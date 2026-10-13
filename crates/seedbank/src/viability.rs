//! Closed-form seed viability (roadmap #7 / #8) — reject a provably-doomed `(seed, cells)` config
//! WITHOUT simulating, reading the engines' OWN quantities so the gate can never disagree with the
//! physics it fronts.

use ages_constants::ConstantsTable;
use ages_engines::{
    climate_lum_viable, world_luminosity_factor, CLIMATE_VIABLE_LUM_HI, CLIMATE_VIABLE_LUM_LO,
};

/// The census grid floor. Below this the outcome classifier reads a DEGENERATE small-grid artifact
/// (e.g. every-cell-a-civ on a 16–32-cell grid), not organic dynamics — so a config below it is not a
/// meaningful sample. The census "deep corpus" runs at 64, which we take as the honest floor for a
/// scannable/reportable world.
pub const MIN_VIABLE_CELLS: u32 = 64;

/// The grid the census-backed `seed_scan` (roadmap #13) populates the DB at — equal to the census grid
/// (`CENSUS_GRID_CELLS`). The server reads the DB at this slice to answer good/verdict/coverage queries
/// WITHOUT depending on the census harness; `seed_scan` asserts this equals `CENSUS_GRID_CELLS`.
pub const CENSUS_SCAN_CELLS: u32 = 64;

/// The macro-step budget the census-backed `seed_scan` runs (equal to the census `CENSUS_STEPS`).
pub const CENSUS_SCAN_STEPS: u64 = 192;

/// The closed-form per-world baseline luminosity `world_lum` for a seed under a constants table — a PURE
/// function of `(seed, draw_schema_version, luminosity_spread)`, NO simulation. Exactly the value the
/// Star engine commits every firing (see [`ages_engines::world_luminosity_factor`]). At the neutral
/// `luminosity_spread == 0.0` this is EXACTLY `1.0` for every seed (the spread is what creates the
/// doomed cold/hot tails), so the climate filter only bites when the profile carries a spread.
#[must_use]
pub fn world_lum(seed: u64, constants: &ConstantsTable) -> f64 {
    world_luminosity_factor(
        seed,
        constants.draw_schema_version,
        constants.emergence.luminosity_spread,
    )
}

/// The closed-form climate-viable band `[LO, HI]` for `world_lum` (the engine's own latch thresholds).
/// Below `LO` a world snowballs (→ Frozen); above `HI` it runs away (→ Boiled).
#[must_use]
pub fn climate_viable_bounds() -> (f64, f64) {
    (CLIMATE_VIABLE_LUM_LO, CLIMATE_VIABLE_LUM_HI)
}

/// Why a config is NOT viable — the first closed-form foreclosure found. Absence of a verdict
/// (`Viability::verdict == None`) is the honest "not provably doomed — must simulate to know" answer,
/// NOT a promise of life or intelligence.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Verdict {
    /// The world's baseline luminosity falls outside the climate-viable band `[LO, HI]`, so the
    /// bistable feedback latches it permanently dead (snowball below `LO`, runaway above `HI`).
    ClimateDead {
        /// The out-of-band `world_lum`.
        world_lum: f64,
        /// The viable band's lower edge (the engine's cold-latch threshold).
        lo: f64,
        /// The viable band's upper edge (the engine's hot-latch threshold).
        hi: f64,
    },
    /// The grid is below the census floor ([`MIN_VIABLE_CELLS`]) — outcomes are a small-grid artifact.
    GridTooSmall {
        /// The requested cell count.
        cells: u32,
        /// The floor it fell below.
        floor: u32,
    },
}

impl Verdict {
    /// A one-line, user-facing reason string (for `ages run` refusal + the manual-seed verdict badge).
    #[must_use]
    pub fn reason(&self) -> String {
        match *self {
            Verdict::ClimateDead { world_lum, lo, hi } => format!(
                "climate latches dead: world_lum {world_lum:.3} is outside the viable band [{lo:.2}, {hi:.2}] \
                 (snowball below, runaway above) — no life can originate"
            ),
            Verdict::GridTooSmall { cells, floor } => format!(
                "grid too small: {cells} cells is below the census floor of {floor} — outcomes on tiny \
                 grids are a degenerate artifact, not organic dynamics"
            ),
        }
    }
}

/// The closed-form viability of a `(seed, cells)` config under a constants table. `world_lum` is always
/// reported (for the live UI badge); `verdict` is `Some` iff the config is PROVABLY doomed.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Viability {
    /// The world's closed-form baseline luminosity (reported even when viable, for the UI badge).
    pub world_lum: f64,
    /// The first foreclosure found, or `None` if the config is not provably doomed.
    pub verdict: Option<Verdict>,
}

impl Viability {
    /// Whether the config is NOT provably doomed (a necessary condition met — NOT a guarantee).
    #[must_use]
    pub fn is_viable(&self) -> bool {
        self.verdict.is_none()
    }

    /// The refusal reason, if doomed.
    #[must_use]
    pub fn reason(&self) -> Option<String> {
        self.verdict.map(|v| v.reason())
    }
}

/// The closed-form pre-flight gate (roadmap #8): reject a `(seed, cells)` config the moment it is
/// PROVABLY doomed — climate latched dead by baseline luminosity, or a sub-census grid. Grid is checked
/// first (a config error the user controls directly), then climate (a property of the seed). This is a
/// NECESSARY-condition filter: `is_viable()` means "might produce a civ, must simulate to know", never a
/// guarantee. Neutral-default / fingerprint-safe: it reads the engines' thresholds and changes no math.
#[must_use]
pub fn viable_config(seed: u64, cells: u32, constants: &ConstantsTable) -> Viability {
    let wl = world_lum(seed, constants);
    let verdict = if cells < MIN_VIABLE_CELLS {
        Some(Verdict::GridTooSmall {
            cells,
            floor: MIN_VIABLE_CELLS,
        })
    } else if !climate_lum_viable(wl) {
        Some(Verdict::ClimateDead {
            world_lum: wl,
            lo: CLIMATE_VIABLE_LUM_LO,
            hi: CLIMATE_VIABLE_LUM_HI,
        })
    } else {
        None
    };
    Viability {
        world_lum: wl,
        verdict,
    }
}

/// The measured climate-viable seed fraction over a seed range (roadmap #7) — computed CLOSED-FORM (no
/// simulation), the foundation the "Generate random" filter and the scan cost model rest on.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ViableFractionStats {
    /// Seeds examined.
    pub total: u64,
    /// Of those, how many are climate-viable (in-band `world_lum`).
    pub viable: u64,
    /// The smallest `world_lum` seen (the coldest world in the range).
    pub lum_min: f64,
    /// The largest `world_lum` seen (the hottest world in the range).
    pub lum_max: f64,
}

impl ViableFractionStats {
    /// The viable fraction in `[0, 1]` (0 when no seeds were examined).
    #[must_use]
    pub fn fraction(&self) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            // total > 0, so the cast is exact for any realistic sweep size.
            #[allow(clippy::cast_precision_loss)]
            {
                self.viable as f64 / self.total as f64
            }
        }
    }
}

/// Sweep `seeds` and measure the climate-viable fraction closed-form under `constants` (roadmap #7).
/// Only the climate band gates here (no grid floor — the fraction is a property of the seeds, not of a
/// chosen grid). The fraction depends entirely on the profile's `luminosity_spread`: at the neutral
/// `0.0` every world is `world_lum == 1.0` (fraction 1.0); at the CLI-default CivRich `0.10` the whole
/// `world_lum` range [0.9,1.1] stays in-band (fraction ≈ 1.0 — nothing is provably doomed); only at the
/// `--realistic` `0.40` does the band [0.6,1.4] spill outside [0.9,1.1] and the fraction fall to ~25%.
#[must_use]
pub fn climate_viable_fraction(
    seeds: impl IntoIterator<Item = u64>,
    constants: &ConstantsTable,
) -> ViableFractionStats {
    let mut total = 0_u64;
    let mut viable = 0_u64;
    let mut lum_min = f64::INFINITY;
    let mut lum_max = f64::NEG_INFINITY;
    for seed in seeds {
        let wl = world_lum(seed, constants);
        total += 1;
        if climate_lum_viable(wl) {
            viable += 1;
        }
        if wl < lum_min {
            lum_min = wl;
        }
        if wl > lum_max {
            lum_max = wl;
        }
    }
    if total == 0 {
        lum_min = 0.0;
        lum_max = 0.0;
    }
    ViableFractionStats {
        total,
        viable,
        lum_min,
        lum_max,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::float_cmp)]
mod tests {
    use super::*;
    use ages_constants::{ConstantsProfile, ConstantsTable};

    // The two shipped profiles differ in their luminosity spread, which is what the closed-form climate
    // filter keys on: the CLI DEFAULT (CivRich) carries spread 0.10 (world_lum ∈ [0.9,1.1] — the whole
    // range is inside the viable band, so NO world is climate-doomed), while `--realistic` (Default /
    // provisional) carries spread 0.40 (world_lum ∈ [0.6,1.4] — the roadmap's ~25% viable, ~75% doomed).
    fn civrich_profile() -> ConstantsTable {
        ConstantsTable::from_profile(ConstantsProfile::CivRich)
    }
    fn realistic_profile() -> ConstantsTable {
        ConstantsTable::from_profile(ConstantsProfile::Default)
    }

    #[test]
    fn shipped_profiles_carry_the_expected_spreads() {
        // Pin the spreads the filter's behaviour depends on (a regression guard: if a profile's spread
        // changes, the climate gate's cull rate changes with it).
        assert_eq!(civrich_profile().emergence.luminosity_spread, 0.10);
        assert_eq!(realistic_profile().emergence.luminosity_spread, 0.40);
    }

    #[test]
    fn neutral_spread_makes_every_world_viable() {
        // At luminosity_spread == 0.0, world_lum is exactly 1.0 for every seed ⇒ all climate-viable.
        let mut c = civrich_profile();
        c.emergence.luminosity_spread = 0.0;
        for seed in 0..1000_u64 {
            assert_eq!(world_lum(seed, &c), 1.0);
            assert!(viable_config(seed, 64, &c).is_viable());
        }
        let stats = climate_viable_fraction(0..1000, &c);
        assert_eq!(stats.viable, stats.total);
        assert_eq!(stats.fraction(), 1.0);
    }

    #[test]
    fn civrich_default_is_entirely_climate_viable() {
        // At the CLI default spread 0.10, world_lum ∈ [0.90, 1.10) sits ENTIRELY inside the viable band
        // [0.9, 1.1], so the closed-form CLIMATE gate rejects nothing — it is honest, not broken: no
        // CivRich world is provably climate-doomed. (The grid floor is the only closed-form cull here.)
        let c = civrich_profile();
        let stats = climate_viable_fraction(0..20_000_u64, &c);
        assert_eq!(
            stats.viable, stats.total,
            "spread 0.10 keeps every world in-band"
        );
        assert!(stats.lum_min >= 0.9 - 1e-9 && stats.lum_max <= 1.1 + 1e-9);
    }

    #[test]
    fn measured_viable_fraction_matches_roadmap_estimate() {
        // At the --realistic spread 0.40 the closed-form gate now tests the SUFFICIENCY (doom) band
        // [DOOM_LO, DOOM_HI] = [0.75, 1.20], NOT the narrower latch-ACTIVATION band [0.9, 1.1] — the old
        // band over-culled ~a third of refused seeds that did not actually freeze/boil (measured by
        // harness/census/tests/climate_verdict_soundness). Widening to sufficiency raises the viable
        // fraction from ~0.25 to ~0.57 (the doom band covers 0.45 of the spread-driven [0.6, 1.4] range).
        // Assert a wide, honest bracket around ~0.57.
        let c = realistic_profile();
        let stats = climate_viable_fraction(0..20_000_u64, &c);
        let f = stats.fraction();
        assert!(
            (0.48..0.66).contains(&f),
            "climate-viable fraction {f} should sit near the sufficiency band's ~0.57 (band [0.48,0.66])"
        );
        // The world_lum range must sit inside [1-spread, 1+spread] and genuinely reach both tails.
        let spread = c.emergence.luminosity_spread;
        assert!(stats.lum_min >= 1.0 - spread - 1e-9 && stats.lum_min < 0.9);
        assert!(stats.lum_max <= 1.0 + spread + 1e-9 && stats.lum_max > 1.1);
    }

    #[test]
    fn grid_floor_rejects_small_grids_first() {
        let c = civrich_profile();
        // A tiny grid is refused regardless of the seed's climate.
        let v = viable_config(7, 32, &c);
        assert!(!v.is_viable());
        assert!(matches!(
            v.verdict,
            Some(Verdict::GridTooSmall { cells: 32, .. })
        ));
        assert!(v.reason().unwrap().contains("grid too small"));
    }

    #[test]
    fn climate_dead_seed_is_rejected_with_a_reason() {
        let c = realistic_profile(); // spread 0.40 — the doomed ~75% exist here
                                     // Find a seed the closed-form gate rejects on climate at an ample grid.
        let doomed = (0..10_000_u64).find(|&s| {
            let v = viable_config(s, 1024, &c);
            matches!(v.verdict, Some(Verdict::ClimateDead { .. }))
        });
        let doomed = doomed.expect("a climate-dead seed exists in the first 10k at spread 0.40");
        let v = viable_config(doomed, 1024, &c);
        assert!(!v.is_viable());
        let reason = v.reason().unwrap();
        assert!(
            reason.contains("climate latches dead"),
            "reason was: {reason}"
        );
        // And its world_lum is genuinely out of band.
        assert!(v.world_lum < CLIMATE_VIABLE_LUM_LO || v.world_lum > CLIMATE_VIABLE_LUM_HI);
    }
}
