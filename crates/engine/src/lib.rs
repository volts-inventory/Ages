//! `ages-engine` — the `Engine` trait and the pure `step()` kernel host that drives the
//! fixed engine order under read-old/write-new. Engine crates plug in here.
//!
//! The pure deterministic kernel: NO I/O, NO logging, NO clock, NO global mutable state;
//! failures are VALUES, never panics (NF-7). Frozen contracts: ARCHITECTURE §3.7 (`step`,
//! the `Engine` trait). Bodies are left to the P0 implementer; this file is an
//! intentionally empty, documented stub.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]
