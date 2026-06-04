//! `ages-feasibility` — the P1.5 (milestone M3) constraint-vs-degrees-of-freedom feasibility
//! ledger and the deterministic build-time solver that sits on top of it.
//!
//! # What this crate is for
//!
//! P1.5 answers a single buildability question (AC-P1-06 / AC-P15-01 / AC-P15-02, DECISIONS
//! D-026): given the run-determining levers the world exposes (the genuine `ConstantsTable`
//! degrees of freedom) and the structural constraints the simulation must satisfy (each engine's
//! quantity must land inside its admissible band over the reduced-grid lattice), is the design
//! space FEASIBLE — does there exist a constants assignment that satisfies every constraint at
//! once? The deterministic build-time solver searches that lattice and returns a structural
//! [`solver::Verdict`] (`Feasible | DidNotConverge | EmptyRegion`); the `EmptyRegion` answer is the
//! honest "no lever can satisfy this constraint" design-fault signal (AC-P15-02), distinct from a
//! mere non-convergence of the search.
//!
//! It is REUSABLE library code (not a harness): P5/M7 calibration consumes the same ledger + solver
//! directly (AC-P5-06 converge-vs-empty == AC-P15-02; AC-P5-03 per-path parity reuses band
//! membership), which is why it lives in a lib crate rather than a test crate (D-026).
//!
//! # Honest scope (DECISIONS D-001 / D-026)
//!
//! The P1-PLAN §5 "71 degrees of freedom" are mostly engine module-scope `const`s, NOT
//! [`ages_constants::ConstantsTable`] fields, and so are NOT build-time-varyable without
//! recompiling engine source. The ledger therefore splits the GENUINE constants levers the solver
//! can actuate from the frozen/source constants that are merely encoded (full + append-only) for
//! the P5 hand-off. The crude P2/P3 stubs and abstract late-gate stand-ins are explicitly labelled
//! STUBS, not real engines (D-001) — the real reduced-grid runner drives the actual engine set.
//!
//! # Module map (pre-declared so the Wave-B/C/D tasks never collide on this file)
//!
//! Each module's concrete data model and logic land in the later M3 tasks
//! (P15-LEDGER-CORE → P15-STUBS → P15-DRIVER → P15-SOLVER); this scaffold only declares them.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

pub mod driver;
pub mod ledger;
pub mod solver;
pub mod stubs;
