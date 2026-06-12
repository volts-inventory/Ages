//! `seam` — the in-process kernel↔UI thread seam over the existing edge fan-out (REQUIREMENTS-TUI.md
//! §14 H-1/H-2/H-3a/H-4, §9 T-1/T-3, §1 G-6).
//!
//! This builds the in-process LIVE-WATCH fan-out (H-1) at the `Write` level, so H-2 byte-identity holds:
//! the UI sees the IDENTICAL bytes the `--out` record stores — ONE shared projection, never a dual
//! write. The kernel runs on its OWN FP-owning thread (H-1), driven through the `ages_cli` run seam
//! (`run_until_stop_to_writer` / `run_segment_to_writer`); it pushes PURE event VALUES into the edge,
//! which serializes them to NDJSON and writes them into a [`TeeSink`]. The `TeeSink` does ONLY byte
//! forwarding + line buffering + a non-blocking `try_send` — NO float math, NO rendering — so it cannot
//! perturb the kernel FP environment (H-1).
//!
//! # The two output disciplines (T-3, distinct backpressure)
//!
//! - the optional `--out` writer (`W: Write`): forwarded BLOCKING and LOSSLESS (H-3a record-writer
//!   backpressure) — never dropped, never coalesced. A slow disk stalls the kernel, which is acceptable
//!   exactly because wall-clock pace is not run-determining (the record is byte-complete regardless).
//! - the bounded UI channel (`sync_channel`): a NON-BLOCKING `try_send` per complete NDJSON line —
//!   DROPPED on full (the lossy DISPLAY path, T-3/D-3/G-6). A slow viewer throttles ONLY the display; it
//!   NEVER blocks the `--out` write. A dropped-line counter lets the UI surface "N display lines
//!   dropped".
//!
//! On a kernel fault the edge records a terminal `RunAborted` beat (H-4) and the driver returns `Ok`
//! (the fault is NOT an `io::Error`); the UI learns the cause by reading that terminal line from the
//! channel / mirror. [`spawn_kernel`] surfaces a clean-vs-aborted terminal status the UI keys its exit
//! code on.
//!
//! `doc_markdown` (pedantic) fires on the dense requirement-ID jargon; a module-scoped allow is cleaner
//! than backticking every token (mirrors `crates/tui/src/lib.rs`).
#![allow(clippy::doc_markdown)]
// Match the kernel robustness posture (D-4): no unwrap/expect/panic/todo in non-test code. Set at the
// module file head so the policy holds regardless of the crate-root attributes (the orchestrator adds
// the `pub mod seam;` declaration, L274).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender, TrySendError};
use std::sync::Arc;
use std::thread::{self, JoinHandle};

// `FeedWriter` lives in `ages-edge` (re-imported PRIVATELY into `ages_cli::run`, so it is not nameable
// as `ages_cli::...`); `Header` lives in `ages-world`. Both are TRANSITIVE deps of this crate through
// `ages-cli`, but Rust requires a DIRECT dependency to name a crate path. The orchestrator must add
// `ages-edge` and `ages-world` as direct deps of `crates/tui/Cargo.toml` (both are already in the tree;
// the G-2 firewall forbids only network/LLM, so this is not a breach — see the seam REPORT note).
use ages_edge::FeedWriter;
use ages_world::Header;

use ages_cli::{header_for, run_segment_to_writer, ConstantsProfile, ResumePoint, CONTINUOUS_RUN};

/// The default bound on the live UI channel (the bounded display path, T-3). A few keyframes' worth of
/// lines so a transient UI hitch does not immediately drop, small enough that a persistently-slow viewer
/// drops display frames (G-6) rather than growing memory.
pub const DEFAULT_UI_CHANNEL_BOUND: usize = 256;

/// A `Write` sink that FANS the kernel's NDJSON byte stream out to two paths with DISTINCT disciplines
/// (T-3), preserving H-2 byte-identity (the UI sees the identical bytes the record stores).
///
/// Constructed over an optional `--out` writer `W` and a bounded UI [`SyncSender<String>`]; wrap it in a
/// `FeedWriter::new(tee)` and hand THAT to the run seam (so the edge writes the one shared projection
/// into it). On each [`Write::write`]:
/// - (a) forward EVERY byte to the optional `--out` writer BLOCKING + LOSSLESS (H-3a) — never dropped;
/// - (b) line-buffer the bytes and, on each COMPLETE `\n`-terminated line, NON-BLOCKING `try_send` the
///   line (a [`String`], no trailing `\n`) to the UI channel, DROPPING it on a full channel (the lossy
///   display path, T-3/G-6) and bumping the shared dropped counter.
///
/// Runs ON the kernel thread, so it does ONLY byte work — no float math, no rendering (H-1) — and cannot
/// perturb the kernel FP environment.
pub struct TeeSink<W: Write> {
    /// The optional canonical `--out` writer — forwarded BLOCKING + LOSSLESS (H-3a). `None` when the run
    /// is watch-only (no `--out` path); the UI channel is still fed.
    out: Option<W>,
    /// The bounded UI channel sender — the lossy display path (T-3). A `try_send` here NEVER blocks the
    /// kernel (G-6).
    ui: SyncSender<String>,
    /// The line-assembly buffer: bytes accumulate here until a `\n` completes a line (the channel
    /// carries whole NDJSON lines, never a mid-line fragment).
    line_buf: Vec<u8>,
    /// The shared count of display lines dropped on a full UI channel — read by the UI thread via the
    /// handle while the kernel thread bumps it.
    dropped: Arc<AtomicU64>,
}

impl<W: Write> TeeSink<W> {
    /// Build a tee over an optional `--out` writer and a bounded UI sender, with a shared dropped
    /// counter the UI can read concurrently. `out == None` is a watch-only run (UI channel only).
    #[must_use]
    pub fn new(out: Option<W>, ui: SyncSender<String>, dropped: Arc<AtomicU64>) -> Self {
        Self {
            out,
            ui,
            line_buf: Vec::new(),
            dropped,
        }
    }

    /// Flush any buffered TAIL bytes (a final line with no trailing `\n`) to the UI channel as a last
    /// line. Called on teardown so a partial final line is not silently lost from the DISPLAY path (the
    /// `--out` writer already has the bytes — they were forwarded immediately). A `try_send` here is
    /// still non-blocking-with-drop (T-3).
    fn flush_pending_line(&mut self) {
        if self.line_buf.is_empty() {
            return;
        }
        // The kernel/edge only ever writes valid UTF-8 JSON lines; on the impossible non-UTF-8 case we
        // drop the display line rather than panic (D-4 robustness, NF-7). The `--out` copy is unaffected.
        if let Ok(line) = std::str::from_utf8(&self.line_buf) {
            self.try_send_line(line.to_string());
        }
        self.line_buf.clear();
    }

    /// Non-blocking `try_send` of one complete line; DROP-on-full (lossy display path, T-3/G-6) and a
    /// DROP-on-disconnect (a closed receiver — the UI quit, T-4 — is treated like a full channel: the
    /// kernel never blocks and never errors on the display path).
    fn try_send_line(&self, line: String) {
        match self.ui.try_send(line) {
            Ok(()) => {}
            Err(TrySendError::Full(_) | TrySendError::Disconnected(_)) => {
                // G-6/T-3: a slow or gone viewer throttles ONLY the display — drop the line, count it,
                // never block the kernel and never stall the `--out` write.
                self.dropped.fetch_add(1, Ordering::Relaxed);
            }
        }
    }
}

impl<W: Write> Write for TeeSink<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        // (a) Forward EVERY byte to the `--out` writer BLOCKING + LOSSLESS (H-3a). `write_all` so a short
        //     write still commits the whole buffer to the record; an I/O error propagates so the edge
        //     records the write failure (the record path is the one that can block/err the kernel, T-3).
        if let Some(out) = self.out.as_mut() {
            out.write_all(buf)?;
        }
        // (b) Line-buffer + non-blocking try_send each COMPLETE line to the lossy UI channel (T-3). We
        //     split on `\n` so the channel carries whole NDJSON lines (never a mid-event fragment, H-3).
        for &byte in buf {
            if byte == b'\n' {
                if let Ok(line) = std::str::from_utf8(&self.line_buf) {
                    self.try_send_line(line.to_string());
                } else {
                    // Impossible for the edge's UTF-8 JSON, but stay total: drop the display line.
                    self.dropped.fetch_add(1, Ordering::Relaxed);
                }
                self.line_buf.clear();
            } else {
                self.line_buf.push(byte);
            }
        }
        // We always consume the whole buffer (the `--out` write_all committed it; the UI bytes are
        // buffered/sent), so report the full length — the edge's `FeedWriter` expects a full write.
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        // Flush the lossless `--out` writer (durability at the edge, H-3a). The buffered TAIL line — a
        // final line with no trailing `\n` yet — is pushed to the DISPLAY channel so the UI is not left
        // one line behind on teardown; the `--out` writer already holds those bytes.
        self.flush_pending_line();
        if let Some(out) = self.out.as_mut() {
            out.flush()?;
        }
        Ok(())
    }
}

/// The terminal disposition of a spawned kernel run, learned after the kernel thread joins (H-4).
///
/// The driver records a `RunAborted` beat at the EDGE on a kernel fault and returns `Ok` (the fault is
/// NOT an `io::Error`), so this status reflects the DRIVER's `io::Result` — a clean drive vs an `--out`
/// write failure. The fault CAUSE itself reaches the UI via the terminal beat in the feed/mirror (H-4);
/// this is the join-side disposition the UI keys its exit code on (clean `RunEnd` vs a write/IO failure).
#[derive(Debug)]
pub enum KernelExit {
    /// The kernel thread drove to completion and the feed was written cleanly (the terminal beat —
    /// `RunEnd` or `RunAborted` — is in the stream the UI mirrored, H-4).
    Clean,
    /// The driver returned an `io::Error` (an `--out` write / flush failure — the only path that errors,
    /// T-3). The UI surfaces this and exits non-zero.
    WriteFailed(io::Error),
    /// The kernel thread panicked AND the panic escaped the driver (the edge's `catch_unwind` normally
    /// converts a kernel panic into a `RunAborted(PanicUnwind)` beat — H-4; this is the defensive
    /// best-effort floor if the join itself observes a panic). The UI falls back to the D-4(d) "end of
    /// stream (partial record)" banner and exits non-zero.
    ThreadPanicked,
}

/// A handle to a spawned kernel run — the UI thread's end of the seam.
///
/// Holds the kernel thread's [`JoinHandle`], the bounded UI [`Receiver<String>`] the UI drains into the
/// mirror, the shared `stop` flag (set it to request a clean stop on a tick boundary — T-4), and the
/// shared dropped-line counter. The receiver is the lossy display path (T-3); dropping it (or letting it
/// disconnect) makes the `TeeSink` `try_send` drop lines, never blocking the kernel.
#[must_use = "the handle owns the kernel thread; dropping it without joining leaks the thread"]
pub struct KernelHandle {
    /// The kernel thread's join handle — [`KernelHandle::join`] waits for it and maps its outcome.
    handle: JoinHandle<io::Result<()>>,
    /// The bounded UI channel receiver — the UI thread drains complete NDJSON lines from here (T-1/T-3).
    rx: Receiver<String>,
    /// The shared cooperative stop flag — set it `true` to request a clean stop on a tick boundary (T-4).
    stop: Arc<AtomicBool>,
    /// The shared dropped-display-line counter (the `TeeSink` bumps it; the UI reads it).
    dropped: Arc<AtomicU64>,
}

impl KernelHandle {
    /// The bounded UI channel receiver — drain complete NDJSON lines into the mirror (T-1/T-3). The first
    /// line is the header (D-2); subsequent lines are events.
    #[must_use]
    pub fn receiver(&self) -> &Receiver<String> {
        &self.rx
    }

    /// Request a CLEAN stop on the next tick boundary (T-4): sets the shared `stop` flag the kernel reads
    /// at the top of each macro-step, so the run ends with a proper `RunEnd` terminal. Idempotent.
    pub fn request_stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }

    /// A clone of the shared stop flag — for a signal handler / another thread to request the stop.
    #[must_use]
    pub fn stop_flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.stop)
    }

    /// The number of display lines dropped on a full UI channel so far (the lossy-path tail indicator,
    /// T-3/G-6). Reads the shared counter the `TeeSink` bumps on the kernel thread.
    #[must_use]
    pub fn dropped_lines(&self) -> u64 {
        self.dropped.load(Ordering::Relaxed)
    }

    /// Join the kernel thread and report its terminal disposition (H-4).
    ///
    /// Blocks until the kernel thread exits, then maps its outcome: a clean drive ⇒ [`KernelExit::Clean`]
    /// (the terminal beat is in the mirrored stream), an `--out` write failure ⇒ [`KernelExit::WriteFailed`],
    /// a thread panic that escaped the driver ⇒ [`KernelExit::ThreadPanicked`] (the defensive floor — the
    /// edge normally converts a kernel panic into a `RunAborted(PanicUnwind)` beat first). The caller
    /// should [`KernelHandle::request_stop`] (and/or drop the receiver) BEFORE joining so a kernel blocked
    /// on a slow `--out` sink is not waited on indefinitely (the UI channel never blocks it — T-3/T-4).
    #[must_use]
    pub fn join(self) -> KernelExit {
        match self.handle.join() {
            Ok(Ok(())) => KernelExit::Clean,
            Ok(Err(e)) => KernelExit::WriteFailed(e),
            // The edge's catch_unwind normally prevents this; treat a join-observed panic as the
            // truncation floor (D-4(d)) — never re-panic on the UI thread (NF-7).
            Err(_panic) => KernelExit::ThreadPanicked,
        }
    }
}

/// Spawn an OPEN-ENDED kernel run on its own FP-owning thread, fanning the feed out to the optional
/// `--out` writer (lossless, H-3a) and the bounded UI channel (lossy display, T-3) — the H-1 live-watch
/// fan-out.
///
/// Builds the header from `(seed, cells, cap, profile)` (one shared projection — H-2), constructs a
/// [`TeeSink`] over `out` + a fresh bounded UI channel, and spawns a thread that drives
/// [`run_segment_to_writer`] from genesis with the shared `stop` flag and the tee. `cap == None` runs
/// CONTINUOUSLY until [`KernelHandle::request_stop`] (CONT-LOOP); `cap == Some(n)` caps the run at `n`
/// macro-steps. Returns a [`KernelHandle`] (the join handle + the receiver + the stop flag + the dropped
/// counter).
///
/// `out` is moved onto the KERNEL thread (it is written only there — H-3a); it must therefore be
/// `Send + 'static`. The UI channel bound is [`DEFAULT_UI_CHANNEL_BOUND`].
///
/// On a kernel fault the edge records a terminal `RunAborted` beat (the UI learns the cause from the
/// mirror — H-4); the driver returns `Ok`, so [`KernelHandle::join`] reports [`KernelExit::Clean`] in
/// that case and the UI keys the abort on the mirrored terminal beat, not on the join result.
pub fn spawn_kernel<W>(
    seed: u64,
    cells: Option<u32>,
    cap: Option<u64>,
    profile: ConstantsProfile,
    out: Option<W>,
) -> KernelHandle
where
    W: Write + Send + 'static,
{
    let header = header_for(seed, cells, cap.unwrap_or(CONTINUOUS_RUN), profile);
    spawn_from_header(header, None, cap, out, DEFAULT_UI_CHANNEL_BOUND)
}

/// Spawn a kernel run SEGMENT from an explicit header + optional [`ResumePoint`] — the lower-level entry
/// the live-attach / reproduce paths build on (CONT-REPRODUCE). `header` MUST be the run's own header
/// (build it with `ages_cli::header_for`) so the leading line + draw coordinates match (H-2).
///
/// Same fan-out discipline as [`spawn_kernel`]: `out` is forwarded lossless (H-3a), the UI channel is
/// lossy (T-3). `ui_channel_bound` sets the bounded display channel size. Returns a [`KernelHandle`].
pub fn spawn_from_header<W>(
    header: Header,
    resume: Option<ResumePoint>,
    cap: Option<u64>,
    out: Option<W>,
    ui_channel_bound: usize,
) -> KernelHandle
where
    W: Write + Send + 'static,
{
    // The bounded UI channel — at least 1 so the display path is never degenerate.
    let (tx, rx): (SyncSender<String>, Receiver<String>) = sync_channel(ui_channel_bound.max(1));
    let stop = Arc::new(AtomicBool::new(false));
    let dropped = Arc::new(AtomicU64::new(0));

    // The kernel thread owns the TeeSink (and thus the `--out` writer — written only here, H-3a) and the
    // FP environment for the whole run (H-1). It does ONLY byte forwarding + line buffering + try_send on
    // this thread; no rendering, no float math.
    let thread_stop = Arc::clone(&stop);
    let thread_dropped = Arc::clone(&dropped);
    let handle = thread::spawn(move || -> io::Result<()> {
        let tee = TeeSink::new(out, tx, thread_dropped);
        let mut writer = FeedWriter::new(tee);
        // CONT-LOOP: drive from genesis (or `resume`) to `cap` (or until `stop`). A kernel `StepError` is
        // recorded as a terminal `RunAborted` beat by the edge (H-4) and is NOT returned as an `Err`; the
        // only `Err` here is an `--out` write/flush failure (T-3).
        let result = run_segment_to_writer(&header, resume, cap, thread_stop, &mut writer);
        // Best-effort flush so a buffered tail line reaches the display channel and `--out` is durable.
        let _ = writer.flush();
        result
    });

    KernelHandle {
        handle,
        rx,
        stop,
        dropped,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    /// A tee whose `--out` writer collects every byte into a shared `Vec<u8>` so a test can assert the
    /// `--out` copy is byte-complete regardless of the UI channel state.
    fn collecting_tee(ui_bound: usize) -> (TeeSink<Vec<u8>>, Receiver<String>, Arc<AtomicU64>) {
        let (tx, rx) = sync_channel::<String>(ui_bound);
        let dropped = Arc::new(AtomicU64::new(0));
        let tee = TeeSink::new(Some(Vec::<u8>::new()), tx, Arc::clone(&dropped));
        (tee, rx, dropped)
    }

    #[test]
    fn out_copy_is_byte_complete_even_when_ui_receiver_lags() {
        // T-3/H-3a: the `--out` copy is LOSSLESS even when the UI channel is full (a lagging viewer). Use
        // a bound-1 channel and NEVER drain it, so every line after the first DROPS on the display path —
        // yet the `--out` Vec must still hold every byte.
        let (mut tee, _rx, dropped) = collecting_tee(1);
        let lines = [
            "{\"record\":\"header\"}\n",
            "{\"type\":\"Beat\"}\n",
            "{\"type\":\"RunEnd\"}\n",
        ];
        let mut expected = Vec::new();
        for l in lines {
            tee.write_all(l.as_bytes()).expect("tee write");
            expected.extend_from_slice(l.as_bytes());
        }
        tee.flush().expect("tee flush");
        // The `--out` copy is byte-identical to everything written (H-2/H-3a — never dropped).
        let out_copy = tee.out.expect("out writer present");
        assert_eq!(out_copy, expected, "the --out copy must be byte-complete");
        // The display path dropped the lines the full channel could not hold (T-3/G-6) — at least one.
        assert!(
            dropped.load(Ordering::Relaxed) >= 1,
            "a full UI channel drops display lines"
        );
        // The receiver was never disconnected (we hold `_rx`), so the bound-1 channel holds exactly one
        // line; the rest dropped — never blocking the writer.
    }

    #[test]
    fn ui_channel_receives_whole_lines_in_order_when_drained() {
        // When the receiver KEEPS UP, the UI channel carries each COMPLETE line (no trailing `\n`), in
        // feed order (H-2 emit order on the display path; the channel is FIFO).
        let (mut tee, rx, dropped) = collecting_tee(8);
        tee.write_all(b"{\"record\":\"header\"}\n").expect("w");
        tee.write_all(b"{\"type\":\"Beat\"}\n").expect("w");
        tee.flush().expect("flush");
        assert_eq!(rx.recv().expect("line 1"), "{\"record\":\"header\"}");
        assert_eq!(rx.recv().expect("line 2"), "{\"type\":\"Beat\"}");
        assert_eq!(
            dropped.load(Ordering::Relaxed),
            0,
            "a kept-up viewer drops nothing"
        );
    }

    #[test]
    fn split_writes_assemble_into_one_whole_line() {
        // A line delivered in multiple `write` calls (the edge's serde writes the object then the `\n`
        // separately) is assembled into ONE channel line — never a mid-event fragment (H-3).
        let (mut tee, rx, _dropped) = collecting_tee(4);
        tee.write_all(b"{\"type\":").expect("w1");
        tee.write_all(b"\"RunEnd\"}").expect("w2");
        tee.write_all(b"\n").expect("w3");
        assert_eq!(rx.recv().expect("assembled line"), "{\"type\":\"RunEnd\"}");
    }

    #[test]
    fn flush_pushes_a_trailing_line_with_no_newline() {
        // A final line with no trailing `\n` is pushed on flush (the display path is not left a line
        // behind); the `--out` writer already holds the bytes.
        let (mut tee, rx, _dropped) = collecting_tee(4);
        tee.write_all(b"{\"type\":\"RunEnd\"}").expect("w"); // no newline
        tee.flush().expect("flush");
        assert_eq!(rx.recv().expect("trailing line"), "{\"type\":\"RunEnd\"}");
    }

    #[test]
    fn watch_only_tee_has_no_out_writer_and_still_feeds_ui() {
        // `out == None` (a watch-only run): no `--out` writer, but the UI channel is still fed.
        let (tx, rx) = sync_channel::<String>(4);
        let dropped = Arc::new(AtomicU64::new(0));
        let mut tee: TeeSink<Vec<u8>> = TeeSink::new(None, tx, dropped);
        tee.write_all(b"{\"type\":\"RunEnd\"}\n").expect("w");
        assert_eq!(rx.recv().expect("ui line"), "{\"type\":\"RunEnd\"}");
    }
}
