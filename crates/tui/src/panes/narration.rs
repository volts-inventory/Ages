//! `panes::narration` — the LIVE NARRATION panel: a year-prefixed prose chronicle of the run's
//! significant beats, rendered alongside the live map on the World tab (REQUIREMENTS-TUI.md §11
//! N-1/N-4/N-6/N-9a, §7 E-1/E-3, §1 G-1/G-2/D-3, §14 H-4).
//!
//! This pane is the dashboard sibling of the `--narration` stdout stream: where that mode drives the
//! verbose full-frame `ages_tellings::live::render_live_from_record` projection (a screen-wide field
//! dump), a COMPACT scrolling panel wants the STORY beats — N-1's "one line per significant event,
//! prefixed with the sim-year". So this pane reuses the EXACT machinery the [`super::log`] pane already
//! owns — the E-1 significance gate ([`super::log::is_significant_beat`]), the E-3 dedup fold
//! ([`super::log_dedup::fold_beats`]), and the VERBATIM archetype label text
//! ([`ages_tellings::labels::archetype_label_text`], N-9a) — and reskins each folded beat as a chronicle
//! line. It authors no classification of its own: the label text is read VERBATIM from the canonical
//! table (N-4 / N-9a), the prose is templated (G-2 — no LLM, no network), and the fold is a pure
//! deterministic function of the mirrored bytes (G-1 / D-3), so a re-render at a fixed canvas is
//! byte-stable.
//!
//! # The chronicle line
//!
//! Each kept beat becomes `‹macro_tick›: ‹verbatim label text›[ (×N)]` — the keyframe macro-tick is the
//! YEAR/anchor the beat fell under (the same anchor the log surfaces as `@k‹tick›`, here read as the
//! sim-year prefix N-1 asks for), the label text is verbatim, and a coalesced flood/cluster carries its
//! `(×N)` count. The terminal `RunEnd` / `RunAborted` (H-4) close the chronicle with a verbatim line, and
//! a header-only feed (no keyframe yet) shows the awaiting-first-chapter placeholder (D-4(e)) so the panel
//! is never blank/broken.
//!
//! The lines are NEWEST-LAST (the chronicle reads top-to-bottom, most-recent at the bottom) and bounded to
//! the region height keeping the newest tail (D-3); the compositor independently clips the region, so the
//! bound + [`crate::width::truncate_to_width`] are belt-and-suspenders against bleed (G-5a / L-8).
#![allow(clippy::doc_markdown)]
// D-4: no unwrap/expect/panic/todo in non-test code (mirrors the sibling panes).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use std::fmt::Write as _;

use ages_tellings::feed_read::EventView;
use ages_tellings::labels::archetype_label_text;

use crate::mirror::{MirrorEvent, MirrorState, MirrorTerminal};
use crate::panes::log::is_significant_beat;
use crate::panes::log_dedup::{fold_beats, FoldedBeat};
use crate::width::truncate_to_width;

/// Build the live narration panel lines from the `mirror`, bounded to `rows` content rows and
/// hard-truncated to `width` display columns (G-5/G-5a).
///
/// Pure over `(mirror state, rows, width)` (D-3): identical inputs yield identical lines, so a re-render
/// at a fixed canvas is byte-stable. The lines are NEWEST-LAST (the freshest chapter sits at the BOTTOM)
/// and bounded to `rows` keeping the newest tail; `rows == 0` / `width == 0` yields no lines (the region
/// is disabled / collapsed away).
#[must_use]
pub fn narration_lines(mirror: &MirrorState, rows: usize, width: usize) -> Vec<String> {
    if rows == 0 || width == 0 {
        return Vec::new();
    }

    // E-1 SELECTION: keep the significant beats (drop the star-pacemaker per-tick noise — E-2/N-6) plus
    // the keyframes (they set the dedup fold's running macro-tick — the year anchor). Same gate as the
    // log pane, so the chronicle and the log agree on WHAT is significant; only the PRESENTATION differs.
    let selected: Vec<MirrorEvent> = mirror
        .recent_events()
        .filter(|ev| match &ev.event {
            EventView::Beat { archetype_label } => is_significant_beat(*archetype_label),
            EventView::Keyframe { .. } => true,
            EventView::PromotionDeferred { .. }
            | EventView::Diagnostic { .. }
            | EventView::RunEnd
            | EventView::RunAborted { .. }
            | EventView::Unknown => false,
        })
        .cloned()
        .collect();

    // E-3 DEDUP, then render each folded beat as a chronicle line + the terminal notices LAST.
    let folded = fold_beats(&selected);
    let mut lines: Vec<String> = folded.iter().map(|b| render_chronicle(b, width)).collect();
    for notice in notice_lines(mirror) {
        lines.push(truncate_to_width(&notice, width));
    }

    bound_to_tail(lines, rows)
}

/// Render ONE folded beat as a chronicle line: `‹macro_tick›: ‹verbatim label text›[ (×N)]`, truncated to
/// `width` columns (G-5/G-5a). The macro-tick is the sim-year anchor (N-1); the label text is read VERBATIM
/// from the canonical table (N-4 / N-9a — never re-classified); a coalesced flood/cluster carries `(×N)`.
fn render_chronicle(beat: &FoldedBeat, width: usize) -> String {
    let label_text = archetype_label_text(beat.label);
    let mut line = format!("{}: {label_text}", beat.macro_tick);
    if beat.count > 1 {
        // Infallible `String` write — the `Result` is discarded (no panic — D-4).
        let _ = write!(line, " (×{})", beat.count);
    }
    truncate_to_width(&line, width)
}

/// The H-4 / D-4 terminal + robustness NOTICES the chronicle closes with, in render order (each
/// width-clipped by the caller). Empty for an ordinary live run with keyframes and no terminal beat.
///
/// * `RunAborted` → the persistent `— run aborted: ‹cause› —` line (H-4); the chronicle stops here.
/// * `RunEnd` → `— run ended —` (T-4 clean close).
/// * `Running` with NO keyframe adopted yet → the D-4(e) awaiting-first-chapter placeholder so the panel
///   is never blank.
/// * a non-zero malformed-skip count → the bounded `N corrupt lines skipped` notice (D-4(d)).
fn notice_lines(mirror: &MirrorState) -> Vec<String> {
    let mut notices = Vec::new();

    let skipped = mirror.malformed_skipped();
    if skipped > 0 {
        notices.push(format!("{skipped} corrupt lines skipped"));
    }

    match mirror.terminal() {
        MirrorTerminal::Aborted { cause } => notices.push(format!("— run aborted: {cause} —")),
        MirrorTerminal::Ended => notices.push("— run ended —".to_string()),
        MirrorTerminal::Running => {
            if mirror.keyframe_count() == 0 {
                notices.push("(awaiting the first chapter…)".to_string());
            }
        }
    }

    notices
}

/// Bound `lines` to at most `max` entries, keeping the NEWEST (drop from the FRONT — the chronicle is a
/// TAIL, D-3).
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

    /// A minimal header line whose feed_schema_version matches this build (mirrors the log.rs helper).
    fn header_line() -> String {
        let v = supported_feed_schema_version();
        format!(
            r#"{{"record":"header","header_schema_version":1,"seed":7,"n_cells":4,"planet_radius":1.0,"step_floor":1.0,"reduction_partition_count":1,"engine_order_version":1,"draw_schema_version":1,"constants_content_fp":0,"build_platform_fp":0,"feed_schema_version":{v}}}"#
        )
    }

    /// A minimal keyframe line with an empty render-state body (mirrors the log.rs helper).
    fn keyframe_line(macro_tick: u64, epoch: &str) -> String {
        format!(
            r#"{{"type":"Keyframe","macro_tick":{macro_tick},"epoch":"{epoch}","render_state":{{"global":{{"activity":0.0,"catastrophe_open":false,"tectonic_mode":"Quiescent","climate_mode":"Quiescent","dynamo_state":"Off","n_civ":0,"n_cells":0,"atmosphere":{{"atmospheric_volatile":0.0,"free_oxygen":0.0,"atmospheric_co2":0.0,"mean_pressure":0.0}},"planet_card":{{"modeled":false,"moon_count":0,"axial_obliquity_deg":0.0,"day_length":0.0,"orbital_period":0.0}}}},"map":{{"surface_temp":[],"albedo":[],"pressure":[],"sea_level":[],"continental_area":[],"radiation_dose":[],"mineral_stocks":[],"nutrient":[],"gpp":[],"population":[],"carrying_capacity":[],"influence_peak":[],"mortality":[]}},"biosphere":[],"civs":[],"standing_relations":[],"knowledge":[],"figures":[]}}}}"#
        )
    }

    fn beat_line(label: u16) -> String {
        format!(r#"{{"type":"Beat","archetype_label":{label}}}"#)
    }

    fn mirror_with(lines: &[String]) -> MirrorState {
        let mut m = MirrorState::new(&header_line()).expect("header parses");
        for l in lines {
            m.ingest_line(l);
        }
        m
    }

    #[test]
    fn beats_render_as_year_prefixed_chronicle_lines() {
        // N-1: each significant beat is one line, prefixed with the sim-year (the keyframe macro-tick),
        // with the VERBATIM label text (N-4 / N-9a).
        let m = mirror_with(&[keyframe_line(4200, "Civilizational"), beat_line(0x0D01)]);
        let out = narration_lines(&m, 10, 80);
        assert!(
            out.iter().any(|l| l.starts_with("4200: ") && l.contains("oxygenation")),
            "year-prefixed verbatim chronicle line: {out:?}"
        );
    }

    #[test]
    fn star_pacemaker_chatter_is_suppressed() {
        // E-2/N-6: the draw-derived per-tick pacemaker band never reaches the chronicle.
        let mut lines = vec![keyframe_line(1, "Civilizational")];
        for i in 0..20u16 {
            lines.push(beat_line(i)); // star pacemaker band [0,256)
        }
        lines.push(beat_line(0x0D01)); // one significant beat
        let m = mirror_with(&lines);
        let out = narration_lines(&m, 20, 80);
        assert!(out.iter().any(|l| l.contains("oxygenation")), "{out:?}");
        assert!(
            !out.iter().any(|l| l.contains("stellar pacemaker")),
            "no pacemaker chatter in the chronicle: {out:?}"
        );
    }

    #[test]
    fn a_war_flood_coalesces_with_a_count() {
        // E-3: a war flood is ONE line carrying the coalesced count.
        let mut lines = vec![keyframe_line(100, "Civilizational")];
        for _ in 0..6 {
            lines.push(beat_line(0x5104)); // war
        }
        let m = mirror_with(&lines);
        let out = narration_lines(&m, 10, 80);
        let war: Vec<&String> = out.iter().filter(|l| l.contains("war")).collect();
        assert_eq!(war.len(), 1, "war flood is one line: {out:?}");
        assert!(war[0].contains("(×6)"), "carries the count: {war:?}");
        assert!(war[0].starts_with("100: "), "year-anchored: {war:?}");
    }

    #[test]
    fn run_aborted_closes_the_chronicle_with_a_verbatim_cause() {
        // H-4: a RunAborted terminal closes the chronicle with the verbatim cause as the last line.
        let m = mirror_with(&[
            keyframe_line(1, "Civilizational"),
            beat_line(0x5101),
            r#"{"type":"RunAborted","cause":"ConservationResidual"}"#.to_string(),
        ]);
        let out = narration_lines(&m, 10, 80);
        assert!(
            out.last()
                .is_some_and(|l| l.contains("run aborted: ConservationResidual")),
            "abort line is last: {out:?}"
        );
    }

    #[test]
    fn run_ended_and_awaiting_first_chapter_placeholder() {
        let ended = mirror_with(&[
            keyframe_line(1, "Civilizational"),
            r#"{"type":"RunEnd"}"#.to_string(),
        ]);
        assert!(narration_lines(&ended, 10, 80)
            .iter()
            .any(|l| l == "— run ended —"));

        // Header-only feed (no keyframe) → the awaiting-first-chapter placeholder (D-4(e)).
        let empty = mirror_with(&[]);
        assert!(narration_lines(&empty, 10, 80)
            .iter()
            .any(|l| l.contains("awaiting the first chapter")));
    }

    #[test]
    fn lines_are_width_truncated_and_bounded_to_the_tail() {
        // Width: a wide line is ellipsis-truncated. Height: only the NEWEST `rows` survive (a TAIL).
        let mut lines = vec![keyframe_line(123_456, "Civilizational")];
        let kinds = [0x5100u16, 0x5101, 0x5102, 0x5103]; // distinct so none coalesce
        for i in 0..12u16 {
            lines.push(beat_line(kinds[(i % 4) as usize]));
        }
        let m = mirror_with(&lines);
        let narrow = narration_lines(&m, 10, 12);
        for l in &narrow {
            assert!(crate::width::str_width(l) <= 12, "line {l:?} exceeds width 12");
        }
        let bounded = narration_lines(&m, 3, 80);
        assert_eq!(bounded.len(), 3, "bounded to the tail: {bounded:?}");
    }

    #[test]
    fn zero_height_or_width_yields_no_lines() {
        let m = mirror_with(&[keyframe_line(1, "Civilizational"), beat_line(0x5101)]);
        assert!(narration_lines(&m, 0, 80).is_empty());
        assert!(narration_lines(&m, 10, 0).is_empty());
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
        assert_eq!(narration_lines(&a, 10, 80), narration_lines(&b, 10, 80));
    }
}
