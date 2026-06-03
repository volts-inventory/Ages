//! `ages-edge` — the NDJSON writer, backpressure, the `catch_unwind` boundary, and the
//! FP-owning dedicated kernel-thread spawn. The ONLY crate that does I/O (ARCHITECTURE
//! §7); `serde_json` enters here at implementation (DECISIONS D-003).
//!
//! # Layout
//!
//! - [`projection`] — the ONE shared projection: frozen `ages_world::Header` / `Event` values →
//!   edge-local `#[derive(serde::Serialize)]` DTOs ([`HeaderLine`] / [`EventLine`]). This is the
//!   documented serde seam: serde stays OUT of the kernel crates; the projection fn is the only
//!   bridge, and it serves BOTH sinks (live feed + on-disk record) so there is no dual-write.
//! - [`writer`] — [`FeedWriter`]: the normative NDJSON sink (one JSON object per newline-terminated
//!   UTF-8 line; header LEADS, events follow in emit order). Generic over `&mut impl Write`, so the
//!   CLI points it at a file OR stdout with the same code.
//! - [`run`] — [`run_to_writer`]: spawns the dedicated FP-owning kernel thread
//!   ([`ages_numerics::enter_kernel_fp_env`]), runs the kernel inside [`std::panic::catch_unwind`]
//!   (a caught panic → `RunAborted(PanicUnwind)`, never propagated — NF-7), applies edge-side
//!   backpressure via a bounded channel, and writes header + events + the terminal line.
//!
//! Frozen boundary: ARCHITECTURE §3.9 (`FeedWriter::write_header`/`write_event`, the panic boundary,
//! the kernel-thread spawn that owns the FP env). The feed JSON shape is the normative feed format,
//! versioned by the header's `feed_schema_version` (a layout change is a `feed_schema_version` bump —
//! NF-6).
//!
//! # The I/O / thread / `catch_unwind` carve-out
//!
//! The edge is THE I/O boundary, so I/O, `std::thread::spawn`, and `std::panic::catch_unwind` live
//! HERE (and only here). `#![forbid(unsafe_code)]` still holds — the per-thread MXCSR FP-env is
//! provided by `ages-numerics`'s safe [`ages_numerics::enter_kernel_fp_env`] wrapper (this crate
//! writes no `unsafe`). No `unwrap`/`expect`/`panic`/`todo` outside `#[cfg(test)]` (NF-7); I/O
//! failures are returned as `io::Result` values.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

pub mod projection;
pub mod run;
pub mod writer;

pub use projection::{project_event, project_header, EventLine, HeaderLine, RenderStateLine};
pub use run::{abort_cause_of, run_to_writer, EmitClosed, EventSink};
pub use writer::FeedWriter;
