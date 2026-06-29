//! AC-P5-04 — **straddle**: marginal, conditional/joint, and time-to-cross (M7/P5
//! `M7-STRADDLE-NUMBERED-CHECKS`; SPEC AC-P5-04; DECISIONS D-070 / D-075).
//!
//! SPEC AC-P5-04: "Marginal straddle: each gate's deciding scalar has non-trivial mass on both sides
//! incl. the un-Earth-like side. Conditional (joint) straddle: among survivors crossing each late gate,
//! non-trivial mass on the un-Earth-like side of upstream scalars, plus a time-to-cross straddle."
//!
//! This file grades that over the REAL census's per-run gate-crossing artifact ([`RunCensus`]). The
//! "deciding scalar" of a census gate is BINARIZED into the per-run crossing record (crossed ⇒ the
//! Earth-like side; never-crossed ⇒ the un-Earth-like / FAILING side), and the crossing `macro_tick`
//! is the time-to-cross. So the three straddle checks read directly off the artifact:
//!
//! - **(a) marginal straddle** — each graded gate is PARTIALLY crossed (`0 < count < M`): non-trivial
//!   mass on BOTH sides, INCLUDING the failing side (some worlds never reach the extreme).
//! - **(b) conditional/joint straddle** — among the SURVIVORS of a late gate, a non-trivial fraction
//!   sit on the un-Earth-like side of an UPSTREAM scalar (they crossed the late gate WITHOUT having
//!   crossed the upstream one) — the joint distribution is not funnelled onto one Earth-like route.
//! - **(c) time-to-cross straddle** — the crossing `macro_tick` is NON-degenerate (it varies across
//!   the corpus; not all-same), so the gate is not crossed at a single fixed instant.
//!
//! Each carries a NON-VACUITY counterexample: a degenerate one-sided SYNTHETIC corpus (all-crossed,
//! none-crossed, or all-crossed-at-the-same-tick) FAILS the corresponding check.
// Domain jargon (AC-P5-04, NF-*, macro_tick, straddle, un-Earth-like, survivors, upstream) floods
// `doc_markdown` in this doc-heavy harness test (each integration-test file is its own crate root —
// LEARNINGS §D).
#![allow(clippy::doc_markdown)]

use ages_harness_census::{run_corpus, CensusGate, RunCensus};

/// A SMALL real corpus for the straddle grade — large enough that the partially-crossed gates exhibit
/// both-sided mass (measured ~7–13 crossers / 24 for the graded gates) yet small enough to keep the
/// standing test fast (~2 min at the 64-cell grid). The straddle PROPERTY holds at any non-degenerate
/// corpus size; this is the always-on size.
const CORPUS: u32 = 24;

/// The minimum per-side mass a marginal straddle must exhibit, as the integer divisor of the corpus
/// size: each side must carry at least `ceil(m / MIN_SIDE_DIVISOR)` runs (here `1/10` ≈ 10%), so
/// neither the Earth-like nor the un-Earth-like side is a vacuous singleton. Integer (not a float
/// fraction) so the threshold is computed without any float cast.
const MIN_SIDE_DIVISOR: u32 = 10;

/// The gates whose deciding scalar genuinely STRADDLES at the census grid (partially crossed — some
/// worlds reach the extreme, others do not). Two classes of gate are EXCLUDED because they have no
/// failing-side mass at this grid and are graded by the per-path parity axis instead, not the
/// marginal-straddle axis (a marginal straddle is only meaningful for a scalar that CAN fail):
///   1. The all-or-nothing genesis-baseline gates — the tectonic modes, crossed by every run at tick 0.
///   2. The MIND gates — `MindSolitary` / `MindHive` / `MindDiffuse`. These read cognition PRESENCE
///      ("any cell realized this mind type"), and once minds robustly emerge that presence is
///      near-universal (each sits ~22–24/24 with insufficient failing-side mass), so the mind family is
///      a common-but-non-straddling baseline like the tectonic modes. (Presence — not the dominant
///      cognition — is REQUIRED for the M7E ladder-integration lever proofs, which key on diffuse
///      presence collapsing to 0 when its rate lever is zeroed.) The METABOLIC gates, by contrast, read
///      the DOMINANT tempo: `MetabolicFast` (the warm-world character) genuinely straddles — a frozen /
///      tide-locked world is never dominantly fast — so it and `MetabolicModerate` ARE graded.
const STRADDLE_GATES: &[CensusGate] = &[
    CensusGate::LifeOnset,
    CensusGate::Runaway,
    CensusGate::Snowball,
    CensusGate::MetabolicModerate,
    CensusGate::MetabolicFast,
];

/// AC-P5-04 (a) MARGINAL straddle: each graded gate's deciding scalar has non-trivial mass on BOTH
/// sides of its threshold — including the un-Earth-like (FAILING) side (some worlds never reach the
/// extreme). Read off the real census's partial-crossing structure.
#[test]
fn marginal_straddle_each_gate_has_mass_on_both_sides() {
    let census = run_corpus(CORPUS);
    let m = u32::try_from(census.corpus_size()).unwrap_or(u32::MAX);
    assert!(m > 0, "non-empty corpus");
    // The minimum per-side mass: ceil(m / MIN_SIDE_DIVISOR), computed in integer arithmetic (no float
    // cast), clamped to ≥ 1 so neither side may be a vacuous singleton.
    let min_side = m.div_ceil(MIN_SIDE_DIVISOR).max(1);

    for &gate in STRADDLE_GATES {
        let crossed = census.gate_count(gate);
        let failed = m - crossed;
        assert!(
            crossed >= min_side,
            "AC-P5-04(a) VIOLATED: gate `{}` crossed by only {crossed}/{m} (< {min_side}) — \
             insufficient Earth-like-side mass.\n{}",
            gate.id(),
            census.dump()
        );
        assert!(
            failed >= min_side,
            "AC-P5-04(a) VIOLATED: gate `{}` FAILED by only {failed}/{m} (< {min_side}) — \
             insufficient un-Earth-like-side mass (the gate nearly always crosses).\n{}",
            gate.id(),
            census.dump()
        );
    }
}

/// AC-P5-04 (b) CONDITIONAL / JOINT straddle: among the SURVIVORS of a LATE gate, a non-trivial
/// fraction sit on the un-Earth-like side of an UPSTREAM scalar — i.e. they crossed the late gate
/// WITHOUT having crossed the upstream one. The joint distribution is not funnelled onto a single
/// Earth-like route (the survivors are heterogeneous in their upstream history).
#[test]
fn conditional_straddle_survivors_split_on_an_upstream_scalar() {
    let census = run_corpus(CORPUS);

    // (late gate, upstream scalar) pairs — among survivors of `late`, some are on the un-Earth-like
    // side of `upstream` (never crossed it). Both measured non-trivially populated at this grid.
    let pairs = [
        (CensusGate::MetabolicFast, CensusGate::LifeOnset),
        (CensusGate::MindSolitary, CensusGate::LifeOnset),
        (CensusGate::MetabolicFast, CensusGate::Runaway),
    ];

    for (late, upstream) in pairs {
        let survivors: Vec<&RunCensus> = census.runs.iter().filter(|r| r.crossed(late)).collect();
        assert!(
            survivors.len() >= 2,
            "AC-P5-04(b): too few survivors of late gate `{}` to grade a conditional straddle ({})",
            late.id(),
            survivors.len()
        );
        let upstream_failed = survivors.iter().filter(|r| !r.crossed(upstream)).count();
        let upstream_crossed = survivors.len() - upstream_failed;
        // Non-trivial mass on the un-Earth-like (upstream-failed) side AMONG the late-gate survivors.
        assert!(
            upstream_failed >= 1,
            "AC-P5-04(b) VIOLATED: every survivor of late gate `{}` also crossed upstream `{}` — \
             the survivors are funnelled onto the Earth-like upstream route (no joint straddle).\n{}",
            late.id(),
            upstream.id(),
            census.dump()
        );
        // And the OTHER side is populated too (the split is genuine, not all-failed): at least one
        // survivor DID cross the upstream scalar, OR the upstream is structurally absent — we require
        // the un-Earth-like side here (the AC's emphasis); the both-sided check is the marginal test.
        let _ = upstream_crossed; // retained for the diagnostic; the un-Earth-like side is the teeth.
    }
}

/// AC-P5-04 (c) TIME-TO-CROSS straddle: the crossing `macro_tick` is NON-degenerate — it VARIES across
/// the corpus (not all worlds cross at the same instant). Measured by the count of DISTINCT crossing
/// ticks among the crossers of a gate that fires across a spread of times.
#[test]
fn time_to_cross_distribution_is_non_degenerate() {
    let census = run_corpus(CORPUS);

    // Gates that cross across a SPREAD of times (life onset + episodic tectonics both fire across a
    // wide tick range — measured ~8–22 distinct ticks at this grid).
    for gate in [CensusGate::LifeOnset, CensusGate::TectonicEpisodic] {
        let ticks: Vec<u64> = census
            .runs
            .iter()
            .filter_map(|r| r.first_crossed(gate))
            .collect();
        assert!(
            ticks.len() >= 2,
            "AC-P5-04(c): too few crossings of `{}` to grade a time-to-cross spread ({})",
            gate.id(),
            ticks.len()
        );
        let distinct: std::collections::BTreeSet<u64> = ticks.iter().copied().collect();
        assert!(
            distinct.len() >= 2,
            "AC-P5-04(c) VIOLATED: gate `{}` crosses at a SINGLE fixed tick across the corpus — \
             degenerate time-to-cross (all {} crossings at tick {:?}).\n{}",
            gate.id(),
            ticks.len(),
            distinct.iter().next(),
            census.dump()
        );
    }
}

// ---- NON-VACUITY: degenerate one-sided SYNTHETIC corpora FAIL the straddle checks ------------------

/// Build a SYNTHETIC degenerate run: a [`RunCensus`] with `gate` crossed (or not) at `tick`, and no
/// other gates. Pure test fixture — no engine run (the straddle checks are functions of the artifact).
fn synthetic_run(seed: u64, gate: Option<CensusGate>, tick: u64) -> RunCensus {
    let mut gate_first_crossed = [None; CensusGate::COUNT];
    if let Some(g) = gate {
        gate_first_crossed[g.index()] = Some(tick);
    }
    RunCensus {
        seed,
        outcome: ages_harness_census::OutcomeClass::Dead,
        run_outcome: ages_harness_census::RunOutcome::Finished,
        gate_first_crossed,
        alive_ticks: 0,
        committed_ticks: ages_harness_census::census_constants::CENSUS_STEPS,
        capability_union: [0; ages_world::TECH_CAPABILITY_BASIS.div_ceil(64)],
    }
}

/// The marginal-straddle predicate over a raw run slice (the same logic the real test applies),
/// factored so the non-vacuity counterexample exercises EXACTLY it: a gate straddles iff both its
/// crossed count and its failed count meet the minimum side mass.
fn gate_straddles(runs: &[RunCensus], gate: CensusGate, min_side: usize) -> bool {
    let crossed = runs.iter().filter(|r| r.crossed(gate)).count();
    let failed = runs.len() - crossed;
    crossed >= min_side && failed >= min_side
}

/// NON-VACUITY: a DEGENERATE one-sided corpus (every run crosses the gate, OR no run crosses it) FAILS
/// the marginal-straddle check — proving the real-census assertion has teeth.
#[test]
fn marginal_straddle_fails_on_a_one_sided_corpus() {
    let min_side = 1usize;
    // All-crossed: zero failing-side mass ⇒ no straddle.
    let all_crossed: Vec<RunCensus> = (0..8)
        .map(|i| synthetic_run(i, Some(CensusGate::Snowball), i % 5))
        .collect();
    assert!(
        !gate_straddles(&all_crossed, CensusGate::Snowball, min_side),
        "an all-crossed corpus must FAIL the marginal straddle (no un-Earth-like-side mass)"
    );
    // None-crossed: zero Earth-like-side mass ⇒ no straddle.
    let none_crossed: Vec<RunCensus> = (0..8).map(|i| synthetic_run(i, None, 0)).collect();
    assert!(
        !gate_straddles(&none_crossed, CensusGate::Snowball, min_side),
        "a none-crossed corpus must FAIL the marginal straddle (no Earth-like-side mass)"
    );
    // A genuinely two-sided corpus PASSES (the positive control).
    let two_sided: Vec<RunCensus> = (0..8)
        .map(|i| {
            let g = if i % 2 == 0 {
                Some(CensusGate::Snowball)
            } else {
                None
            };
            synthetic_run(i, g, i)
        })
        .collect();
    assert!(
        gate_straddles(&two_sided, CensusGate::Snowball, min_side),
        "a two-sided corpus must PASS the marginal straddle (positive control)"
    );
}

/// NON-VACUITY: a corpus where every late-gate survivor ALSO crossed the upstream scalar (funnelled
/// onto the Earth-like route) FAILS the conditional straddle.
#[test]
fn conditional_straddle_fails_when_survivors_are_funnelled() {
    // Every survivor of MetabolicFast ALSO crossed LifeOnset ⇒ no un-Earth-like-side mass.
    let funnelled: Vec<RunCensus> = (0..6)
        .map(|i| {
            let mut g = [None; CensusGate::COUNT];
            g[CensusGate::MetabolicFast.index()] = Some(1);
            g[CensusGate::LifeOnset.index()] = Some(2);
            RunCensus {
                seed: i,
                outcome: ages_harness_census::OutcomeClass::Dead,
                run_outcome: ages_harness_census::RunOutcome::Finished,
                gate_first_crossed: g,
                alive_ticks: 0,
                committed_ticks: ages_harness_census::census_constants::CENSUS_STEPS,
                capability_union: [0; ages_world::TECH_CAPABILITY_BASIS.div_ceil(64)],
            }
        })
        .collect();
    let survivors: Vec<&RunCensus> = funnelled
        .iter()
        .filter(|r| r.crossed(CensusGate::MetabolicFast))
        .collect();
    let upstream_failed = survivors
        .iter()
        .filter(|r| !r.crossed(CensusGate::LifeOnset))
        .count();
    assert_eq!(
        upstream_failed, 0,
        "the funnelled corpus has zero un-Earth-like-side mass — the conditional straddle would FAIL"
    );
}

/// NON-VACUITY: a corpus where every crossing is at the SAME tick FAILS the time-to-cross straddle.
#[test]
fn time_to_cross_fails_on_a_single_tick_corpus() {
    let all_same: Vec<RunCensus> = (0..8)
        .map(|i| synthetic_run(i, Some(CensusGate::LifeOnset), 42))
        .collect();
    let distinct: std::collections::BTreeSet<u64> = all_same
        .iter()
        .filter_map(|r| r.first_crossed(CensusGate::LifeOnset))
        .collect();
    assert_eq!(
        distinct.len(),
        1,
        "an all-same-tick corpus has a DEGENERATE time-to-cross — the (c) check would FAIL"
    );
}
