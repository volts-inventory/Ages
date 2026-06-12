//! `narrator::stream` — LIVE STREAMING narration (C-14 / N-2): stream prose to stdout AS the run runs.
//!
//! [`narrate_stream`] drives a LIVE run through the kernel↔UI seam ([`crate::seam::spawn_kernel`]) and
//! STREAMS prose to an `impl Write` (stdout) as the run progresses — INSTEAD of the dashboard. It consumes
//! the seam's bounded UI channel (the lossy DISPLAY path, T-3), folding each NDJSON line into the bounded,
//! read-only [`crate::mirror::MirrorState`] (so memory stays O(capacity) — never the whole record), and
//! emits prose INCREMENTALLY at the N-* cadence by re-rendering through the ONE canonical tellings
//! renderer.
//!
//! # The streaming cadence (N-2 / N-6) + bounded memory
//!
//! The cadence keys on the FEED's own structure, never per-tick noise (N-6 — the feed already drops
//! per-tick snapshots; this narrates the events the feed emits):
//! - the leading header line opens the [`MirrorState`] (D-2) and is surfaced as a one-time banner;
//! - each KEYFRAME line, once folded, emits a fresh per-keyframe prose FRAME — re-rendered from the
//!   mirror's latest committed snapshot through [`ages_tellings::live::render_live_from_record`] over a
//!   tiny one-keyframe [`ages_tellings::feed_read::RecordView`] (the latest keyframe + the since-keyframe
//!   beats from the mirror's H-3 resync window);
//! - each BEAT line emits its development-character / archetype label VERBATIM (N-9a) via
//!   [`ages_tellings::labels::archetype_label_text`] — the SAME label-table token replay resolves, so
//!   streaming and replay agree at every beat (N-3a);
//! - the terminal `RunEnd` / `RunAborted` line emits the closing line (the abort cause read VERBATIM, H-4).
//!
//! Memory is BOUNDED: only the [`crate::mirror::MirrorState`] window is retained (its event ring is
//! `cfg.event_ring_capacity()`, the latest snapshot is a single keyframe) — the whole record is NEVER
//! accumulated. The `--out` record write is INDEPENDENT (the seam tees it on the kernel thread, H-2/H-3a);
//! this path writes ONLY prose to its own sink.
//!
//! # Determinism (N-8)
//!
//! The PROSE is a pure function of the feed bytes through the deterministic tellings renderers (no clock /
//! RNG / `HashMap` on the render path). Two runs of the SAME seed produce the SAME ordered feed lines
//! (the kernel is deterministic — H-2 byte-identity) and the SAME mirror folds, so the streamed prose is
//! byte-identical across runs of the same seed. (The DISPLAY channel is lossy under backpressure (T-3),
//! so a UI that drops lines would narrate a tail; for a deterministic narration the drain keeps up — the
//! bounded-run / test path drains fully before the channel can fill.)
//!
//! G-2: all prose is from the templated `ages_tellings` renderers — no LLM, no network on any path.
#![allow(clippy::doc_markdown)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use std::fmt::Write as _;
use std::io::Write;

use ages_cli::ConstantsProfile;
use ages_tellings::feed_read::{EventView, RecordView};
use ages_tellings::labels::archetype_label_text;
use ages_tellings::live::render_live_from_record;

use crate::mirror::{MirrorState, MirrorTerminal};
use crate::narrator::replay::NarratorError;
use crate::narrator::NarratorConfig;
use crate::seam::spawn_kernel;

/// Stream the prose narration of a LIVE run to `out` AS the run progresses (C-14 / N-2).
///
/// Drives a run from genesis through [`crate::seam::spawn_kernel`] on its OWN FP-owning thread (H-1),
/// drains the bounded UI channel line-by-line into a bounded [`MirrorState`], and emits prose
/// INCREMENTALLY at the keyframe / beat / terminal cadence (N-2 / N-6) via the ONE canonical tellings
/// renderers (N-10). Memory stays bounded (the mirror window only — never the whole record). `cap == None`
/// runs CONTINUOUSLY (the caller must arrange a stop via a signal on a separate thread); `cap == Some(n)`
/// is a bounded, terminating narration (the form a non-tty / test caller uses).
///
/// The `--out` record write is independent of this prose stream (the seam tees the record on the kernel
/// thread — H-2/H-3a); here `out` receives ONLY prose. A kernel fault is NOT an error here — it reaches the
/// prose as a terminal `RunAborted` line (H-4), exactly as the dashboard surfaces it.
///
/// # Errors
///
/// Returns [`NarratorError::Parse`] if the leading header line fails to parse / version-gate (the split
/// gate — the run cannot be narrated against an unsupported feed schema), or [`NarratorError::Write`] if
/// writing prose to `out` fails. The narration is total otherwise (D-4): a malformed interior line is
/// skipped-and-counted by the mirror, never a panic.
pub fn narrate_stream<W: Write>(
    seed: u64,
    cells: Option<u32>,
    cap: Option<u64>,
    profile: ConstantsProfile,
    cfg: NarratorConfig,
    out: &mut W,
) -> Result<(), NarratorError> {
    // Drive the run on its own thread. We narrate WATCH-ONLY (no `--out` writer here — the prose stream is
    // this path's product; a caller wanting the record uses the dashboard/run `--out` path, which the seam
    // tees independently). `Vec<u8>` names the `W: Write` type parameter; `None` means no record copy.
    let handle = spawn_kernel::<Vec<u8>>(seed, cells, cap, profile, None);

    // Fold the feed into a bounded mirror, lazily constructed from the leading header line (D-2). Until the
    // header arrives the mirror is `None`; the header banner is emitted exactly once.
    let mut mirror: Option<MirrorState> = None;
    let mut wrote_header_banner = false;
    let mut emitted_terminal = false;

    // Drain the bounded UI channel until the kernel thread closes it (run complete). `recv` blocks for the
    // next line; a closed channel (`Err`) ends the drain. This keeps memory O(capacity): one line at a
    // time, folded into the bounded mirror, then the line is dropped.
    while let Ok(line) = handle.receiver().recv() {
        if line.trim().is_empty() {
            continue;
        }
        match mirror.as_mut() {
            None => {
                // The FIRST non-blank line is the header (D-2). Build the bounded mirror from it; a schema
                // mismatch / malformed header is a returned Parse error (the split gate — D-054).
                let state = MirrorState::with_capacity(&line, cfg.event_ring_capacity())
                    .map_err(NarratorError::Parse)?;
                if !wrote_header_banner {
                    write_str(out, &header_banner(&state))?;
                    wrote_header_banner = true;
                }
                mirror = Some(state);
            }
            Some(state) => {
                // Fold the event line, then emit its incremental prose keyed on WHAT this line folded to
                // (the mirror's most-recently retained event — robust even for two same-label beats in a
                // row). A blank / malformed line folds to nothing (the mirror counts malformed lines,
                // D-4(d)); there is no prose to emit for it.
                if !state.ingest_line(&line) {
                    continue;
                }
                // Classify the just-folded event from the mirror's newest retained event (the bounded ring's
                // tail is exactly this line). Cloning the small `EventView` discriminant view avoids holding
                // a borrow of `state` across the subsequent `keyframe_prose(state, ..)` re-render.
                let just = state.recent_events().last().map(|e| e.event.clone());
                match just {
                    // A keyframe ⇒ emit its per-keyframe prose frame from the latest committed snapshot.
                    Some(EventView::Keyframe { .. }) => {
                        let frame = keyframe_prose(state, cfg);
                        write_str(out, &frame)?;
                    }
                    // A beat ⇒ emit its archetype label VERBATIM (N-9a) — the SAME label-table token replay
                    // resolves (N-3a).
                    Some(EventView::Beat { archetype_label }) => {
                        write_str(out, &beat_prose(archetype_label))?;
                    }
                    // Other recognized / forward-compat events carry no prose of their own (N-6 quiet).
                    _ => {}
                }
                // The terminal line ⇒ emit the closing prose (once).
                if state.is_terminal() && !emitted_terminal {
                    write_str(out, &terminal_prose(state.terminal()))?;
                    emitted_terminal = true;
                }
            }
        }
    }

    // The channel closed: the run is complete. If a header never arrived (a degenerate empty run), emit a
    // total placeholder so the narration is never silent (NF-7). Then join the kernel thread (we are done
    // draining, so the kernel is not blocked on a slow display — T-3/T-4) to reap it cleanly.
    if !wrote_header_banner {
        write_str(
            out,
            "=== live narration (C-14): the run produced no feed (empty) ===\n",
        )?;
    }
    // Join to reap the kernel thread; its terminal disposition (H-4) already reached the prose via the
    // mirror's terminal line, so the join result is not re-surfaced here (a clean drive is the norm).
    let _ = handle.join();
    Ok(())
}

/// The one-time C-14 header banner surfaced when the live feed's header arrives (D-2): the run identity
/// axes read VERBATIM from the mirror's header (the narrator authors no fact — N-9 / N-10).
fn header_banner(state: &MirrorState) -> String {
    let h = state.header();
    // Infallible `fmt::Write` to a `String`; `Result` discarded with `let _` (no expect/unwrap), and
    // `writeln!` avoids the `format_push_string` lint.
    let mut banner = String::new();
    let _ = writeln!(
        banner,
        "=== live narration (C-14: streaming prose as the run runs; not the dashboard) ==="
    );
    let _ = writeln!(
        banner,
        "  seed {} | n_cells {} | planet_radius {} | step_floor {}",
        h.seed, h.n_cells, h.planet_radius, h.step_floor
    );
    let _ = writeln!(
        banner,
        "  feed_schema_version {} | engine_order_version {} | draw_schema_version {}\n",
        h.feed_schema_version, h.engine_order_version, h.draw_schema_version
    );
    banner
}

/// Re-render the per-keyframe prose FRAME from the mirror's latest committed snapshot, through the ONE
/// canonical [`ages_tellings::live::render_live_from_record`] renderer (N-10).
///
/// Builds a TINY one-keyframe [`RecordView`] (the mirror's header + the latest keyframe event + the
/// since-keyframe beats from the H-3 resync window) and renders it — so the prose surfaces the latest
/// committed facts (epoch / modes / atmosphere / per-civ summary) VERBATIM (N-9). Bounded memory: only the
/// mirror's already-retained window is referenced, never the whole record.
fn keyframe_prose(state: &MirrorState, cfg: NarratorConfig) -> String {
    let prefix = state.resync_prefix();
    // Assemble the one-keyframe record: the latest keyframe (if retained) followed by its since-keyframe
    // beats. The mirror's header is cloned (a small struct) so the RecordView owns its header.
    let mut events: Vec<EventView> = Vec::new();
    if let Some(kf) = prefix.keyframe {
        events.push(kf.event.clone());
    } else if let Some(snapshot) = prefix.snapshot {
        // The keyframe event slid out of the bounded ring but its snapshot is retained — synthesize the
        // keyframe event from the retained snapshot + the verbatim epoch / macro-tick (C-17) so the prose
        // still re-renders the latest committed state (never a fabricated fact — every field is the
        // mirror's own retained copy).
        events.push(EventView::Keyframe {
            macro_tick: prefix.keyframe_macro_tick,
            epoch: prefix.keyframe_epoch.to_string(),
            render_state: snapshot.clone(),
        });
    }
    for e in &prefix.since_keyframe {
        events.push(e.event.clone());
    }
    let record = RecordView {
        header: state.header().clone(),
        events,
    };
    render_live_from_record(&record, cfg.live_pacing())
}

/// One BEAT's prose line — the development-character / archetype label surfaced VERBATIM (N-9a) via the
/// ONE canonical label table (the SAME token replay resolves, so streaming and replay agree — N-3a).
fn beat_prose(label: u16) -> String {
    format!("  beat: {}\n", archetype_label_text(label))
}

/// The closing terminal prose line (H-4) — a clean end or an abort whose cause is read VERBATIM from the
/// mirror's terminal status. A still-`Running` status emits nothing (this is only called once terminal).
fn terminal_prose(terminal: &MirrorTerminal) -> String {
    match terminal {
        MirrorTerminal::Ended => "--- the run ended (clean) ---\n".to_string(),
        MirrorTerminal::Aborted { cause } => format!("--- the run aborted: {cause} ---\n"),
        // Defensive: only called when `is_terminal()`; a Running status here would be a logic slip, so emit
        // a neutral line rather than nothing (totality — NF-7).
        MirrorTerminal::Running => "--- end of stream (partial record) ---\n".to_string(),
    }
}

/// Write a string to the sink, mapping any I/O error to a returned [`NarratorError::Write`] (D-4).
fn write_str<W: Write>(out: &mut W, s: &str) -> Result<(), NarratorError> {
    out.write_all(s.as_bytes())
        .map_err(|e| NarratorError::Write { msg: e.to_string() })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// Drive a tiny bounded run into an in-memory sink and return the streamed prose (no tty needed — the
    /// sink is a `Vec<u8>`). A small `cap` keeps the run terminating and the channel drained.
    fn stream_to_string(seed: u64, cap: u64) -> String {
        let mut out: Vec<u8> = Vec::new();
        narrate_stream(
            seed,
            Some(16),
            Some(cap),
            ConstantsProfile::Default,
            NarratorConfig::default(),
            &mut out,
        )
        .expect("a bounded run narrates cleanly");
        String::from_utf8(out).expect("prose is utf8")
    }

    #[test]
    fn streams_bounded_prose_to_an_in_memory_sink() {
        // C-14 / N-2: a tiny run streams prose lines to the Vec sink — non-empty, with the C-14 header
        // banner and at least one keyframe prose frame, and a clean terminal line.
        let prose = stream_to_string(7, 16);
        assert!(!prose.is_empty(), "a streamed run emits prose");
        assert!(
            prose.contains("live narration (C-14"),
            "the C-14 header banner is surfaced: {prose}"
        );
        assert!(
            prose.contains("seed 7"),
            "the header seed is surfaced: {prose}"
        );
        // At least one keyframe prose frame is emitted (the live-view frame banner from the tellings
        // renderer), proving the per-keyframe cadence fired.
        assert!(
            prose.contains("keyframe 1"),
            "at least one keyframe prose frame is emitted: {prose}"
        );
        // A bounded run terminates cleanly — the terminal line is surfaced (H-4).
        assert!(
            prose.contains("the run ended (clean)") || prose.contains("the run aborted"),
            "the terminal line is surfaced: {prose}"
        );
    }

    #[test]
    fn re_running_the_same_seed_yields_identical_prose() {
        // N-8 determinism: two runs of the SAME seed produce the SAME ordered feed and the SAME mirror
        // folds, so the streamed prose is byte-identical (the bounded run drains fully, so no display drop).
        let a = stream_to_string(7, 16);
        let b = stream_to_string(7, 16);
        assert_eq!(a, b, "the same seed narrates identically (N-8)");
    }

    #[test]
    fn different_seeds_can_differ() {
        // A sanity check that the prose actually reflects the run (not a constant): two different seeds
        // produce prose that surfaces their own seed header line. (The bodies may also differ; we only
        // require the header identity to track the seed, which is the load-bearing per-run fact.)
        let a = stream_to_string(7, 16);
        let b = stream_to_string(8, 16);
        assert!(a.contains("seed 7"), "{a}");
        assert!(b.contains("seed 8"), "{b}");
    }
}
