// D-011: index-assigning a conserved nutrient reservoir cell does not compile.
// `nutrient` is a PRIVATE field; there is no public index-write route — the only mutation route is
// the paired-`transfer`-mediated `WorldState::transfer_cells`.
fn main() {
    let mut ws = ages_world::WorldState::with_dims(2, 0);
    ws.nutrient[0] = ws.nutrient[1]; // ERROR: field `nutrient` is private
}
