// AC-P2-04 anti-omniscience: GatedSummary exposes NO public constructor that takes a true value.
// `GatedSummary::new(5.0)` does not exist — the gate (`gate::observe`) is the sole constructor and it
// never accepts a raw true quantity. A model stage cannot mint a summary from an omniscient value.
fn main() {
    let _summary = ages_science::gate::GatedSummary::new(5.0); // ERROR: no associated fn `new` on GatedSummary
}
