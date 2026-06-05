//! `ages-harness-feasibility` — the P1.5 (milestone M3) END-TO-END acceptance harness arm
//! (AC-P15-01 / AC-P15-02 + AC-P1-06 + the build-time determinism gate NF-1).
//!
//! This crate drives the PUBLIC `ages-feasibility` ledger + build-time solver API from a SEPARATE
//! test crate (it modifies none of `ages-feasibility`), re-proving the milestone acceptance criteria
//! against the public surface — the milestone-completion gate (DECISIONS D-026 / D-028 / D-029).
//!
//! # Where the harness lives
//!
//! The acceptance machinery is the INTEGRATION-TEST target, not this library: the AC tests are in
//! `tests/{ac_p15_01,ac_p15_02,ac_p1_06,determinism}.rs`, and the shared seeding fixtures are in
//! `tests/common/mod.rs`. The biosphere is seeded via `ages-world`'s `testonly`
//! `WorldState::seed_lineage_population` (the AC-P0-06 firewall, L18) — which is a `[dev-dependencies]`
//! feature, visible ONLY to the test target. The `[dependencies]` (`ages-feasibility`,
//! `ages-constants`) carry default features, so the PRODUCTION `ages-cli` tree does NOT gain
//! `testonly` (verified by the milestone gate `cargo tree -p ages-cli -e features | grep -c testonly`
//! == 0). This `src/lib.rs` is therefore an intentionally empty, documented stub — putting the
//! seeding helpers here would require promoting the dev-deps to runtime deps and pull `testonly` into
//! the library target.
//!
//! # What the AC tests assert
//!
//! - **AC-P15-01** (`tests/ac_p15_01.rs`): the FULL constraint vector's feasible region is NON-EMPTY
//!   on a SEEDED biosphere — `solve(&full_ledger(), &seeded, seed)` → `Verdict::Feasible`, and an
//!   INDEPENDENT evaluator (re-realize the assignment, re-run the engine, re-evaluate EVERY constraint)
//!   confirms each is satisfied WITH MARGIN on the actuatable axes (not trusting the solver's verdict).
//! - **AC-P15-02** (`tests/ac_p15_02.rs`): EmptyRegion (design fault; relax/add a lever → Feasible) vs
//!   DidNotConverge (jointly hard but individually attainable; wide band → Feasible).
//! - **AC-P1-06** (`tests/ac_p1_06.rs`): the ledger is PRODUCED + inspectable (`full_ledger()` builds,
//!   71 seed + 5 stub DoFs, every constraint a scalar + band, `Ledger::dump()` non-empty).
//! - **Determinism (NF-1)** (`tests/determinism.rs`): `solve` twice ⇒ field-equal verdict; `run_reduced`
//!   smoke + byte-identity.
#![forbid(unsafe_code)]
// `doc_markdown` (pedantic, via the workspace lints) floods on the domain jargon this crate's prose
// is dense with — `DoF`/`DoFs`, `AC-P*`, `NF-1`, the `Verdict` variant names in prose, `k_*`. Backticking
// every prose occurrence hurts readability without value (L08/L23/L27); genuine code identifiers in the
// docs ARE backticked.
#![allow(clippy::doc_markdown)]
