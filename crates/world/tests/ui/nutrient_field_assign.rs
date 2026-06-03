// D-011: reassigning the whole conserved nutrient reservoir array does not compile.
// `nutrient` is a PRIVATE field; there is no public field-write route.
fn main() {
    let mut ws = ages_world::WorldState::with_dims(2, 0);
    ws.nutrient = Vec::new(); // ERROR: field `nutrient` is private
}
