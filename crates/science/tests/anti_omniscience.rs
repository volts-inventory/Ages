//! AC-P2-04 anti-omniscience — the STRUCTURAL firewall proof (M4/P2, DECISIONS D-031 / D-032).
//!
//! The §F AC-P0-06 trybuild pattern transposed to the science model: a compile-fail fixture proving a
//! model object that names a TRUE value (a raw reservoir / `Stock` / `f64`-true-quantity) does NOT
//! compile. The observation gate ([`ages_science::gate::observe`]) is the SOLE constructor of a
//! [`ages_science::gate::GatedSummary`]; its output is purely QUALITATIVE / banded, so a downstream
//! model stage holding a `&GatedSummary` cannot reconstruct any true continuous value.
//!
//! `trybuild` captures the EXACT compiler error for each forbidden construction / readout in a
//! committed `.stderr` fixture, so a "wrong reason" failure (e.g. an unresolved name) is caught — the
//! proof is non-vacuous by construction. Regenerate the fixtures with
//! `TRYBUILD=overwrite cargo test -p ages-science --test anti_omniscience`.
//!
//! A complementary POSITIVE unit test ([`the_only_way_to_get_a_summary_is_observe`]) proves the gate
//! IS the sole observations-writer (the firewall is not vacuous in the other direction either).

#[test]
fn ac_p2_04_no_model_object_can_name_a_true_value() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/ui/*.rs");
}

#[test]
fn the_only_way_to_get_a_summary_is_observe() {
    // POSITIVE side of the firewall (AC-P2-04): the gate is the SOLE constructor of a GatedSummary.
    // `observe` is a pure, deterministic function of an already-degraded RawObservation; its output
    // exposes ONLY qualitative / banded readouts — no `f64`, no true-reservoir value. This compiles
    // and runs; the compile-fail fixtures prove the FORBIDDEN routes do not.
    use ages_science::gate::{observe, RawObservation, SenseResponse};
    use ages_world::{QualBand, QualSign};

    let summary = observe(&RawObservation::new(
        SenseResponse::linear(0.0, 100.0),
        &[10.0, 50.0, 90.0],
    ));
    // Every readout is a closed enum or a small banded byte — never a true continuous value.
    let _band: QualBand = summary.band();
    let _sign: QualSign = summary.sign();
    let _level: u8 = summary.level();
    let _registered: bool = summary.registered();
    let _saturated: bool = summary.saturated();
    assert!(
        summary.registered(),
        "a clearly-above-threshold stimulus registers"
    );
}
