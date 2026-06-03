// D-011 / B1-RESIDUAL: the encapsulated population reservoir array has NO public write route.
// `lineage_population` is a PRIVATE field of `WorldState`, mirroring the `nutrient` encapsulation, so
// an engine-like context holding only `&mut WorldState` can neither index-assign a cell
// (`ws.lineage_population[c] = ..`) nor reassign the whole array. Reads go through the read-only
// `lineage_population()` accessor; the only write route is the paired `transfer_population`.
fn main() {
    let mut ws = ages_world::WorldState::with_dims(2, 0);
    // ERROR: field `lineage_population` is private (E0616).
    ws.lineage_population = Vec::new();
}
