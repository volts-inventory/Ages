//! `ages-engines` — engine implementations (placeholder in P0; Star..Knowledge in P1+).
//!
//! One module per engine, collision-managed per-engine (ARCHITECTURE §2). Engines depend
//! only DOWNWARD on foundations + the host (§7 DAG). Impls are left to the P0/P1
//! implementers; this file is an intentionally empty, documented stub.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]
