//! `ages-world` — the schema-versioned `Header`, the `WorldState` structure-of-arrays
//! plus bounded arenas, the `Event`/keyframe value, and `StepError`. The shared registry of
//! state types.
//!
//! CROSS-CUTTING: the `WorldState` field registry and `Header` are single-owner — every
//! engine that owns a new quantity edits this crate (ARCHITECTURE §2).
//!
//! Frozen contracts: ARCHITECTURE §3.1 (`Header`, `reproduce_key`/`render_key`), §3.2
//! (`WorldState`, arenas, bounded-growth types §6), §3.8 (`StepError`). Bodies are left
//! to the P0 implementer; this file is an intentionally empty, documented stub.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]
