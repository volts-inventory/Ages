//! `ages-constants` — THE versioned constants table (DECISIONS D-007).
//!
//! Pure data plus the canonical-serialization and constants-content fingerprint.
//! NO logic, NO dependencies. CROSS-CUTTING: the table struct is single-owner and a
//! collision hazard — every constant addition touches it (ARCHITECTURE §2).
//!
//! P0 scaffold: contracts live in ARCHITECTURE §3 and are implemented by the P0
//! owner of this crate. This file is an intentionally empty, documented stub.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]
