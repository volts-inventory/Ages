// AC-P0-06: `*s = 5.0` does not compile — Stock implements no DerefMut to its inner f64.
// Built with --features testonly so `testonly_stock` is available to construct an instance.
fn main() {
    let mut s = ages_conserve::testonly_stock(1.0);
    *s = 5.0; // ERROR: type `Stock` cannot be dereferenced (no `DerefMut`)
}
