//! Template-and-grammar prose telling (M6/P4, Wave 3 — P4-PROSE).
//!
//! This module owns the prose telling produced by a FIXED template-and-grammar system over the
//! [`crate::feed_read`] view — there is NO LLM (AC-P4-03, structural): the prose is assembled from a
//! CLOSED set of templates + grammar rules, fully deterministic (NF-1 byte-identical per build).
//!
//! # The telling: planet, then species, then civilizations as a tale (REQUIREMENTS L2587)
//!
//! [`render_prose`] reads the record as a tale, in three fixed movements.
//!
//! PLANET — opened from the header (seed / cell count / radius) and the LAST committed keyframe's
//! global facts (epoch, tectonic / climate / dynamo modes, atmosphere) — with the planet-card framing
//! reported HONESTLY (if `planet_card.modeled` is false the prose SAYS so, D-056 — it never fabricates
//! a day-length / obliquity it does not hold).
//!
//! SPECIES / biosphere — the aggregate producer + heterotroph census of the final keyframe.
//!
//! CIVILIZATIONS — one paragraph per civ, surfacing its committed bands (institutions / cohesion /
//! complexity / phase / surplus-reserve / life-expectancy) VERBATIM as their stored tag strings, its
//! founding tick, claimed-cell / tool counts, belief (dogmatism), and — if it collapsed — its collapse
//! memorial (severity / survivor-fraction / final-population + the dominant pressure, `pressures[0]`).
//!
//! The closing coda surfaces the development-character / archetype BEATS that punctuate the run,
//! VERBATIM via [`crate::labels::archetype_label_text`].
//!
//! # Determinism (AC-P4-01): grammar selection is a PURE FUNCTION of record content
//!
//! Phrasing VARIANTS are chosen by indexing a FIXED phrase table with a record-derived `usize`
//! (`% table.len()`) — NEVER by hashing into a `HashMap`, by iteration order, by a clock, or by an
//! RNG. The selector ([`variant_index`]) is a pure fn of a stable record scalar (the header seed,
//! the civ's founding tick, etc.), so the SAME record always selects the SAME phrasing and the prose
//! is byte-identical across runs. There is no `serde_json::Value`/`Map` here (the read path already
//! deserialized into typed views), so there is no key-order hazard either.
#![allow(clippy::doc_markdown)]

use std::fmt::Write as _;

use crate::feed_read::{CivRenderView, EventView, GlobalRenderView, RecordView, RenderStateView};
use crate::fmt::fmt_f64;
use crate::history::war_episodes;
use crate::labels::{
    archetype_label_text_in, cause_text, civ_beat_sentence, classify_tech_road, TechLineage,
    CIV_COLLAPSE,
};

// =====================================================================================================
// Grammar: the CLOSED phrase tables + the PURE record-derived selector.
//
// Every variant set is a fixed `&[&str]` indexed by `variant_index(key, table_len)`. The KEY is always
// a stable record scalar; the index is `key % len`. No HashMap, no clock, no RNG (AC-P4-01).
// =====================================================================================================

/// Pick a variant index into a table of `len` entries from a record-derived `key` — a PURE function
/// (`key % len`). The ONLY source of phrasing variation, so determinism is structural: the same `key`
/// (a stable record scalar) always selects the same variant. Guards `len == 0` (returns 0; an empty
/// table is never indexed).
#[must_use]
fn variant_index(key: u64, len: usize) -> usize {
    let modulus = u64::try_from(len).unwrap_or(0);
    if modulus == 0 {
        return 0;
    }
    // `key % modulus < modulus <= usize::MAX`, so the result always fits a `usize` (the `try_from`
    // can never fail here; a 0 fallback is a total, never-taken guard).
    usize::try_from(key % modulus).unwrap_or(0)
}

/// Opening clauses for the planet movement (selected by the header seed).
const PLANET_OPENINGS: [&str; 3] = [
    "In the long reckoning of a single world,",
    "Across the deep time of one planet,",
    "Through the unhurried ages of a world,",
];

/// Connective clauses introducing the species movement (selected by the keyframe count).
const SPECIES_OPENINGS: [&str; 3] = [
    "Upon this stage life took its hold.",
    "Onto this world life pressed its claim.",
    "Here the biosphere found its footing.",
];

/// Connective clauses introducing the civilizations movement (selected by the civ count).
const CIV_OPENINGS: [&str; 3] = [
    "And from the living world, peoples arose.",
    "From the biosphere, civilizations took shape.",
    "Out of the species came its peoples.",
];

/// Per-civ rise clauses (selected by the civ's founding tick).
const CIV_RISE_PHRASES: [&str; 3] = [
    "rose into history",
    "took its place among the ages",
    "made its mark upon the world",
];

// =====================================================================================================
// The public entry point.
// =====================================================================================================

/// Render the full prose telling of a record as a tale: the planet, then the species, then the
/// civilizations (REQUIREMENTS L2583-2588). Pure / total / no-panic (NF-7); byte-identical for the
/// same record (AC-P4-01) — every phrasing choice is a pure fn of record content.
///
/// An EMPTY / zero-civ / zero-keyframe record is handled gracefully: the planet movement still opens
/// from the header, and absent biosphere / civilizations are reported honestly rather than fabricated.
#[must_use]
pub fn render_prose(record: &RecordView) -> String {
    render_prose_in(record, TechLineage::Terran)
}

/// [`render_prose`] under a [`TechLineage`] era vocabulary (`ages render --lineage <tag>`).
/// [`TechLineage::Terran`] is byte-identical to the un-themed telling; any other lineage differs only in
/// the world-era beat strings of the coda (a display vocabulary, never a re-classification).
#[must_use]
pub fn render_prose_in(record: &RecordView, lineage: TechLineage) -> String {
    let mut out = String::new();

    planet_movement(record, &mut out);
    species_movement(record, &mut out);
    civilizations_movement(record, &mut out);
    wars_paragraph(record, &mut out);
    beats_coda(record, &mut out, lineage);

    out
}

/// The final committed render-state — the last keyframe in file order (the most-developed snapshot).
/// `None` for a record with no keyframes (a record that never anchored a re-render frame).
fn final_render_state(record: &RecordView) -> Option<&RenderStateView> {
    record.keyframes().into_iter().rev().find_map(|e| match e {
        EventView::Keyframe { render_state, .. } => Some(render_state),
        _ => None,
    })
}

/// The committed epoch tag string of the final keyframe (read VERBATIM), if any.
fn final_epoch(record: &RecordView) -> Option<&str> {
    record.keyframes().into_iter().rev().find_map(|e| match e {
        EventView::Keyframe { epoch, .. } => Some(epoch.as_str()),
        _ => None,
    })
}

/// Movement 1 — the planet.
fn planet_movement(record: &RecordView, out: &mut String) {
    let h = &record.header;
    let opening = PLANET_OPENINGS[variant_index(h.seed, PLANET_OPENINGS.len())];
    let _ = writeln!(out, "{opening}");
    let _ = writeln!(
        out,
        "Seed {} shaped a world of {} cells and radius {}.",
        h.seed, h.n_cells, h.planet_radius
    );

    match final_epoch(record) {
        Some(epoch) => {
            let _ = writeln!(out, "Its committed age is {epoch}.");
        }
        None => {
            let _ = writeln!(
                out,
                "No committed keyframe anchors this record, so its age cannot be told."
            );
        }
    }

    if let Some(rs) = final_render_state(record) {
        planet_globals(&rs.global, out);
    }
    out.push('\n');
}

/// The global / planet-card facts of the final keyframe — modes VERBATIM, planet-card reported HONESTLY.
fn planet_globals(g: &GlobalRenderView, out: &mut String) {
    let _ = writeln!(
        out,
        "Its tectonics ran {}, its climate {}, its dynamo {}.",
        g.tectonic_mode, g.climate_mode, g.dynamo_state
    );
    let _ = writeln!(
        out,
        "The air carried free oxygen {} and carbon dioxide {}.",
        g.atmosphere.free_oxygen, g.atmosphere.atmospheric_co2
    );
    // D-056/D-062 (feed v3): the planet-card framing scalars are now MODELED — tell them with their
    // committed values (read VERBATIM). A genesis `modeled == false` still SAYS so honestly, never
    // fabricating a scalar the record does not hold.
    let pc = &g.planet_card;
    if pc.modeled {
        let _ = writeln!(
            out,
            "Its sky held {} moon(s); the world tilted {} degrees on its axis, turned once every {} hours, and circled its star every {} days.",
            pc.moon_count,
            fmt_f64(pc.axial_obliquity_deg),
            fmt_f64(pc.day_length),
            fmt_f64(pc.orbital_period)
        );
    } else {
        let _ = writeln!(
            out,
            "Its planet-card framing scalars (day length, obliquity, moons) are not modeled and so are not told."
        );
    }
}

// The planet-card scalar formatter is now the shared `crate::fmt::fmt_f64`
// (M7-TELLINGS-FMT-CONSOLIDATE) — imported at the top; identical NaN/inf + string-`-0.0` normalization.

/// Movement 2 — the species / biosphere.
fn species_movement(record: &RecordView, out: &mut String) {
    let kf_count = record.keyframes().len() as u64;
    let opening = SPECIES_OPENINGS[variant_index(kf_count, SPECIES_OPENINGS.len())];

    match final_render_state(record) {
        Some(rs) if !rs.biosphere.is_empty() => {
            let _ = writeln!(out, "{opening}");
            let cells = rs.biosphere.len();
            let producer: f64 = rs.biosphere.iter().map(|c| c.producer_biomass).sum();
            let heterotroph: f64 = rs.biosphere.iter().map(|c| c.heterotroph_biomass).sum();
            let _ = writeln!(
                out,
                "Across {cells} cells the producers held biomass {producer} and the heterotrophs {heterotroph}."
            );
        }
        _ => {
            let _ = writeln!(
                out,
                "No biosphere census is recorded — this world's life, if any, is not told here."
            );
        }
    }
    out.push('\n');
}

/// Movement 3 — the civilizations, one paragraph per civ.
fn civilizations_movement(record: &RecordView, out: &mut String) {
    let civs: &[CivRenderView] = match final_render_state(record) {
        Some(rs) => &rs.civs,
        None => &[],
    };

    if civs.is_empty() {
        let _ = writeln!(
            out,
            "No civilization is recorded — this world's history ends with its biosphere."
        );
        out.push('\n');
        return;
    }

    let opening = CIV_OPENINGS[variant_index(civs.len() as u64, CIV_OPENINGS.len())];
    let _ = writeln!(out, "{opening}");
    for (idx, civ) in civs.iter().enumerate() {
        civ_paragraph(record, idx, civ, out);
    }
    out.push('\n');
}

/// One civilization's paragraph — its bands VERBATIM, its founding, counts, belief, and (if it
/// collapsed) its collapse memorial naming the dominant pressure.
fn civ_paragraph(record: &RecordView, idx: usize, civ: &CivRenderView, out: &mut String) {
    let rise =
        CIV_RISE_PHRASES[variant_index(u64::from(civ.state.founding_tick), CIV_RISE_PHRASES.len())];
    let founding = founding_text(civ.state.founding_tick);
    let _ = writeln!(out, "Civilization {idx} {rise}, {founding}.");
    // Committed bands rendered VERBATIM as their stored tag strings.
    let _ = writeln!(
        out,
        "Its institutions were {}, its cohesion {}, its complexity {}; it lived in a {} phase, with {} reserves and {} life expectancy.",
        civ.state.institutions,
        civ.state.cohesion,
        civ.state.complexity,
        civ.state.phase,
        civ.state.surplus_reserve,
        civ.state.life_expectancy
    );
    let _ = writeln!(
        out,
        "It claimed {} cells and wielded {} tools; its dogmatism ran {} at a cultural distance of {}.",
        civ.claimed_cell_count, civ.tool_count, civ.belief.dogmatism, civ.belief.cultural_distance
    );
    // The ROAD it walked — classified from its committed capability bits (labels.rs
    // `classify_tech_road`); silent when no distinct road is readable yet (honest scope).
    if let Some(road) = classify_tech_road(&civ.capability) {
        let _ = writeln!(out, "Its knowledge walked {}.", road.road());
    }
    if let Some(parent) = civ.parent {
        let _ = writeln!(out, "It broke away from civilization {parent}.");
    }
    if !civ.at_war_with.is_empty() {
        let foes: Vec<String> = civ
            .at_war_with
            .iter()
            .map(|c| format!("civilization {c}"))
            .collect();
        let _ = writeln!(
            out,
            "At the last reckoning it was at war with {}.",
            foes.join(" and ")
        );
    }
    collapse_memorial(civ, out);
    if let Some(reason) = collapse_reason(record, idx) {
        let _ = writeln!(out, "The chronicle records its fall as {reason}.");
    }
}

/// The named reason on this civ's LAST collapse beat, if it carries one.
fn collapse_reason(record: &RecordView, idx: usize) -> Option<&'static str> {
    let civ = u16::try_from(idx).ok()?;
    record.events.iter().rev().find_map(|e| match e {
        EventView::Beat {
            archetype_label: CIV_COLLAPSE,
            subject_civ,
            cause,
            ..
        } if *subject_civ == civ => cause_text(*cause),
        _ => None,
    })
}

/// The wars, one sentence per war, grouped by civ pair (concurrent wars stay distinct).
fn wars_paragraph(record: &RecordView, out: &mut String) {
    let wars = war_episodes(record);
    if wars.is_empty() {
        return;
    }
    for w in &wars {
        let began = match w.declared {
            Some((by, tick)) => {
                format!("civilization {by} declared war at tick {tick}")
            }
            None => "the war was already under way".to_string(),
        };
        let battles = w.battles_won[0] + w.battles_won[1];
        let ended = match w.peace {
            Some(tick) => format!("peace came at tick {tick}"),
            None => "no peace was recorded".to_string(),
        };
        let _ = writeln!(
            out,
            "Between civilizations {} and {}, {began}; {battles} battle(s) were fought and {ended}.",
            w.a, w.b
        );
    }
    out.push('\n');
}

/// The founding clause — a not-yet-founded slot (`founding_tick == u32::MAX`) is told honestly.
fn founding_text(founding_tick: u32) -> String {
    if founding_tick == u32::MAX {
        "though its founding is not recorded".to_string()
    } else {
        format!("founded at tick {founding_tick}")
    }
}

/// The collapse memorial (REQUIREMENTS L2677-2680): render the collapse-scalar bands VERBATIM and name
/// the DOMINANT pressure (`pressures[0]`). A civ whose severity is "none" (or whose pressure vector is
/// empty) gets no memorial — it did not collapse.
fn collapse_memorial(civ: &CivRenderView, out: &mut String) {
    let c = &civ.collapse;
    if c.severity == "none" {
        return;
    }
    let dominant = c
        .pressures
        .first()
        .map_or("an unnamed pressure", String::as_str);
    let _ = writeln!(
        out,
        "It fell with severity {}: a survivor fraction of {} and a final population of {}, the dominant pressure being {}.",
        c.severity, c.survivor_fraction, c.final_population, dominant
    );
}

/// The closing coda — the development-character beats that punctuated the run, surfaced VERBATIM via
/// the label table (REQUIREMENTS L2694). A record with no beats gets no coda line.
fn beats_coda(record: &RecordView, out: &mut String, lineage: TechLineage) {
    let beats = record.beats();
    if beats.is_empty() {
        return;
    }
    let _ = writeln!(out, "Through it all, these moments marked the age:");
    for beat in beats {
        if let EventView::Beat {
            archetype_label,
            subject_civ,
            cause,
            object_civ,
            ..
        } = beat
        {
            let label = archetype_label_text_in(lineage, *archetype_label);
            match civ_beat_sentence(*archetype_label, *subject_civ, *object_civ, *cause) {
                Some(sentence) => {
                    let _ = writeln!(out, "  - {label}: {sentence}");
                }
                None => {
                    let _ = writeln!(out, "  - {label}");
                }
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::feed_read::{
        AtmosphereRenderView, BeliefDescriptorView, CellBiosphereRenderView, CivStateView,
        CollapseScalarView, GlobalRenderView, HeaderView, KnowledgeSummaryRenderView,
        PerCellMapRenderView, PlanetCardView, RenderStateView,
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

    fn empty_global() -> GlobalRenderView {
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
                free_oxygen: 0.21,
                atmospheric_co2: 0.04,
                mean_pressure: 1.0,
            },
            hydrosphere: 0.0,
            world_era: "civilized".to_string(),
            planet_card: PlanetCardView {
                modeled: true,
                moon_count: 2,
                axial_obliquity_deg: 23.5,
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
            nomads: vec![],
        }
    }

    fn collapsed_civ() -> CivRenderView {
        CivRenderView {
            state: CivStateView {
                institutions: "developed".to_string(),
                cohesion: "nascent".to_string(),
                complexity: "complex".to_string(),
                influence_level: 2,
                phase: "mature".to_string(),
                surplus_reserve: "surplus".to_string(),
                life_expectancy: "high".to_string(),
                founding_tick: 12,
            },
            collapse: CollapseScalarView {
                severity: "severe".to_string(),
                survivor_fraction: "few".to_string(),
                final_population: "low".to_string(),
                pressures: vec!["social_fracture".to_string(), "famine".to_string()],
            },
            belief: BeliefDescriptorView {
                worldview: vec![1, 2, 3],
                dogmatism: "high".to_string(),
                cultural_distance: "low".to_string(),
                religion: 7,
            },
            dogmatism_accumulator: 5,
            capability: vec![255, 0],
            claimed_cell_count: 4,
            tool_count: 8,
            population: 1234.5,
            cohesion: 0.0,
            parent: None,
            at_war_with: vec![],
        }
    }

    fn surviving_civ() -> CivRenderView {
        let mut c = collapsed_civ();
        c.collapse = CollapseScalarView {
            severity: "none".to_string(),
            survivor_fraction: "all".to_string(),
            final_population: "high".to_string(),
            pressures: vec![],
        };
        c.state.founding_tick = u32::MAX;
        c
    }

    fn render_state(civs: Vec<CivRenderView>, with_biosphere: bool) -> RenderStateView {
        let biosphere = if with_biosphere {
            vec![CellBiosphereRenderView {
                slots: vec![],
                focal_lineage: 0,
                producer_biomass: 10.0,
                heterotroph_biomass: 4.0,
                ..Default::default()
            }]
        } else {
            vec![]
        };
        RenderStateView {
            global: empty_global(),
            map: empty_map(),
            biosphere,
            civs,
            standing_relations: vec![],
            knowledge: vec![KnowledgeSummaryRenderView {
                confirmed: 1,
                overturned: 0,
                proposed: 0,
                mythologized: 0,
                corrupted: 0,
                unease: 0,
                entrenchment: 0,
                depends_on_edges: 0,
                refines_edges: 0,
                contradicts_edges: 0,
                derived_channels: 0,
                max_depth: 0,
                derived_node_count: 0,
                top_nodes: vec![],
            }],
            figures: vec![],
        }
    }

    fn keyframe(epoch: &str, rs: RenderStateView) -> EventView {
        EventView::Keyframe {
            macro_tick: 42,
            epoch: epoch.to_string(),
            render_state: rs,
        }
    }

    fn populated_record(seed: u64) -> RecordView {
        RecordView {
            header: header(seed),
            events: vec![
                keyframe(
                    "civilizational",
                    render_state(vec![collapsed_civ(), surviving_civ()], true),
                ),
                EventView::beat(0x5101), // civilization: collapse
                EventView::beat(0xFFFF), // unrecognized — prints verbatim
                EventView::RunEnd,
            ],
        }
    }

    fn civ_beat(label: u16, tick: u64, subject_civ: u16, object_civ: u16, cause: u16) -> EventView {
        EventView::Beat {
            archetype_label: label,
            subject_civ,
            tick,
            cause,
            object_civ,
        }
    }

    #[test]
    fn wars_breakaways_and_collapse_reasons_are_told_by_civ() {
        let mut breakaway = surviving_civ();
        breakaway.parent = Some(0);
        breakaway.at_war_with = vec![0];
        let mut rec = RecordView {
            header: header(7),
            events: vec![
                civ_beat(0x5109, 10, 0, 1, 5),
                civ_beat(0x5109, 11, 3, 2, 5),
                civ_beat(0x510A, 12, 1, 0, 5),
                civ_beat(0x510B, 15, 0, 1, 0),
                civ_beat(0x510C, 16, 1, 0, 0),
                civ_beat(0x5101, 18, 0, crate::feed_read::NO_CIV, 11),
                keyframe(
                    "civilizational",
                    render_state(vec![collapsed_civ(), breakaway], true),
                ),
            ],
        };
        let out = render_prose(&rec);
        assert!(out.contains("Between civilizations 0 and 1, civilization 0 declared war at tick 10; 1 battle(s) were fought and peace came at tick 15."), "{out}");
        assert!(out.contains("Between civilizations 2 and 3, civilization 3 declared war at tick 11; 0 battle(s) were fought and no peace was recorded."), "{out}");
        assert!(out.contains("It broke away from civilization 0."), "{out}");
        assert!(
            out.contains("At the last reckoning it was at war with civilization 0."),
            "{out}"
        );
        assert!(
            out.contains("The chronicle records its fall as territory too small."),
            "{out}"
        );
        assert!(
            out.contains(
                "  - civilization: breakaway: civilization 1 broke away from civilization 0"
            ),
            "{out}"
        );
        rec.events.retain(|e| !matches!(e, EventView::Beat { .. }));
        assert!(!render_prose(&rec).contains("Between civilizations"));
    }

    // ----- AC-P4-01: byte-identity / determinism -------------------------------------------------

    #[test]
    fn same_record_yields_byte_identical_prose() {
        let rec = populated_record(7);
        assert_eq!(
            render_prose(&rec),
            render_prose(&rec),
            "the same record must render byte-identical prose (AC-P4-01)"
        );
    }

    #[test]
    fn grammar_selection_is_a_pure_fn_of_record_content() {
        // The SAME record always selects the SAME phrasing; a DIFFERENT seed selects a (possibly)
        // different opening — proving the selector keys on record content, not a clock/RNG.
        let a1 = render_prose(&populated_record(0)); // seed 0 -> opening 0
        let a2 = render_prose(&populated_record(0));
        assert_eq!(a1, a2);
        // variant_index is the pure selector; pin its arithmetic directly.
        assert_eq!(variant_index(0, PLANET_OPENINGS.len()), 0);
        assert_eq!(variant_index(1, PLANET_OPENINGS.len()), 1);
        assert_eq!(variant_index(3, PLANET_OPENINGS.len()), 0); // 3 % 3
        assert_eq!(variant_index(5, 0), 0, "empty table guard");
        // Two seeds that map to DIFFERENT openings produce different opening lines.
        let s0 = render_prose(&populated_record(0));
        let s1 = render_prose(&populated_record(1));
        assert!(s0.starts_with(PLANET_OPENINGS[0]));
        assert!(s1.starts_with(PLANET_OPENINGS[1]));
        assert_ne!(s0, s1);
    }

    // ----- The collapse memorial names the dominant pressure (pressures[0]) ----------------------

    #[test]
    fn collapse_memorial_renders_bands_and_dominant_pressure_verbatim() {
        let rec = populated_record(7);
        let prose = render_prose(&rec);
        // The collapsed civ's bands + dominant pressure (pressures[0]) appear VERBATIM.
        assert!(
            prose.contains("severity severe"),
            "severity verbatim: {prose}"
        );
        assert!(prose.contains("survivor fraction of few"), "{prose}");
        assert!(prose.contains("final population of low"), "{prose}");
        assert!(
            prose.contains("dominant pressure being social_fracture"),
            "the memorial names pressures[0] verbatim: {prose}"
        );
        // The SECONDARY pressure ("famine") is NOT the named dominant one (we name pressures[0] only).
        assert!(
            !prose.contains("dominant pressure being famine"),
            "only pressures[0] is the dominant pressure"
        );
    }

    #[test]
    fn surviving_civ_gets_no_collapse_memorial() {
        // A civ whose severity is "none" did not collapse → no memorial line.
        let rec = RecordView {
            header: header(7),
            events: vec![keyframe(
                "civilizational",
                render_state(vec![surviving_civ()], true),
            )],
        };
        let prose = render_prose(&rec);
        assert!(!prose.contains("It fell with severity"), "{prose}");
        // A not-yet-founded slot is told honestly.
        assert!(
            prose.contains("though its founding is not recorded"),
            "{prose}"
        );
    }

    // ----- VERBATIM beats incl. an unrecognized label --------------------------------------------

    #[test]
    fn beats_coda_surfaces_labels_verbatim_including_unrecognized() {
        let rec = populated_record(7);
        let prose = render_prose(&rec);
        // The recognized beat label.
        assert!(prose.contains("civilization: collapse"), "{prose}");
        // The UNRECOGNIZED beat (0xFFFF) still prints verbatim with its raw id surfaced.
        assert!(
            prose.contains("0xFFFF"),
            "unrecognized beat prints verbatim: {prose}"
        );
    }

    // ----- Honest framing (D-056) + committed band/tag strings -----------------------------------

    #[test]
    fn planet_card_modeled_scalars_are_told() {
        // PLANET-CARD-SCALARS (D-056/D-062, feed v3): a MODELED planet card tells the 4 committed
        // scalars VERBATIM. The fixture seeds moons 2, obliquity 23.5, day length 24, orbital 365.
        let rec = populated_record(7);
        let prose = render_prose(&rec);
        assert!(
            prose.contains(
                "Its sky held 2 moon(s); the world tilted 23.500000 degrees on its axis, turned once every 24.000000 hours, and circled its star every 365.000000 days."
            ),
            "the modeled planet-card scalars are told (D-056/D-062): {prose}"
        );
    }

    #[test]
    fn planet_card_is_reported_honestly_when_not_modeled() {
        // A genesis `modeled == false` still reports the deferred-scalars framing honestly (never
        // fabricating a scalar) — the modeled / not-modeled branch select is load-bearing.
        let mut g = empty_global();
        g.planet_card = PlanetCardView {
            modeled: false,
            moon_count: 0,
            axial_obliquity_deg: 0.0,
            day_length: 0.0,
            orbital_period: 0.0,
        };
        let rs = RenderStateView {
            global: g,
            map: empty_map(),
            biosphere: vec![],
            civs: vec![surviving_civ()],
            standing_relations: vec![],
            knowledge: vec![],
            figures: vec![],
        };
        let rec = RecordView {
            header: header(7),
            events: vec![keyframe("civilizational", rs)],
        };
        let prose = render_prose(&rec);
        assert!(
            prose.contains("not modeled and so are not told"),
            "an unmodeled planet card is reported honestly (D-056): {prose}"
        );
        assert!(
            !prose.contains("Its sky held"),
            "a not-modeled card does not tell the scalars: {prose}"
        );
    }

    #[test]
    fn committed_bands_render_verbatim_as_tag_strings() {
        let rec = populated_record(7);
        let prose = render_prose(&rec);
        // The committed band tag strings appear VERBATIM (institutions/phase/etc.).
        assert!(prose.contains("institutions were developed"), "{prose}");
        assert!(prose.contains("in a mature phase"), "{prose}");
        assert!(prose.contains("with surplus reserves"), "{prose}");
        // The committed modes appear VERBATIM.
        assert!(prose.contains("tectonics ran mobile"), "{prose}");
        assert!(prose.contains("committed age is civilizational"), "{prose}");
    }

    // ----- Graceful degradation: empty / zero-civ / zero-keyframe --------------------------------

    #[test]
    fn empty_record_renders_gracefully_without_panic() {
        let rec = RecordView {
            header: header(7),
            events: vec![],
        };
        let prose = render_prose(&rec);
        assert!(prose.contains("No committed keyframe"), "{prose}");
        assert!(prose.contains("No biosphere census"), "{prose}");
        assert!(prose.contains("No civilization is recorded"), "{prose}");
        // Determinism still holds on the empty record.
        assert_eq!(prose, render_prose(&rec));
    }

    // ----- The species movement guards on a NON-EMPTY biosphere ----------------------------------

    #[test]
    fn species_movement_distinguishes_populated_from_sterile() {
        // The match guard `Some(rs) if !rs.biosphere.is_empty()` (:189) selects the populated census
        // branch ONLY when a biosphere is committed. A POPULATED keyframe must render the biomass
        // census; a STERILE one (keyframe present, empty biosphere) must render the "no biosphere"
        // sentence. The guard→true / guard→false / delete-! mutants all swap these two branches.

        // Populated: one cell, producer biomass 10, heterotroph 4 → the census line appears.
        let populated = RecordView {
            header: header(7),
            events: vec![keyframe(
                "civilizational",
                render_state(vec![surviving_civ()], true),
            )],
        };
        let p = render_prose(&populated);
        assert!(
            p.contains("the producers held biomass 10 and the heterotrophs 4"),
            "a populated biosphere renders the census: {p}"
        );
        assert!(
            !p.contains("No biosphere census is recorded"),
            "a populated biosphere must NOT hit the sterile branch: {p}"
        );

        // Sterile: a keyframe IS present but its biosphere is empty → the honest "no census" sentence.
        let sterile = RecordView {
            header: header(7),
            events: vec![keyframe(
                "civilizational",
                render_state(vec![surviving_civ()], false),
            )],
        };
        let s = render_prose(&sterile);
        assert!(
            s.contains("No biosphere census is recorded"),
            "a sterile (empty-biosphere) keyframe renders the no-census sentence: {s}"
        );
        assert!(
            !s.contains("held biomass"),
            "a sterile keyframe must NOT render a census: {s}"
        );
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
        let a = render_prose(&rec);
        let b = render_prose(&rec);
        assert_eq!(a, b, "a real record renders byte-identically (AC-P4-01)");
        assert!(!a.is_empty(), "a real record produces non-empty prose");
        // The planet movement always opens from the header.
        assert!(a.contains("shaped a world of 16 cells"), "{a}");
    }
}
