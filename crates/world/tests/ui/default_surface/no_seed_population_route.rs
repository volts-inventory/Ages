// D-010/D-011 off-book-mutation proof: the t=0 genesis seeder `WorldState::seed_lineage_population`
// OVERWRITES a conserved Population `Stock` to an arbitrary value with NO paired transfer, so if it
// were on the default public surface it would re-open the off-book Population mutation route that
// D-011 / AC-P0-06 closed (callable mid-run by any `&mut WorldState` holder, incl. an engine's
// `advance`). It is feature-gated behind `testonly` (`#[cfg(any(test, feature = "testonly"))]`), so on
// the DEFAULT (non-testonly) surface — the shipped CLI build — the method must NOT exist: a call must
// FAIL to compile (E0599, method not found). Production seeds population via genesis defaults and
// moves it ONLY via the paired `WorldState::transfer_population`.
fn main() {
    let mut ws = ages_world::WorldState::with_dims(2, 0);
    // ERROR: no method `seed_lineage_population` on `WorldState` (E0599) — gated off the default surface.
    ws.seed_lineage_population(0, 0, 1000.0);
}
