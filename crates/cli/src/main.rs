//! `ages-cli` — the single terminal binary: `ages run` / reproduce / re-render
//! (DECISIONS D-006 OQ-1; TUI deferred to P4). The CLI runs on a separate thread from the
//! FP-owning kernel thread (ARCHITECTURE §4).
//!
//! P0 scaffold: subcommand wiring is left to the CLI implementer. `main` is an
//! intentionally empty entry point so the workspace builds a clean binary.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

fn main() {}
