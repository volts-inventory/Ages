//! Written history telling (M6/P4, Wave 3 — P4-HISTORY-MAPS).
//!
//! This module owns the written history: the planet -> species -> per-civilization chapter
//! narrative composed over the [`crate::feed_read`] in-memory view of the record. It is a PURE,
//! DETERMINISTIC transcription of committed aggregate state (NF-1 byte-identical per build): no
//! re-run, no LLM, no network, no authored kernel facts — every line is template-assembled from
//! the parsed [`crate::feed_read::RecordView`].
//!
//! # What it renders
//!
//! [`render_history`] composes, from the LAST committed keyframe's
//! [`crate::feed_read::RenderStateView`] plus the beat stream:
//!
//! * a PLANET section — global committed facts (tectonic / climate / dynamo modes, activity,
//!   catastrophe flag, atmosphere incl. free-oxygen, `n_cells` / `n_civ`) and the planet-card
//!   framing rendered HONESTLY (`modeled == false` ⇒ "not modeled", D-056 — the deferred scalars
//!   are never fabricated);
//! * a SPECIES / biosphere section — aggregate producer / heterotroph biomass and trophic split
//!   summed across cells (group-level, never per-organism);
//! * a CHAPTER PER CIVILIZATION — founding (`u32::MAX` ⇒ "unfounded"), the VERBATIM state bands
//!   (institutions / cohesion / complexity / phase / surplus-reserve / life-expectancy),
//!   population, claimed-cell count, tool count, belief (worldview / dogmatism / cultural-distance
//!   / religion), and COLLAPSE (severity + survivor-fraction + final-population + the RANKED
//!   dominant-pressure vector, with a memorial naming the dominant pressure(s) — REQUIREMENTS
//!   L2677-2680), plus the standing-relations stance bands READ from the stored `u8` matrix
//!   (renderer-side rivalry / neutral / trade-partner / alliance bands, never recomputed);
//! * a BEATS section — the development-character / archetype stream surfaced VERBATIM via
//!   [`crate::labels::archetype_label_text`] (an unrecognized id still prints its raw value).
//!
//! # Determinism (AC-P4-01)
//!
//! Every fn here is a pure fn of the borrowed [`crate::feed_read::RecordView`]: a fixed-order pass
//! over the events / civs / cells, no clock / RNG / `HashMap`, and any `f64` is rendered through
//! the deterministic [`fmt_f64`] helper (a fixed-precision format) — so rendering the SAME record
//! twice yields BYTE-IDENTICAL text. No mutation of the record; no second source of truth.
//!
//! # No-panic (NF-7)
//!
//! Lib code never panics / unwraps / expects: empty records, zero civs, zero cells, and a missing
//! keyframe are all handled with graceful framing text.
#![allow(clippy::doc_markdown)]

use std::fmt::Write as _;

use crate::feed_read::{
    BeliefDescriptorView, CivRenderView, CollapseScalarView, EventView, GlobalRenderView,
    RecordView, RenderStateView,
};
use crate::labels::archetype_label_text;

/// `u32::MAX` is the not-yet-founded sentinel for `CivStateView::founding_tick` (D-062).
const FOUNDING_UNSET: u32 = u32::MAX;

/// Render the full written history for a parsed record as a single `String`.
///
/// PURE / DETERMINISTIC (AC-P4-01) and total / no-panic (NF-7). Composes the planet section, the
/// species / biosphere section, a chapter per civilization, and the beat stream — all from the
/// borrowed [`RecordView`], reading the LAST committed keyframe as the final committed state.
#[must_use]
pub fn render_history(record: &RecordView) -> String {
    let mut out = String::new();

    // Header line — the run identity the history is a view over (READ, never recomputed).
    let _ = writeln!(out, "= WRITTEN HISTORY =");
    let _ = writeln!(
        out,
        "seed {} | {} cells | feed v{}",
        record.header.seed, record.header.n_cells, record.header.feed_schema_version
    );
    out.push('\n');

    // The final committed state is the LAST keyframe (the latest re-render anchor). If a record has
    // no keyframe at all (a degenerate / aborted-early run), we still render an honest framing.
    match last_keyframe_state(record) {
        Some((macro_tick, epoch, state)) => {
            render_planet_section(&mut out, macro_tick, epoch, &state.global);
            render_species_section(&mut out, state);
            render_civ_chapters(&mut out, state);
        }
        None => {
            let _ = writeln!(
                out,
                "[no committed keyframe in this record — no final state to transcribe]\n"
            );
        }
    }

    render_beats_section(&mut out, record);

    out
}

/// The LAST committed keyframe's `(macro_tick, epoch, render_state)`, if any.
///
/// The final committed state is the latest re-render anchor (file order is preserved by the reader,
/// so the last `Keyframe` event is the final committed state). Returns `None` for a record with no
/// keyframe.
fn last_keyframe_state(record: &RecordView) -> Option<(u64, &str, &RenderStateView)> {
    record.events.iter().rev().find_map(|e| match e {
        EventView::Keyframe {
            macro_tick,
            epoch,
            render_state,
        } => Some((*macro_tick, epoch.as_str(), render_state)),
        _ => None,
    })
}

/// The PLANET section — committed global facts + an honest planet-card framing.
fn render_planet_section(out: &mut String, macro_tick: u64, epoch: &str, g: &GlobalRenderView) {
    let _ = writeln!(out, "-- THE PLANET --");
    let _ = writeln!(out, "final committed tick: {macro_tick}");
    let _ = writeln!(out, "epoch class: {epoch}");
    let _ = writeln!(
        out,
        "tectonics: {} | climate: {} | dynamo: {}",
        g.tectonic_mode, g.climate_mode, g.dynamo_state
    );
    let _ = writeln!(
        out,
        "dynamical activity: {} | catastrophe: {}",
        fmt_f64(g.activity),
        if g.catastrophe_open { "OPEN" } else { "quiet" }
    );
    let _ = writeln!(
        out,
        "grid: {} cells | civilizations: {}",
        g.n_cells, g.n_civ
    );
    let a = &g.atmosphere;
    let _ = writeln!(
        out,
        "atmosphere: volatile {} | free-oxygen {} | CO2 {} | mean pressure {}",
        fmt_f64(a.atmospheric_volatile),
        fmt_f64(a.free_oxygen),
        fmt_f64(a.atmospheric_co2),
        fmt_f64(a.mean_pressure)
    );
    // D-056: the planet-card framing scalars (day length, obliquity, moons, ...) are NOT modeled at
    // P4. Render that honestly — NEVER fabricate the deferred scalars.
    if g.planet_card.modeled {
        let _ = writeln!(out, "planet card: modeled");
    } else {
        let _ = writeln!(
            out,
            "planet card: not modeled (day length / obliquity / moons deferred — D-056)"
        );
    }
    out.push('\n');
}

/// The SPECIES / biosphere section — biomass and the trophic split aggregated across cells.
fn render_species_section(out: &mut String, state: &RenderStateView) {
    let _ = writeln!(out, "-- THE SPECIES (biosphere) --");
    if state.biosphere.is_empty() {
        let _ = writeln!(out, "no biosphere committed (sterile world)\n");
        return;
    }

    // Aggregate group-level biomass across cells (never per-organism). Trophic split is summed over
    // each cell's filled lineage slots by the slot's trophic level (0 = producer, >0 = consumer).
    let mut producer_biomass = 0.0_f64;
    let mut heterotroph_biomass = 0.0_f64;
    let mut producer_pop = 0.0_f64;
    let mut consumer_pop = 0.0_f64;
    let mut filled_slots: u64 = 0;
    for cell in &state.biosphere {
        producer_biomass += cell.producer_biomass;
        heterotroph_biomass += cell.heterotroph_biomass;
        for slot in &cell.slots {
            if slot.biomass > 0.0 || slot.population > 0.0 {
                filled_slots += 1;
                if slot.trophic == 0 {
                    producer_pop += slot.population;
                } else {
                    consumer_pop += slot.population;
                }
            }
        }
    }

    let _ = writeln!(
        out,
        "producer biomass: {} | heterotroph biomass: {}",
        fmt_f64(producer_biomass),
        fmt_f64(heterotroph_biomass)
    );
    let _ = writeln!(
        out,
        "trophic split (population): producers {} | consumers {}",
        fmt_f64(producer_pop),
        fmt_f64(consumer_pop)
    );
    let _ = writeln!(
        out,
        "living lineage slots across {} cells: {}",
        state.biosphere.len(),
        filled_slots
    );

    // Focal lineage of the first cell that has a non-empty slot array (group-level, deterministic
    // first-in-file-order pick — no HashMap iteration).
    if let Some(cell) = state.biosphere.iter().find(|c| !c.slots.is_empty()) {
        let _ = writeln!(out, "focal lineage slot: {}", cell.focal_lineage);
    }
    out.push('\n');
}

/// One CHAPTER per civilization (file order — deterministic).
fn render_civ_chapters(out: &mut String, state: &RenderStateView) {
    let _ = writeln!(out, "-- THE CIVILIZATIONS --");
    if state.civs.is_empty() {
        let _ = writeln!(out, "no civilizations arose\n");
        return;
    }
    let n_civ = state.civs.len();
    for (idx, civ) in state.civs.iter().enumerate() {
        render_one_civ_chapter(out, idx, n_civ, civ, &state.standing_relations);
    }
}

/// Render a single civilization chapter.
fn render_one_civ_chapter(
    out: &mut String,
    idx: usize,
    n_civ: usize,
    civ: &CivRenderView,
    standing_relations: &[u8],
) {
    let _ = writeln!(out, "Chapter {}: Civilization {idx}", idx + 1);

    // Founding (D-062): u32::MAX renders as "unfounded".
    if civ.state.founding_tick == FOUNDING_UNSET {
        let _ = writeln!(out, "  founding: not yet founded (unfounded slot)");
    } else {
        let _ = writeln!(out, "  founding tick: {}", civ.state.founding_tick);
    }

    // VERBATIM qualitative state bands (read, never re-derived).
    let s = &civ.state;
    let _ = writeln!(
        out,
        "  state: institutions {} | cohesion {} | complexity {} | phase {}",
        s.institutions, s.cohesion, s.complexity, s.phase
    );
    let _ = writeln!(
        out,
        "  surplus reserve: {} | life expectancy: {}",
        s.surplus_reserve, s.life_expectancy
    );
    let _ = writeln!(
        out,
        "  population: {} | claimed cells: {} | tools: {}",
        fmt_f64(civ.population),
        civ.claimed_cell_count,
        civ.tool_count
    );

    render_belief(out, &civ.belief);
    render_collapse(out, &civ.collapse);
    render_standing_relations(out, idx, n_civ, standing_relations);
    out.push('\n');
}

/// The belief paragraph — worldview component levels + VERBATIM dogmatism / cultural-distance bands.
fn render_belief(out: &mut String, b: &BeliefDescriptorView) {
    let worldview = if b.worldview.is_empty() {
        "none".to_string()
    } else {
        // Deterministic comma-join of the coarse u8 component levels (no HashMap).
        let mut s = String::new();
        for (i, lvl) in b.worldview.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            let _ = write!(s, "{lvl}");
        }
        s
    };
    let religion = if b.religion == 0 {
        "secular (none)".to_string()
    } else {
        format!("religion #{}", b.religion)
    };
    let _ = writeln!(
        out,
        "  belief: dogmatism {} | cultural distance {} | {} | worldview [{}]",
        b.dogmatism, b.cultural_distance, religion, worldview
    );
}

/// The COLLAPSE paragraph — severity + survivor-fraction + final-population + the RANKED
/// dominant-pressure vector, with a memorial naming the dominant pressure(s) (REQUIREMENTS
/// L2677-2680). All fields are READ from the collapse payload, never recomputed.
fn render_collapse(out: &mut String, c: &CollapseScalarView) {
    let _ = writeln!(
        out,
        "  collapse: severity {} | survivor fraction {} | final population {}",
        c.severity, c.survivor_fraction, c.final_population
    );

    // The ranked dominant-pressure vector — pressures[0] is the dominant pressure.
    if c.pressures.is_empty() {
        let _ = writeln!(out, "  pressures: (none recorded)");
        return;
    }
    let mut ranked = String::new();
    for (rank, p) in c.pressures.iter().enumerate() {
        if rank > 0 {
            ranked.push_str(" > ");
        }
        let _ = write!(ranked, "{p}");
    }
    let _ = writeln!(out, "  pressures (ranked): {ranked}");

    // A memorial naming the dominant pressure(s): pressures[0], plus any co-dominant that ties it.
    let dominant = &c.pressures[0];
    let co_dominant: Vec<&String> = c
        .pressures
        .iter()
        .skip(1)
        .take_while(|p| *p == dominant)
        .collect();
    if co_dominant.is_empty() {
        let _ = writeln!(out, "  memorial: fell chiefly to {dominant}");
    } else {
        let _ = writeln!(
            out,
            "  memorial: fell chiefly to {dominant} (and {} co-dominant pressure(s))",
            co_dominant.len()
        );
    }
}

/// The standing-relations stance bands for one civ toward every other (READ from the stored `u8`
/// matrix, indexed `a * n_civ + b`; the renderer lays a stance band over the stored level, NEVER
/// recomputing the relation).
fn render_standing_relations(out: &mut String, a: usize, n_civ: usize, matrix: &[u8]) {
    if n_civ <= 1 {
        let _ = writeln!(out, "  standing relations: (sole civilization)");
        return;
    }
    let mut line = String::new();
    for b in 0..n_civ {
        if b == a {
            continue;
        }
        // Defensive bounds: index only if the matrix is the expected n_civ*n_civ length.
        let stance = matrix
            .get(a * n_civ + b)
            .map_or("unknown", |&code| stance_band(code));
        if !line.is_empty() {
            line.push_str(" | ");
        }
        let _ = write!(line, "civ {b}: {stance}");
    }
    let _ = writeln!(out, "  standing relations: {line}");
}

/// Map a stored standing-relations leaky-accumulator level (`0..=STANDING_RELATIONS_MAX`, neutral
/// at the mid-band) to a renderer-side stance band. PURE fn of the stored `u8` — the relation is
/// READ, never recomputed (the level itself is the kernel's committed state).
///
/// The accumulator ceiling is 16 with neutral at 8 (`ages_world::STANDING_RELATIONS_*`); higher =
/// warmer (toward alliance), lower = colder (toward rivalry). The band thresholds are a DISPLAY
/// choice over the stored level (LEARNINGS: never recompute relations renderer-side).
fn stance_band(level: u8) -> &'static str {
    // Bands over the [0, 16] accumulator (neutral mid-band at 8). Deterministic, total.
    match level {
        0..=3 => "hostile (rivalry)",
        4..=6 => "cool",
        7..=9 => "neutral",
        10..=12 => "warm (trade partner)",
        _ => "allied",
    }
}

/// The BEATS section — the development-character / archetype stream surfaced VERBATIM via the label
/// table (an unrecognized id still prints, its raw value preserved by `archetype_label_text`).
fn render_beats_section(out: &mut String, record: &RecordView) {
    let _ = writeln!(out, "-- THE BEATS (development character) --");
    let beats = record.beats();
    if beats.is_empty() {
        let _ = writeln!(out, "no beats recorded");
        return;
    }
    for (i, b) in beats.iter().enumerate() {
        if let EventView::Beat { archetype_label } = b {
            let _ = writeln!(
                out,
                "  beat {}: {} (0x{archetype_label:04X})",
                i + 1,
                archetype_label_text(*archetype_label)
            );
        }
    }
}

/// Render an `f64` deterministically (NF-1): a fixed 6-decimal format so the same value always
/// renders byte-identically across calls / builds, with no locale / `{}`-shortest-repr drift. A
/// non-finite value renders as a stable token (it never reaches `{:.6}` ambiguity). Signed zero is
/// normalized: both `-0.0` AND any sub-ulp negative that ROUNDS to `-0.000000` at `{:.6}` render as
/// `0.000000` (no leading minus) so the sign bit cannot perturb byte-identity (AC-P4-01; L81). A
/// value-level `if x == 0.0` is INSUFFICIENT — `-0.0000004` rounds to `-0.000000` yet is not
/// `== 0.0`, so the normalization is done on the FORMATTED string.
fn fmt_f64(x: f64) -> String {
    if x.is_nan() {
        "NaN".to_string()
    } else if x.is_infinite() {
        if x > 0.0 {
            "+inf".to_string()
        } else {
            "-inf".to_string()
        }
    } else {
        let s = format!("{x:.6}");
        // Normalize a negative-zero render ("-0.000000", reachable from a committed -0.0 OR a sub-ulp
        // negative that rounds to zero) to the positive form so byte-identity holds regardless of the
        // committed sign bit.
        if s == "-0.000000" {
            "0.000000".to_string()
        } else {
            s
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp
)]
mod tests {
    use super::*;
    use crate::feed_read::{
        AtmosphereRenderView, CivStateView, GlobalRenderView, HeaderView, PerCellMapRenderView,
        PlanetCardView,
    };

    /// A header view at the supported feed version.
    fn header() -> HeaderView {
        HeaderView {
            record: "header".to_string(),
            header_schema_version: 1,
            seed: 7,
            n_cells: 16,
            planet_radius: 6_371_000.0,
            step_floor: 1.0,
            reduction_partition_count: 1,
            engine_order_version: 1,
            draw_schema_version: 1,
            constants_content_fp: 123,
            build_platform_fp: 456,
            feed_schema_version: 2,
        }
    }

    fn empty_global(n_civ: u32, n_cells: u32) -> GlobalRenderView {
        GlobalRenderView {
            activity: 0.5,
            catastrophe_open: false,
            tectonic_mode: "mobile".to_string(),
            climate_mode: "temperate".to_string(),
            dynamo_state: "on".to_string(),
            n_civ,
            n_cells,
            atmosphere: AtmosphereRenderView {
                atmospheric_volatile: 0.1,
                free_oxygen: 0.21,
                atmospheric_co2: 0.04,
                mean_pressure: 1.0,
            },
            planet_card: PlanetCardView { modeled: false },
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
            mortality: vec![],
        }
    }

    fn seeded_civ(founding: u32) -> CivRenderView {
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
                severity: "severe".to_string(),
                survivor_fraction: "few".to_string(),
                final_population: "low".to_string(),
                pressures: vec![
                    "social_fracture".to_string(),
                    "resource_exhaustion".to_string(),
                ],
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
        }
    }

    /// A record with one populated keyframe carrying `n_civ` civilizations + a standing-relations
    /// matrix, a beat, and a RunEnd.
    fn record_with(n_civ: usize, standing_relations: Vec<u8>, foundings: &[u32]) -> RecordView {
        let civs: Vec<CivRenderView> = (0..n_civ)
            .map(|i| seeded_civ(foundings.get(i).copied().unwrap_or(0)))
            .collect();
        let n_civ_u32 = u32::try_from(n_civ).unwrap_or(0);
        let state = RenderStateView {
            global: empty_global(n_civ_u32, 2),
            map: empty_map(),
            biosphere: vec![],
            civs,
            standing_relations,
            knowledge: vec![],
            figures: vec![],
        };
        RecordView {
            header: header(),
            events: vec![
                EventView::Beat {
                    archetype_label: 0x5101,
                },
                EventView::Beat {
                    archetype_label: 0xFFFF,
                },
                EventView::Keyframe {
                    macro_tick: 42,
                    epoch: "civilizational".to_string(),
                    render_state: state,
                },
                EventView::RunEnd,
            ],
        }
    }

    #[test]
    fn same_record_renders_byte_identically() {
        let rec = record_with(2, vec![8, 12, 2, 8], &[12, FOUNDING_UNSET]);
        let a = render_history(&rec);
        let b = render_history(&rec);
        assert_eq!(a, b, "AC-P4-01: same record renders byte-identically");
    }

    #[test]
    fn chapter_contains_founding_collapse_and_pressure_vector() {
        let rec = record_with(2, vec![8, 12, 2, 8], &[12, FOUNDING_UNSET]);
        let out = render_history(&rec);
        // Founding for civ 0 (tick 12) and the unfounded sentinel for civ 1.
        assert!(out.contains("founding tick: 12"), "{out}");
        assert!(out.contains("not yet founded"), "{out}");
        // Collapse bands (verbatim).
        assert!(out.contains("severity severe"), "{out}");
        assert!(out.contains("survivor fraction few"), "{out}");
        assert!(out.contains("final population low"), "{out}");
        // The RANKED dominant-pressure vector — dominant first.
        assert!(
            out.contains("pressures (ranked): social_fracture > resource_exhaustion"),
            "{out}"
        );
        // The memorial names the dominant pressure.
        assert!(out.contains("fell chiefly to social_fracture"), "{out}");
    }

    #[test]
    fn standing_relations_render_stance_bands_from_stored_values() {
        // civ 0 -> civ 1 = level 12 (warm/trade partner); civ 1 -> civ 0 = level 2 (rivalry).
        let rec = record_with(2, vec![8, 12, 2, 8], &[0, 0]);
        let out = render_history(&rec);
        assert!(out.contains("warm (trade partner)"), "{out}");
        assert!(out.contains("hostile (rivalry)"), "{out}");
    }

    #[test]
    fn unrecognized_beat_prints_verbatim_via_labels() {
        let rec = record_with(1, vec![8], &[0]);
        let out = render_history(&rec);
        // The recognized civ-collapse beat label and the unrecognized 0xFFFF both surface.
        assert!(out.contains("civilization: collapse"), "{out}");
        assert!(out.contains("0xFFFF"), "{out}");
        assert!(out.contains("unrecognized archetype"), "{out}");
    }

    #[test]
    fn zero_civ_and_no_keyframe_are_graceful() {
        // Zero civs.
        let rec = record_with(0, vec![], &[]);
        let out = render_history(&rec);
        assert!(out.contains("no civilizations arose"), "{out}");

        // No keyframe at all.
        let rec2 = RecordView {
            header: header(),
            events: vec![EventView::RunEnd],
        };
        let out2 = render_history(&rec2);
        assert!(out2.contains("no committed keyframe"), "{out2}");
    }

    #[test]
    fn planet_card_not_modeled_is_honest() {
        let rec = record_with(1, vec![8], &[0]);
        let out = render_history(&rec);
        assert!(out.contains("planet card: not modeled"), "{out}");
        // The honest free-oxygen value is surfaced.
        assert!(out.contains("free-oxygen 0.210000"), "{out}");
    }

    #[test]
    fn stance_band_is_total_and_deterministic() {
        // Every u8 maps to a band; the mapping is stable across calls.
        for code in 0u8..=255 {
            let a = stance_band(code);
            let b = stance_band(code);
            assert_eq!(a, b);
        }
        assert_eq!(stance_band(8), "neutral");
        assert_eq!(stance_band(0), "hostile (rivalry)");
        assert_eq!(stance_band(16), "allied");
    }

    #[test]
    fn fmt_f64_is_deterministic_and_handles_non_finite() {
        assert_eq!(fmt_f64(0.5), "0.500000");
        assert_eq!(fmt_f64(f64::NAN), "NaN");
        assert_eq!(fmt_f64(f64::INFINITY), "+inf");
        assert_eq!(fmt_f64(f64::NEG_INFINITY), "-inf");
        // Signed-zero normalization (L81): -0.0, a sub-ulp negative, and a value that ROUNDS to
        // negative zero at {:.6} all render WITHOUT a leading minus (byte-identity, AC-P4-01).
        assert_eq!(fmt_f64(-0.0), "0.000000");
        assert_eq!(fmt_f64(-1e-7), "0.000000");
        // -0.0000004 is NOT == 0.0 yet rounds to "-0.000000" at {:.6} — the formatted-string
        // normalization (not a value-level == 0.0) is what catches it.
        assert_eq!(fmt_f64(-0.000_000_4), "0.000000");
        // Non-zero values keep their sign (only the rounds-to-±0 cases change).
        assert_eq!(fmt_f64(-0.5), "-0.500000");
    }

    /// Generate a REAL record via the ages-cli dev-dep and render its history — proves the renderer
    /// composes over a producer-generated record (not just hand fixtures) and stays deterministic.
    #[test]
    fn renders_a_real_record_deterministically() {
        let bytes = ages_cli::run_to_bytes(7, Some(16), ages_cli::DEFAULT_STEPS).unwrap();
        let text = String::from_utf8(bytes).unwrap();
        let rec = crate::feed_read::parse_record(&text).unwrap();
        let a = render_history(&rec);
        let b = render_history(&rec);
        assert_eq!(a, b, "real-record history is byte-identical");
        assert!(a.contains("= WRITTEN HISTORY ="), "{a}");
        assert!(a.contains("-- THE PLANET --"), "{a}");
        assert!(a.contains("-- THE SPECIES (biosphere) --"), "{a}");
    }
}
