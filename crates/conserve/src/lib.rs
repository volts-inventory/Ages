//! `ages-conserve` — named reservoirs, the `Stock` newtype, the ONLY `pub transfer`,
//! terminal sinks, read-only `assert_closure`, and the positivity-admissibility probe.
//!
//! Frozen contract: ARCHITECTURE §3.3 (`Stock`, `Invariant`, `transfer`, `canonical_sum`,
//! `assert_closure`, `admissible`). `Stock`'s inner `f64` MUST stay private with no `pub`
//! write path outside `transfer` (AC-P0-06). Bodies are left to the P0 implementer; this
//! file is an intentionally empty, documented stub.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]
