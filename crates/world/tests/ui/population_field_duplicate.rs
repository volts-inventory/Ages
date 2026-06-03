// D-011 / B1-RESIDUAL: duplicating conserved population by copying a slot field does not compile.
// Because `LineageSlot: Copy` and the old `population: Stock` field was `Copy`, an engine could once
// duplicate quantity off-book via `target.population = source.population`. The `population` field was
// PULLED OUT of `LineageSlot` into the encapsulated `lineage_population` array, so this route no
// longer names a field; population moves ONLY via the paired `WorldState::transfer_population`.
fn main() {
    let mut ws = ages_world::WorldState::with_dims(2, 0);
    let source = ws.biosphere[0][0];
    if let Some(target) = ws.biosphere[0].get_mut(1) {
        // ERROR: no field `population` on `LineageSlot` (E0609) — duplication route is gone.
        target.population = source.population;
    }
}
