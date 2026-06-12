//! ★ CONT-PHYSICS (D-126, SPEC §6 P7.6) — sensible LONG-RUN end-states.
//!
//! An open-ended run (CONT-LOOP) is driven FAR past the production `CENSUS_STEPS` (192). This suite
//! proves that a long horizon stays a LIVING HISTORY — sensible, conserving, EVOLVING — rather than
//! panicking, violating conservation, or freezing into a static attractor. It drives each seed to a
//! multiple of the production budget via [`ages_harness_census::long_run_report`] and grades:
//!
//! CONT-PHYS-01 — TOTALITY + CONSERVATION over the horizon: the run commits EVERY tick to the horizon
//!   with NO abort. The per-step kernel returns `Err` on any conservation residual (NF-2) or
//!   admissibility exhaustion, so a clean long run proves BOTH NF-7 (no panic) and NF-2 (conservation)
//!   hold not just at 192 but across the whole deep-time horizon.
//! CONT-PHYS-02 — STELLAR EVOLUTION (the world is not frozen): mean insolation RISES from the early to
//!   the late probe (main-sequence brightening — the star ages, the planet warms over deep time) and
//!   mean stellar XUV FALLS (a settling star). The long run is a moving history, not a fixed point.
//! CONT-PHYS-03 — EPOCH TURNOVER: across the corpus the runs visit ≥ 2 distinct committed epoch classes
//!   (the deep-time forcing drives the world THROUGH epochs, not stuck in one).
//! CONT-PHYS-04 — DETERMINISM (NF-1): the long-run report reproduces over a subset (a pure fn of the
//!   inputs at any horizon).
//!
//! Graded under `provisional()` (fast); these are properties of the long-run PHYSICS (totality,
//! conservation, secular trends), profile-independent.
#![allow(clippy::doc_markdown)]

use ages_constants::ConstantsTable;
use ages_harness_census::{census_constants, long_run_report, LongRunReport};

/// The long-run corpus (first 3 FROZEN seeds) — small, since each run drives many ticks.
const PHYS_CORPUS: u32 = 3;
/// A SMALL grid: the long-run properties (totality, conservation, the stellar secular trends, epoch
/// turnover, determinism) hold at ANY cell count, so 16 cells keeps the deep-time horizon cheap.
const PHYS_CELLS: u32 = 16;
/// The early stellar probe tick (a young star, just past genesis transients).
const EARLY_TICK: u64 = 48;
/// The late probe tick / horizon — 4× the production `CENSUS_STEPS`, i.e. deep time past the usual run.
const LATE_TICK: u64 = 4 * census_constants::CENSUS_STEPS;

#[test]
fn long_runs_stay_a_living_history_not_a_frozen_attractor() {
    // Determinism (CONT-PHYS-04) is a universal property — re-running this many seeds proves it.
    const DETERMINISM_SUBSET: usize = 2;
    let table = ConstantsTable::provisional();
    let seeds: Vec<u64> = (0..PHYS_CORPUS).map(census_constants::nth_seed).collect();

    // Each report is a pure deterministic fn of (seed, constants, ticks) ⇒ run across seeds in parallel
    // with the inner science forced serial (byte-identical — a valid partition; D-121).
    std::env::set_var("AGES_SCIENCE_THREADS", "1");
    let reports: Vec<(u64, LongRunReport)> = std::thread::scope(|scope| {
        let table = &table;
        let handles: Vec<_> = seeds
            .iter()
            .map(|&seed| {
                scope.spawn(move || {
                    (
                        seed,
                        long_run_report(seed, table, PHYS_CELLS, EARLY_TICK, LATE_TICK),
                    )
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("long-run thread"))
            .collect()
    });

    let dump = || -> String {
        use std::fmt::Write as _;
        let mut s = String::new();
        for (seed, r) in &reports {
            let _ = writeln!(
                s,
                "  seed={seed:#018x} aborted={:?} ticks={} insol {:.4}->{:.4} xuv {:.4}->{:.4} epochs={}",
                r.aborted_at,
                r.committed_ticks,
                r.mean_insolation_early,
                r.mean_insolation_late,
                r.mean_xuv_early,
                r.mean_xuv_late,
                r.distinct_epochs,
            );
        }
        s
    };

    // --- CONT-PHYS-01: TOTALITY + CONSERVATION across the deep-time horizon. ---
    for (seed, r) in &reports {
        assert_eq!(
            r.aborted_at, None,
            "CONT-PHYS-01 VIOLATED: seed {seed:#018x} aborted at {:?} (a long run must commit every \
             tick — no panic (NF-7), no conservation residual (NF-2) — over the whole horizon).\n{}",
            r.aborted_at,
            dump()
        );
        assert_eq!(
            r.committed_ticks,
            LATE_TICK,
            "CONT-PHYS-01: the run drove the full horizon ({LATE_TICK} ticks).\n{}",
            dump()
        );
    }

    // --- CONT-PHYS-02: STELLAR EVOLUTION — brightening insolation, decaying XUV (a moving history). ---
    for (seed, r) in &reports {
        assert!(
            r.mean_insolation_late > r.mean_insolation_early,
            "CONT-PHYS-02 VIOLATED: seed {seed:#018x} insolation did not rise over deep time \
             ({:.6} -> {:.6}) — the star must brighten on the main sequence (the world is not frozen).\n{}",
            r.mean_insolation_early,
            r.mean_insolation_late,
            dump()
        );
        assert!(
            r.mean_xuv_late < r.mean_xuv_early,
            "CONT-PHYS-02 VIOLATED: seed {seed:#018x} XUV did not decay over deep time ({:.6} -> {:.6}) \
             — an aging star settles.\n{}",
            r.mean_xuv_early,
            r.mean_xuv_late,
            dump()
        );
    }

    // --- CONT-PHYS-03: EPOCH TURNOVER — the corpus passes through ≥ 2 distinct epoch classes. ---
    let max_distinct_epochs = reports
        .iter()
        .map(|(_, r)| r.distinct_epochs)
        .max()
        .unwrap_or(0);
    assert!(
        max_distinct_epochs >= 2,
        "CONT-PHYS-03 VIOLATED: no seed visited ≥ 2 epoch classes over {LATE_TICK} ticks — a deep-time \
         run should move THROUGH epochs, not freeze in one.\n{}",
        dump()
    );

    // --- CONT-PHYS-04: DETERMINISM (NF-1) over a subset (see `DETERMINISM_SUBSET`). ---
    for (seed, r) in reports.iter().take(DETERMINISM_SUBSET) {
        let again = long_run_report(*seed, &table, PHYS_CELLS, EARLY_TICK, LATE_TICK);
        assert_eq!(
            &again, r,
            "CONT-PHYS-04 VIOLATED: seed {seed:#018x} long-run report is not reproducible (NF-1)."
        );
    }
}
