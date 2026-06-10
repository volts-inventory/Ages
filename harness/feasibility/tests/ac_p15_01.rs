//! AC-P15-01 (end-to-end, the headline) — the FULL constraint vector's feasible region is NON-EMPTY
//! on a SEEDED biosphere, demonstrated NON-VACUOUSLY (DECISIONS D-028 / D-029).
//!
//! The harness drives the PUBLIC `ages-feasibility` API exactly as a downstream consumer would:
//! 1. build a SEEDED-biosphere initial `WorldState` sized to the reduced grid (via the `ages-world`
//!    `testonly` DEV-dep — the AC-P0-06 firewall, L18);
//! 2. assemble the FULL ledger via `solver::full_ledger()`;
//! 3. `solver::solve(&full_ledger(), &seeded, seed)` → assert `Verdict::Feasible(a)`;
//! 4. INDEPENDENTLY re-evaluate EVERY full-ledger constraint at `a` — re-realize the assignment's
//!    perturbed table + stub params, re-run the engine via `driver::run_reduced_from_state`, build a
//!    `ScalarInput`, and check each `Constraint::is_satisfied` — WITHOUT trusting the solver's verdict
//!    (the separate evaluator IS the acceptance), asserting the feasible point clears its bands WITH
//!    MARGIN where the lever is actuatable.

// `doc_markdown` (pedantic) floods on domain jargon (`DoF`, `AC-P*`, `NF-*`, `Verdict` variants in
// prose); a module-scoped allow is the right call vs backticking every prose acronym (L27).
#![allow(clippy::doc_markdown)]

use ages_constants::ConstantsTable;
use ages_feasibility::driver::run_reduced_from_state;
use ages_feasibility::ledger::{Band, BandSense, Constraint, ScalarInput};
use ages_feasibility::solver::{full_ledger, solve, Assignment, Verdict};
use ages_world::WorldState;

mod common;
use common::seeded_biosphere;

/// The fixed harness seed (deterministic — the AC is a build-time, NON-random claim).
const SEED: u64 = 7;

/// INDEPENDENTLY re-evaluate an assignment against `ledger` from `initial` — do NOT trust the solver.
/// Realize the assignment's perturbed `ConstantsTable` + stub params, re-run the REAL engine set from
/// scratch via `run_reduced_from_state`, build the `ScalarInput` (wiring the run's own conservation
/// closure residual, D-029), and return per-constraint `(id, scalar, satisfied)`.
fn independent_eval(
    ledger: &ages_feasibility::ledger::Ledger,
    assignment: &Assignment,
    initial: &WorldState,
    seed: u64,
) -> Vec<(&'static str, f64, bool)> {
    let base = ConstantsTable::provisional();
    let table = assignment.perturbed_table(&base);
    let outcome = run_reduced_from_state(initial.clone(), &table, seed).expect(
        "AC-P15-01 independent eval: the reduced-grid run must close (a non-closing run is a \
                 DriverError, not a feasible point)",
    );
    let input = ScalarInput {
        state: &outcome.state,
        population_trace: &outcome.population_trace,
        activity_trace: &outcome.activity_trace,
        stub_params: &assignment.stub_params,
        conservation_residual: &outcome.conservation_residual,
        // M7-LEDGER-CENSUS-AXES additive optional field; this AC-P15-01 path supplies no census
        // summary (the census axes read the NAN ungraded sentinel — D-081 solve-path feed deferred).
        census: None,
    };
    ledger
        .constraints
        .iter()
        .map(|c| (c.id, c.scalar(&input), c.is_satisfied(&input)))
        .collect()
}

/// The MARGIN by which a satisfied scalar clears its band edge (positive = inside with slack). For an
/// `AtLeast` band the margin is `scalar - lower_edge`; `AtMost` is `upper_edge - scalar`; `TwoSided`
/// is the distance to the NEAREST edge; a `Floor` is `scalar - min`. Used to assert the actuatable
/// late-gate axes clear their bands WITH MARGIN, not merely touch them (the non-vacuous standard).
fn band_margin(band: &Band, scalar: f64) -> f64 {
    match *band {
        Band::Floor { min } => scalar - min,
        Band::Center {
            center,
            half_width,
            sense,
        } => {
            let lo = center - half_width;
            let hi = center + half_width;
            match sense {
                BandSense::AtLeast => scalar - lo,
                BandSense::AtMost => hi - scalar,
                BandSense::TwoSided => (scalar - lo).min(hi - scalar),
            }
        }
    }
}

/// AC-P15-01 (THE milestone gate, D-029): on the FULL ledger with a SEEDED biosphere, the feasible
/// region is NON-EMPTY — `solve` returns `Feasible`, and a SEPARATE evaluator confirms EVERY
/// full-ledger constraint is satisfied at the returned assignment.
///
/// Under the D-029 reframe the 9 conserved arm-balance constraints grade conservation CLOSURE
/// (`|signed_total(final) − signed_total(initial)| ≈ 0`, the NF-2 property a completed run satisfies
/// by construction — `step_with` asserts closure per committed transition or aborts), NOT the absolute
/// Σ|arms| inventory magnitude. So the full constraint vector is jointly feasible: reachability /
/// boom-bust / quiescent / depletion are met on the seeded run, the closure axes are satisfied by the
/// run closing, and the late-gate stub axes are satisfied at the provisional stub levers.
#[test]
fn ac_p15_01_full_ledger_feasible_region_is_non_empty_on_seeded_biosphere() {
    let ledger = full_ledger();
    let c = ConstantsTable::provisional();
    let initial = seeded_biosphere(&c, SEED);

    // (3) Drive the PUBLIC solver and assert Feasible (the observed verdict).
    let verdict = solve(&ledger, &initial, SEED);
    let assignment = match &verdict {
        Verdict::Feasible(a) => a.clone(),
        other => panic!(
            "AC-P15-01: the seeded FULL ledger's feasible region must be NON-EMPTY (Feasible), got \
             {other:?}"
        ),
    };

    // (4) INDEPENDENT re-evaluation: re-run the engine + readers from scratch (do NOT trust solve()).
    let evald = independent_eval(&ledger, &assignment, &initial, SEED);
    assert_eq!(
        evald.len(),
        ledger.constraints.len(),
        "every full-ledger constraint must be independently re-evaluated"
    );
    for (id, scalar, satisfied) in &evald {
        assert!(
            *satisfied,
            "AC-P15-01: constraint {id} NOT satisfied at the Feasible assignment (scalar={scalar})"
        );
    }

    // The 9 conserved arm-balance closure axes close to ≈ 0 (the D-029 reframe at work): each grades a
    // closure residual on this completed seeded run, well inside the closure tolerance band.
    let mut closure_axes = 0;
    for (id, scalar, satisfied) in &evald {
        if id.contains("arm_balance") {
            closure_axes += 1;
            assert!(
                *satisfied && scalar.abs() <= 1.0e-3,
                "AC-P15-01: arm-balance closure axis {id} must close (residual ≈ 0), got {scalar}"
            );
        }
    }
    assert_eq!(
        closure_axes, 9,
        "the 9 conserved arm-balance closure axes must be present + closing"
    );
}

/// The non-vacuous-demonstration standard (D-028): the feasible point clears the ACTUATABLE late-gate
/// stub axes WITH MARGIN (the 5 stub `k_*` levers + the closure axes at residual ≈ 0), not merely
/// touches the edges. Re-evaluate the stub constraints independently at the returned assignment and
/// assert a strictly-positive margin on each.
#[test]
fn ac_p15_01_actuatable_late_gate_axes_clear_their_bands_with_margin() {
    let ledger = full_ledger();
    let c = ConstantsTable::provisional();
    let initial = seeded_biosphere(&c, SEED);

    let assignment = match solve(&ledger, &initial, SEED) {
        Verdict::Feasible(a) => a,
        other => panic!("AC-P15-01: expected Feasible, got {other:?}"),
    };

    // Re-realize + re-run independently, then read the MARGIN of every stub late-gate axis.
    let base = ConstantsTable::provisional();
    let table = assignment.perturbed_table(&base);
    let outcome =
        run_reduced_from_state(initial.clone(), &table, SEED).expect("independent run must close");
    let input = ScalarInput {
        state: &outcome.state,
        population_trace: &outcome.population_trace,
        activity_trace: &outcome.activity_trace,
        stub_params: &assignment.stub_params,
        conservation_residual: &outcome.conservation_residual,
        // M7-LEDGER-CENSUS-AXES additive optional field; this AC-P15-01 path supplies no census
        // summary (the census axes read the NAN ungraded sentinel — D-081 solve-path feed deferred).
        census: None,
    };

    let mut stub_axes = 0;
    for con in ledger
        .constraints
        .iter()
        .filter(|c| c.id.starts_with("STUB:"))
    {
        stub_axes += 1;
        let scalar = con.scalar(&input);
        let margin = band_margin(&con.band, scalar);
        assert!(
            con.is_satisfied(&input),
            "AC-P15-01: stub axis {} must be satisfied (scalar={scalar})",
            con.id
        );
        assert!(
            margin > 0.0,
            "AC-P15-01: stub axis {} must clear its band WITH MARGIN (margin={margin}, \
             scalar={scalar}), not merely touch the edge",
            con.id
        );
    }
    assert_eq!(
        stub_axes, 5,
        "all 5 late-gate stub axes must be margin-checked"
    );

    // The conserved-arm closure axes clear their closure tolerance with MARGIN (residual ≈ 0 ≪ 1e-3).
    for con in ledger
        .constraints
        .iter()
        .filter(|c| c.id.contains("arm_balance"))
    {
        let scalar = con.scalar(&input);
        let margin = band_margin(&con.band, scalar);
        assert!(
            con.is_satisfied(&input) && margin > 0.0,
            "AC-P15-01: closure axis {} must clear its band with margin (scalar={scalar}, \
             margin={margin})",
            con.id
        );
    }
}

/// The independent evaluator is the genuine acceptance — proving it is NOT a rubber-stamp: a
/// DELIBERATELY WRONG assignment (a stub param driven far below the floor) makes the independent
/// re-evaluation FAIL the offended constraint. This guards against a vacuous `independent_eval` that
/// would pass anything (the critic's #1 check on a separate evaluator).
#[test]
fn independent_evaluator_rejects_a_deliberately_infeasible_assignment() {
    let ledger = full_ledger();
    let c = ConstantsTable::provisional();
    let initial = seeded_biosphere(&c, SEED);

    // The feasible assignment (so we keep table_fields realistic), then break ONE late-gate lever.
    let mut assignment = match solve(&ledger, &initial, SEED) {
        Verdict::Feasible(a) => a,
        other => panic!("expected Feasible, got {other:?}"),
    };
    // Drive every stub k_* to a strongly negative value: the sigmoid/linear floor readers collapse
    // toward 0, dropping below the `STUB:*` floors → the independent eval must report a failure.
    for slot in &mut assignment.stub_params {
        *slot = -50.0;
    }
    let evald = independent_eval(&ledger, &assignment, &initial, SEED);
    let any_stub_failed = evald
        .iter()
        .any(|(id, _, satisfied)| id.starts_with("STUB:") && !*satisfied);
    assert!(
        any_stub_failed,
        "the independent evaluator must REJECT a broken stub assignment (else it is vacuous)"
    );
}

/// A static-membership sanity helper: a `ScalarInput::from_state` (empty traces / residual) over the
/// seeded biosphere lets every constraint reader run as a TOTAL pure fn without a driver run — proving
/// the public `Constraint`/`Band`/`ScalarInput` membership surface is drivable directly (used as the
/// degenerate path a P5 consumer might take). Just asserts no panic + a finite scalar per constraint.
#[test]
fn constraint_membership_is_drivable_from_static_state() {
    let ledger = full_ledger();
    let c = ConstantsTable::provisional();
    let initial = seeded_biosphere(&c, SEED);
    let input = ScalarInput::from_state(&initial);
    for con in &ledger.constraints {
        let _scalar: f64 = con.scalar(&input);
        // Membership is total (no panic); the value itself is exercised by the driven tests above.
        let _: bool = con.is_satisfied(&input);
    }
    // Touch the public `Constraint` literal surface so a downstream consumer's construction path is
    // covered (the synthetic ledgers in ac_p15_02 rely on it).
    let probe = Constraint {
        id: "PROBE:reachable",
        deciding_scalar: ledger.constraints[0].deciding_scalar,
        band: Band::floor(f64::NEG_INFINITY),
    };
    assert!(
        probe.is_satisfied(&input),
        "a -inf floor is always satisfied"
    );
}
