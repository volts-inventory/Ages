//! The outcome data model (roadmap #12): the classified fate of a fully-simulated `(seed, cells, steps,
//! constants_fingerprint)` config, and the composite key it is stored under.

/// The classified fate of a fully-simulated world. Extends the census's four `OutcomeClass` classes
/// (`Dead|Frozen|Boiled|Microbial`) with a `Civ` tier for a world that crossed the intelligence gate.
///
/// The variants are NOT a single total order (Dead/Frozen/Boiled are three distinct *lifeless* fates);
/// the meaningful ranking for "good" queries is [`OutcomeTier::achievement_rank`] — 0 lifeless, 1
/// microbial life, 2 civilization. "Good" is a THRESHOLD over that rank chosen at query time, never a
/// stored bool (roadmap #12).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum OutcomeTier {
    /// No life — the world never crossed abiogenesis (and is not a climate-latched frozen/boiled world).
    Dead,
    /// Climate latched to a snowball — permanently frozen, lifeless.
    Frozen,
    /// Climate latched to a runaway greenhouse — permanently boiled, lifeless.
    Boiled,
    /// Life originated and persisted, but no civilization emerged.
    Microbial,
    /// A civilization emerged (the intelligence gate crossed / peak `n_civ >= 1`).
    Civ,
}

impl OutcomeTier {
    /// The stable persistence/display label (matches the roadmap's `dead|frozen|boiled|microbial|civ`).
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            OutcomeTier::Dead => "dead",
            OutcomeTier::Frozen => "frozen",
            OutcomeTier::Boiled => "boiled",
            OutcomeTier::Microbial => "microbial",
            OutcomeTier::Civ => "civ",
        }
    }

    /// Parse a persisted label back to a tier (`None` on an unknown label — a forward-compat guard).
    #[must_use]
    pub fn from_label(s: &str) -> Option<Self> {
        Some(match s {
            "dead" => OutcomeTier::Dead,
            "frozen" => OutcomeTier::Frozen,
            "boiled" => OutcomeTier::Boiled,
            "microbial" => OutcomeTier::Microbial,
            "civ" => OutcomeTier::Civ,
            _ => return None,
        })
    }

    /// The achievement rank for "good at tier" queries: 0 = lifeless (Dead/Frozen/Boiled), 1 = microbial
    /// life, 2 = civilization. A query for "good at rank ≥ 1" returns every life-bearing world; "≥ 2"
    /// returns only civ worlds.
    #[must_use]
    pub fn achievement_rank(self) -> u8 {
        match self {
            OutcomeTier::Dead | OutcomeTier::Frozen | OutcomeTier::Boiled => 0,
            OutcomeTier::Microbial => 1,
            OutcomeTier::Civ => 2,
        }
    }

    /// Whether the world is a KNOWN-BAD outcome (lifeless — nothing worth revisiting for a "good" draw).
    #[must_use]
    pub fn is_bad(self) -> bool {
        self.achievement_rank() == 0
    }
}

/// The composite key a scanned outcome is stored under (roadmap #12). Two identity fingerprints are IN
/// the key, so a change to either mints fresh keys and old rows are simply never matched again —
/// automatic staleness handling, no migration:
/// - `constants_fp` (a [`ages_constants::ConstantsTable::constants_content_fingerprint`]) — a constants
///   change invalidates old rows.
/// - `build_platform_fp` (the record header's [`ages_world::build_platform_fp`], passed in by the
///   caller so this crate stays kernel-free) — because kernel determinism is bit-identity scoped PER
///   build/platform (NF-1): libm transcendentals (`exp`/`expm1`/`log`) and the FP-env enforcement are
///   platform-dependent, so an outcome classified on one CPU/build is only reproducible on that same
///   build/platform. Keying on it means a row is matched ONLY on the platform it was scanned on — the
///   exact same identity the CLI's `reproduce` gate checks — so a shared DB never serves a verdict this
///   machine's kernel would not reproduce; a foreign-platform row is simply invisible (→ rescan).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SeedKey {
    /// The kernel seed (exact reproduction).
    pub seed: u64,
    /// The grid cell count.
    pub cells: u32,
    /// The number of macro-steps simulated.
    pub steps: u64,
    /// The constants content fingerprint (`constants_content_fingerprint`).
    pub constants_fp: u64,
    /// The build/platform fingerprint (`ages_world::build_platform_fp`) — scopes the row to the
    /// CPU/build it was classified on (see the type doc: kernel determinism is per-platform).
    pub build_platform_fp: u64,
}

impl SeedKey {
    /// Build a key.
    #[must_use]
    pub fn new(
        seed: u64,
        cells: u32,
        steps: u64,
        constants_fp: u64,
        build_platform_fp: u64,
    ) -> Self {
        Self {
            seed,
            cells,
            steps,
            constants_fp,
            build_platform_fp,
        }
    }
}

/// One scanned outcome row: the config key, its classified [`OutcomeTier`], and the peak `n_civ` the run
/// reached (stored so a "good" threshold can be chosen at query time, not baked in at scan time).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SeedRecord {
    /// The config this outcome is for.
    pub key: SeedKey,
    /// The classified fate.
    pub tier: OutcomeTier,
    /// The peak number of civilizations the run reached (0 for a lifeless/microbial world).
    pub peak_n_civ: u32,
}

impl SeedRecord {
    /// Build a record.
    #[must_use]
    pub fn new(key: SeedKey, tier: OutcomeTier, peak_n_civ: u32) -> Self {
        Self {
            key,
            tier,
            peak_n_civ,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_round_trip() {
        for t in [
            OutcomeTier::Dead,
            OutcomeTier::Frozen,
            OutcomeTier::Boiled,
            OutcomeTier::Microbial,
            OutcomeTier::Civ,
        ] {
            assert_eq!(OutcomeTier::from_label(t.label()), Some(t));
        }
        assert_eq!(OutcomeTier::from_label("nonsense"), None);
    }

    #[test]
    fn achievement_ranks_order_life_then_civ() {
        assert_eq!(OutcomeTier::Dead.achievement_rank(), 0);
        assert_eq!(OutcomeTier::Frozen.achievement_rank(), 0);
        assert_eq!(OutcomeTier::Boiled.achievement_rank(), 0);
        assert_eq!(OutcomeTier::Microbial.achievement_rank(), 1);
        assert_eq!(OutcomeTier::Civ.achievement_rank(), 2);
        assert!(OutcomeTier::Frozen.is_bad());
        assert!(!OutcomeTier::Civ.is_bad());
    }
}
