//! `ages-record` — the **record-emission POLICY** for engine 12 (ARCHITECTURE §12 / §3.8, SPEC
//! §3.4, AC-P0-07). NO I/O (on-disk NDJSON persistence is the EDGE's job, P0-EDGE).
//!
//! # Contract split (resolved)
//!
//! `ages-world` owns the `Event`/`Keyframe`/`StepError` **type/schema** (FROZEN, ARCHITECTURE
//! §3.8). This crate owns the **POLICY**: how/when a committed `WorldState` transition (prev → next)
//! plus the schedule and engine-returned events/diagnostics is turned into the in-memory
//! `Vec<ages_world::Event>` value stream, and the keyframe **sparsity/cadence**. It does NOT
//! redefine `Event` — it consumes [`ages_world::Event`] and only SEQUENCES values of that frozen
//! type. The edge (P0-EDGE) later serializes this in-memory stream to NDJSON.
//!
//! # What the policy guarantees (AC-P0-07)
//!
//! - **Deterministic / byte-stable** emission: a pure function of committed state + the engine
//!   signals + a versioned cadence constant — no I/O, no clock, no `HashMap` nondeterminism. Same
//!   committed transition ⇒ same Event sequence (AC-P0-01).
//! - **Keyframe sparsity (NF-4):** keyframes are gated by [`cadence::keyframe_due`] (a versioned
//!   cadence — every [`cadence::KEYFRAME_CADENCE`] macro-steps + at epoch transitions + genesis),
//!   so over deep time the keyframe count grows SUB-LINEARLY, NOT one-per-step → a deep-time run
//!   does not exhaust disk.
//! - **Re-render-only keyframes (SPEC §3.4):** a keyframe carries committed render-state + the
//!   committed epoch class and EXCLUDES scheduler/pending-integration state (the keyframe type has
//!   no scheduler field), so the record is a re-render anchor, never a reproduce restart point.
//! - **Verbatim archetype label (AC-P4-04 / N-9a):** the core-emitted development-character /
//!   archetype label on a beat is emitted VERBATIM — the policy never computes or rewrites it.
//!
//! # Split version gate / feed schema (NF-6 / LEARNINGS L06)
//!
//! The emitted Event VALUE layout is versioned by the header's `feed_schema_version`. Re-render
//! gates on `Header::render_key()` (= `feed_schema_version`) ONLY; reproduce gates on the FULL
//! header. The [`emit::EmissionContext`] exposes the feed version via
//! [`emit::EmissionContext::feed_schema_version`] (== `render_key`) and never folds a reproduce
//! axis into a keyframe. The gate LOGIC itself lives in `ages_world::Header::render_key`; this crate
//! only respects the layout-versioning.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

mod cadence;
mod emit;

pub use cadence::{keyframe_due, KEYFRAME_CADENCE};
pub use emit::{abort_cause_of, CommittedTransition, EmissionContext, StepSignals};

// Re-export the FROZEN event/keyframe types from ages-world so downstream crates (edge/classifier)
// build the emission API against ONE canonical path and never redefine `Event` (ARCHITECTURE §3.8).
pub use ages_world::{
    AbortCause, BeatKind, CommittedEpochClass, Diagnostic, Event, Keyframe, RenderState,
};
