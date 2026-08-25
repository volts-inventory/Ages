//! The kernel-drive bridge: run a live deterministic kernel on its own FP-owning thread and forward
//! its NDJSON feed — line by line — into the async world over a bounded channel.
//!
//! # The ONE shared projection, unchanged
//!
//! The server does NOT re-project or mutate the feed. It drives the kernel through the same
//! `ages_cli` run seam the TUI used (`run_segment_to_writer`), pointed at a [`ChannelSink`] that
//! splits the byte stream on `\n` and forwards each COMPLETE NDJSON line to a Tokio channel. The
//! browser therefore sees the IDENTICAL bytes the on-disk record stores (the "one projection, no
//! divergence" guarantee), now carried over a WebSocket instead of a terminal.
//!
//! # Backpressure IS the pacing
//!
//! The channel is bounded. [`ChannelSink::write`] uses `blocking_send` (legal: the kernel runs on a
//! plain `std::thread`, never a Tokio worker), so when the browser consumes slowly — or pauses — the
//! channel fills, the kernel blocks on its next emit, and the whole run throttles to the viewer. This
//! is exactly the project's "pacing is display-only, never run-determining" discipline: the committed
//! record is byte-identical at any consumption rate.

use std::io::{self, Write};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use ages_cli::{header_for, run_segment_to_writer, ConstantsProfile, CONTINUOUS_RUN};
use ages_edge::FeedWriter;
use ages_grid::Grid;
use ages_world::Header;
use serde::{Deserialize, Serialize};

/// The bounded channel capacity between the kernel thread and the WebSocket task. A few keyframes'
/// worth of lines: large enough to smooth a transient hitch, small enough that a paused/slow viewer
/// promptly backpressures the kernel rather than buffering an unbounded backlog.
pub const FEED_CHANNEL_BOUND: usize = 256;

/// The run-determining parameters a browser supplies when opening a live stream (the `/ws` query).
///
/// These mirror the run-determining CLI flags: `seed` (the world), `cells` (grid resolution), and
/// `years` (optional run-length cap — absent ⇒ a continuous run until the socket closes). The census
/// profile is no longer selectable: every run uses the physically-honest rare-emergence provisional
/// census (the every-world-civ mode was removed). A legacy `realistic` query param is still accepted
/// but ignored.
#[derive(Clone, Debug, Deserialize)]
pub struct StreamParams {
    /// The run seed (default 0).
    #[serde(default)]
    pub seed: u64,
    /// Grid cell count (None ⇒ the header default).
    #[serde(default)]
    pub cells: Option<u32>,
    /// Run-length cap in macro-ticks/years (None ⇒ continuous until the client disconnects).
    #[serde(default)]
    pub years: Option<u64>,
    /// DEPRECATED / ignored: the census profile is fixed to the provisional census. Accepted for
    /// backward compatibility with older clients that still send it.
    #[serde(default)]
    pub realistic: bool,
    /// Opt-in NON-EARTH SOLVENT chemistry: when `true`, the run seeds a per-world non-water solvent
    /// identity (the `NonEarthSolvents` profile) so life is graded under an alien liquid-solvent window
    /// instead of the water-tuned default. Absent/`false` ⇒ the shipped default census.
    #[serde(default)]
    pub non_earth_solvents: bool,
}

impl StreamParams {
    /// The constants profile this request uses: the shipped rare-emergence `Default` census, or the
    /// opt-in `NonEarthSolvents` profile when the client requests alien solvent chemistry. Both carry
    /// the shipped chemosynthesis route; `NonEarthSolvents` additionally seeds a non-water solvent
    /// identity. The profile is header-encoded so `reproduce` reconstructs the same table.
    #[must_use]
    pub fn profile(&self) -> ConstantsProfile {
        if self.non_earth_solvents {
            ConstantsProfile::NonEarthSolvents
        } else {
            ConstantsProfile::Default
        }
    }

    /// Build the run [`Header`] for this request (the same `ages_cli::header_for` the CLI uses, so the
    /// leading feed line + draw coordinates match a headless `ages run` of the same seed).
    #[must_use]
    pub fn header(&self) -> Header {
        header_for(
            self.seed,
            self.cells,
            self.years.unwrap_or(CONTINUOUS_RUN),
            self.profile(),
        )
    }
}

/// A control/geometry envelope the server sends ALONGSIDE the verbatim feed lines, discriminated by a
/// top-level `kind` field (the feed's own lines carry `record`/`type` instead, never `kind`).
///
/// The geometry payload is sent ONCE, first, before the feed: per-cell `(lat, lon)` centroids derived
/// from the run's `Grid`, so the browser can place every cell on a true map. It is a pure function of
/// `n_cells` (the equal-area tessellation), not of any simulated state.
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind")]
pub enum Envelope {
    /// The one-shot cell geometry: parallel `lat`/`lon` arrays (degrees), `len == n_cells`.
    #[serde(rename = "geometry")]
    Geometry {
        /// Grid cell count.
        n_cells: u32,
        /// Per-cell centroid latitude in degrees, `[-90, 90]`.
        lat: Vec<f64>,
        /// Per-cell centroid longitude in degrees, `[-180, 180)`.
        lon: Vec<f64>,
    },
    /// A terminal note the server appends after the kernel thread joins (the feed already carries its
    /// own `RunEnd`/`RunAborted` terminal line; this is a transport-level "stream closed" marker).
    #[serde(rename = "stream_end")]
    StreamEnd,
}

/// Compute the one-shot geometry envelope for a run header: each cell's centroid `(lat, lon)` from the
/// equal-area `Grid` reconstructed from the header's `n_cells` + `planet_radius`.
#[must_use]
pub fn geometry_envelope(header: &Header) -> Envelope {
    let n_cells = header.grid.n_cells;
    let grid = Grid::new(n_cells as usize, header.grid.planet_radius);
    let mut lat = Vec::with_capacity(n_cells as usize);
    let mut lon = Vec::with_capacity(n_cells as usize);
    for cell in 0..n_cells {
        let (la, lo) = grid.centroid(cell);
        lat.push(la);
        lon.push(lo);
    }
    Envelope::Geometry { n_cells, lat, lon }
}

/// A `Write` sink that line-buffers the kernel's NDJSON byte stream and forwards each COMPLETE
/// `\n`-terminated line to a bounded Tokio channel via `blocking_send` (backpressure at the edge).
///
/// Runs ON the kernel thread, so it does ONLY byte work (split on `\n`, send) — no float math, no
/// rendering — and cannot perturb the kernel FP environment. A closed receiver (the browser
/// disconnected) makes `write` return an `io::Error`, which propagates up through `FeedWriter` and
/// ends the run cleanly (no orphaned kernel thread).
struct ChannelSink {
    tx: tokio::sync::mpsc::Sender<String>,
    line: Vec<u8>,
}

impl ChannelSink {
    fn new(tx: tokio::sync::mpsc::Sender<String>) -> Self {
        Self {
            tx,
            line: Vec::new(),
        }
    }

    /// Forward one assembled line with the right backpressure discipline:
    ///
    /// - **Important lines** (the header, keyframes, and the terminal line) are sent LOSSLESS via
    ///   `blocking_send` — the browser must see every full world snapshot, so the kernel briefly
    ///   paces to the viewer here. These are sparse (a keyframe every ~64 ticks), so blocking on
    ///   them does not meaningfully slow the run.
    /// - **Beats / diagnostics** are a LOSSY display stream: `try_send`, and DROP on a full channel.
    ///   The kernel emits these in huge volume between keyframes; forwarding every one over the
    ///   socket would let a slow browser backpressure the kernel to a crawl (and the chronicle only
    ///   keeps a rolling tail anyway). Dropping them keeps the world advancing at kernel speed.
    ///
    /// A closed channel (the client disconnected) maps to an `io::Error` either way, so the run
    /// unwinds promptly.
    fn forward(&self, line: String) -> io::Result<()> {
        use tokio::sync::mpsc::error::TrySendError;
        if is_important(&line) {
            return self
                .tx
                .blocking_send(line)
                .map_err(|_| io::Error::other("websocket receiver dropped"));
        }
        match self.tx.try_send(line) {
            Ok(()) | Err(TrySendError::Full(_)) => Ok(()), // lossy display path: drop on full
            Err(TrySendError::Closed(_)) => Err(io::Error::other("websocket receiver dropped")),
        }
    }
}

/// Whether a feed line must be delivered losslessly (the header, a keyframe, or the terminal line).
/// The `EventLine`/`HeaderLine` projections emit their discriminator first, so a cheap prefix test
/// classifies the line without parsing.
fn is_important(line: &str) -> bool {
    line.starts_with("{\"type\":\"Keyframe\"")
        || line.starts_with("{\"record\":\"header\"")
        || line.starts_with("{\"type\":\"RunEnd\"")
        || line.starts_with("{\"type\":\"RunAborted\"")
}

impl Write for ChannelSink {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        for &byte in buf {
            if byte == b'\n' {
                // The kernel/edge only ever writes valid UTF-8 JSON; on the impossible non-UTF-8 case
                // we still forward a lossy rendering rather than panic (robustness).
                let line = String::from_utf8_lossy(&self.line).into_owned();
                self.line.clear();
                self.forward(line)?;
            } else {
                self.line.push(byte);
            }
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A handle to a spawned live run: the kernel thread and the shared cooperative stop flag.
pub struct LiveRun {
    handle: JoinHandle<()>,
    stop: Arc<AtomicBool>,
}

impl LiveRun {
    /// Request a clean stop on the next tick boundary (the run ends with a proper terminal line). Set
    /// this when the browser disconnects so a compute-bound kernel does not run on unobserved.
    pub fn request_stop(&self) {
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
    }

    /// Join the kernel thread (blocks until it exits). Call after `request_stop` + dropping the
    /// receiver so a kernel blocked on a full channel is released first.
    pub fn join(self) {
        let _ = self.handle.join();
    }
}

/// Spawn a live kernel run for `header`, forwarding its NDJSON feed line-by-line into `tx`.
///
/// The kernel runs on its own FP-owning thread via `run_segment_to_writer` (genesis → `cap`, or until
/// the shared stop flag is set / the receiver is dropped). `cap == None` runs continuously. Returns a
/// [`LiveRun`] the caller uses to stop + join on disconnect.
#[must_use]
pub fn spawn_live_run(
    header: Header,
    cap: Option<u64>,
    tx: tokio::sync::mpsc::Sender<String>,
) -> LiveRun {
    let stop = Arc::new(AtomicBool::new(false));
    let thread_stop = Arc::clone(&stop);
    let handle = thread::spawn(move || {
        let sink = ChannelSink::new(tx);
        let mut writer = FeedWriter::new(sink);
        // A kernel StepError is recorded by the edge as a terminal RunAborted line (it reaches the
        // browser through the feed); the only Err here is a closed channel (client gone), which we
        // intentionally ignore — the run is simply over.
        let _ = run_segment_to_writer(&header, None, cap, thread_stop, &mut writer);
        let _ = writer.flush();
    });
    LiveRun { handle, stop }
}
