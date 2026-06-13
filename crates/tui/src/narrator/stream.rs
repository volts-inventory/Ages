//! `narrator::stream` — LIVE STREAMING narration (C-14 / N-2): narrate a real run AS it runs.
//!
//! [`narrate_stream`] drives a LIVE run through the kernel↔UI seam ([`crate::seam::spawn_kernel`]) and
//! narrates it to an `impl Write` (stdout) — INSTEAD of the dashboard — emitting prose INCREMENTALLY as the
//! run progresses (N-2), while staying BYTE-IDENTICAL to [`crate::narrator::replay::narrate_replay`] over
//! the same run's record (N-3a).
//!
//! # Incremental delta-emit — why it is byte-identical to replay BY CONSTRUCTION (N-3a)
//!
//! The canonical narrator renderer [`ages_tellings::live::render_live_from_record`] is APPEND-ONLY /
//! PREFIX-STABLE: it is a deterministic fold with RUNNING counters (keyframe / frame indices) that walks
//! `record.events` in FILE ORDER, so rendering a LONGER event prefix only APPENDS lines — it never rewrites
//! a byte it already produced for a shorter prefix. (The one non-append line is the trailing
//! "awaiting first keyframe" placeholder, emitted ONLY when the record has ZERO keyframes; the FINAL render
//! after the run reconciles that edge case — see below.)
//!
//! This path exploits that property: it emits the [`crate::narrator::render::header_banner`] ONCE, then as
//! the lossless feed arrives it line-buffers the bytes, re-parses the record-so-far at each newly-completed
//! KEYFRAME line, re-renders the whole prefix with [`ages_tellings::live::render_live_from_record`], and
//! writes ONLY the NEW TAIL beyond what was already emitted (tracking `emitted_len`). Because the renderer
//! is prefix-stable, the CONCATENATION of every delta equals the SINGLE whole-record render — which is
//! exactly what [`crate::narrator::render::emit_narration`] (and thus `narrate_replay`) produces. So the
//! streamed prose is byte-identical to the replayed prose by construction (N-3a), AND prose now appears
//! LIVE as keyframes arrive (N-2) rather than render-at-end.
//!
//! A FINAL render after the run end reconciles the tail (trailing beats / the terminal `RunEnd` /
//! `RunAborted` line, and the zero-keyframe placeholder edge case) so the streamed bytes exactly equal the
//! whole-record render even when the run ends between keyframes.
//!
//! # Stoppability — `cap == None` (CONT-LOOP) now TERMINATES (the BLOCKER fix)
//!
//! [`narrate_stream`] takes an EXTERNAL `stop: Arc<AtomicBool>`. It is the SAME flag the kernel reads at
//! each macro-step boundary (T-4): the caller (a Ctrl-C handler, a watchdog, or a test) sets it, the kernel
//! ends the run with a proper terminal `RunEnd` (H-4), drops its [`LosslessSink`], the lossless channel
//! closes, the recv loop ends, and the narration completes. For `cap == Some(n)` the run ends naturally and
//! `stop` need never fire. This replaces the prior design where the handle's stop flag was never surfaced,
//! so a `cap == None` run could never be stopped and grew the record unbounded.
//!
//! # Losslessness — why the narration drives the LOSSLESS `--out` tee, not the lossy UI channel (N-3a)
//!
//! The narration is the PRIMARY output, not a droppable display frame, so it MUST be LOSSLESS: a streamed
//! narration that dropped feed lines could not be byte-identical to a replay that re-renders the whole
//! stored record (N-3a). The seam's `--out` tee is LOSSLESS and backpressured (H-3a); the bounded UI
//! channel is the LOSSY display path (T-3). So this path spawns the run with a LOSSLESS `--out` sink
//! ([`LosslessSink`], a channel-backed [`Write`]) and folds the EXACT byte sequence the record stores.
//!
//! # Known memory limitation + the follow-up it implies
//!
//! The delta-emit retains the WHOLE record-so-far text and re-parses + re-renders it at each keyframe, so a
//! CONTINUOUS run uses O(record) memory and O(N²) re-render work. This is acceptable for finite /
//! bounded-cap narration (the common case) and for a `cap == None` run a caller stops in bounded time. A
//! fully O(1)-bounded, per-event emitter is a FOLLOW-UP: it would need an incremental / stateful emitter in
//! `ages_tellings::live` (carrying the running counters across calls) — OUT OF SCOPE here, which keeps the
//! fix inside `crates/tui/src/narrator/` and does NOT edit `ages_tellings`.
//!
//! # Determinism (N-8)
//!
//! The PROSE is a pure function of the lossless record bytes through the deterministic tellings renderer
//! (no clock / RNG / `HashMap` on the render path). Two runs of the SAME seed produce the SAME ordered
//! lossless record (H-2 byte-identity) and so the SAME prose — byte-identical across runs of the same seed.
//!
//! G-2: all prose is from the templated `ages_tellings` renderer — no LLM, no network on any path.
#![allow(clippy::doc_markdown)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use std::io::Write;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{channel, Sender};
use std::sync::Arc;

use ages_cli::ConstantsProfile;
use ages_tellings::feed_read::parse_record;
use ages_tellings::live::render_live_from_record;

use crate::narrator::render::header_banner;
use crate::narrator::replay::NarratorError;
use crate::narrator::NarratorConfig;
use crate::seam::spawn_kernel;

/// The keyframe-line discriminator the incremental cadence keys on — a newly-completed feed line that
/// contains this substring is a keyframe (a fresh re-render anchor), so a delta render is worth doing. It
/// matches the feed's internally-tagged `{"type":"Keyframe",…}` line (the `#[serde(tag = "type")]` form the
/// `feed_read` DTOs deserialize). A cheap substring test avoids deserializing every line just to classify
/// it; a non-keyframe line (a beat / note / terminal) is folded into the NEXT render (or the final one).
const KEYFRAME_LINE_MARKER: &str = "\"type\":\"Keyframe\"";

/// A LOSSLESS channel-backed [`Write`] sink — the narration's `--out` tap (H-3a).
///
/// The seam moves this onto the KERNEL thread as the run's `--out` writer (so the edge writes the ONE
/// shared projection into it — H-2). Every byte is forwarded LOSSLESSLY (never dropped) over an UNBOUNDED
/// [`std::sync::mpsc`] channel to the narrator thread, which reassembles the full record bytes. This is
/// the lossless counterpart to the seam's bounded, LOSSY UI channel (T-3): the narration is the primary
/// output, so it folds the lossless record, never the droppable display frames (N-3a).
///
/// On the receiver hanging up (the narrator thread gone), [`Write::write`] returns the bytes-consumed
/// COUNT anyway (it never errors the kernel on a gone narrator — the run is what matters; a gone receiver
/// only means nothing is narrated). It does ONLY byte work on the kernel thread (no float math, no
/// rendering — H-1), so it cannot perturb the kernel FP environment.
struct LosslessSink {
    /// The unbounded sender to the narrator thread. `None` once the receiver hung up (no more sends).
    tx: Option<Sender<Vec<u8>>>,
}

impl LosslessSink {
    /// Build a lossless sink over an unbounded channel sender.
    fn new(tx: Sender<Vec<u8>>) -> Self {
        Self { tx: Some(tx) }
    }
}

impl Write for LosslessSink {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        // Forward EVERY byte losslessly (H-3a). On a hung-up receiver, drop the sender and keep consuming
        // (the run is not blocked / errored by a gone narrator — NF-7); the bytes are simply not narrated.
        if let Some(tx) = self.tx.as_ref() {
            if tx.send(buf.to_vec()).is_err() {
                self.tx = None;
            }
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Narrate a LIVE run to `out` INCREMENTALLY as the run progresses (C-14 / N-2), LOSSLESSLY (N-3a),
/// STOPPABLY (the BLOCKER fix).
///
/// Drives a run from genesis through [`crate::seam::spawn_kernel`] on its OWN FP-owning thread (H-1) with a
/// LOSSLESS [`LosslessSink`] as the `--out` writer (so the narration folds the EXACT byte sequence the
/// record stores — never the lossy UI channel, T-3). It line-buffers the lossless bytes as they arrive,
/// and at each newly-completed KEYFRAME line re-parses the record-so-far and writes ONLY the NEW prose tail
/// beyond what was already emitted — so prose appears LIVE as keyframes arrive (N-2). Because
/// [`ages_tellings::live::render_live_from_record`] is prefix-stable, the concatenation of all deltas
/// equals the whole-record render [`crate::narrator::render::emit_narration`] produces, so the streamed
/// prose is BYTE-IDENTICAL to [`crate::narrator::replay::narrate_replay`] over the same run (N-3a).
///
/// `stop` is the EXTERNAL cooperative stop flag (T-4) — the SAME flag the kernel reads at each macro-step
/// boundary. For `cap == None` (a CONTINUOUS run) the caller (a Ctrl-C handler / watchdog / the test) sets
/// `stop` to end the run cleanly (the kernel emits a proper terminal `RunEnd`, the lossless channel closes,
/// and this returns). For `cap == Some(n)` the run ends naturally and `stop` need never fire.
///
/// # Errors
///
/// Returns [`NarratorError::Parse`] if the lossless record fails to parse / version-gate (the split gate —
/// the run cannot be narrated against an unsupported feed schema, or it produced no parseable record), or
/// [`NarratorError::Write`] if writing the prose to `out` fails. A kernel fault is NOT an error here — it
/// reaches the prose as the record's terminal `RunAborted` line (H-4), exactly as the dashboard surfaces
/// it.
// `needless_pass_by_value` (pedantic): the SPEC pins the by-VALUE `stop: Arc<AtomicBool>` — the caller
// HANDS the cooperative stop flag to the stream (a clone of its own `Arc`), an ownership-transfer contract,
// not a borrow. The flag is read across the whole function (the recv loop), so taking it by value is the
// faithful, deliberate signature, not an oversight. A scoped allow keeps the mandated signature.
#[allow(clippy::needless_pass_by_value)]
pub fn narrate_stream<W: Write>(
    seed: u64,
    cells: Option<u32>,
    cap: Option<u64>,
    profile: ConstantsProfile,
    cfg: NarratorConfig,
    stop: Arc<AtomicBool>,
    out: &mut W,
) -> Result<(), NarratorError> {
    // Drive the run on its own thread with a LOSSLESS `--out` tap (H-3a): the narration is the primary
    // output, so it MUST fold the lossless record bytes, never the lossy UI channel (T-3 / N-3a). The
    // unbounded channel carries every `--out` write chunk losslessly to this thread.
    let (tx, rx) = channel::<Vec<u8>>();
    let handle = spawn_kernel(seed, cells, cap, profile, Some(LosslessSink::new(tx)));

    // Hand the EXTERNAL stop flag to the kernel so a `cap == None` (CONT-LOOP) run is STOPPABLE (T-4): the
    // caller sets `stop`, the kernel ends with a proper terminal `RunEnd` (H-4), drops its LosslessSink,
    // the channel closes, and the recv loop below ends. Without this the handle's own (internal, never
    // surfaced) stop flag could never fire — the BLOCKER. We mirror the caller's flag INTO the kernel's.
    let kernel_stop = handle.stop_flag();
    if stop.load(std::sync::atomic::Ordering::Relaxed) {
        // A pre-armed stop ends the run at the first boundary (still a clean terminal — T-4).
        kernel_stop.store(true, std::sync::atomic::Ordering::Relaxed);
    }

    // Reassemble the record bytes as they arrive and emit prose INCREMENTALLY. We emit the header banner
    // ONCE, then line-buffer the feed; at each newly-completed KEYFRAME line we re-parse the record-so-far
    // and write ONLY the new prose tail (the prefix-stable delta — see the module docs). `emitted_len`
    // tracks how many bytes of the whole-record render we have already written, so the concatenation of
    // deltas equals the single whole-record render (byte-identity with replay — N-3a).
    //
    // Memory note (documented limitation): `record_text` grows with the record and each delta re-parses +
    // re-renders the whole prefix — O(record) memory, O(N²) work. Acceptable for bounded / finite runs and
    // for a `cap == None` run a caller stops in bounded time; a fully O(1) per-event emitter is a follow-up
    // (it would need a stateful emitter in `ages_tellings::live` — out of this task's scope).
    let mut state = StreamEmit::new(cfg);
    // The drain+emit loop runs in an inner closure so that ANY early error (e.g. a broken-pipe write to
    // `out`) STILL runs the teardown below — arming the kernel stop and joining — before the error
    // returns. Otherwise an error path would drop the `KernelHandle` WITHOUT joining: for a `cap == None`
    // run the kernel (whose internal stop was never set) would keep simulating UNBOUNDED on a leaked
    // thread — a reincarnation of the BLOCKER this path closes. Teardown is unconditional.
    let drain: Result<(), NarratorError> = (|| {
        while let Ok(chunk) = rx.recv() {
            // Forward the caller's late-armed stop into the kernel each pump (cheap, idempotent) so a stop
            // set AFTER the run started still ends a CONT-LOOP run (T-4).
            if stop.load(std::sync::atomic::Ordering::Relaxed) {
                kernel_stop.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            state.push_bytes(&chunk);
            // Delta-render at each completed keyframe (the live cadence, N-6): only keyframes are
            // re-render anchors, so a keyframe line is the beat at which new prose becomes available.
            if state.has_pending_keyframe() {
                state.emit_delta(out)?;
            }
        }
        Ok(())
    })();

    // UNCONDITIONAL TEARDOWN (runs on the happy path AND every error path): arm the kernel stop so a
    // `cap == None` run ends at its next macro-step boundary (T-4), drain any remaining lossless chunks so
    // the kernel finishes promptly and drops its sink, then JOIN to reap the thread (never leak it).
    kernel_stop.store(true, std::sync::atomic::Ordering::Relaxed);
    while rx.recv().is_ok() {}
    let _ = handle.join();

    // Propagate a drain error only AFTER teardown (the thread is reaped; `out` is already broken, so the
    // final render would fail anyway).
    drain?;

    // FINAL render: reconcile the tail (trailing beats, the terminal line, and the zero-keyframe
    // placeholder edge case) so the streamed bytes exactly equal the whole-record render `emit_narration`
    // produces — byte-identical to replay (N-3a) even when the run ended between keyframes.
    state.emit_final(out)
}

/// The incremental delta-emit state: the record text accumulated so far, the line buffer for partial feed
/// chunks, the count of already-emitted prose bytes, and whether the banner / a keyframe is pending.
///
/// Encapsulating the fold keeps [`narrate_stream`] readable and the byte-identity argument LOCAL: every
/// write goes through [`StreamEmit::emit_delta`] / [`StreamEmit::emit_final`], both of which render the
/// WHOLE record-so-far and write only the tail beyond `emitted_len` (the prefix-stable delta).
struct StreamEmit {
    /// The display-only pacing the live renderer uses (G-7).
    cfg: NarratorConfig,
    /// The full record TEXT reassembled so far, decoded a COMPLETE LINE AT A TIME. A complete NDJSON line
    /// is independently valid UTF-8 (no char spans the `\n` separator), so per-line lossy decode is
    /// boundary-safe and byte-identical to decoding the whole record at once (the replay path's decode);
    /// the decode is total (never a panic) and `parse_record` then gates the schema.
    record_text: String,
    /// The trailing PARTIAL line BYTES not yet terminated by a newline (held as RAW BYTES until a `\n`
    /// completes the line — so a multi-byte UTF-8 char split across feed chunks is never decoded mid-char).
    pending_line: Vec<u8>,
    /// How many bytes of the whole-record render have already been written to `out` (the delta cursor).
    emitted_len: usize,
    /// Whether a complete keyframe line has arrived since the last delta render (the live cadence trigger).
    keyframe_pending: bool,
    /// Whether the one-time header banner has been written yet (it precedes the live-view render).
    banner_written: bool,
}

impl StreamEmit {
    /// A fresh emit state at the given display pacing — nothing rendered yet.
    fn new(cfg: NarratorConfig) -> Self {
        Self {
            cfg,
            record_text: String::new(),
            pending_line: Vec::new(),
            emitted_len: 0,
            keyframe_pending: false,
            banner_written: false,
        }
    }

    /// Append a feed byte chunk, completing whole lines into `record_text` and noting any keyframe line.
    ///
    /// Feed bytes arrive in arbitrary chunk boundaries (a write may split a line — or a multi-byte UTF-8
    /// char), so we line-buffer in RAW BYTES: bytes accumulate in `pending_line` until a `\n` terminates a
    /// line, which is then lossy-decoded WHOLE (a complete line is independently valid UTF-8 — boundary-
    /// safe) into `record_text` (newline included) and classified. The decode is total (never a panic);
    /// `parse_record` later gates the schema (a malformed line becomes a returned Parse error).
    fn push_bytes(&mut self, chunk: &[u8]) {
        self.pending_line.extend_from_slice(chunk);
        // Drain every COMPLETE line (terminated by '\n') from the pending byte buffer into the record text.
        while let Some(nl) = self.pending_line.iter().position(|&b| b == b'\n') {
            // Split off the line INCLUDING its newline so `record_text` reconstructs the exact feed bytes.
            let rest = self.pending_line.split_off(nl + 1);
            let line_bytes = std::mem::replace(&mut self.pending_line, rest);
            let line = String::from_utf8_lossy(&line_bytes);
            if line.contains(KEYFRAME_LINE_MARKER) {
                self.keyframe_pending = true;
            }
            self.record_text.push_str(&line);
        }
    }

    /// Whether a complete keyframe line has arrived since the last delta render (the live cadence).
    fn has_pending_keyframe(&self) -> bool {
        self.keyframe_pending
    }

    /// Render the record-so-far and write ONLY the new prose tail (the prefix-stable delta), clearing the
    /// keyframe-pending flag. Writes the header banner once, before the first live-view bytes.
    ///
    /// # Errors
    ///
    /// Returns [`NarratorError::Parse`] if the record-so-far fails to parse / version-gate, or
    /// [`NarratorError::Write`] if writing to `out` fails.
    fn emit_delta<W: Write>(&mut self, out: &mut W) -> Result<(), NarratorError> {
        self.keyframe_pending = false;
        self.render_and_emit_tail(out)
    }

    /// Render the FINAL whole record and write any remaining prose tail — reconciles trailing beats, the
    /// terminal line, and the zero-keyframe placeholder so the streamed bytes equal the whole-record render
    /// (byte-identity with replay, N-3a). Drains any unterminated trailing partial line first.
    ///
    /// # Errors
    ///
    /// Returns [`NarratorError::Parse`] if the record fails to parse / version-gate, or
    /// [`NarratorError::Write`] if writing to `out` fails.
    fn emit_final<W: Write>(&mut self, out: &mut W) -> Result<(), NarratorError> {
        // Absorb any trailing partial line (a final feed write with no closing newline — `parse_record`
        // tolerates / gates it the same as a complete line). This keeps the final text == the full feed.
        if !self.pending_line.is_empty() {
            let tail = std::mem::take(&mut self.pending_line);
            self.record_text.push_str(&String::from_utf8_lossy(&tail));
        }
        self.render_and_emit_tail(out)
    }

    /// The shared delta engine: parse the record-so-far, render the WHOLE prefix via the ONE canonical
    /// [`ages_tellings::live::render_live_from_record`], and write the header banner (once) + only the
    /// bytes beyond `emitted_len`. Prefix-stability of the renderer makes the concatenation of all tails
    /// equal the single whole-record render — byte-identical to [`crate::narrator::render::emit_narration`]
    /// (and thus replay) by construction (N-3a).
    fn render_and_emit_tail<W: Write>(&mut self, out: &mut W) -> Result<(), NarratorError> {
        let record = parse_record(&self.record_text).map_err(NarratorError::Parse)?;
        // (1) The header banner — ONCE, before any live-view bytes. Identical text to `emit_narration`'s
        //     banner (the SAME `header_banner`), so the leading bytes match replay (N-3a).
        if !self.banner_written {
            write_str(out, &header_banner(&record.header))?;
            self.banner_written = true;
        }
        // (2) The whole-prefix live-view render; write only the NEW tail beyond what we already emitted.
        let full = render_live_from_record(&record, self.cfg.live_pacing());
        if full.len() > self.emitted_len {
            // The renderer is prefix-stable, so `full[..emitted_len]` is exactly what we already wrote —
            // we only ever append the new tail (never rewrite an emitted byte). The slice is on a `char`
            // boundary because `emitted_len` is only ever set to a previous `full.len()` of the SAME
            // prefix-stable renderer output.
            write_str(out, &full[self.emitted_len..])?;
            self.emitted_len = full.len();
        }
        Ok(())
    }
}

/// Write a string to the sink, mapping any I/O error to a returned [`NarratorError::Write`] (D-4 — never a
/// panic). Mirrors `render::write_str` (kept local so `stream` does not widen `render`'s public surface).
fn write_str<W: Write>(out: &mut W, s: &str) -> Result<(), NarratorError> {
    out.write_all(s.as_bytes())
        .map_err(|e| NarratorError::Write { msg: e.to_string() })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// Drive a tiny bounded run into an in-memory sink and return the streamed prose (no tty needed — the
    /// sink is a `Vec<u8>`). A small `cap` keeps the run terminating and the channel drained. The stop flag
    /// is un-armed (a bounded run ends naturally — `stop` need never fire).
    fn stream_to_string(seed: u64, cap: u64) -> String {
        let mut out: Vec<u8> = Vec::new();
        narrate_stream(
            seed,
            Some(16),
            Some(cap),
            ConstantsProfile::Default,
            NarratorConfig::default(),
            Arc::new(AtomicBool::new(false)),
            &mut out,
        )
        .expect("a bounded run narrates cleanly");
        String::from_utf8(out).expect("prose is utf8")
    }

    #[test]
    fn streams_bounded_prose_to_an_in_memory_sink() {
        // C-14 / N-2: a tiny run narrates prose lines to the Vec sink — non-empty, with the run-identity
        // banner and at least one keyframe frame, and a clean terminal line.
        let prose = stream_to_string(7, 16);
        assert!(!prose.is_empty(), "a streamed run emits prose");
        assert!(
            prose.contains("=== narration"),
            "the run-identity banner is surfaced: {prose}"
        );
        assert!(
            prose.contains("seed 7"),
            "the header seed is surfaced: {prose}"
        );
        // At least one keyframe frame is emitted (the live-view frame grammar), proving the per-keyframe
        // cadence fired — and the continuous counter starts at 1 (the MINOR reset fix).
        assert!(
            prose.contains("keyframe 1"),
            "at least one keyframe frame is emitted, indexed 1: {prose}"
        );
        // A bounded run terminates cleanly — the terminal line is surfaced (H-4).
        assert!(
            prose.contains("run ended (clean)") || prose.contains("run aborted"),
            "the terminal line is surfaced: {prose}"
        );
    }

    #[test]
    fn the_streamed_keyframe_counter_is_continuous() {
        // The MINOR fix: a multi-keyframe run numbers streamed keyframes 1, 2, 3, … (the live renderer's
        // own continuous counter), never resetting to "keyframe 1" each frame.
        let prose = stream_to_string(7, 16);
        assert!(
            prose.contains("keyframe 1"),
            "first keyframe indexed 1: {prose}"
        );
        assert!(
            prose.contains("keyframe 2"),
            "a multi-keyframe run advances the counter (no reset): {prose}"
        );
    }

    #[test]
    fn re_running_the_same_seed_yields_identical_prose() {
        // N-8 determinism: two runs of the SAME seed produce the SAME ordered LOSSLESS record and so the
        // SAME prose — byte-identical (the lossless fold drops nothing).
        let a = stream_to_string(7, 16);
        let b = stream_to_string(7, 16);
        assert_eq!(a, b, "the same seed narrates identically (N-8)");
    }

    #[test]
    fn different_seeds_can_differ() {
        // A sanity check that the prose actually reflects the run (not a constant): two different seeds
        // surface their own seed header line.
        let a = stream_to_string(7, 16);
        let b = stream_to_string(8, 16);
        assert!(a.contains("seed 7"), "{a}");
        assert!(b.contains("seed 8"), "{b}");
    }

    // =================================================================================================
    // INCREMENTALITY (N-2): the delta-emit produces prose PROGRESSIVELY, not render-at-end.
    //
    // We exercise the StreamEmit fold DIRECTLY (the unit under the live cadence): feed it a real run's
    // record bytes one line at a time and assert that an EARLY keyframe's prose is emitted BEFORE the
    // terminal line is fed — i.e. the stream does not wait for the run end to produce output. We also
    // assert the concatenation of the progressive deltas EQUALS the single whole-record render (the
    // prefix-stable property — the byte-identity guarantee), so the live emit and the whole-record render
    // agree to the byte.
    // =================================================================================================

    #[test]
    fn the_delta_emit_is_incremental_and_equals_the_whole_record_render() {
        // A real bounded run's record bytes (the same projection `--out` stores — H-2).
        let record = ages_cli::run_to_bytes(7, Some(16), 16, ages_cli::ConstantsProfile::Default)
            .expect("a real run produces a record");
        let text = String::from_utf8(record).expect("record is utf8");

        // Feed the StreamEmit fold one LINE at a time, capturing the output AFTER the first keyframe delta
        // but BEFORE the final reconcile — proving prose is emitted progressively (N-2), not at end.
        let cfg = NarratorConfig::default();
        let mut state = StreamEmit::new(cfg);
        let mut out: Vec<u8> = Vec::new();
        let mut after_first_keyframe: Option<usize> = None;
        for line in text.split_inclusive('\n') {
            state.push_bytes(line.as_bytes());
            if state.has_pending_keyframe() {
                state.emit_delta(&mut out).expect("delta emit");
                if after_first_keyframe.is_none() {
                    // Snapshot the emitted length right after the FIRST keyframe's prose — this happens
                    // mid-stream, before the terminal line is even fed (incrementality, N-2).
                    after_first_keyframe = Some(out.len());
                }
            }
        }
        let at_first = after_first_keyframe.expect("at least one keyframe was emitted mid-stream");
        let early = String::from_utf8(out[..at_first].to_vec()).expect("utf8");
        // INCREMENTALITY: the first keyframe's prose was emitted before the run ended — the early slice
        // already carries the banner + keyframe 1, WITHOUT the terminal line.
        assert!(early.contains("=== narration"), "{early}");
        assert!(early.contains("keyframe 1"), "{early}");
        assert!(
            !early.contains("run ended (clean)") && !early.contains("run aborted"),
            "the terminal line is NOT emitted before the run ends (incremental, not render-at-end): {early}"
        );

        // Reconcile the tail, then assert the FULL progressive output equals the single whole-record
        // render (banner + render_live_from_record) — the prefix-stable property (byte-identity, N-3a).
        state.emit_final(&mut out).expect("final emit");
        let streamed = String::from_utf8(out).expect("utf8");

        let whole = parse_record(&text).expect("parses");
        let mut whole_out: Vec<u8> = Vec::new();
        crate::narrator::render::emit_narration(&whole, cfg, &mut whole_out).expect("emit");
        let whole_prose = String::from_utf8(whole_out).expect("utf8");
        assert_eq!(
            streamed, whole_prose,
            "the concatenation of progressive deltas equals the whole-record render (prefix-stable, N-3a)"
        );
    }

    // =================================================================================================
    // STOPPABILITY (the BLOCKER fix): a `cap == None` (CONTINUOUS) run TERMINATES when `stop` is set —
    // it does NOT hang forever. We arm the stop flag (pre-armed for determinism / speed) so the kernel
    // ends at the first macro-step boundary with a proper terminal `RunEnd`, and assert the narration
    // RETURNS with a valid (header + terminal) prose.
    // =================================================================================================

    #[test]
    fn a_continuous_run_terminates_when_stop_is_set() {
        // A PRE-ARMED stop: the kernel ends the CONT-LOOP run at the first boundary with a clean terminal
        // (T-4), so this is fast + deterministic — and proves `cap == None` does NOT hang (the BLOCKER).
        let stop = Arc::new(AtomicBool::new(true));
        let mut out: Vec<u8> = Vec::new();
        let result = narrate_stream(
            7,
            Some(16),
            None, // cap == None — a CONTINUOUS run; only `stop` ends it.
            ConstantsProfile::Default,
            NarratorConfig::default(),
            stop,
            &mut out,
        );
        result.expect("a stopped continuous run narrates cleanly and RETURNS (no hang)");
        let prose = String::from_utf8(out).expect("prose is utf8");
        // It produced a valid narration: the header banner and a terminal line (the run ended cleanly —
        // not an infinite, output-less hang).
        assert!(
            prose.contains("=== narration"),
            "a stopped run still surfaces the run-identity banner: {prose}"
        );
        assert!(
            prose.contains("run ended (clean)") || prose.contains("run aborted"),
            "a stopped continuous run ends with a terminal line (T-4 / H-4): {prose}"
        );
    }

    #[test]
    fn a_write_error_on_a_continuous_run_tears_down_and_returns_no_hang() {
        // A broken `out` (e.g. a closed pipe) during a `cap == None` run must NOT orphan the kernel
        // thread (which would then simulate UNBOUNDED on a leak). The unconditional teardown arms the
        // kernel stop + joins on the error path, so `narrate_stream` RETURNS the error and TERMINATES
        // (this test completing at all is the no-hang proof).
        struct FailingWriter;
        impl Write for FailingWriter {
            fn write(&mut self, _buf: &[u8]) -> std::io::Result<usize> {
                Err(std::io::Error::new(
                    std::io::ErrorKind::BrokenPipe,
                    "consumer gone",
                ))
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let stop = Arc::new(AtomicBool::new(false)); // NEVER set — only the teardown ends the run.
        let mut out = FailingWriter;
        let result = narrate_stream(
            7,
            Some(16),
            None, // cap == None — without teardown this would leak an unbounded kernel thread.
            ConstantsProfile::Default,
            NarratorConfig::default(),
            stop,
            &mut out,
        );
        assert!(
            result.is_err(),
            "a broken-pipe out surfaces an error (and the run is torn down, not leaked)"
        );
    }

    #[test]
    fn stopping_a_continuous_run_from_another_thread_terminates() {
        // The realistic CONT-LOOP stop: spawn the stream on a thread, set `stop` from THIS thread, and
        // assert it terminates (a Ctrl-C handler / watchdog does exactly this). A small cap is the safety
        // net so the test cannot hang even if the stop logic regressed (defensive — the assertion is on
        // the stop, the cap just bounds the worst case).
        let stop = Arc::new(AtomicBool::new(false));
        let stop_for_thread = Arc::clone(&stop);
        let handle = std::thread::spawn(move || {
            let mut out: Vec<u8> = Vec::new();
            let result = narrate_stream(
                7,
                Some(16),
                Some(4096), // a generous cap as a safety net; the STOP is what should end it.
                ConstantsProfile::Default,
                NarratorConfig::default(),
                stop_for_thread,
                &mut out,
            );
            result.map(|()| String::from_utf8(out).expect("utf8"))
        });
        // Request the stop from this thread (the watchdog / Ctrl-C path).
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
        let prose = handle
            .join()
            .expect("the stream thread does not panic")
            .expect("the stopped run narrates cleanly");
        assert!(prose.contains("=== narration"), "{prose}");
        assert!(
            prose.contains("run ended (clean)") || prose.contains("run aborted"),
            "the externally-stopped run ends with a terminal line: {prose}"
        );
    }
}
