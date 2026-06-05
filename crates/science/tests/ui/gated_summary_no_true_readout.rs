// AC-P2-04 anti-omniscience: a model stage holding a GatedSummary CANNOT read a true continuous value
// out of it — there is no `true_value()` (or any `f64`-returning) accessor. Every readout is a closed
// qualitative enum or a banded byte. So the model literally cannot name the underlying true reservoir
// value; this call does NOT compile.
fn main() {
    let summary = ages_science::gate::observe(&ages_science::gate::RawObservation::new(
        ages_science::gate::SenseResponse::linear(0.0, 100.0),
        &[50.0],
    ));
    let _true: f64 = summary.true_value(); // ERROR: no method `true_value` on GatedSummary
}
