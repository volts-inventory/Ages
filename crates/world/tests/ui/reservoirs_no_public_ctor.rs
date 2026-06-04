// D-011 / B1: a downstream crate (an engine) cannot CONSTRUCT a `Reservoirs` to inject a
// forged/foreign token. `Reservoirs` has only PRIVATE fields and no public constructor — it is built
// solely inside `WorldState::with_reservoirs` — so a struct-literal construction from outside the
// `ages-world` crate must FAIL to compile.
fn main() {
    // ERROR: cannot construct `Reservoirs` — its fields `arms`/`deferred`/`n_cells` are private
    // (E0451). The registry generalization (D-015) keeps the private-ctor guarantee: an engine can
    // neither name the registered arm arrays nor build a handle from outside `ages-world`.
    let _forged = ages_world::Reservoirs {
        arms: Vec::new(),
        deferred: Vec::new(),
        n_cells: 0,
    };
}
