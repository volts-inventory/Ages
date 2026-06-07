//! `ages-tellings` — the three tellings as pure deterministic views over the record (M6/P4).
//!
//! A LEAF, pure-VIEW crate: it READS the already-stored canonical record (the FROZEN
//! [`ages_world::Event`] / keyframe / [`ages_world::RenderState`] / [`ages_world::Header`] value
//! types) and renders the written history + territory/influence maps + highlight reel, the terminal
//! live view, and the template/grammar prose. It NEVER re-runs the simulation — re-render only — so
//! it depends DOWN only on `ages-world` (the frozen types) and `ages-constants` (the supported
//! `feed_schema_version`), and on NO engine / scheduler / kernel crate (preserving the §7 DAG and
//! keeping `cli` thin).
//!
//! # Structural invariant (AC-P4-03 / AC-P4-04): no serde, no network, no LLM
//!
//! This crate carries NO serde / serde_json, NO network crate (reqwest/tokio/hyper/ureq/…), and NO
//! LLM/AI crate — proven STRUCTURALLY by a `Cargo.toml` that simply lacks them (the AC-P2-04
//! structural-absence pattern; verify with `cargo tree -p ages-tellings`). Every telling is a
//! template-and-grammar / table-driven view; the development-character/archetype label is read
//! VERBATIM from the core-emitted record field (no renderer-side classifier). "No LLM, no network in
//! the renderer path" is therefore an ABSENCE, not a runtime guard.
//!
//! # Reading discipline (D-003): std-only, deterministic
//!
//! All reading is std-only and deterministic (NF-1: byte-identical tellings per build): a fixed-order
//! pass over the stored record, version-gated on `feed_schema_version` (the split version gate, NF-6
//! — re-render gates ONLY on feed/projection schema version, never on the full reproduce key).
//!
//! # Scaffold (P4-TELLINGS-SCAFFOLD): modules pre-declared, logic deferred
//!
//! This crate is PRE-DECLARED with doc-only module stubs so each Wave-3 telling task edits ONLY its
//! own file and never collides on this `lib.rs` (LEARNINGS §D module pre-declaration discipline,
//! L-D). NO rendering logic lives here yet. `pub use` re-exports are deferred to P4-INTEGRATION
//! (Wave 4) to avoid a `lib.rs` collision with the parallel Wave-3 module tasks; declaring
//! `pub mod X;` is enough for each module to compile and be addressable as `ages_tellings::X`.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]
// The crate doc names crate identifiers as prose firewall jargon (serde_json, feed_schema_version,
// NF-1/NF-6, L-D, AC-P4-*); a module-scoped allow is cleaner than backticking every token (§D).
#![allow(clippy::doc_markdown)]

pub mod feed_read;
pub mod highlight;
pub mod history;
pub mod labels;
pub mod live;
pub mod maps;
pub mod prose;
