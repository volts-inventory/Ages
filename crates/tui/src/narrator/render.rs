//! `narrator::render` — the ONE SHARED prose emitter both narrator modes drive (REQUIREMENTS-TUI.md §11
//! N-2 / N-3 / N-3a / N-10, §13 R-1).
//!
//! # Why a shared emitter (the byte-identity fix — N-3a)
//!
//! The narrator has two modes (streaming C-14 / N-2 and replay C-15 / N-3) that MUST produce
//! BYTE-IDENTICAL prose for the same run (N-3a). Byte-identity cannot be ASSERTED — it has to hold BY
//! CONSTRUCTION. This module provides that construction: ONE emitter ([`emit_narration`]) that renders a
//! header banner + the per-event prose stream from a parsed [`ages_tellings::feed_read::RecordView`]
//! whose `events` are in FEED ORDER (D-2 emit order). BOTH modes parse their input into the SAME
//! `RecordView` shape and call this ONE emitter, so the two modes select the identical token at the
//! identical beat (N-3a) and the counters advance identically — byte-identity is then structural, not an
//! invariant to police.
//!
//! # The canonical narrator prose form (the §11 reading)
//!
//! The canonical narrator prose is the INCREMENTAL, EVENT-DRIVEN feed-order stream — NOT the whole-record
//! tale ([`ages_tellings::prose::render_prose`], the §13 R-1 post-run REPORT). The justification from §11:
//!
//! - N-2 streams prose LIVE during the run, event-by-event; N-1 is "one line per significant event,
//!   prefixed with the sim-year" — an INCREMENTAL feed-order cadence, not a whole-record reordering.
//! - N-3a requires streaming and replay to select the IDENTICAL token at the IDENTICAL beat in feed
//!   order; only a single feed-order pass can guarantee that across the two modes by construction.
//! - §13 R-1 explicitly SEPARATES the data/prose post-run report (`render_prose`, a whole-record tale)
//!   from the LIVE narrator. So the narrator's canonical form is the incremental feed-order pass, and the
//!   `render_prose` tale stays the separate post-run report artifact (R-1) — replay STOPS rendering it.
//!
//! The ONE incremental feed-order renderer `ages_tellings` already exposes is
//! [`ages_tellings::live::render_live_from_record`]: it walks `record.events` IN FILE ORDER, adopting each
//! keyframe as a fresh frame anchor, surfacing each beat's archetype label VERBATIM (N-9a), and noting the
//! terminal `RunEnd` / `RunAborted` — with its OWN continuous keyframe / frame counters (so streamed
//! keyframes read 1, 2, 3, … — the MINOR counter-reset fix). The narrator authors NO grammar of its own
//! (N-9 / N-10); it drives this ONE canonical renderer.
//!
//! # G-2 firewall
//!
//! All prose is produced by the templated `ages_tellings` renderers — NO LLM, NO network on any path
//! (G-2). This module is a renderer-side VIEW: it parses feed bytes and projects prose; it authors no
//! kernel fact.
//!
//! `doc_markdown` (pedantic) fires on the dense requirement-ID jargon (N-1..N-12, C-14/C-15, R-1, G-2);
//! a module-scoped allow is cleaner than backticking every token (mirrors the sibling narrator modules).
#![allow(clippy::doc_markdown)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use std::fmt::Write as _;
use std::io::Write;

use ages_tellings::feed_read::{HeaderView, RecordView};
use ages_tellings::live::render_live_from_record;

use crate::narrator::replay::NarratorError;
use crate::narrator::NarratorConfig;

/// Emit the FULL narration of a parsed record to `out` (the ONE shared emitter both modes drive).
///
/// Writes the [`header_banner`] (the C-14/C-15 run-identity banner — read VERBATIM from the header,
/// N-9 / N-10) followed by the incremental feed-order prose stream from the ONE canonical
/// [`ages_tellings::live::render_live_from_record`] renderer (N-2 / N-10). Because BOTH modes parse their
/// input into the SAME [`RecordView`] (events in feed order, D-2) and call THIS function, the streamed
/// and replayed prose are BYTE-IDENTICAL by construction (N-3a) — including the continuous keyframe /
/// frame counters the live renderer carries (the MINOR reset fix).
///
/// `cfg` supplies the DISPLAY-ONLY pacing (G-7) the live renderer's frame cadence uses; it never enters
/// the run-determining set, so the same record narrates identically under the same `cfg`.
///
/// # Errors
///
/// Returns [`NarratorError::Write`] if writing the banner or the prose to `out` fails (D-4 — never a
/// panic).
pub fn emit_narration<W: Write>(
    record: &RecordView,
    cfg: NarratorConfig,
    out: &mut W,
) -> Result<(), NarratorError> {
    // (1) The run-identity banner (C-14/C-15) — read VERBATIM from the header (the narrator authors no
    //     fact, N-9 / N-10). Identical text in both modes (same header ⇒ same banner).
    write_str(out, &header_banner(&record.header))?;
    // (2) The incremental feed-order prose stream — the ONE canonical renderer over `record.events` IN
    //     FEED ORDER (N-2 / N-10). Its own continuous keyframe / frame counters fix the streamed
    //     counter-reset (the MINOR finding); driving it from the SAME RecordView in both modes makes the
    //     prose byte-identical (N-3a).
    write_str(out, &render_live_from_record(record, cfg.live_pacing()))
}

/// The run-identity banner surfaced before the prose stream (C-14 / C-15) — every identity axis read
/// VERBATIM from the parsed header (D-2) plus the keyframe-index count (the re-render anchors). This is a
/// PURE function of the header + the keyframe count, so it is byte-identical across modes for the same
/// record (the narrator authors no fact — N-9 / N-10).
///
/// The banner is mode-NEUTRAL on purpose: the SAME header must render the SAME banner whether the run is
/// streamed (N-2) or replayed (N-3), or the two modes would diverge on the leading bytes (N-3a). The
/// stream/replay DISTINCTION is a transport detail, not part of the prose the byte-identity claim covers.
#[must_use]
pub fn header_banner(h: &HeaderView) -> String {
    // Writing to a `String` via `fmt::Write` is infallible, so each `Result` is discarded with `let _`
    // (the crate forbids `expect`/`unwrap`); `writeln!` avoids the `format_push_string` lint.
    let mut banner = String::new();
    let _ = writeln!(
        banner,
        "=== narration (templated prose from the record; no LLM, no network — G-2) ==="
    );
    let _ = writeln!(
        banner,
        "  seed {} | n_cells {} | planet_radius {} | step_floor {}",
        h.seed, h.n_cells, h.planet_radius, h.step_floor
    );
    let _ = writeln!(
        banner,
        "  feed_schema_version {} | header_schema_version {} | engine_order_version {}",
        h.feed_schema_version, h.header_schema_version, h.engine_order_version
    );
    let _ = writeln!(
        banner,
        "  draw_schema_version {} | constants_content_fp {} | build_platform_fp {} | reduction_partition_count {}\n",
        h.draw_schema_version, h.constants_content_fp, h.build_platform_fp, h.reduction_partition_count
    );
    banner
}

/// Write a string to the sink, mapping any I/O error to a returned [`NarratorError::Write`] (D-4 — never
/// a panic). Shared by both modes via [`emit_narration`].
fn write_str<W: Write>(out: &mut W, s: &str) -> Result<(), NarratorError> {
    out.write_all(s.as_bytes())
        .map_err(|e| NarratorError::Write { msg: e.to_string() })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use ages_tellings::feed_read::parse_record;

    /// A real stored record to render — written via the edge's ONE shared projection (the same record the
    /// `--out` path stores), so the emitter renders exactly what was stored.
    fn real_record_text() -> String {
        let bytes = ages_cli::run_to_bytes(
            7,
            Some(16),
            ages_cli::DEFAULT_STEPS,
            ages_cli::ConstantsProfile::Default,
        )
        .expect("a real run produces a record");
        String::from_utf8(bytes).expect("the record is valid utf8")
    }

    #[test]
    fn emit_renders_banner_then_incremental_prose() {
        // The shared emitter writes the run-identity banner, then the incremental feed-order prose stream
        // (the live-view frame grammar — NOT the whole-record `render_prose` tale).
        let text = real_record_text();
        let record = parse_record(&text).expect("a real record parses");
        let mut out: Vec<u8> = Vec::new();
        emit_narration(&record, NarratorConfig::default(), &mut out).expect("emit");
        let prose = String::from_utf8(out).expect("utf8");
        assert!(
            prose.contains("=== narration"),
            "the banner heads the prose: {prose}"
        );
        assert!(
            prose.contains("seed 7"),
            "the header seed is surfaced: {prose}"
        );
        // The incremental feed-order frame grammar (NOT the `render_prose` tale opening).
        assert!(
            prose.contains("keyframe 1"),
            "the incremental frame stream is emitted: {prose}"
        );
        assert!(
            !prose.contains("shaped a world"),
            "the narrator is the incremental stream, not the render_prose tale: {prose}"
        );
    }

    #[test]
    fn emit_is_byte_identical_for_the_same_record() {
        // Byte-identity by construction: the same record + the same cfg renders identically (N-3a / N-8).
        let text = real_record_text();
        let record = parse_record(&text).expect("parses");
        let mut a: Vec<u8> = Vec::new();
        let mut b: Vec<u8> = Vec::new();
        emit_narration(&record, NarratorConfig::default(), &mut a).expect("a");
        emit_narration(&record, NarratorConfig::default(), &mut b).expect("b");
        assert_eq!(a, b, "the same record narrates byte-identically");
    }

    #[test]
    fn the_keyframe_counter_is_continuous_across_the_stream() {
        // The MINOR fix: streamed keyframes read 1, 2, 3, … (the live renderer's own continuous counter),
        // never resetting to "keyframe 1" each frame. A real multi-keyframe run surfaces a 2nd keyframe.
        let text = real_record_text();
        let record = parse_record(&text).expect("parses");
        let mut out: Vec<u8> = Vec::new();
        emit_narration(&record, NarratorConfig::default(), &mut out).expect("emit");
        let prose = String::from_utf8(out).expect("utf8");
        assert!(
            prose.contains("keyframe 1"),
            "first keyframe indexed 1: {prose}"
        );
        assert!(
            prose.contains("keyframe 2"),
            "a multi-keyframe run advances the counter (no reset): {prose}"
        );
    }
}
