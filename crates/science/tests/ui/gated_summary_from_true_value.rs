// AC-P2-04 anti-omniscience: a GatedSummary CANNOT be constructed from a raw true value.
// There is no `From<f64>` (or any `From<true-quantity>`) for GatedSummary — the ONLY constructor is
// `gate::observe`, which takes an already-degraded RawObservation and emits a qualitative summary.
// So a model object set equal to a true reservoir value (here a raw `f64`) does NOT compile.
fn main() {
    let _summary: ages_science::gate::GatedSummary = 5.0_f64.into(); // ERROR: no From<f64> for GatedSummary
}
