//! AC-P5-05 — the two NUMBERED census checks (M7/P5 `M7-STRADDLE-NUMBERED-CHECKS`; SPEC AC-P5-05;
//! DECISIONS D-070 / D-075).
//!
//! SPEC AC-P5-05: "The two numbered census checks: active OR-path count > 1 per floored gate, and
//! expected alive-time > summed expected gate-crossing time (with margin) on the favorable
//! sub-ensemble."
//!
//! Both checks are PURE deterministic functions of the census artifact ([`RunCensus`]'s gate-crossing
//! log + alive-time):
//!
//! - **(05a) active OR-path count > 1 per floored gate** — a floored gate must be REACHABLE via more
//!   than one upstream route. The "OR-path count" of a gate is computed as the number of DISTINCT
//!   upstream-gate SIGNATURES among the runs that crossed it (the set of upstream gates each crosser
//!   had ALSO crossed at-or-before the gate's own crossing tick). `> 1` distinct signature ⇒ the gate
//!   is reached by genuinely different upstream histories — an OR of paths, not a single funnel.
//! - **(05b) expected alive-time > summed expected gate-crossing time (with margin)** — on the
//!   FAVORABLE sub-ensemble (the life-bearing cohort: runs that crossed `LifeOnset`), the expected
//!   alive-time must EXCEED the summed expected crossing time of the early structural rungs the cohort
//!   traverses, with a margin (the alive window CONTAINS the gate-crossing process — the OD-6 property).
//!
//! Each is paired with a NON-VACUITY counterexample: a degenerate SYNTHETIC corpus (a single funnelled
//! path, or an alive window shorter than the summed crossing time) FAILS the corresponding check.
// Domain jargon (AC-P5-05, OR-path, NF-*, macro_tick, alive-time, favorable sub-ensemble, OD-6) floods
// `doc_markdown` in this doc-heavy harness test (each integration-test file is its own crate root —
// LEARNINGS §D).
#![allow(clippy::doc_markdown)]

use ages_harness_census::{run_corpus, CensusGate, RunCensus};

/// A SMALL real corpus for the numbered grade — enough crossers per floored gate to expose >1 upstream
/// signature (measured ~4–15 distinct signatures) and a populated favorable cohort, while keeping the
/// standing test fast (~2 min at the 64-cell grid). Both PROPERTIES hold at any non-degenerate size.
const CORPUS: u32 = 24;

/// The clearance MARGIN the favorable cohort's alive-time must beat the summed crossing time by (the
/// "with margin" of AC-P5-05). `2.0` ⇒ alive-time ≥ 3× the summed early-rung crossing time — measured
/// ~9× at this grid, so the test is robust to corpus jitter while still rejecting a marginal cohort.
const ALIVE_MARGIN: f64 = 2.0;

/// The floored gates whose OR-path count (05a) is graded — the gates that genuinely straddle at the
/// census grid (so "reached via >1 path" is a meaningful, measurable claim). The genesis-baseline
/// all-or-nothing gates are excluded (every run crosses them at tick 0 — a single trivial path), as is
/// any gate with too few crossers at this small corpus to expose multiple signatures.
const FLOORED_GATES: &[CensusGate] = &[
    CensusGate::Snowball,
    CensusGate::Runaway,
    CensusGate::MetabolicFast,
    CensusGate::MetabolicModerate,
    CensusGate::MindSolitary,
];

/// The upstream gates whose crossing pattern defines an OR-path SIGNATURE — the candidate predecessors
/// a downstream gate can be reached "via". A run's signature for a target gate is the subset of THESE
/// it crossed at-or-before the target's own crossing tick.
const UPSTREAM_BASIS: &[CensusGate] = &[
    CensusGate::TectonicMobile,
    CensusGate::TectonicEpisodic,
    CensusGate::Snowball,
    CensusGate::Runaway,
    CensusGate::LifeOnset,
    CensusGate::MetabolicFast,
    CensusGate::MetabolicModerate,
    CensusGate::MindSolitary,
    CensusGate::MindHive,
    CensusGate::MindDiffuse,
];

/// The **active OR-path count** of `gate` over a run slice: the number of DISTINCT upstream-gate
/// signatures among the runs that crossed `gate`. A signature is the [`UPSTREAM_BASIS`] subset the run
/// crossed at-or-before its own `gate` crossing tick (the gate itself is excluded from the basis). `>1`
/// distinct signature ⇒ the gate is reached via genuinely different upstream histories.
///
/// Pure / total (NF-7): a never-crossed gate yields `0` (no paths — the honest "unreachable" answer a
/// floored gate must beat).
fn or_path_count(runs: &[RunCensus], gate: CensusGate) -> usize {
    let mut signatures: std::collections::BTreeSet<u32> = std::collections::BTreeSet::new();
    for run in runs {
        let Some(gate_tick) = run.first_crossed(gate) else {
            continue;
        };
        let mut sig: u32 = 0;
        for (bit, &upstream) in UPSTREAM_BASIS.iter().enumerate() {
            if upstream == gate {
                continue;
            }
            if let Some(upstream_tick) = run.first_crossed(upstream) {
                if upstream_tick <= gate_tick {
                    sig |= 1u32 << bit;
                }
            }
        }
        signatures.insert(sig);
    }
    signatures.len()
}

/// AC-P5-05 (05a): every floored gate has an active OR-path count > 1 over the real census — it is
/// reachable via more than one distinct upstream route (an OR of paths, not a single funnel).
#[test]
fn floored_gate_or_path_count_exceeds_one() {
    use std::fmt::Write as _;
    let census = run_corpus(CORPUS);
    let mut report = String::new();
    for &gate in FLOORED_GATES {
        let paths = or_path_count(&census.runs, gate);
        let crossers = census.gate_count(gate);
        // `write!` into a String is infallible; `let _ =` the Result (no unwrap, mirrors lib.rs).
        let _ = writeln!(
            report,
            "  {:20} crossers={crossers:>3} or_path_count={paths}",
            gate.id()
        );
        assert!(
            paths > 1,
            "AC-P5-05(05a) VIOLATED: floored gate `{}` has OR-path count {paths} (<= 1) — reachable \
             via a SINGLE upstream route ({crossers} crossers).\n{report}\ncensus dump:\n{}",
            gate.id(),
            census.dump()
        );
    }
    eprintln!("AC-P5-05(05a) OR-path counts (M={CORPUS}):\n{report}");
}

/// AC-P5-05 (05b): on the FAVORABLE sub-ensemble (the life-bearing cohort — `LifeOnset` crossers) the
/// expected alive-time EXCEEDS the summed expected crossing time of the early structural rungs, WITH
/// margin (the alive window contains the gate-crossing process — the OD-6 property).
#[test]
fn favorable_alive_time_exceeds_summed_gate_crossing_time() {
    let census = run_corpus(CORPUS);
    let favorable: Vec<&RunCensus> = census
        .runs
        .iter()
        .filter(|r| r.crossed(CensusGate::LifeOnset))
        .collect();
    assert!(
        favorable.len() >= 2,
        "AC-P5-05(05b): too few favorable (life-bearing) runs to grade ({})",
        favorable.len()
    );

    let expected_alive = expected_alive_ticks(&favorable);

    // The early structural rungs the favorable cohort traverses (small absolute crossing ticks — the
    // genesis-onset metabolic + climate rungs). The summed expected crossing time over these is the
    // "summed expected gate-crossing time" the alive window must exceed.
    let early_rungs = [CensusGate::MetabolicFast, CensusGate::Snowball];
    let summed_crossing: f64 = early_rungs
        .iter()
        .map(|&g| expected_crossing_tick(&favorable, g))
        .sum();

    assert!(
        expected_alive > summed_crossing * (1.0 + ALIVE_MARGIN),
        "AC-P5-05(05b) VIOLATED: favorable expected alive-time {expected_alive:.2} does NOT exceed \
         {ALIVE_MARGIN_PLUS}× the summed expected gate-crossing time {summed_crossing:.2} \
         (= {target:.2}).\n{}",
        census.dump(),
        ALIVE_MARGIN_PLUS = 1.0 + ALIVE_MARGIN,
        target = summed_crossing * (1.0 + ALIVE_MARGIN),
    );
    eprintln!(
        "AC-P5-05(05b): favorable n={} expected_alive={expected_alive:.2} \
         summed_crossing={summed_crossing:.2} ratio={:.2}",
        favorable.len(),
        expected_alive / summed_crossing.max(1e-9)
    );
}

/// E[crossing tick | crossed] of `gate` over a favorable run slice — the expected first-crossing
/// `macro_tick` among the runs that crossed it. `0.0` if none crossed (total — no divide-by-zero).
fn expected_crossing_tick(runs: &[&RunCensus], gate: CensusGate) -> f64 {
    let ticks: Vec<f64> = runs
        .iter()
        .filter_map(|r| r.first_crossed(gate))
        .map(|t| {
            #[allow(clippy::cast_precision_loss)]
            let t = t as f64;
            t
        })
        .collect();
    if ticks.is_empty() {
        return 0.0;
    }
    #[allow(clippy::cast_precision_loss)]
    let denom = ticks.len() as f64;
    ticks.iter().sum::<f64>() / denom
}

/// E[alive-time] over a favorable run slice — the mean `alive_ticks`. `0.0` for an empty slice (total,
/// no divide-by-zero). The counts are tiny (≤ the macro budget), so the f64 casts are exact.
fn expected_alive_ticks(runs: &[&RunCensus]) -> f64 {
    if runs.is_empty() {
        return 0.0;
    }
    #[allow(clippy::cast_precision_loss)]
    let total: f64 = runs.iter().map(|r| r.alive_ticks as f64).sum();
    #[allow(clippy::cast_precision_loss)]
    let denom = runs.len() as f64;
    total / denom
}

// ---- NON-VACUITY: degenerate SYNTHETIC corpora FAIL the numbered checks ---------------------------

/// A SYNTHETIC run with an explicit gate-crossing map + alive-time. Pure test fixture (no engine run —
/// the numbered checks are functions of the artifact).
fn synthetic_run(seed: u64, gates: &[(CensusGate, u64)], alive_ticks: u64) -> RunCensus {
    let mut gate_first_crossed = [None; CensusGate::COUNT];
    for &(g, t) in gates {
        gate_first_crossed[g.index()] = Some(t);
    }
    RunCensus {
        seed,
        outcome: ages_harness_census::OutcomeClass::Dead,
        run_outcome: ages_harness_census::RunOutcome::Finished,
        gate_first_crossed,
        alive_ticks,
        committed_ticks: ages_harness_census::census_constants::CENSUS_STEPS,
        capability_union: [0; ages_world::TECH_CAPABILITY_BASIS.div_ceil(64)],
    }
}

/// NON-VACUITY (05a): a corpus where EVERY crosser of a gate shares the SAME upstream signature (a
/// single funnel) has OR-path count == 1 and FAILS the check; a corpus with two distinct upstream
/// histories has count > 1 and PASSES (the positive control).
#[test]
fn or_path_count_fails_on_a_single_funnel() {
    // Single funnel: every Snowball crosser ALSO crossed exactly LifeOnset (at an earlier tick) and
    // nothing else from the basis ⇒ one signature ⇒ count 1.
    let funnel: Vec<RunCensus> = (0..6)
        .map(|i| {
            synthetic_run(
                i,
                &[(CensusGate::Snowball, 5), (CensusGate::LifeOnset, 2)],
                0,
            )
        })
        .collect();
    assert_eq!(
        or_path_count(&funnel, CensusGate::Snowball),
        1,
        "a single-funnel corpus must have OR-path count 1 (the 05a check would FAIL)"
    );
    // Two distinct upstream histories ⇒ count 2 ⇒ PASSES.
    let two_paths: Vec<RunCensus> = (0..6)
        .map(|i| {
            let upstream = if i % 2 == 0 {
                CensusGate::LifeOnset
            } else {
                CensusGate::Runaway
            };
            synthetic_run(i, &[(CensusGate::Snowball, 5), (upstream, 2)], 0)
        })
        .collect();
    assert!(
        or_path_count(&two_paths, CensusGate::Snowball) > 1,
        "a two-path corpus must have OR-path count > 1 (positive control)"
    );
    // A never-crossed gate has zero paths (the honest unreachable answer).
    let none: Vec<RunCensus> = (0..4).map(|i| synthetic_run(i, &[], 0)).collect();
    assert_eq!(
        or_path_count(&none, CensusGate::Snowball),
        0,
        "a never-crossed gate has OR-path count 0"
    );
}

/// NON-VACUITY (05b): a corpus whose favorable cohort has alive-time SHORTER than the summed gate
/// crossing time FAILS the alive-time check.
#[test]
fn alive_time_check_fails_when_alive_window_is_too_short() {
    // A favorable run alive for only 3 ticks but whose early rungs crossed late (ticks 10 + 8) — the
    // summed crossing time (18) dwarfs the alive-time (3) ⇒ the 05b inequality FAILS.
    let starved: Vec<RunCensus> = (0..4)
        .map(|i| {
            synthetic_run(
                i,
                &[
                    (CensusGate::LifeOnset, 1),
                    (CensusGate::MetabolicFast, 10),
                    (CensusGate::Snowball, 8),
                ],
                3,
            )
        })
        .collect();
    let favorable: Vec<&RunCensus> = starved.iter().collect();
    let expected_alive = expected_alive_ticks(&favorable);
    let summed: f64 = [CensusGate::MetabolicFast, CensusGate::Snowball]
        .iter()
        .map(|&g| expected_crossing_tick(&favorable, g))
        .sum();
    assert!(
        expected_alive <= summed * (1.0 + ALIVE_MARGIN),
        "the starved cohort (alive {expected_alive} vs summed crossing {summed}) must FAIL the \
         05b alive-time inequality"
    );
}
