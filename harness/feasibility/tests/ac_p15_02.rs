//! AC-P15-02 (end-to-end, both arms) — the harness distinguishes "feasible region EMPTY" (a design
//! fault: fix by adding a lever / relaxing the band) from "did NOT converge" (a search limitation).
//!
//! Both arms are built from SYNTHETIC `Ledger`s assembled via the PUBLIC `ages-feasibility` API
//! (`Ledger`/`Constraint`/`Band`/`BandSense`/`ScalarSource` are all `pub` with `pub` fields, so the
//! harness constructs them directly — no missing `pub` item):
//! - **EmptyRegion arm:** a constraint whose band sits OUTSIDE its scalar's attainable interval over
//!   the whole lattice ⇒ `Verdict::EmptyRegion{offending_constraint, attainable, band}`; widening the
//!   band to COVER the attainable interval (the prescribed remedy) flips it to `Feasible`.
//! - **DidNotConverge arm:** two bands on ONE lever, jointly impossible but EACH individually
//!   attainable ⇒ `Verdict::DidNotConverge` (NOT `EmptyRegion`); a single wide band the lever can hit
//!   reaches `Feasible` (proving the converge failure is a search limit, not a design fault).

// `doc_markdown` (pedantic) floods on domain jargon; a module-scoped allow is the right call (L27).
#![allow(clippy::doc_markdown)]
// This test asserts exact band-center / scalar values (`assert_eq!` on a synthetic band we set
// ourselves) — an intentional exact f64 compare, the L15/L27 test discipline.
#![allow(clippy::float_cmp)]

use ages_constants::ConstantsTable;
use ages_feasibility::driver::run_reduced_from_state;
use ages_feasibility::ledger::{Band, BandSense, Constraint, Ledger, ScalarInput, ScalarSource};
use ages_feasibility::solver::{solve, Verdict};
use ages_feasibility::stubs::{stub_dofs, StubParam};
use ages_world::WorldState;

mod common;
use common::genesis_state;

const SEED: u64 = 7;

// ----------------------------------------------------------------------------------------------
// AC-P15-02 arm (i): EmptyRegion = design fault; adding/relaxing the lever flips it to Feasible.
// ----------------------------------------------------------------------------------------------

/// A synthetic ledger with ONE deliberately-UNSATISFIABLE constraint: the `Activity` scalar (a genesis
/// transient bounded well under 10) required to sit in a band centered at 1000 — outside its attainable
/// interval on ANY lattice node ⇒ EmptyRegion. The stub levers give the sweep active axes; a stub floor
/// is the always-satisfiable companion (so the offender is unambiguous).
fn empty_region_ledger() -> Ledger {
    Ledger {
        dofs: stub_dofs(),
        constraints: vec![
            Constraint {
                id: "SYNTH:activity_unreachable_band",
                deciding_scalar: ScalarSource::Activity,
                band: Band::center(1000.0, 0.5),
            },
            Constraint {
                id: "SYNTH:rarity_floor",
                deciding_scalar: ScalarSource::IntelligenceRarity,
                band: Band::floor(0.0),
            },
        ],
    }
}

#[test]
fn ac_p15_02_empty_region_is_reported_as_a_design_fault() {
    let ledger = empty_region_ledger();
    let c = ConstantsTable::provisional();
    let initial = genesis_state(&c, SEED);

    match solve(&ledger, &initial, SEED) {
        Verdict::EmptyRegion {
            offending_constraint,
            attainable,
            band,
        } => {
            // The OFFENDING constraint is named (the design fault to fix).
            assert_eq!(offending_constraint, "SYNTH:activity_unreachable_band");
            // The attainable interval genuinely MISSES the band (its max is far below 1000).
            assert!(
                attainable.1 < 999.0,
                "attainable max {} must miss the band centered at 1000",
                attainable.1
            );
            match band {
                Band::Center { center, .. } => assert_eq!(center, 1000.0),
                Band::Floor { .. } => {
                    panic!("expected the reported band to be the centered offender")
                }
            }
        }
        other => {
            panic!("AC-P15-02 (empty arm): expected EmptyRegion (design fault), got {other:?}")
        }
    }
}

#[test]
fn ac_p15_02_relaxing_the_band_flips_empty_region_to_feasible() {
    // The AC-P15-02 remedy: the EmptyRegion is fixed by relaxing the design — widen the offending band
    // to COVER the attainable Activity interval (equivalently, "add a lever that reaches it"). The same
    // synthetic ledger, with the band moved onto the reachable interval, must now be Feasible.
    let c = ConstantsTable::provisional();
    let initial = genesis_state(&c, SEED);
    let fixed = Ledger {
        dofs: stub_dofs(),
        constraints: vec![
            Constraint {
                id: "SYNTH:activity_reachable_band",
                deciding_scalar: ScalarSource::Activity,
                band: Band::Center {
                    center: 0.5,
                    half_width: 5.0,
                    sense: BandSense::AtLeast,
                },
            },
            Constraint {
                id: "SYNTH:rarity_floor",
                deciding_scalar: ScalarSource::IntelligenceRarity,
                band: Band::floor(0.0),
            },
        ],
    };
    match solve(&fixed, &initial, SEED) {
        Verdict::Feasible(_) => {}
        other => panic!(
            "AC-P15-02 (empty arm remedy): relaxing the band must flip EmptyRegion → Feasible, got \
             {other:?}"
        ),
    }
}

// ----------------------------------------------------------------------------------------------
// AC-P15-02 arm (ii): DidNotConverge (jointly hard, individually attainable) ≠ EmptyRegion.
// ----------------------------------------------------------------------------------------------

/// Evaluate the `PerPathParityStraddle` scalar at `stub_params` over a closing genesis run — the
/// helper the synthetic ledgers below calibrate their bands against (so the bands straddle the scalar's
/// genuine attainable interval). Drives the PUBLIC `ScalarSource::evaluate` + `run_reduced_from_state`.
fn straddle_scalar(initial: &WorldState, seed: u64, stub_params: &[f64]) -> f64 {
    let c = ConstantsTable::provisional();
    let outcome = run_reduced_from_state(initial.clone(), &c, seed)
        .expect("AC-P15-02 synthetic run must close");
    ScalarSource::PerPathParityStraddle.evaluate(&ScalarInput {
        state: &outcome.state,
        population_trace: &outcome.population_trace,
        activity_trace: &outcome.activity_trace,
        stub_params,
        conservation_residual: &outcome.conservation_residual,
        // M7-LEDGER-CENSUS-AXES additive optional field; this stub-straddle path supplies no census.
        census: None,
    })
}

/// A synthetic ledger where ONE stub lever (`k_straddle`) drives two constraints that CONFLICT across
/// the lever's range — each band individually ATTAINABLE by the scalar's interval `[0, 8·d]`, but NO
/// single point satisfies BOTH (`>= 1.5·d` needs large k; `<= 0.5·d` needs small k). A CONVERGE
/// failure, NOT EmptyRegion.
fn did_not_converge_ledger(d: f64) -> Ledger {
    // SIGN-ROBUST conflict (M7-CONSTANTS-FREEZE: the calibrated provisional() now nucleates a biosphere
    // at the reduced grid, so the straddle `d = activity − biosphere` is NEGATIVE; the old `d > 0`
    // assumption no longer holds). Both centers (`1.5·d`, `0.5·d`) sit strictly inside the attainable
    // interval between 0 and 8·d for EITHER sign; the senses flip with the sign so the pair stays
    // jointly-impossible-but-individually-attainable ⇒ DidNotConverge, NOT EmptyRegion.
    let far = 1.5 * d;
    let near = 0.5 * d;
    let (far_sense, near_sense) = if d > 0.0 {
        (BandSense::AtLeast, BandSense::AtMost)
    } else {
        (BandSense::AtMost, BandSense::AtLeast)
    };
    Ledger {
        dofs: vec![stub_dofs()[StubParam::Straddle.index()]],
        constraints: vec![
            Constraint {
                id: "SYNTH:straddle_high",
                deciding_scalar: ScalarSource::PerPathParityStraddle,
                band: Band::Center {
                    center: far,
                    half_width: 0.0,
                    sense: far_sense,
                },
            },
            Constraint {
                id: "SYNTH:straddle_low",
                deciding_scalar: ScalarSource::PerPathParityStraddle,
                band: Band::Center {
                    center: near,
                    half_width: 0.0,
                    sense: near_sense,
                },
            },
        ],
    }
}

#[test]
fn ac_p15_02_jointly_hard_bands_report_did_not_converge_not_empty_region() {
    let c = ConstantsTable::provisional();
    let initial = genesis_state(&c, SEED);
    // The straddle scalar at k=1 is k·d for a fixed d (SIGN may be negative post-M7-CONSTANTS-FREEZE —
    // a nucleated biosphere flips activity−biosphere) — calibrate the sign-robust conflicting bands to it.
    let d = straddle_scalar(&initial, SEED, &[0.0, 0.0, 0.0, 0.0, 1.0]);
    assert!(
        d.abs() > 1.0e-9,
        "need a non-degenerate straddle difference (d={d})"
    );

    let ledger = did_not_converge_ledger(d);
    match solve(&ledger, &initial, SEED) {
        Verdict::DidNotConverge { iterations } => {
            assert!(iterations >= 1, "must have iterated at least once");
        }
        Verdict::EmptyRegion {
            offending_constraint,
            ..
        } => panic!(
            "AC-P15-02 (converge arm): must be DidNotConverge (both bands individually attainable), \
             got EmptyRegion on {offending_constraint}"
        ),
        Verdict::Feasible(_) => {
            panic!("AC-P15-02 (converge arm): jointly-impossible bands must NOT be Feasible")
        }
    }
}

#[test]
fn ac_p15_02_widening_to_a_single_band_reaches_feasible() {
    // A single WIDE attainable band the lever CAN hit reaches Feasible — proving the DidNotConverge
    // case above is a SEARCH limit, not a design fault (the converge-vs-empty distinction is real).
    let c = ConstantsTable::provisional();
    let initial = genesis_state(&c, SEED);
    let d = straddle_scalar(&initial, SEED, &[0.0, 0.0, 0.0, 0.0, 1.0]);
    let feasible = Ledger {
        dofs: vec![stub_dofs()[StubParam::Straddle.index()]],
        constraints: vec![Constraint {
            id: "SYNTH:straddle_band",
            deciding_scalar: ScalarSource::PerPathParityStraddle,
            band: Band::center(d, 10.0 * d.abs() + 10.0),
        }],
    };
    match solve(&feasible, &initial, SEED) {
        Verdict::Feasible(_) => {}
        other => panic!(
            "AC-P15-02 (converge arm remedy): a wide attainable band must be Feasible, got {other:?}"
        ),
    }
}
