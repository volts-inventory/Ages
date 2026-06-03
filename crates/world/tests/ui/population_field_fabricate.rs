// D-011 / B1-RESIDUAL: fabricating conserved population by writing a slot field does not compile.
// `population` was PULLED OUT of `LineageSlot` into `WorldState`'s encapsulated `lineage_population`
// reservoir array, so the old off-book fabricate route (`slot.population = Stock::genesis(999.0)`)
// no longer even NAMES a field on `LineageSlot`. The only mutation route is the paired-`transfer`-
// mediated `WorldState::transfer_population`.
fn main() {
    let mut ws = ages_world::WorldState::with_dims(2, 0);
    if let Some(slot) = ws.biosphere[0].get_mut(0) {
        // ERROR: no field `population` on `LineageSlot` (E0609) — the conserved reservoir is gone.
        slot.population = ages_conserve::Stock::genesis(999.0);
    }
}
