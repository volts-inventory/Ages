//! D-011 off-book-mutation proof: the conserved nutrient reservoir cells of a `WorldState` have NO
//! public write route. The ONLY mutation route is the paired-`transfer`-mediated
//! `WorldState::transfer_cells`; a direct index-assign (`ws.nutrient[i] = ws.nutrient[j]`) or a
//! field-assign (`ws.nutrient = ..`) must FAIL to compile (completing build-plan §1.1's system
//! guarantee — an engine holding `&mut WorldState` cannot move quantity off-book).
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
