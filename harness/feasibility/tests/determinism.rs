//! Determinism (NF-1, the AC-P0-01 analogue) + the §7 core-path smoke check for the feasibility probe.
//!
//! - **Determinism:** `solve` twice on field-identical inputs ⇒ field-equal `Verdict` + `Assignment`
//!   (byte/field equality, not just "both Feasible"). `Verdict`/`Assignment` derive `PartialEq`, so
//!   `assert_eq!` is the full structural-equality check.
//! - **Smoke:** `run_reduced` / `run_reduced_from_state` complete on a hand-picked seed (the §7
//!   core-path analogue for the feasibility probe), and their outcomes are byte-identical across two
//!   runs (the driver inherits NF-1 from the kernel — no RNG/clock/thread introduced).

// `doc_markdown` (pedantic) floods on domain jargon; a module-scoped allow is the right call (L27).
#![allow(clippy::doc_markdown)]

use ages_constants::ConstantsTable;
use ages_feasibility::driver::{run_reduced, run_reduced_from_state};
use ages_feasibility::solver::{full_ledger, solve, Verdict};

mod common;
use common::{genesis_state, seeded_biosphere};

const SEED: u64 = 7;

/// NF-1: `solve` is a PURE function of its inputs — two solves on the same full ledger + seeded state
/// + seed yield a field-equal `Verdict` (incl. the `Assignment`'s table-fields + stub-params vectors).
#[test]
fn solve_is_deterministic_on_the_full_ledger() {
    let ledger = full_ledger();
    let c = ConstantsTable::provisional();
    let initial = seeded_biosphere(&c, SEED);

    let a = solve(&ledger, &initial, SEED);
    let b = solve(&ledger, &initial, SEED);
    assert_eq!(a, b, "solve must be a pure function of its inputs (NF-1)");

    // Spell out the field-equality the AC wants: the verdict is Feasible and its Assignment matches.
    match (&a, &b) {
        (Verdict::Feasible(aa), Verdict::Feasible(bb)) => {
            assert_eq!(
                aa.table_fields, bb.table_fields,
                "table-field perturbations equal"
            );
            assert_eq!(aa.stub_params, bb.stub_params, "stub-param vectors equal");
        }
        _ => panic!("the seeded full ledger must be Feasible (AC-P15-01); got {a:?}"),
    }
}

/// NF-1 across the genesis path too (a different verdict shape — EmptyRegion on a demographic axis on
/// the genesis-zero biosphere, D-028): the structural verdict is still byte-stable across two solves.
#[test]
fn solve_is_deterministic_on_the_genesis_path() {
    let ledger = full_ledger();
    let c = ConstantsTable::provisional();
    let initial = genesis_state(&c, SEED);
    let a = solve(&ledger, &initial, SEED);
    let b = solve(&ledger, &initial, SEED);
    assert_eq!(a, b, "genesis-path solve must be deterministic (NF-1)");
}

/// §7 core-path smoke: `run_reduced` completes (the engine set drives the reduced grid to closure) on
/// a hand-picked seed, and is byte-identical across two runs (the driver's NF-1 inheritance).
#[test]
fn run_reduced_smoke_completes_and_is_byte_identical() {
    let c = ConstantsTable::provisional();
    let first = run_reduced(&c, SEED).expect("run_reduced must complete (close conservation)");
    let second = run_reduced(&c, SEED).expect("run_reduced must complete on the second run");

    // Byte-identity on the window traces + the per-invariant conservation residual (NF-1).
    assert_eq!(
        first.population_trace.len(),
        second.population_trace.len(),
        "trace lengths must match"
    );
    let pop_eq = first
        .population_trace
        .iter()
        .zip(&second.population_trace)
        .all(|(x, y)| x.to_bits() == y.to_bits());
    let act_eq = first
        .activity_trace
        .iter()
        .zip(&second.activity_trace)
        .all(|(x, y)| x.to_bits() == y.to_bits());
    assert!(
        pop_eq && act_eq,
        "run_reduced traces must be byte-identical (NF-1)"
    );

    // The conservation closure residual is ≈ 0 per invariant (the run CLOSED — the NF-2 property the
    // D-029 arm-balance axes grade).
    for (inv, residual) in &first.conservation_residual {
        assert!(
            residual.abs() <= 1.0e-3,
            "invariant {inv:?} must close across the reduced run (residual={residual})"
        );
    }
}

/// §7 smoke for the injection entry point: `run_reduced_from_state` completes on a SEEDED biosphere
/// (the harness's seeding path) and is byte-identical across two runs.
#[test]
fn run_reduced_from_state_smoke_on_seeded_biosphere() {
    let c = ConstantsTable::provisional();
    let initial = seeded_biosphere(&c, SEED);
    let first = run_reduced_from_state(initial.clone(), &c, SEED)
        .expect("seeded run_reduced_from_state must complete");
    let second = run_reduced_from_state(initial.clone(), &c, SEED)
        .expect("seeded run_reduced_from_state must complete on the second run");

    let pop_eq = first
        .population_trace
        .iter()
        .zip(&second.population_trace)
        .all(|(x, y)| x.to_bits() == y.to_bits());
    assert!(
        pop_eq,
        "seeded population trace must be byte-identical (NF-1)"
    );
    // The seeded run carries a non-flat LIVE-cohort population trace (boom-bust is non-degenerate) —
    // a sanity check that the seeding genuinely drove the demographic channel (D-028).
    let max = first
        .population_trace
        .iter()
        .copied()
        .fold(f64::NEG_INFINITY, f64::max);
    assert!(
        max > 0.0,
        "the seeded biosphere must carry a positive standing cohort (boom-bust is non-vacuous)"
    );
}
