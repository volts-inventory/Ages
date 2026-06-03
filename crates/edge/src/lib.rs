//! `ages-edge` — the NDJSON writer, backpressure, the `catch_unwind` boundary, and the
//! FP-owning dedicated kernel-thread spawn. The ONLY crate that does I/O (ARCHITECTURE
//! §7); `serde_json` enters here at implementation.
//!
//! Frozen boundary: ARCHITECTURE §3.9 (`FeedWriter::write_header`/`write_event`, the
//! panic boundary, the kernel-thread spawn that owns the FP env). Bodies are left to the
//! P0 implementer; this file is an intentionally empty, documented stub.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]
