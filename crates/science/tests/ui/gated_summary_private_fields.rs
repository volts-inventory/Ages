// AC-P2-04 anti-omniscience: GatedSummary's fields are PRIVATE — a model object cannot be built with a
// literal that names a true value (the fields are not nameable outside the gate module). A struct
// literal naming the private fields does NOT compile, so no caller can inject a true-value-bearing
// summary by hand; the only route is `gate::observe`.
fn main() {
    let _summary = ages_science::gate::GatedSummary {
        level: 4, // ERROR: fields of GatedSummary are private
    };
}
