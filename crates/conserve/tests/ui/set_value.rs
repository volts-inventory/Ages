// AC-P0-06: `s.set_value(5.0)` does not compile — Stock exposes no public setter.
// Built with --features testonly so `testonly_stock` is available to construct an instance.
fn main() {
    let mut s = ages_conserve::testonly_stock(1.0);
    s.set_value(5.0); // ERROR: no method `set_value` on `Stock`
}
