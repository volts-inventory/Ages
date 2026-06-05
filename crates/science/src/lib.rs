//! `ages-science` — the pure-logic science data-model + algorithm (M4/P2, DECISIONS D-031).
//!
//! A LEAF crate holding the ENTIRE science algorithm — the relation grammar + content-key ordering,
//! the observation gate + derived channels, the knowledge-graph operations, the bounded
//! generate-and-select search, and consensus/anomaly. It depends DOWN only on `ages-numerics` /
//! `ages-constants` / `ages-world` (reusing the already-scaffolded [`ages_world::KnowledgeArena`] /
//! [`ages_world::FixedCap`] bounded-capacity types + the engine-6 descriptor field registry) and on
//! NO engine crate, preserving the §7 dependency DAG.
//!
//! # Two clients, one code path (D-031)
//!
//! The hard, uncertain logic is built + exhaustively validated HERE (and standalone in
//! `harness/oracle` against synthetic known-law worlds — the build-plan §5.1 "validate in isolation
//! before wiring" mandate) BEFORE a thin engine-7 adapter (`crates/engines/src/science.rs`, ID 7,
//! Fast) wires it live into the kernel. The adapter is plumbing risk only.
//!
//! # Invariants this crate upholds
//!
//! - **Anti-omniscience (AC-P2-04, STRUCTURAL):** the observation gate is the sole observations
//!   writer and NO model object ([`ages_world::Node`] / [`ages_world::Edge`] /
//!   [`ages_world::DerivedChannel`] / any summary) has a slot that can name a true reservoir /
//!   `Stock` value — enforced at the type level (see the arena payloads in `ages-world`).
//! - **Determinism (NF-1 / AC-P2-08/11):** a content-key TOTAL ORDER everywhere,
//!   coordinate-addressed candidate generation, a rotation cursor expressed as a content-key
//!   POSITION (never an array index).
//! - **Bounded growth (NF-3):** every search dimension is capped at the type level (array bounds
//!   from [`ages_constants::GrowthCaps`]), so combinatorial blowup is uncompilable.
//!
//! # Scaffold (P2-SCHEMA): modules pre-declared, logic deferred
//!
//! This crate is PRE-DECLARED with doc-only module stubs so each Wave-1/2 P2 task edits ONLY its own
//! file (LEARNINGS §D module pre-declaration discipline). NO science logic lives here yet — the
//! grammar / ordering / gate / channel / graph / search logic lands in the later waves.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

pub mod channel;
pub mod gate;
pub mod grammar;
pub mod graph;
pub mod ordering;
pub mod search;
