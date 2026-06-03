//! AC-P0-06 mutation-route proof (part 2 of the proof; part 1 is the construction-impossibility
//! `compile_fail` doctests on `stock.rs`).
//!
//! These cases need a `Stock`/`StockInt` *instance* to attack, so they are compiled WITH the
//! non-default `testonly` feature, which exposes the `ages_conserve::testonly_stock[_int]` helper.
//! `trybuild` captures the EXACT compiler error for each forbidden mutation in a committed `.stderr`
//! fixture, so a "wrong reason" failure (e.g. an unresolved name) is caught — the proof is
//! non-vacuous by construction.
//!
//! Run with: `cargo test -p ages-conserve --features testonly`.
//! Under the default build (no `testonly`) this whole test is `#[cfg]`'d out and the harness does
//! nothing, keeping the default test run std-only and the helper absent from the shipped API.

#![cfg(feature = "testonly")]

#[test]
fn ac_p0_06_mutation_routes_do_not_compile() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/ui/*.rs");
}
