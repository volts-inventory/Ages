//! ★ M7-STANDING-ACCEPTANCE — the terminal P5 standing acceptance proof (NF-8 + AC-P5-01/02/03).
//!
//! This is the capstone of the M7/P5 work: re-run the FROZEN corpus at the shipped, CALIBRATED
//! `ConstantsTable::provisional()` (M7-CONSTANTS-FREEZE) and assert the realized outcome census lands
//! inside EVERY AC-P5-01 target band AND clears EVERY AC-P5-02 rarity floor, with margin. It is the
//! single always-meaningful "is the universe believable?" gate — the realized distribution is a real
//! Dead -> Frozen/Boiled -> Microbial -> (rare) Intelligence spread, NOT a degenerate all-Dead or
//! all-life census.
//!
//! # Why the assertions mirror the ledger bands by value (not by delegation)
//!
//! The canonical SOURCE OF TRUTH for these bands is the feasibility T3 ledger (`census_axis_constraints`
//! in `crates/feasibility/src/ledger.rs`): `Band::center` two-sided for the four classes, `Band::floor`
//! for the rarity gates. This harness (`ages-harness-census`) sits UPSTREAM of `ages-feasibility` in the
//! crate DAG, so it cannot construct the ledger `Band`/`CensusSummary` objects here; instead it asserts
//! the SAME canonical AC-P5 numbers directly. The feasibility crate independently grades a projected
//! `CensusSummary` against those bands (the T3 path); the per-axis STATISTICAL TEETH live alongside:
//! the family-wise confidence bounds in `ac_p5_02_rarity_floors.rs` (+ `crate::stats`), the marginal /
//! conditional straddle in `ac_p5_04_straddle.rs`, and the numbered OR-path / alive-time checks in
//! `ac_p5_05_numbered.rs`. This test is the SINGLE roll-up that the realized freeze satisfies all of it.
//!
//! `#[ignore]`d for SPEED only (a 64-world census is ~30-50 s — too slow for the every-build suite, like
//! the other census-driving proofs); it is run at the milestone gate and on demand. NOT a non-convergence
//! marker — the freeze CONVERGED (the body PASSES at the shipped values).
#![allow(clippy::doc_markdown)]

use ages_constants::ConstantsTable;
use ages_harness_census::{run_corpus_with_constants, CensusGate, OutcomeClass};

/// The standing acceptance corpus: enough worlds to resolve the four AC-P5-01 class bands and the
/// presence of the rare extremes at the 64-cell census grid. (The DEEP family-wise confidence bound on
/// the 1/512 Intelligence floor — which needs M >> N — is the separate `#[ignore]`d deep check in
/// `ac_p5_02_rarity_floors.rs`; here Intelligence is graded on PRESENCE against its fractional floor.)
const ACCEPTANCE_CORPUS: u32 = 64;

#[test]
#[ignore = "STANDING ACCEPTANCE (M7-STANDING-ACCEPTANCE): the freeze CONVERGED — the census lands every \
            AC-P5-01 band + clears every AC-P5-02 floor. #[ignore]'d for SPEED (64-world census ~30-50 s); \
            run at the milestone gate + on demand."]
fn census_meets_every_ac_p5_band_and_floor_with_margin() {
    let c = run_corpus_with_constants(ACCEPTANCE_CORPUS, &ConstantsTable::provisional());

    // --- AC-P5-01: the four-class outcome distribution lands inside its two-sided target band. The
    //     centers/half-widths are the canonical ledger bands (HONEST post-thermostat, D-070 re-derived):
    //     Dead 0.30±0.15, Frozen 0.28±0.15, Boiled 0.25±0.15, Microbial 0.18±0.10. The removed climate
    //     thermostat (fix-2) had rigged worlds toward temperate-Dead (old Dead 0.55 / extremes 0.12);
    //     with it gone the extreme fraction is set by the true luminosity spread (~half the worlds fall
    //     outside the viable band), so Frozen+Boiled ≈ 0.53 is the honest rate — see the ledger note and
    //     ladder_integration's requirement-bound rationale. "With margin" = a strictly-positive residual
    //     to the nearer edge (reported), i.e. the realized value is inside, not on, the band. ---
    let dead = c.class_fraction(OutcomeClass::Dead);
    let frozen = c.class_fraction(OutcomeClass::Frozen);
    let boiled = c.class_fraction(OutcomeClass::Boiled);
    let microbial = c.class_fraction(OutcomeClass::Microbial);

    // Residual to the nearer band edge: `half_width - |x - center|` (> 0 ⇔ strictly inside, with that
    // much margin). A pure, total comparison (no RNG, no transcendental).
    let margin = |x: f64, center: f64, half_width: f64| half_width - (x - center).abs();

    let bands = [
        ("Dead", dead, 0.30, 0.15),
        ("Frozen", frozen, 0.28, 0.15),
        ("Boiled", boiled, 0.25, 0.15),
        ("Microbial", microbial, 0.18, 0.10),
    ];
    for (name, x, center, half_width) in bands {
        let m = margin(x, center, half_width);
        assert!(
            m > 0.0,
            "AC-P5-01 {name} = {x:.4} is OUTSIDE its band {center}±{half_width} (margin {m:.4} ≤ 0)\n{}",
            c.dump()
        );
    }

    // --- AC-P5-02: the rarity floors are CLEARED. Intelligence (`n_civ > 0`) ≥ 1/512 (PRESENCE: civ
    //     genuinely emerges on a thin fraction — the realized ~2/64 clears 1/512 by a wide factor). The
    //     climate / tectonic extremes ≥ 1/64 (they are reachable, not degenerate-never-fire). ---
    let floor_intelligence = 1.0 / 512.0;
    let floor_1_over_64 = 1.0 / 64.0;
    let floors = [
        (CensusGate::Intelligence, floor_intelligence),
        (CensusGate::Snowball, floor_1_over_64),
        (CensusGate::TectonicMobile, floor_1_over_64),
        (CensusGate::TectonicStagnant, floor_1_over_64),
        (CensusGate::TectonicEpisodic, floor_1_over_64),
    ];
    for (gate, floor) in floors {
        let f = c.gate_fraction(gate);
        assert!(
            f >= floor,
            "AC-P5-02 {gate:?} = {f:.4} is BELOW its rarity floor {floor:.5}\n{}",
            c.dump()
        );
    }

    // --- AC-P5-03 (reachability): the life + mind rungs the upper distribution chains on are REACHED
    //     (a non-sterile census). LifeOnset crosses on a real fraction; MindDiffuse (the purely
    //     emergence-lever-driven mind rung) crosses. ---
    let life = c.gate_fraction(CensusGate::LifeOnset);
    let diffuse = c.gate_fraction(CensusGate::MindDiffuse);
    assert!(
        life > 0.0 && diffuse > 0.0,
        "AC-P5-03 reachability: LifeOnset={life:.4} MindDiffuse={diffuse:.4} (both must be reached)\n{}",
        c.dump()
    );

    // NF-8: a single standing roll-up — if any axis above regresses (a future change drifts the freeze
    // off a band or collapses a floor) this terminal proof FAILS loudly. The per-axis statistical teeth
    // (confidence bounds / straddle / numbered checks) are graded in their dedicated AC-P5-02/04/05 files.
}
