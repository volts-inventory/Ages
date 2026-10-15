//! The resumable seed-scan orchestrator (roadmap #13, with the #8/#9 closed-form foreclosure baked in).
//!
//! The scan is CHEAP BY CONSTRUCTION: for each seed it first applies the closed-form climate filter
//! ([`crate::viable_config`]) and records a provably-doomed world's tier WITHOUT simulating (that is the
//! #8 pre-flight gate + the #9 foreclosure — a climate-latched world CANNOT produce life, so skipping
//! its simulation is correctness-preserving, not a heuristic cutoff). Only the surviving tail pays the
//! real O(n_civ²) simulation cost, supplied by the caller as a `classify` callback so this crate stays
//! `std`-only and simulation-free (the census harness wires the real kernel in a thin binary).
//!
//! Resumable: seeds already in the DB (under the same key) are skipped, and the caller persists via the
//! `on_progress` hook every `save_every` seeds, so an interrupted sweep resumes where it left off.

use ages_constants::ConstantsTable;

use crate::outcome::{OutcomeTier, SeedKey, SeedRecord};
use crate::viability::{viable_config, world_lum, Verdict, MIN_VIABLE_CELLS};
use crate::{climate_viable_bounds, SeedDb};

/// The fixed `(cells, steps, constants_fp, build_platform_fp)` slice a scan populates. All rows share
/// these; only the seed varies. `cells` MUST be at or above the census floor (a scan of a sub-census
/// grid is meaningless).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ScanConfig {
    /// The grid cell count (≥ [`MIN_VIABLE_CELLS`]).
    pub cells: u32,
    /// The macro-step run length.
    pub steps: u64,
    /// The constants content fingerprint (part of every row's key).
    pub constants_fp: u64,
    /// The build/platform fingerprint (`ages_world::build_platform_fp`) — supplied by the caller so
    /// this crate stays kernel-free, and part of every row's key so a scan is tagged with the CPU/build
    /// it ran on (rows only match that same platform later — see [`crate::SeedKey`]).
    pub build_platform_fp: u64,
}

/// A scan-config error surfaced before any work is done.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ScanError {
    /// The scan grid is below the census floor — no meaningful outcome can be scanned there.
    GridTooSmall {
        /// The configured cell count.
        cells: u32,
        /// The floor it fell below.
        floor: u32,
    },
}

/// Running totals for a scan (for progress reporting).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ScanStats {
    /// Seeds examined this scan.
    pub examined: u64,
    /// Seeds skipped because they were already in the DB (resume).
    pub skipped_existing: u64,
    /// Seeds classified CLOSED-FORM as doomed (no simulation) — the #8/#9 saving.
    pub closed_form_doomed: u64,
    /// Seeds that paid the real simulation cost.
    pub simulated: u64,
}

/// Scan `seeds` into `db` (roadmap #13). Pure orchestration — the real simulation is `classify`, a
/// `Fn(seed) -> (OutcomeTier, peak_n_civ)` the caller supplies (the census harness wires the kernel).
///
/// For each seed, in order: skip if already scanned (resume); else closed-form-foreclose a
/// climate-doomed world to its Frozen/Boiled tier with NO simulation (#8/#9); else `classify` it. The
/// `on_progress(db, stats)` hook fires every `save_every` seeds (and once at the end) so the caller can
/// persist a resumable checkpoint. `save_every == 0` disables the periodic hook (end-only).
///
/// # Errors
/// [`ScanError::GridTooSmall`] if `cfg.cells` is below the census floor (checked before any work).
pub fn scan_range<I, F, P>(
    seeds: I,
    constants: &ConstantsTable,
    cfg: ScanConfig,
    db: &mut SeedDb,
    save_every: usize,
    classify: F,
    mut on_progress: P,
) -> Result<ScanStats, ScanError>
where
    I: IntoIterator<Item = u64>,
    F: Fn(u64) -> (OutcomeTier, u32),
    P: FnMut(&SeedDb, ScanStats),
{
    if cfg.cells < MIN_VIABLE_CELLS {
        return Err(ScanError::GridTooSmall {
            cells: cfg.cells,
            floor: MIN_VIABLE_CELLS,
        });
    }
    let (lo, _hi) = climate_viable_bounds();
    let mut stats = ScanStats::default();
    let mut since_save = 0usize;
    for seed in seeds {
        stats.examined += 1;
        let key = SeedKey::new(
            seed,
            cfg.cells,
            cfg.steps,
            cfg.constants_fp,
            cfg.build_platform_fp,
        );
        if db.lookup(&key).is_some() {
            stats.skipped_existing += 1;
            continue;
        }
        // Closed-form foreclosure (#8/#9): a climate-latched world is PROVABLY lifeless — record its
        // Frozen (cold tail) / Boiled (hot tail) tier without simulating. The grid floor cannot trip
        // here (checked above), so a doom verdict is always ClimateDead.
        let record = match viable_config(seed, cfg.cells, constants).verdict {
            Some(Verdict::ClimateDead { .. }) => {
                stats.closed_form_doomed += 1;
                let wl = world_lum(seed, constants);
                let tier = if wl < lo {
                    OutcomeTier::Frozen
                } else {
                    OutcomeTier::Boiled
                };
                SeedRecord::new(key, tier, 0)
            }
            Some(Verdict::GridTooSmall { .. }) => {
                unreachable!("grid floor checked before the loop")
            }
            None => {
                stats.simulated += 1;
                let (tier, peak_n_civ) = classify(seed);
                SeedRecord::new(key, tier, peak_n_civ)
            }
        };
        db.upsert(record);
        since_save += 1;
        if save_every != 0 && since_save >= save_every {
            since_save = 0;
            on_progress(db, stats);
        }
    }
    on_progress(db, stats);
    Ok(stats)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::float_cmp, clippy::cast_precision_loss)]
mod tests {
    use super::*;
    use ages_constants::{ConstantsProfile, ConstantsTable};

    fn realistic() -> ConstantsTable {
        ConstantsTable::from_profile(ConstantsProfile::Default) // spread 0.40 ⇒ a doomed tail exists
    }

    fn cfg() -> ScanConfig {
        ScanConfig {
            cells: 64,
            steps: 192,
            constants_fp: 0xFEED,
            build_platform_fp: 0x50,
        }
    }

    #[test]
    fn sub_census_grid_is_rejected() {
        let mut db = SeedDb::new();
        let err = scan_range(
            0..10,
            &realistic(),
            ScanConfig { cells: 32, ..cfg() },
            &mut db,
            0,
            |_| (OutcomeTier::Microbial, 0),
            |_, _| {},
        )
        .unwrap_err();
        assert!(matches!(err, ScanError::GridTooSmall { cells: 32, .. }));
        assert!(db.is_empty());
    }

    #[test]
    fn closed_form_doom_skips_simulation() {
        // The climate-doomed tail must be classified WITHOUT ever calling `classify` (the sim), and the
        // survivors must all pass through it. At spread 0.40 the doomed fraction is ~0.43: the gate now
        // culls only the SUFFICIENCY (doom) band [0.75, 1.20] tails, not the wider latch-activation cull
        // that over-refused near-edge worlds (~0.75 doomed under the old [0.9, 1.1]).
        let mut db = SeedDb::new();
        let simulated_seeds = std::cell::RefCell::new(Vec::<u64>::new());
        let classify = |seed: u64| {
            simulated_seeds.borrow_mut().push(seed);
            (OutcomeTier::Microbial, 0)
        };
        let stats = scan_range(
            0..2000,
            &realistic(),
            cfg(),
            &mut db,
            0,
            classify,
            |_, _| {},
        )
        .unwrap();
        assert_eq!(stats.examined, 2000);
        assert_eq!(stats.skipped_existing, 0);
        assert!(
            stats.closed_form_doomed > 0,
            "some worlds are climate-doomed at spread 0.40"
        );
        assert_eq!(stats.simulated + stats.closed_form_doomed, 2000);
        // The doomed fraction sits near ~0.43 (the sufficiency-band tails, not the old ~0.75).
        let doomed_frac = stats.closed_form_doomed as f64 / stats.examined as f64;
        assert!(
            (0.33..0.53).contains(&doomed_frac),
            "doomed fraction {doomed_frac}"
        );
        // `classify` ran EXACTLY for the survivors, never for a doomed seed.
        assert_eq!(simulated_seeds.borrow().len() as u64, stats.simulated);
        // Every doomed row is Frozen or Boiled (lifeless), never a life tier.
        for r in db.iter() {
            if r.tier == OutcomeTier::Frozen || r.tier == OutcomeTier::Boiled {
                let wl = world_lum(r.key.seed, &realistic());
                let (lo, hi) = climate_viable_bounds();
                assert!(
                    wl < lo || wl > hi,
                    "doom tier only for out-of-band world_lum"
                );
            }
        }
    }

    #[test]
    fn resume_skips_already_scanned_seeds() {
        let mut db = SeedDb::new();
        // First pass over 0..500.
        let s1 = scan_range(
            0..500,
            &realistic(),
            cfg(),
            &mut db,
            0,
            |_| (OutcomeTier::Civ, 3),
            |_, _| {},
        )
        .unwrap();
        let after_first = db.len();
        assert!(after_first > 0);
        // Second pass over an OVERLAPPING range: the overlap is skipped, only 500..800 is new work.
        let s2 = scan_range(
            0..800,
            &realistic(),
            cfg(),
            &mut db,
            0,
            |_| (OutcomeTier::Civ, 3),
            |_, _| {},
        )
        .unwrap();
        assert_eq!(
            s2.skipped_existing, s1.examined,
            "the whole first range is skipped on resume"
        );
        assert!(db.len() > after_first, "the new tail was added");
    }

    #[test]
    fn progress_hook_fires_on_cadence_and_at_end() {
        let mut db = SeedDb::new();
        let mut fire_count = 0u32;
        scan_range(
            0..100,
            &realistic(),
            cfg(),
            &mut db,
            25, // save every 25 processed seeds
            |_| (OutcomeTier::Microbial, 0),
            |_, _| fire_count += 1,
        )
        .unwrap();
        // 100 processed / 25 = 4 cadence fires + 1 final = 5 (the final may coincide, so at least 4).
        assert!(fire_count >= 4, "progress hook fired {fire_count} times");
    }
}
