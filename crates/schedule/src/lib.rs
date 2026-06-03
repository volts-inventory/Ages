//! `ages-schedule` — master clock, macro/fine nesting, epoch classifier + hysteresis,
//! and step-size policy + coupling-CFL ceiling.
//!
//! Frozen contracts: ARCHITECTURE §3.6 (`EpochClass`, `Schedule`, `classify`,
//! `plan_step`) plus the exact intra-macro-step nesting rules. Bodies are left to the P0
//! implementer; this file is an intentionally empty, documented stub.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]
