//! `panes::log` — the SCROLLING EVENT LOG region's lines (REQUIREMENTS-TUI.md §7 E-1/E-1a/E-2/E-3/E-4,
//! §11 N-6, §1 D-4, §14 H-4; C-8 `--viewport-log-lines`; G-5/G-5a width discipline).
//!
//! This pane turns the mirror's recent BEATS into the `Vec<String>` the compositor blits into the
//! scrolling-log region ([`crate::compositor::FrameContent::log`]). It is a READ-ONLY, deterministic
//! VIEW (G-1 / D-3 / G-7): it folds the mirror's retained bytes and produces lines; it NEVER feeds
//! anything back into the run.
//!
//! # The pipeline (E-1 → E-3 → render → bound)
//!
//! 1. **E-1 SELECTION + E-2/N-6 SUPPRESSION.** Only SIGNIFICANT beats reach the log: civ
//!    development/collapse/succession/promotion, war/peace, knowledge-trade (contact), relation
//!    confirmed/overturned, stance changes, oxygenation, climate/tectonic tips, abiogenesis, belief,
//!    technology rungs, LIP emplacements. Per-tick chatter (ticks, snapshots, territory churn,
//!    recognition firings — E-2/N-6) NEVER reaches the log: it is not a typed beat at all, and the
//!    observable-but-UNNAMED star-pacemaker beats (a per-step draw-derived band) are dropped here as
//!    noise via [`is_significant_beat`].
//! 2. **E-3 DEDUP.** The selected beats are folded through [`super::log_dedup::fold_beats`]: a war flood
//!    coalesces to one counted line, relation confirmations are first-only, same-tick contacts merge,
//!    and a stance change logs only on a band crossing.
//! 3. **RENDER.** Each [`super::log_dedup::FoldedBeat`] becomes one line: a keyframe-anchor prefix
//!    (`@k‹tick›`), the VERBATIM label text (`ages_tellings::labels::archetype_label_text` — N-9a, never
//!    re-classified), and a `×N` suffix for a coalesced flood/cluster. Each line is hard-truncated to
//!    the region width (G-5/G-5a, [`crate::width::truncate_to_width`]).
//! 4. **D-4 / H-4 NOTICES.** The end-of-stream / partial-record / run-aborted banners surface in the log
//!    per D-4(d) / H-4: a `RunAborted` mirror terminal prints the persistent "run aborted: ‹cause›"
//!    line; a truncated stream with NO terminal beat prints the "end of stream (partial record)" floor;
//!    a clean `RunEnd` prints "run ended"; a header-only feed prints the D-4(e) "empty record" notice;
//!    a non-zero malformed-skip count prints the bounded "N corrupt lines skipped" notice. These are
//!    appended LAST (newest-last) so they sit at the bottom of the log.
//! 5. **BOUND.** The line vector is bounded to the log height ([`max_lines`]) keeping the NEWEST lines
//!    (the log is a TAIL — D-3), matching the C-8 `--viewport-log-lines` budget.
//!
//! The compositor independently clips the region vertically + horizontally, so this pane's bound +
//! truncation are belt-and-suspenders against bleed (G-5a / L-8); producing already-bounded lines keeps
//! the work proportional to the visible region, not the whole event history.
#![allow(clippy::doc_markdown)]
// D-4: no unwrap/expect/panic/todo in non-test code. Set at the module head (the orchestrator adds the
// `pub mod` declaration — L137 wave pattern).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use std::fmt::Write as _;

use ages_tellings::feed_read::EventView;
use ages_tellings::labels::archetype_label_text;

use crate::mirror::{MirrorEvent, MirrorState, MirrorTerminal};
use crate::panes::log_dedup::{fold_beats, FoldedBeat};
use crate::width::truncate_to_width;

/// The star-pacemaker beat band base — draw-derived labels in `[0, 256)` (star.rs `BEAT_LABELS = 256`).
/// These are OBSERVABLE-BUT-UNNAMED per-step pacemaker beats; the log treats them as per-tick noise and
/// SUPPRESSES them (E-2 / N-6), so they never flood the significant-beat stream.
const STAR_PACEMAKER_BASE: u16 = 0x0000;
/// The star-pacemaker band width (star.rs `BEAT_LABELS`).
const STAR_PACEMAKER_WIDTH: u16 = 256;

/// Is this beat archetype label a SIGNIFICANT beat the event log should surface (E-1), or per-tick /
/// unnamed noise to suppress (E-2 / N-6)?
///
/// The log surfaces the NAMED semantic beats — civilizations, knowledge, geology/oxygenation, climate,
/// interior, belief, life, technology. It SUPPRESSES the draw-derived star-pacemaker band (a per-step
/// observable-but-unnamed pacemaker, not a story beat) so a continuous run's pacemaker firing does not
/// flood the log. An UNKNOWN/future label (outside every known band) is treated as significant so a
/// newer sim's new beat KIND still surfaces (forward-compat, D-4(a)); the verbatim-unknown text carries
/// its raw id.
///
/// This is the E-1 SELECTION gate: per-tick chatter (ticks, snapshots, territory churn, recognition
/// firings — N-6) is not a typed beat and never reaches here, and the one observable-but-noisy beat band
/// (star pacemaker) is dropped here.
#[must_use]
pub fn is_significant_beat(label: u16) -> bool {
    // The star-pacemaker band is the per-step noise the log suppresses (E-2 / N-6). Everything else —
    // every NAMED beat AND any unknown/future label — is significant (E-1 + D-4(a) forward-compat).
    let lo = u32::from(STAR_PACEMAKER_BASE);
    let hi = lo + u32::from(STAR_PACEMAKER_WIDTH);
    let v = u32::from(label);
    !(v >= lo && v < hi)
}

/// Build the scrolling-log lines from the `mirror`, bounded to `log_lines` content rows (the C-8
/// `--viewport-log-lines` budget) and hard-truncated to `width` display columns (G-5/G-5a).
///
/// Pure over `(mirror state, log_lines, width)` (D-3): identical inputs yield identical lines, so a
/// re-render at a fixed canvas is byte-stable. The lines are NEWEST-LAST (the most recent beats + the
/// terminal notices sit at the BOTTOM), and the vector is bounded to `log_lines` keeping the newest tail
/// (the log is a TAIL of the event history — D-3); `log_lines == 0` yields no lines (the log region is
/// disabled). The width truncation drops a straddling width-2 glyph whole and appends `…` (L-8).
#[must_use]
pub fn log_lines(mirror: &MirrorState, log_lines: usize, width: usize) -> Vec<String> {
    if log_lines == 0 || width == 0 {
        return Vec::new();
    }

    // E-1 SELECTION: keep only the significant beats (drop the star-pacemaker noise — E-2/N-6). We fold
    // over the RETAINED events (keyframes pass through so the dedup fold can read the running tick; only
    // BEAT events are filtered by significance). Collect into an owned Vec so the dedup fold reads a
    // contiguous slice in feed order.
    let selected: Vec<MirrorEvent> = mirror
        .recent_events()
        .filter(|ev| match &ev.event {
            EventView::Beat { archetype_label } => is_significant_beat(*archetype_label),
            // Keep keyframes (they set the dedup fold's running macro-tick); drop the rest here — the
            // D-4 notices are surfaced separately below, not from the per-event stream.
            EventView::Keyframe { .. } => true,
            EventView::PromotionDeferred { .. }
            | EventView::Diagnostic { .. }
            | EventView::RunEnd
            | EventView::RunAborted { .. }
            | EventView::Unknown => false,
        })
        .cloned()
        .collect();

    // E-3 DEDUP: coalesce the selected beats into folded lines.
    let folded = fold_beats(&selected);

    // RENDER each folded beat to a line, then append the D-4 / H-4 notices LAST (newest-last).
    let mut lines: Vec<String> = folded.iter().map(|b| render_folded(b, width)).collect();
    for notice in notice_lines(mirror) {
        lines.push(truncate_to_width(&notice, width));
    }

    // BOUND to the log height, keeping the NEWEST tail (drop from the FRONT — D-3).
    bound_to_tail(lines, max_lines(log_lines))
}

/// The maximum number of log lines to retain — the C-8 `--viewport-log-lines` content budget. A thin
/// pass-through today; named so the bound has ONE source of truth the pane and its tests share.
#[must_use]
pub const fn max_lines(log_lines: usize) -> usize {
    log_lines
}

/// Render ONE folded beat to a single log line: `@k‹tick› ‹verbatim label text›[ ×N]`, hard-truncated
/// to `width` columns (G-5/G-5a). The label text is read VERBATIM from the canonical table (N-9a — never
/// re-classified); a coalesced flood/cluster (`count > 1`) gets a `×N` suffix so the count is visible.
fn render_folded(beat: &FoldedBeat, width: usize) -> String {
    let label_text = archetype_label_text(beat.label);
    let mut line = format!("@k{} {label_text}", beat.macro_tick);
    if beat.count > 1 {
        // `write!` append without a trailing newline (the compositor lays lines out by row). Writing to
        // a `String` is infallible, so the `Result` is deliberately discarded (no panic — D-4).
        let _ = write!(line, " ×{}", beat.count);
    }
    truncate_to_width(&line, width)
}

/// The D-4 / H-4 terminal + robustness NOTICES the log surfaces, in render order (each is width-clipped
/// by the caller). Empty for an ordinary live run with no terminal beat AND a fully-parsed stream.
///
/// * `RunAborted` → the PERSISTENT "run aborted: ‹cause›" line (H-4 — the consumer also exits non-zero,
///   keyed on the same terminal elsewhere; this is the log surface of it).
/// * `RunEnd` → "run ended" (T-4 clean close).
/// * `Running` (no terminal beat) but the feed had keyframes/beats → no terminal line (the run is live);
///   the "end of stream (partial record)" FLOOR (D-4(d) / H-4 panic-unwind fallback) is a REPLAY/EOF
///   affordance the orchestrator adds when the input stream ENDS without a terminal beat — the pane
///   exposes [`partial_record_notice`] for that path so the orchestrator need not re-template it.
/// * a header-only feed (no keyframe yet) → the D-4(e) "empty record" notice.
/// * a non-zero malformed-skip count → the bounded "N corrupt lines skipped" notice (D-4(d)).
fn notice_lines(mirror: &MirrorState) -> Vec<String> {
    let mut notices = Vec::new();

    // D-4(d): bounded corrupt-line notice (independent of the terminal status).
    let skipped = mirror.malformed_skipped();
    if skipped > 0 {
        notices.push(format!("{skipped} corrupt lines skipped"));
    }

    match mirror.terminal() {
        MirrorTerminal::Aborted { cause } => {
            notices.push(format!("run aborted: {cause}"));
        }
        MirrorTerminal::Ended => {
            notices.push("run ended".to_string());
        }
        MirrorTerminal::Running => {
            // No terminal beat: a live run shows no terminal line. A header-only feed (no keyframe
            // adopted) shows the D-4(e) "empty record" notice so the log is never blank/broken.
            if mirror.keyframe_count() == 0 {
                notices.push("empty record".to_string());
            }
        }
    }

    notices
}

/// The D-4(d) / H-4 "end of stream (partial record)" FLOOR notice line. The orchestrator appends this to
/// the log (via the [`crate::compositor::FrameContent::log`] field) when an input stream ENDS WITHOUT a
/// terminal beat (a truncated record, or the H-4 panic-unwind fallback) — exposed here so the templating
/// lives with the other log notices, not duplicated at the call site.
#[must_use]
pub fn partial_record_notice() -> String {
    "end of stream (partial record)".to_string()
}

/// Bound `lines` to at most `max` entries, keeping the NEWEST (the log is a TAIL — drop from the FRONT,
/// so the most recent beats + terminal notices remain — D-3).
fn bound_to_tail(mut lines: Vec<String>, max: usize) -> Vec<String> {
    if lines.len() > max {
        let drop = lines.len() - max;
        lines.drain(0..drop);
    }
    lines
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use ages_tellings::feed_read::supported_feed_schema_version;

    /// A minimal header line whose feed_schema_version matches this build (mirrors the mirror.rs test
    /// helper — every identity axis present, D-2).
    fn header_line() -> String {
        let v = supported_feed_schema_version();
        format!(
            r#"{{"record":"header","header_schema_version":1,"seed":7,"n_cells":4,"planet_radius":1.0,"step_floor":1.0,"reduction_partition_count":1,"engine_order_version":1,"draw_schema_version":1,"constants_content_fp":0,"build_platform_fp":0,"feed_schema_version":{v}}}"#
        )
    }

    /// A minimal keyframe line with an empty render-state body (mirrors mirror.rs's helper).
    fn keyframe_line(macro_tick: u64, epoch: &str) -> String {
        format!(
            r#"{{"type":"Keyframe","macro_tick":{macro_tick},"epoch":"{epoch}","render_state":{{"global":{{"activity":0.0,"catastrophe_open":false,"tectonic_mode":"Quiescent","climate_mode":"Quiescent","dynamo_state":"Off","n_civ":0,"n_cells":0,"atmosphere":{{"atmospheric_volatile":0.0,"free_oxygen":0.0,"atmospheric_co2":0.0,"mean_pressure":0.0}},"planet_card":{{"modeled":false,"moon_count":0,"axial_obliquity_deg":0.0,"day_length":0.0,"orbital_period":0.0}}}},"map":{{"surface_temp":[],"albedo":[],"pressure":[],"sea_level":[],"continental_area":[],"radiation_dose":[],"mineral_stocks":[],"nutrient":[],"gpp":[],"population":[],"carrying_capacity":[],"influence_peak":[],"mortality":[]}},"biosphere":[],"civs":[],"standing_relations":[],"knowledge":[],"figures":[]}}}}"#
        )
    }

    fn beat_line(label: u16) -> String {
        format!(r#"{{"type":"Beat","archetype_label":{label}}}"#)
    }

    /// Build a mirror, ingest the given event lines in order, return it.
    fn mirror_with(lines: &[String]) -> MirrorState {
        let mut m = MirrorState::new(&header_line()).expect("header parses");
        for l in lines {
            m.ingest_line(l);
        }
        m
    }

    #[test]
    fn per_tick_star_pacemaker_chatter_is_suppressed() {
        // E-2/N-6: a flood of star-pacemaker beats (draw-derived [0,256)) NEVER reaches the log, while a
        // significant beat (oxygenation) does.
        assert!(!is_significant_beat(0x0000));
        assert!(!is_significant_beat(0x00FF));
        assert!(is_significant_beat(0x0D01)); // oxygenation
        let mut lines = Vec::new();
        for i in 0..20u16 {
            lines.push(beat_line(i)); // star pacemaker band
        }
        lines.push(beat_line(0x0D01)); // one significant beat
        let m = mirror_with(&lines);
        let out = log_lines(&m, 10, 80);
        // Only the one significant beat survives (plus no terminal notice — the run is still live AND has
        // a keyframe? no keyframe here → "empty record" notice is appended).
        assert!(
            out.iter().any(|l| l.contains("oxygenation")),
            "the significant beat surfaces: {out:?}"
        );
        assert!(
            !out.iter().any(|l| l.contains("stellar pacemaker")),
            "no star-pacemaker chatter in the log: {out:?}"
        );
    }

    #[test]
    fn war_flood_coalesces_to_one_line_in_the_rendered_log() {
        let mut lines = vec![keyframe_line(100, "Civilizational")];
        for _ in 0..6 {
            lines.push(beat_line(0x5104)); // war flood
        }
        let m = mirror_with(&lines);
        let out = log_lines(&m, 10, 80);
        let war_lines: Vec<&String> = out.iter().filter(|l| l.contains("war")).collect();
        assert_eq!(war_lines.len(), 1, "war flood is one line: {out:?}");
        assert!(
            war_lines[0].contains("×6"),
            "carries the count: {war_lines:?}"
        );
        // E-1 year/anchor prefix from the keyframe macro-tick.
        assert!(
            war_lines[0].contains("@k100"),
            "anchor prefix: {war_lines:?}"
        );
    }

    #[test]
    fn relation_confirmations_are_first_only() {
        let lines = vec![
            keyframe_line(1, "Civilizational"),
            beat_line(0x0701),
            beat_line(0x0701),
            beat_line(0x0701),
        ];
        let m = mirror_with(&lines);
        let out = log_lines(&m, 10, 80);
        let conf: Vec<&String> = out.iter().filter(|l| l.contains("confirmed")).collect();
        assert_eq!(conf.len(), 1, "first-only confirmation: {out:?}");
    }

    #[test]
    fn same_tick_contacts_merge_and_a_new_tick_splits() {
        // Two knowledge-trade beats under keyframe tick 1 (merge), then a NEW keyframe (tick 2) and two
        // more (a fresh merged line) → TWO contact lines.
        let lines = vec![
            keyframe_line(1, "Civilizational"),
            beat_line(0x5105),
            beat_line(0x5105),
            keyframe_line(2, "Civilizational"),
            beat_line(0x5105),
            beat_line(0x5105),
        ];
        let m = mirror_with(&lines);
        let out = log_lines(&m, 10, 80);
        let contact: Vec<&String> = out
            .iter()
            .filter(|l| l.contains("knowledge-trade"))
            .collect();
        assert_eq!(contact.len(), 2, "two ticks → two merged lines: {out:?}");
        assert!(
            contact.iter().all(|l| l.contains("×2")),
            "each merged ×2: {contact:?}"
        );
    }

    #[test]
    fn intra_band_stance_wobble_does_not_log_but_a_crossing_does() {
        let lines = vec![
            keyframe_line(1, "Civilizational"),
            beat_line(0x5106), // warm — logs
            beat_line(0x5106), // same band — wobble, suppressed
            beat_line(0x5107), // cool — crossing, logs
        ];
        let m = mirror_with(&lines);
        let out = log_lines(&m, 10, 80);
        let warm = out.iter().filter(|l| l.contains("warm to peace")).count();
        let cool = out
            .iter()
            .filter(|l| l.contains("cool to hostility"))
            .count();
        assert_eq!(warm, 1, "one warm crossing: {out:?}");
        assert_eq!(cool, 1, "one cool crossing: {out:?}");
    }

    #[test]
    fn run_aborted_surfaces_a_persistent_banner_in_the_log() {
        // H-4: a RunAborted terminal surfaces "run aborted: ‹cause›" in the log (newest-last).
        let lines = vec![
            keyframe_line(1, "Civilizational"),
            beat_line(0x5101),
            r#"{"type":"RunAborted","cause":"ConservationResidual"}"#.to_string(),
        ];
        let m = mirror_with(&lines);
        let out = log_lines(&m, 10, 80);
        assert!(
            out.last()
                .is_some_and(|l| l.contains("run aborted: ConservationResidual")),
            "abort banner is the last (newest) line: {out:?}"
        );
    }

    #[test]
    fn run_ended_and_empty_record_notices_surface() {
        let ended = mirror_with(&[
            keyframe_line(1, "Civilizational"),
            r#"{"type":"RunEnd"}"#.to_string(),
        ]);
        assert!(log_lines(&ended, 10, 80).iter().any(|l| l == "run ended"));

        // Header-only feed → D-4(e) "empty record" notice (no keyframe adopted).
        let empty = mirror_with(&[]);
        assert!(log_lines(&empty, 10, 80)
            .iter()
            .any(|l| l == "empty record"));
    }

    #[test]
    fn corrupt_line_notice_surfaces() {
        // D-4(d): a skipped malformed line surfaces the bounded "N corrupt lines skipped" notice.
        let m = mirror_with(&[
            keyframe_line(1, "Civilizational"),
            "{not valid json".to_string(),
            beat_line(0x5101),
        ]);
        let out = log_lines(&m, 10, 80);
        assert!(
            out.iter().any(|l| l == "1 corrupt lines skipped"),
            "corrupt-line notice: {out:?}"
        );
    }

    #[test]
    fn partial_record_notice_is_the_floor_template() {
        assert_eq!(partial_record_notice(), "end of stream (partial record)");
    }

    #[test]
    fn lines_are_width_truncated() {
        let lines = vec![keyframe_line(123_456, "Civilizational"), beat_line(0x5101)];
        let m = mirror_with(&lines);
        let out = log_lines(&m, 10, 12);
        for l in &out {
            assert!(
                crate::width::str_width(l) <= 12,
                "line {l:?} exceeds width 12"
            );
        }
        // The collapse line was wider than 12 cols → ellipsis-truncated.
        assert!(out.iter().any(|l| l.ends_with('…')), "truncated: {out:?}");
    }

    #[test]
    fn lines_are_bounded_to_the_log_height_keeping_the_newest() {
        // Twelve distinct significant beats but a 3-line log → only the NEWEST 3 survive (a TAIL).
        let mut lines = vec![keyframe_line(1, "Civilizational")];
        // Use distinct collapse/development/promotion/succession beats so none coalesce.
        let kinds = [0x5100u16, 0x5101, 0x5102, 0x5103];
        for i in 0..12u16 {
            lines.push(beat_line(kinds[(i % 4) as usize]));
        }
        let m = mirror_with(&lines);
        let out = log_lines(&m, 3, 80);
        assert_eq!(out.len(), 3, "bounded to the log height: {out:?}");
    }

    #[test]
    fn zero_height_or_zero_width_yields_no_lines() {
        let m = mirror_with(&[keyframe_line(1, "Civilizational"), beat_line(0x5101)]);
        assert!(log_lines(&m, 0, 80).is_empty());
        assert!(log_lines(&m, 10, 0).is_empty());
    }

    #[test]
    fn output_is_deterministic_for_identical_mirror() {
        let lines = vec![
            keyframe_line(7, "Civilizational"),
            beat_line(0x5104),
            beat_line(0x5104),
            beat_line(0x5106),
            beat_line(0x0701),
        ];
        let a = mirror_with(&lines);
        let b = mirror_with(&lines);
        assert_eq!(log_lines(&a, 10, 80), log_lines(&b, 10, 80));
    }
}
