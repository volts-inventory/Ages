//! ★ CONT-ACCEPTANCE (D-125, SPEC §6 P7.6) — the OPEN-ENDED acceptance model.
//!
//! The frozen AC-P5 / AC-CIV gates grade a SINGLE endpoint snapshot at `CENSUS_STEPS` (192). An
//! open-ended run (CONT-LOOP) has no fixed endpoint, so its acceptance must grade a TRAJECTORY — the
//! outcome sampled at a SCHEDULE of ticks — as a distribution / steady-state OVER TIME, not at one lucky
//! endpoint. This suite grades [`ages_harness_census::outcome_trajectory`] (the snapshot-at-N primitive)
//! on properties that hold for ANY schedule, while PRESERVING the 192-snapshot as the regression
//! baseline: the trajectory's endpoint snapshot is byte-equal to the frozen `run_one` verdict, so the
//! existing AC-P5 / AC-CIV gates are unaffected (they keep grading the 192 endpoint).
//!
//! CONT-ACC-01 — BASELINE PRESERVED: for every seed, the trajectory's `CENSUS_STEPS` snapshot EQUALS the
//!   frozen single-endpoint `run_one` verdict (same sparse-keyframe cadence, same endpoint — by
//!   construction). The open-ended primitive does not perturb the regression baseline.
//! CONT-ACC-02 — DETERMINISM (NF-1): the same `(seed, constants, schedule)` yields an identical
//!   trajectory across runs (the open-ended sampling is a pure deterministic fn — reproducible).
//! CONT-ACC-03 — STRUCTURE: a trajectory has exactly one snapshot per requested tick, in order.
//! CONT-ACC-04 — DISCRIMINATING + SETTLING: across the corpus the endpoint snapshots show ≥ 2 distinct
//!   outcome classes (the schedule captures a real, varied world distribution — not a constant), and a
//!   non-vacuous fraction of seeds have SETTLED by the late schedule (the 144 and 192 snapshots agree —
//!   the runs reach a steady class rather than flipping at the end).
//!
//! Graded under `provisional()` (the fast Default profile, ~1.55 s/run at the 64-cell census grid):
//! these are PROPERTIES OF THE ACCEPTANCE MODEL (baseline-equality, determinism, structure,
//! discrimination), independent of profile. The civ-RICH every-world habitability thesis stays graded by
//! `m76_civ_guarantee` at its 192 endpoint.
#![allow(clippy::doc_markdown)]

use std::collections::BTreeSet;
use std::fmt::Write as _;

use ages_constants::ConstantsTable;
use ages_harness_census::{
    census_constants, outcome_trajectory, run_one_with_constants, OutcomeClass,
};

/// The open-ended acceptance corpus (first 12 FROZEN seeds) — small, fast under provisional.
const CONT_CORPUS: u32 = 12;

/// The snapshot schedule: quarter, half, three-quarter, and the `CENSUS_STEPS` endpoint. The endpoint
/// MUST be `CENSUS_STEPS` so CONT-ACC-01 can compare it to the frozen `run_one` baseline.
const SCHEDULE: [u64; 4] = [48, 96, 144, census_constants::CENSUS_STEPS];

#[test]
fn open_ended_outcome_trajectory_is_a_valid_acceptance_model() {
    // Determinism (CONT-ACC-02) is a universal property of the pure sampling fn — re-running this many
    // of the seeds demonstrates it without a second full-corpus pass.
    const DETERMINISM_SUBSET: usize = 3;
    let table = ConstantsTable::provisional();
    let seeds: Vec<u64> = (0..CONT_CORPUS).map(census_constants::nth_seed).collect();

    // Each seed's trajectory is a pure deterministic fn of (seed, constants, schedule) ⇒ run the corpus
    // ACROSS SEEDS in parallel (D-121); the inner science is forced serial so N seeds × hw does not
    // oversubscribe (byte-identical — serial science is a valid partition).
    std::env::set_var("AGES_SCIENCE_THREADS", "1");
    // Per seed: the trajectory AND the independent single-endpoint `run_one` baseline, computed on the
    // SAME thread so both parallelize across seeds (the baseline pass is not a serial second corpus).
    let trajectories: Vec<(u64, Vec<ages_harness_census::OutcomeSnapshot>, OutcomeClass)> =
        std::thread::scope(|scope| {
            let table = &table;
            let handles: Vec<_> = seeds
                .iter()
                .map(|&seed| {
                    scope.spawn(move || {
                        let traj = outcome_trajectory(seed, table, &SCHEDULE);
                        let baseline = run_one_with_constants(seed, table).outcome;
                        (seed, traj, baseline)
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|h| h.join().expect("trajectory thread"))
                .collect()
        });

    let dump = || -> String {
        let mut s = String::new();
        for (seed, traj, _baseline) in &trajectories {
            let pts: Vec<String> = traj
                .iter()
                .map(|p| format!("{}:{:?}", p.at_tick, p.outcome))
                .collect();
            let _ = writeln!(s, "  seed={seed:#018x} [{}]", pts.join(" "));
        }
        s
    };

    // --- CONT-ACC-03: STRUCTURE — one snapshot per requested tick, in order. ---
    for (seed, traj, _baseline) in &trajectories {
        assert_eq!(
            traj.len(),
            SCHEDULE.len(),
            "CONT-ACC-03: seed {seed:#018x} trajectory has one snapshot per scheduled tick"
        );
        for (snap, &tick) in traj.iter().zip(SCHEDULE.iter()) {
            assert_eq!(
                snap.at_tick, tick,
                "CONT-ACC-03: snapshots are in the requested tick order"
            );
        }
    }

    // --- CONT-ACC-01: BASELINE PRESERVED — the endpoint snapshot == the frozen run_one verdict. ---
    for (seed, traj, baseline) in &trajectories {
        let endpoint = traj.last().expect("non-empty schedule");
        assert_eq!(
            endpoint.at_tick,
            census_constants::CENSUS_STEPS,
            "the schedule's endpoint is CENSUS_STEPS"
        );
        assert_eq!(
            endpoint.outcome,
            *baseline,
            "CONT-ACC-01 VIOLATED: seed {seed:#018x} trajectory endpoint {:?} != frozen run_one \
             baseline {baseline:?} (the 192-snapshot regression baseline must be preserved).\n{}",
            endpoint.outcome,
            dump()
        );
    }

    // --- CONT-ACC-02: DETERMINISM (NF-1) — the same inputs reproduce the same trajectory (a SUBSET; see
    //     `DETERMINISM_SUBSET`). ---
    for (seed, traj, _baseline) in trajectories.iter().take(DETERMINISM_SUBSET) {
        let again = outcome_trajectory(*seed, &table, &SCHEDULE);
        assert_eq!(
            &again, traj,
            "CONT-ACC-02 VIOLATED: seed {seed:#018x} trajectory is not reproducible (NF-1)."
        );
    }

    // --- CONT-ACC-04: DISCRIMINATING + SETTLING. ---
    // `OutcomeClass` is not `Ord`; key the distinct set on a stable small index per class.
    let class_index = |c: OutcomeClass| -> u8 {
        match c {
            OutcomeClass::Dead => 0,
            OutcomeClass::Frozen => 1,
            OutcomeClass::Boiled => 2,
            OutcomeClass::Microbial => 3,
        }
    };
    let endpoint_classes: BTreeSet<u8> = trajectories
        .iter()
        .map(|(_, t, _)| class_index(t.last().unwrap().outcome))
        .collect();
    assert!(
        endpoint_classes.len() >= 2,
        "CONT-ACC-04 VIOLATED: the corpus must show ≥ 2 distinct endpoint classes (a discriminating \
         distribution, not a constant); got {endpoint_classes:?}.\n{}",
        dump()
    );
    // SETTLING: a non-vacuous fraction of seeds have reached a steady class by the late schedule — the
    // 144 and 192 snapshots agree (the runs are not still flipping class at the end). This is the
    // steady-state observation an open-ended acceptance rests on; asserted as non-vacuous (> 0) rather
    // than a hard fraction so a legitimately churning seed does not fail the gate.
    let settled = trajectories
        .iter()
        .filter(|(_, t, _)| {
            let n = t.len();
            n >= 2 && t[n - 1].outcome == t[n - 2].outcome
        })
        .count();
    assert!(
        settled > 0,
        "CONT-ACC-04 VIOLATED: no seed settled (144 == 192 snapshot) — an open-ended run should reach \
         a steady class for at least some worlds.\n{}",
        dump()
    );
}
