// D-011 / B1: the old off-book detach/attach surface is GONE. An engine-like context holding only a
// `&mut WorldState next` cannot replace `next`'s conserved cells off-book: there is no public
// `attach_nutrient` / `detach_nutrient` route (they were folded entirely into the scoped
// `with_reservoirs` accessor), so both calls must FAIL to compile (no such method).
fn main() {
    let mut forged = ages_world::WorldState::with_dims(2, 0);
    let mut next = ages_world::WorldState::with_dims(2, 0);
    // ERROR: no method `detach_nutrient` on `WorldState` (E0599).
    let token = forged.detach_nutrient();
    // ERROR: no method `attach_nutrient` on `WorldState` (E0599).
    next.attach_nutrient(token);
}
