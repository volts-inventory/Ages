//! D-011 off-book-mutation proof: the conserved nutrient reservoir cells of a `WorldState` have NO
//! public write route. The ONLY mutation route is the paired-`transfer`-mediated
//! `Reservoirs::transfer_cells`, reachable solely inside the scoped `WorldState::with_reservoirs`
//! accessor. A direct index-assign (`ws.nutrient[i] = ws.nutrient[j]`) or a field-assign
//! (`ws.nutrient = ..`) must FAIL to compile; and an engine-like context (holding only
//! `&mut WorldState`) can neither name `Reservoirs`/its inner cells, construct a `Reservoirs`, nor
//! reach an attach route — so it cannot move quantity off-book (build-plan §1.1's system guarantee).
//!
//! `trybuild` captures the EXACT compiler error for each forbidden route in a committed `.stderr`
//! fixture, so a "wrong reason" failure (e.g. an unresolved name) is caught — the proof is
//! non-vacuous by construction. `WorldState` is built via the PUBLIC `with_dims`, so this needs no
//! feature gate (unlike conserve's `Stock`, which needs `testonly` to obtain an instance).

#[test]
fn d011_off_book_nutrient_mutation_does_not_compile() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/ui/*.rs");
}
