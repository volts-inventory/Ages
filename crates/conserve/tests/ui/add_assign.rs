// AC-P0-06: `s += 5.0` does not compile — Stock implements no AddAssign / arithmetic-assign.
// Built with --features testonly so `testonly_stock` is available to construct an instance.
fn main() {
    let mut s = ages_conserve::testonly_stock(1.0);
    s += 5.0; // ERROR: no `AddAssign<f64>` (or any arithmetic-assign) for `Stock`
}
