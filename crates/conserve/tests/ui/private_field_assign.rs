// AC-P0-06: assigning the private tuple field of a Stock does not compile.
// Built with --features testonly so `testonly_stock` is available to construct an instance.
fn main() {
    let mut s = ages_conserve::testonly_stock(1.0);
    s.0 = 5.0; // ERROR: field `0` of `Stock` is private
}
