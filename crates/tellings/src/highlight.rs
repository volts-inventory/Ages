//! Highlight-reel telling (M6/P4, Wave 3 — P4-PROSE owns this file per the BACKLOG record, even
//! though the stub doc mentions P4-HISTORY-MAPS).
//!
//! This module owns the highlight reel: it collapses the event stream to the MOST SIGNIFICANT
//! timestamped beats — founding / collapse / contact / war-peace / tech-unlock / science-lifecycle /
//! speciation-extinction / figures (REQUIREMENTS L2677-2688) — into a deterministic, timestamped reel.
//! It reads the [`crate::feed_read`] view only and authors no new kernel facts (NF-1 byte-identical).
//!
//! # What the reel renders
//!
//! [`render_highlights`] walks the record and emits, in FILE ORDER:
//!   - one timestamped line per development-character BEAT, labeled VERBATIM via
//!     [`crate::labels::archetype_label_text`] (an unrecognized label still prints, raw id surfaced);
//!   - for each committed keyframe, the COLLAPSE memorials of any collapsed civ — each rendered with
//!     its severity / survivor-fraction / final-population + the ranked dominant-pressure vector
//!     VERBATIM from [`crate::feed_read::CollapseScalarView`], naming the dominant pressure
//!     (`pressures[0]`) per REQUIREMENTS L2677-2680;
//!   - the notable FIGURES of the final keyframe (their promoted-at timestamp + role / prominence).
//!
//! # Significance ORDERING (deterministic, documented)
//!
//! The reel is grouped by a FIXED significance-band order, and WITHIN a band by event FILE ORDER
//! (the macro-tick / emit-order tiebreak the feed already carries — REQUIREMENTS L2699). The band
//! order, highest first, is: COLLAPSE memorials (the gravest moments), then the development-character
//! BEATS, then the FIGURES. The collapse memorials are themselves sub-ranked by a FIXED
//! severity-band key (`extinction > severe > major > minor > none`), file order breaking ties. This
//! ordering is a PURE function of record content — NO clock, NO `HashMap` iteration, NO RNG
//! (AC-P4-01): the same record always produces the same reel, byte-identical.
#![allow(clippy::doc_markdown)]

use std::fmt::Write as _;

use crate::feed_read::{
    CivRenderView, CollapseScalarView, EventView, FigureView, RecordView, RenderStateView,
};
use crate::labels::{archetype_label_text_in, TechLineage};

// =====================================================================================================
// The FIXED severity-band ranking — a pure fn of the stored severity tag string.
//
// Lower rank == graver == sorted earlier. An unrecognized severity tag sorts LAST among collapses but
// is STILL rendered verbatim (we never drop a memorial we cannot rank). This is the documented stable
// sort key (with file order as the tiebreak) — no HashMap, no clock (AC-P4-01).
// =====================================================================================================

/// The collapse-severity rank: the FIXED band order `extinction < severe < major < minor` (graver
/// first). An unrecognized tag ranks last (`u8::MAX`) but is still rendered. A pure fn of the tag.
#[must_use]
fn severity_rank(severity: &str) -> u8 {
    match severity {
        "extinction" => 0,
        "severe" => 1,
        "major" => 2,
        "minor" => 3,
        _ => u8::MAX,
    }
}

/// `true` iff this collapse-scalar describes a civ that ACTUALLY collapsed (severity is not "none").
/// A "none"-severity civ contributes no memorial to the reel.
#[must_use]
fn did_collapse(c: &CollapseScalarView) -> bool {
    c.severity != "none"
}

// =====================================================================================================
// The public entry point.
// =====================================================================================================

/// Render the highlight reel of a record: the most significant timestamped beats, in the documented
/// significance order (collapse memorials, then development-character beats, then figures). Pure /
/// total / no-panic (NF-7); byte-identical for the same record (AC-P4-01) — the ordering is a pure fn
/// of record content (a stable severity-band key + file order, never a clock / `HashMap` / RNG).
///
/// An EMPTY record renders a single honest "no significant moments" line rather than nothing.
#[must_use]
pub fn render_highlights(record: &RecordView) -> String {
    render_highlights_in(record, TechLineage::Terran)
}

/// [`render_highlights`] under a [`TechLineage`] era vocabulary (`ages render --lineage <tag>`).
/// [`TechLineage::Terran`] is byte-identical to the un-themed reel; any other lineage differs only in the
/// world-era beat strings (a display vocabulary, never a re-classification).
#[must_use]
pub fn render_highlights_in(record: &RecordView, lineage: TechLineage) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "Highlight reel (seed {}):", record.header.seed);

    let mut any = false;
    any |= collapse_section(record, &mut out);
    any |= beats_section(record, &mut out, lineage);
    any |= figures_section(record, &mut out);

    if !any {
        let _ = writeln!(out, "  (no significant moments recorded)");
    }
    out
}

/// The final committed render-state — the last keyframe in file order. `None` if no keyframe exists.
fn final_render_state(record: &RecordView) -> Option<&RenderStateView> {
    record.keyframes().into_iter().rev().find_map(|e| match e {
        EventView::Keyframe { render_state, .. } => Some(render_state),
        _ => None,
    })
}

/// The COLLAPSE section — every collapsed civ in the final keyframe, sub-ranked by the FIXED severity
/// band (graver first) with original civ index as the stable tiebreak. Returns `true` if any line was
/// emitted. The memorial names the dominant pressure (`pressures[0]`) verbatim (REQUIREMENTS L2677).
fn collapse_section(record: &RecordView, out: &mut String) -> bool {
    let Some(rs) = final_render_state(record) else {
        return false;
    };

    // Collect (original index, civ) for every civ that ACTUALLY collapsed, then sort by the FIXED
    // severity-band key with the original index as a stable tiebreak (a deterministic stable sort —
    // no HashMap, no clock). The macro-tick of the final keyframe stamps each memorial.
    let mut collapsed: Vec<(usize, &CivRenderView)> = rs
        .civs
        .iter()
        .enumerate()
        .filter(|(_, civ)| did_collapse(&civ.collapse))
        .collect();
    collapsed.sort_by_key(|(idx, civ)| (severity_rank(&civ.collapse.severity), *idx));

    if collapsed.is_empty() {
        return false;
    }

    let stamp = final_keyframe_tick(record);
    let _ = writeln!(out, "  Collapses (gravest first):");
    for (idx, civ) in collapsed {
        collapse_memorial_line(stamp, idx, civ, out);
    }
    true
}

/// One collapse memorial line — the severity / survivor-fraction / final-population + the ranked
/// dominant-pressure VECTOR rendered VERBATIM, naming the dominant pressure (`pressures[0]`).
fn collapse_memorial_line(stamp: u64, idx: usize, civ: &CivRenderView, out: &mut String) {
    let c = &civ.collapse;
    let dominant = c.pressures.first().map_or("(unnamed)", String::as_str);
    let vector = if c.pressures.is_empty() {
        "(none ranked)".to_string()
    } else {
        c.pressures.join(" > ")
    };
    let _ = writeln!(
        out,
        "    [tick {stamp}] civ {idx} collapse — severity={}, survivor_fraction={}, final_population={}; dominant pressure: {}; ranked pressures: {}",
        c.severity, c.survivor_fraction, c.final_population, dominant, vector
    );
}

/// The development-character BEATS section — one timestamped line per beat IN FILE ORDER, labeled
/// VERBATIM. The timestamp is the beat's ordinal position in the event stream (the feed's emit order,
/// REQUIREMENTS L2699 — file order is the sim-time order). Returns `true` if any beat was emitted.
fn beats_section(record: &RecordView, out: &mut String, lineage: TechLineage) -> bool {
    let mut emitted = false;
    for (ordinal, event) in record.events.iter().enumerate() {
        if let EventView::Beat { archetype_label } = event {
            if !emitted {
                let _ = writeln!(out, "  Beats (in sim-time order):");
                emitted = true;
            }
            let _ = writeln!(
                out,
                "    [event {ordinal}] {}",
                archetype_label_text_in(lineage, *archetype_label)
            );
        }
    }
    emitted
}

/// The FIGURES section — the notable cast of the final keyframe (Live figures with their promoted-at
/// timestamp + role / prominence; Retired figures by record ref). Returns `true` if any was emitted.
fn figures_section(record: &RecordView, out: &mut String) -> bool {
    let Some(rs) = final_render_state(record) else {
        return false;
    };
    if rs.figures.is_empty() {
        return false;
    }
    let _ = writeln!(out, "  Notable figures:");
    for figure in &rs.figures {
        figure_line(figure, out);
    }
    true
}

/// One figure line (in the cast's FILE ORDER — the edge already emits only filled slots in a stable
/// order). A Live figure carries its promoted-at timestamp + role / prominence VERBATIM; a Retired
/// figure carries its record ref; an Unknown (forward-compat) kind is told honestly.
fn figure_line(figure: &FigureView, out: &mut String) {
    match figure {
        FigureView::Live {
            civ,
            content_key,
            promoted_at,
            role,
            prominence,
        } => {
            let _ = writeln!(
                out,
                "    [tick {promoted_at}] civ {civ}: {} the {role} ({prominence})",
                crate::fmt::figure_name(*content_key)
            );
        }
        FigureView::Retired { record_ref } => {
            let _ = writeln!(out, "    retired figure (record ref {record_ref})");
        }
        FigureView::Unknown => {
            let _ = writeln!(out, "    (figure of an unrecognized kind)");
        }
    }
}

/// The macro-tick of the final keyframe (the stamp for its collapse memorials). `0` if no keyframe.
fn final_keyframe_tick(record: &RecordView) -> u64 {
    record
        .keyframes()
        .into_iter()
        .rev()
        .find_map(|e| match e {
            EventView::Keyframe { macro_tick, .. } => Some(*macro_tick),
            _ => None,
        })
        .unwrap_or(0)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::feed_read::{
        AtmosphereRenderView, BeliefDescriptorView, CivStateView, GlobalRenderView, HeaderView,
        PerCellMapRenderView, PlanetCardView,
    };

    // ----- Fixture builders ----------------------------------------------------------------------

    fn header(seed: u64) -> HeaderView {
        HeaderView {
            record: "header".to_string(),
            header_schema_version: 1,
            seed,
            n_cells: 16,
            planet_radius: 6_371_000.0,
            step_floor: 1.0,
            reduction_partition_count: 1,
            engine_order_version: 1,
            draw_schema_version: 1,
            constants_content_fp: 123,
            build_platform_fp: 456,
            feed_schema_version: 5,
        }
    }

    fn global() -> GlobalRenderView {
        GlobalRenderView {
            activity: 0.0,
            catastrophe_open: false,
            tectonic_mode: "mobile".to_string(),
            climate_mode: "temperate".to_string(),
            dynamo_state: "on".to_string(),
            n_civ: 0,
            n_cells: 0,
            atmosphere: AtmosphereRenderView {
                atmospheric_volatile: 0.0,
                free_oxygen: 0.0,
                atmospheric_co2: 0.0,
                mean_pressure: 0.0,
            },
            hydrosphere: 0.0,
            world_era: "civilized".to_string(),
            planet_card: PlanetCardView {
                modeled: true,
                moon_count: 0,
                axial_obliquity_deg: 0.0,
                day_length: 24.0,
                orbital_period: 365.0,
            },
        }
    }

    fn empty_map() -> PerCellMapRenderView {
        PerCellMapRenderView {
            surface_temp: vec![],
            albedo: vec![],
            pressure: vec![],
            sea_level: vec![],
            continental_area: vec![],
            radiation_dose: vec![],
            mineral_stocks: vec![],
            nutrient: vec![],
            gpp: vec![],
            population: vec![],
            carrying_capacity: vec![],
            influence_peak: vec![],
            influence_owner: vec![],
            mortality: vec![],
        }
    }

    fn civ(severity: &str, pressures: Vec<&str>, founding: u32) -> CivRenderView {
        CivRenderView {
            state: CivStateView {
                institutions: "developed".to_string(),
                cohesion: "nascent".to_string(),
                complexity: "complex".to_string(),
                influence_level: 2,
                phase: "mature".to_string(),
                surplus_reserve: "surplus".to_string(),
                life_expectancy: "high".to_string(),
                founding_tick: founding,
            },
            collapse: CollapseScalarView {
                severity: severity.to_string(),
                survivor_fraction: "few".to_string(),
                final_population: "low".to_string(),
                pressures: pressures.into_iter().map(str::to_string).collect(),
            },
            belief: BeliefDescriptorView {
                worldview: vec![1],
                dogmatism: "high".to_string(),
                cultural_distance: "low".to_string(),
                religion: 0,
            },
            dogmatism_accumulator: 0,
            capability: vec![0],
            claimed_cell_count: 1,
            tool_count: 0,
            population: 1.0,
        }
    }

    fn render_state(civs: Vec<CivRenderView>, figures: Vec<FigureView>) -> RenderStateView {
        RenderStateView {
            global: global(),
            map: empty_map(),
            biosphere: vec![],
            civs,
            standing_relations: vec![],
            knowledge: vec![],
            figures,
        }
    }

    fn keyframe(tick: u64, rs: RenderStateView) -> EventView {
        EventView::Keyframe {
            macro_tick: tick,
            epoch: "civilizational".to_string(),
            render_state: rs,
        }
    }

    fn record_with(events: Vec<EventView>) -> RecordView {
        RecordView {
            header: header(7),
            events,
        }
    }

    // ----- AC-P4-01: byte-identity / determinism -------------------------------------------------

    #[test]
    fn same_record_yields_byte_identical_highlights() {
        let rec = record_with(vec![
            keyframe(
                50,
                render_state(
                    vec![
                        civ("severe", vec!["famine"], 10),
                        civ("extinction", vec!["impact"], 20),
                    ],
                    vec![],
                ),
            ),
            EventView::Beat {
                archetype_label: 0x5101,
            },
        ]);
        assert_eq!(
            render_highlights(&rec),
            render_highlights(&rec),
            "same record must render byte-identical highlights (AC-P4-01)"
        );
    }

    // ----- The collapse memorial: severity/survivor/final-pop/ranked-pressure VERBATIM -----------

    #[test]
    fn collapse_memorial_renders_full_scalar_vector_verbatim() {
        let rec = record_with(vec![keyframe(
            99,
            render_state(
                vec![civ("severe", vec!["social_fracture", "famine"], 10)],
                vec![],
            ),
        )]);
        let reel = render_highlights(&rec);
        assert!(reel.contains("[tick 99]"), "timestamped: {reel}");
        assert!(
            reel.contains("severity=severe"),
            "severity verbatim: {reel}"
        );
        assert!(reel.contains("survivor_fraction=few"), "{reel}");
        assert!(reel.contains("final_population=low"), "{reel}");
        // The dominant pressure (pressures[0]) is named.
        assert!(
            reel.contains("dominant pressure: social_fracture"),
            "memorial names pressures[0]: {reel}"
        );
        // The FULL ranked pressure vector is rendered verbatim, in order.
        assert!(
            reel.contains("ranked pressures: social_fracture > famine"),
            "ranked vector verbatim in order: {reel}"
        );
    }

    // ----- The DOCUMENTED ordering: gravest severity first, file order as tiebreak ----------------

    #[test]
    fn collapses_are_ranked_gravest_first_then_file_order() {
        // Two collapses in file order [severe(idx0), extinction(idx1)] must be REORDERED to
        // [extinction, severe] by the fixed severity-band key (extinction is graver).
        let rec = record_with(vec![keyframe(
            50,
            render_state(
                vec![
                    civ("severe", vec!["a"], 10),     // idx 0
                    civ("extinction", vec!["b"], 20), // idx 1 — graver, must sort first
                ],
                vec![],
            ),
        )]);
        let reel = render_highlights(&rec);
        let ext = reel.find("civ 1 collapse").expect("extinction line");
        let sev = reel.find("civ 0 collapse").expect("severe line");
        assert!(
            ext < sev,
            "the graver (extinction, civ 1) must appear before the milder (severe, civ 0): {reel}"
        );
    }

    #[test]
    fn equal_severity_keeps_file_order_as_tiebreak() {
        // Two equally-severe collapses keep their original index order (the stable tiebreak).
        let rec = record_with(vec![keyframe(
            50,
            render_state(
                vec![civ("major", vec!["a"], 10), civ("major", vec!["b"], 20)],
                vec![],
            ),
        )]);
        let reel = render_highlights(&rec);
        let first = reel.find("civ 0 collapse").expect("civ 0");
        let second = reel.find("civ 1 collapse").expect("civ 1");
        assert!(first < second, "equal severity keeps file order: {reel}");
    }

    #[test]
    fn severity_rank_is_the_fixed_band_order() {
        // Pin the documented band order directly (the load-bearing ranking logic). EXACT values pin
        // each arm — deleting the "minor" arm (:54) would fall it through to u8::MAX, which an ordering-
        // only assertion (minor < MAX) would NOT catch, so assert the exact rank.
        assert_eq!(severity_rank("extinction"), 0);
        assert_eq!(severity_rank("severe"), 1);
        assert_eq!(severity_rank("major"), 2);
        assert_eq!(severity_rank("minor"), 3); // arm "minor" — exact, kills the delete-arm mutant
        assert!(severity_rank("extinction") < severity_rank("severe"));
        assert!(severity_rank("severe") < severity_rank("major"));
        assert!(severity_rank("major") < severity_rank("minor"));
        // "minor" must outrank (be graver than) an unrecognized tag — proves it is NOT u8::MAX.
        assert!(severity_rank("minor") < severity_rank("???"));
        // An unrecognized tag ranks LAST but is still a value (never panics).
        assert_eq!(severity_rank("???"), u8::MAX);
        // "none" never collapses → never enters the reel.
        assert!(!did_collapse(&CollapseScalarView {
            severity: "none".to_string(),
            survivor_fraction: "all".to_string(),
            final_population: "high".to_string(),
            pressures: vec![],
        }));
    }

    #[test]
    fn unrecognized_severity_is_still_rendered_verbatim() {
        // A collapse with a severity tag we cannot rank still appears (we never drop a memorial).
        let rec = record_with(vec![keyframe(
            10,
            render_state(vec![civ("cataclysmic", vec!["x"], 10)], vec![]),
        )]);
        let reel = render_highlights(&rec);
        assert!(
            reel.contains("severity=cataclysmic"),
            "an unrankable severity is still rendered verbatim: {reel}"
        );
    }

    // ----- VERBATIM beats incl. an unrecognized label --------------------------------------------

    #[test]
    fn beats_render_verbatim_including_unrecognized_label() {
        let rec = record_with(vec![
            EventView::Beat {
                archetype_label: 0x5101,
            }, // civilization: collapse
            EventView::Beat {
                archetype_label: 0xABCD,
            }, // unrecognized
        ]);
        let reel = render_highlights(&rec);
        assert!(reel.contains("civilization: collapse"), "{reel}");
        // The unrecognized label still prints verbatim with the raw id.
        assert!(
            reel.contains("0xABCD"),
            "unrecognized beat prints verbatim: {reel}"
        );
        // The section HEADER is printed exactly once before the beat lines. The `if !emitted` guard
        // (:155) prints it on the FIRST beat; deleting the `!` (so `if emitted`) never sets emitted=true
        // and the header NEVER prints. Assert the header is present.
        assert!(
            reel.contains("Beats (in sim-time order):"),
            "the beats header must be printed (kills the delete-! guard): {reel}"
        );
        // Each beat is timestamped by its event ordinal.
        assert!(
            reel.contains("[event 0]") && reel.contains("[event 1]"),
            "{reel}"
        );
    }

    /// The `any |= section(..)` accumulator (:82/83/84) ORs whether ANY section emitted. Flipping a
    /// `|=` to `&=` ANDs instead, so a record that triggers ONLY ONE section would have `any` reset to
    /// false and WRONGLY print the "no significant moments" fallback. Drive EACH section in isolation
    /// and assert the fallback is ABSENT — this makes the OR-vs-AND decision load-bearing per line.
    #[test]
    fn single_section_records_do_not_print_the_no_moments_fallback() {
        // Collapse-only (section :82): a keyframe with one collapsed civ, no beats, no figures.
        let collapse_only = record_with(vec![keyframe(
            50,
            render_state(vec![civ("severe", vec!["famine"], 10)], vec![]),
        )]);
        let r1 = render_highlights(&collapse_only);
        assert!(r1.contains("civ 0 collapse"), "{r1}");
        assert!(
            !r1.contains("(no significant moments recorded)"),
            "collapse-only must set `any` (kills the :82 |= -> &= mutant): {r1}"
        );

        // Beats-only (section :83): no keyframe, just a beat. collapse=false, beats=true, figures=false.
        let beats_only = record_with(vec![EventView::Beat {
            archetype_label: 0x5101,
        }]);
        let r2 = render_highlights(&beats_only);
        assert!(r2.contains("civilization: collapse"), "{r2}");
        assert!(
            !r2.contains("(no significant moments recorded)"),
            "beats-only must set `any` (kills the :83 |= -> &= mutant): {r2}"
        );

        // Figures-only (section :84): a keyframe with no collapses and no beats, just one figure.
        let figures_only = record_with(vec![keyframe(
            50,
            render_state(vec![], vec![FigureView::Retired { record_ref: 5 }]),
        )]);
        let r3 = render_highlights(&figures_only);
        assert!(r3.contains("retired figure (record ref 5)"), "{r3}");
        assert!(
            !r3.contains("(no significant moments recorded)"),
            "figures-only must set `any` (kills the :84 |= -> &= mutant): {r3}"
        );
    }

    // ----- Figures -------------------------------------------------------------------------------

    #[test]
    fn figures_render_with_timestamp_and_role() {
        let rec = record_with(vec![keyframe(
            50,
            render_state(
                vec![],
                vec![
                    FigureView::Live {
                        civ: 0,
                        content_key: 99,
                        promoted_at: 12,
                        role: "prophet".to_string(),
                        prominence: "epochal".to_string(),
                    },
                    FigureView::Retired { record_ref: 77 },
                ],
            ),
        )]);
        let reel = render_highlights(&rec);
        assert!(
            reel.contains(&format!(
                "[tick 12] civ 0: {} the prophet (epochal)",
                crate::fmt::figure_name(99)
            )),
            "live figure verbatim: {reel}"
        );
        assert!(reel.contains("retired figure (record ref 77)"), "{reel}");
    }

    // ----- Graceful degradation ------------------------------------------------------------------

    #[test]
    fn empty_record_renders_honest_placeholder() {
        let rec = record_with(vec![]);
        let reel = render_highlights(&rec);
        assert!(reel.contains("Highlight reel (seed 7)"), "{reel}");
        assert!(reel.contains("(no significant moments recorded)"), "{reel}");
        assert_eq!(reel, render_highlights(&rec), "determinism on empty record");
    }

    #[test]
    fn none_severity_civ_contributes_no_collapse_line() {
        let rec = record_with(vec![keyframe(
            50,
            render_state(vec![civ("none", vec![], 10)], vec![]),
        )]);
        let reel = render_highlights(&rec);
        assert!(
            !reel.contains("collapse —"),
            "a non-collapsed civ has no memorial: {reel}"
        );
        assert!(reel.contains("(no significant moments recorded)"), "{reel}");
    }

    // ----- A real generated record renders + is deterministic ------------------------------------

    #[test]
    fn a_real_record_renders_and_is_deterministic() {
        let bytes = ages_cli::run_to_bytes(
            7,
            Some(16),
            ages_cli::DEFAULT_STEPS,
            ages_cli::ConstantsProfile::Default,
        )
        .expect("run");
        let text = String::from_utf8(bytes).expect("utf8");
        let rec = crate::feed_read::parse_record(&text).expect("parse");
        let a = render_highlights(&rec);
        let b = render_highlights(&rec);
        assert_eq!(a, b, "a real record renders byte-identically (AC-P4-01)");
        assert!(a.contains("Highlight reel (seed 7)"), "{a}");
    }
}
