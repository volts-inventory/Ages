//! AC-P1-06 (end-to-end) — the constraint-vs-DoF feasibility LEDGER is PRODUCED and inspectable.
//!
//! AC-P1-06 = the ledger is a produced artifact: every census band/floor is a scalar constraint, every
//! tunable constant is a DoF. The harness drives the PUBLIC `ages-feasibility` API and asserts:
//! - `solver::full_ledger()` builds;
//! - the FULL DoF set is exactly the 71 P1 seed DoFs + the 5 stub levers (count-check via the public
//!   `p1_seed_dofs` / `stub_dofs`);
//! - every constraint has a deciding scalar + a band (a complete row);
//! - `Ledger::dump()` renders a non-empty, human-readable string (the inspectable artifact).

// `doc_markdown` (pedantic) floods on domain jargon; a module-scoped allow is the right call (L27).
#![allow(clippy::doc_markdown)]

use ages_constants::ConstantsTable;
use ages_feasibility::ledger::{p1_seed_constraints, p1_seed_dofs, Ledger};
use ages_feasibility::solver::full_ledger;
use ages_feasibility::stubs::{stub_constraints, stub_dofs};

mod common;
use common::genesis_state;

#[test]
fn ac_p1_06_full_ledger_builds_and_concatenates_seed_plus_stubs() {
    let full = full_ledger();
    // The full DoF set = the §5 seed (71 frozen rows) + the M7E-LEVERS emergence append + 5 stub
    // levers. The §5 transcription stays 71 (the rows NOT prefixed `emergence.`); the M7 append added
    // the solver-actuatable emergence levers (a SEPARATE M7 set), so the seed length is 71 + that
    // append. Assert the FROZEN §5 subset is still exactly 71, then derive the rest from the builders.
    let section5 = p1_seed_dofs()
        .into_iter()
        .filter(|d| !d.id.starts_with("emergence."))
        .count();
    assert_eq!(
        section5, 71,
        "the frozen §5 seed transcription stays 71 (§5.7)"
    );
    assert_eq!(
        stub_dofs().len(),
        5,
        "the late-gate stub set must carry 5 k_* levers"
    );
    assert_eq!(
        full.dofs.len(),
        p1_seed_dofs().len() + 5,
        "the full ledger DoF set = §5 seed + emergence append + 5 stub"
    );
    // Constraints concatenate seed ⧺ stub, with the stub fragment at the TAIL (canonical order).
    assert_eq!(
        full.constraints.len(),
        p1_seed_constraints().len() + stub_constraints().len()
    );
    let tail = &full.constraints[p1_seed_constraints().len()..];
    assert_eq!(tail.len(), 5, "5 late-gate stub constraints at the tail");
    assert_eq!(tail[0].id, "STUB:mind_reachable");
}

#[test]
fn ac_p1_06_every_constraint_has_a_deciding_scalar_and_a_band() {
    let full = full_ledger();
    let c = ConstantsTable::provisional();
    let state = genesis_state(&c, 7);
    assert!(
        !full.constraints.is_empty(),
        "AC-P1-06: the ledger must carry constraints"
    );
    for con in &full.constraints {
        assert!(
            !con.id.is_empty(),
            "AC-P1-06: every constraint has a stable id"
        );
        // The deciding scalar + band are present BY TYPE (non-optional fields). Evaluate the scalar
        // over a static state to prove the deciding-scalar reader is wired (a complete row), and match
        // the band to prove it is a well-formed Floor/Center (not a placeholder).
        let input = ages_feasibility::ledger::ScalarInput::from_state(&state);
        let _scalar: f64 = con.scalar(&input);
        match con.band {
            ages_feasibility::ledger::Band::Floor { .. }
            | ages_feasibility::ledger::Band::Center { .. } => {}
        }
    }
}

#[test]
fn ac_p1_06_every_dof_is_a_tunable_constant_with_search_bounds() {
    let full = full_ledger();
    for dof in &full.dofs {
        assert!(!dof.id.is_empty(), "AC-P1-06: every DoF has a stable id");
        let (lo, hi) = dof.search_bounds;
        assert!(
            lo <= dof.provisional_value && dof.provisional_value <= hi,
            "AC-P1-06: DoF {} bounds must bracket its provisional ({lo} <= {} <= {hi})",
            dof.id,
            dof.provisional_value
        );
    }
    // The live-lever subset is a non-empty, deterministic view (the lattice the solver searches).
    let live = full.live_dofs();
    assert!(
        !live.is_empty(),
        "AC-P1-06: the ledger must expose at least one actuatable live lever"
    );
    for d in &live {
        assert!(
            d.actuation.is_live(),
            "live_dofs must return only live levers"
        );
    }
}

#[test]
fn ac_p1_06_ledger_dump_renders_a_non_empty_inspectable_string() {
    // The PRODUCED, inspectable artifact (AC-P1-06): a human-readable dump.
    let full = full_ledger();
    let dump = full.dump();
    assert!(
        !dump.is_empty(),
        "AC-P1-06: Ledger::dump() must be non-empty"
    );
    assert!(
        dump.contains("ledger"),
        "the dump must read as a ledger artifact:\n{dump}"
    );
    // A deterministic (NF-1) artifact: dumping twice yields byte-identical output.
    assert_eq!(full.dump(), dump, "Ledger::dump() must be deterministic");

    // The `Ledger::p1_seed()` convenience ctor also produces an inspectable, non-empty dump (the P1
    // seed alone, without the late-gate stubs).
    let seed_only: Ledger = Ledger::p1_seed();
    // The §5 transcription stays 71; the M7E-LEVERS emergence append makes the total larger (assert
    // the frozen §5 subset, not a hardcoded total that a lever add/remove would invalidate).
    let section5 = seed_only
        .dofs
        .iter()
        .filter(|d| !d.id.starts_with("emergence."))
        .count();
    assert_eq!(section5, 71);
    assert!(!seed_only.dump().is_empty());
}
