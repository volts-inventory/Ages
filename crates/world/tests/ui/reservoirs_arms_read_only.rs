// D-011 / D-015: the per-invariant registry is a transfer-mediated VIEW, not a new off-book write
// route. `Reservoirs::arms(inv)` yields a read-only `&[Stock]` — there is NO public route to mutate a
// registered arm cell except the paired-`transfer` `Reservoirs::transfer_arm` / `transfer_cells`. So
// an index-assign through the `arms()` view must FAIL to compile (the slice is shared/immutable and
// `Stock` exposes no `pub` mutator — AC-P0-06).
fn main() {
    let mut ws = ages_world::WorldState::with_dims(2, 0);
    ws.with_reservoirs(|_next, arms| {
        // ERROR: cannot assign into a `&[Stock]` element obtained from the read-only `arms()` view
        // (the registry grants no `&mut` to an arm cell — the only write is `transfer_arm`).
        arms.arms(ages_world::NUTRIENT_INVARIANT)[0] = arms.arms(ages_world::NUTRIENT_INVARIANT)[1];
    });
}
