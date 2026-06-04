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

// ----------------------------------------------------------------------------------------------
// D-010/D-011 default-surface proof for the t=0 `seed_lineage_population` genesis seeder.
//
// Unlike the encapsulation fixtures above (private field / removed field — immune to any feature),
// the seeder is ABSENT from the surface ONLY because it is `#[cfg(any(test, feature = "testonly"))]`.
// Its absence-proof is therefore meaningful EXACTLY when `testonly` is OFF (the shipped/default
// surface). It MUST be checked in a `cfg(not(feature = "testonly"))` context, because:
//
//   * `trybuild` discovers the host test binary's enabled features (from its fingerprint JSON) and
//     forwards them to the nested fixture build. Under `cargo test --workspace`, resolver-v2 UNIFIES
//     `ages-world/testonly` onto this crate's own test build (it is enabled by `ages-engines`'s
//     DEV-dependency for P1-LIFE's tests). With `testonly` thus ON, the seeder LEGITIMATELY exists,
//     so `tests/ui/default_surface/no_seed_population_route.rs` (which asserts the method is ABSENT)
//     would wrongly "succeed to compile" and the proof would mis-fire.
//
// Gating with `cfg(not(feature = "testonly"))` runs the absence-proof precisely when its claim holds
// (the default surface), and skips it when the feature is intentionally on — the inverse of conserve's
// `#![cfg(feature = "testonly")]` idiom. The default `cargo test -p ages-world` run (testonly OFF, the
// shipped public surface) executes it; the D-010 invariant that no PRODUCTION crate enables `testonly`
// is verified independently via `cargo tree -p ages-cli -e features | grep testonly` (empty). The
// fixture lives in `tests/ui/default_surface/` so the `tests/ui/*.rs` glob above never double-runs it.
#[cfg(not(feature = "testonly"))]
#[test]
fn d010_d011_seed_lineage_population_absent_from_default_surface() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/ui/default_surface/*.rs");
}
