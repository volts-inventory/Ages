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

use crate::feed_read::NO_CIV;
use crate::feed_read::{
    BeliefDescriptorView, CivRenderView, CollapseScalarView, EventView, FigureView,
    GlobalRenderView, KnowledgeSummaryRenderView, RecordView, RenderStateView,
};
use crate::fmt::{figure_name, fmt_f64};
use crate::labels::{
    archetype_label_text_in, civ_beat_sentence, classify_tech_road, TechLineage, CIV_BATTLE,
    CIV_BREAKAWAY, CIV_PEACE, CIV_WAR_DECLARED,
};
use crate::orbital_time::{days_elapsed, fmt_count, orbits_elapsed};

/// `u32::MAX` is the not-yet-founded sentinel for `CivStateView::founding_tick` (D-062).
const FOUNDING_UNSET: u32 = u32::MAX;

/// Render the full written history for a parsed record as a single `String`.
///
/// PURE / DETERMINISTIC (AC-P4-01) and total / no-panic (NF-7). Composes the planet section, the
/// species / biosphere section, a chapter per civilization, and the beat stream — all from the
/// borrowed [`RecordView`], reading the LAST committed keyframe as the final committed state.
#[must_use]
pub fn render_history(record: &RecordView) -> String {
    render_history_in(record, TechLineage::Terran)
}

/// [`render_history`] under a [`TechLineage`] era vocabulary (`ages render --lineage <tag>`).
/// [`TechLineage::Terran`] is byte-identical to the un-themed report; any other lineage differs only in
/// the world-era beat strings (a display vocabulary — the label ids print verbatim beside them).
#[must_use]
pub fn render_history_in(record: &RecordView, lineage: TechLineage) -> String {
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
            render_knowledge_section(&mut out, state);
            render_civ_chapters(&mut out, macro_tick, state);
            render_figures_section(&mut out, state);
        }
        None => {
            let _ = writeln!(
                out,
                "[no committed keyframe in this record — no final state to transcribe]\n"
            );
        }
    }

    render_wars_section(&mut out, record);
    render_breakaways_section(&mut out, record);
    render_beats_section(&mut out, record, lineage);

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
    // D-056/D-062 (feed v3): the planet-card framing scalars are now MODELED committed render
    // projections (moon count / axial obliquity / day length / orbital period) — surface them with
    // their real values (read VERBATIM, never recomputed). A genesis `modeled == false` still renders
    // the honest "not modeled" framing (the deferred scalars are never fabricated).
    let pc = &g.planet_card;
    if pc.modeled {
        let _ = writeln!(
            out,
            "planet card: moons {} | axial obliquity {}° | day length {} | orbital period {}",
            pc.moon_count,
            fmt_f64(pc.axial_obliquity_deg),
            fmt_f64(pc.day_length),
            fmt_f64(pc.orbital_period)
        );
        // M75-ORBITAL-TIME: express the deep-time in THIS world's OWN cycles — orbits (local years)
        // and rotations (days), DERIVED at render time from the committed `macro_tick` + per-world
        // planet-card scalars (no new feed field). APPROXIMATE / nominal-dt (D-001) — labelled `~`.
        let _ = writeln!(
            out,
            "local time: ~{} orbits / ~{} days of this world (approx framing, nominal-dt — D-001)",
            fmt_count(orbits_elapsed(macro_tick, pc.orbital_period)),
            fmt_count(days_elapsed(macro_tick, pc.day_length))
        );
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

/// The KNOWLEDGE section (PROJ-KNOWLEDGE-GRAPH, feed v5) — a group-level prose summary of the
/// knowledge-graph TOPOLOGY the previous renderer threw away: aggregate confirmed/derived node counts,
/// the deepest dependency chain, the dependency-edge totals (DependsOn / Refines / Contradicts), the
/// published derived channels, and a band/sign readout of the deepest band-sample slot.
///
/// PURE / DETERMINISTIC (AC-P4-01): a single fixed-order pass over `state.knowledge` (file order — no
/// clock / RNG / HashMap). Total / no-panic (NF-7): all aggregates saturate; an empty knowledge feed
/// renders the honest "no knowledge graph" framing.
fn render_knowledge_section(out: &mut String, state: &RenderStateView) {
    let _ = writeln!(out, "-- THE KNOWLEDGE GRAPH --");
    // Aggregate across every (cell, civ) knowledge summary in file order (deterministic).
    let mut confirmed = 0u64;
    let mut proposed = 0u64;
    let mut overturned = 0u64;
    let mut derived_nodes = 0u64;
    let mut depends_on = 0u64;
    let mut refines = 0u64;
    let mut contradicts = 0u64;
    let mut derived_channels = 0u64;
    let mut max_depth = 0u32;
    let mut max_entrenchment = 0u8;
    // The single deepest band-sample slot we surface as a qualitative exemplar (the strongest band,
    // tie-broken by file order — a deterministic fixed-order scan, no HashMap).
    let mut exemplar: Option<&KnowledgeSummaryRenderView> = None;
    for k in &state.knowledge {
        confirmed += u64::from(k.confirmed);
        proposed += u64::from(k.proposed);
        overturned += u64::from(k.overturned);
        derived_nodes += u64::from(k.derived_node_count);
        depends_on += u64::from(k.depends_on_edges);
        refines += u64::from(k.refines_edges);
        contradicts += u64::from(k.contradicts_edges);
        derived_channels += u64::from(k.derived_channels);
        max_depth = max_depth.max(k.max_depth);
        max_entrenchment = max_entrenchment.max(k.entrenchment);
        if k.confirmed > 0 && exemplar.is_none() {
            exemplar = Some(k);
        }
    }

    if confirmed == 0 && proposed == 0 && overturned == 0 {
        let _ = writeln!(out, "no knowledge graph committed (no hypotheses gated)\n");
        return;
    }

    let _ = writeln!(
        out,
        "knowledge: {confirmed} confirmed ({derived_nodes} derived, depth up to {max_depth}) | \
         {proposed} proposed | {overturned} overturned | entrenchment up to {max_entrenchment}"
    );
    let _ = writeln!(
        out,
        "dependency edges: {depends_on} depends-on | {refines} refines | {contradicts} contradicts \
         | {derived_channels} derived channels published"
    );
    // A qualitative exemplar: the first confirmed (cell, civ)'s leading band-sample node.
    if let Some(node) = exemplar.and_then(|ex| ex.top_nodes.first()) {
        let _ = writeln!(
            out,
            "leading relation: strength {} | sign {} | {}",
            band_label(node.band),
            sign_label(node.sign),
            confirmation_label(node.confirmation)
        );
    }
    out.push('\n');
}

/// The qualitative-strength band rank → a stable prose label (PROJ-KNOWLEDGE-GRAPH). PURE fn of the
/// committed `u8` rank — the rank is the kernel fact, the word is the renderer's framing.
fn band_label(rank: u8) -> &'static str {
    match rank {
        1 => "negligible",
        2 => "weak",
        3 => "moderate",
        4 => "strong",
        _ => "unknown",
    }
}

/// The qualitative-sign rank → a stable prose label.
fn sign_label(rank: u8) -> &'static str {
    match rank {
        1 => "positive (rises-with)",
        2 => "negative (falls-with)",
        _ => "unknown",
    }
}

/// The confirmation-lifecycle rank → a stable prose label.
fn confirmation_label(rank: u8) -> &'static str {
    match rank {
        1 => "confirmed",
        2 => "overturned",
        _ => "proposed",
    }
}

/// One CHAPTER per civilization (file order — deterministic).
///
/// `final_tick` is the record's final committed `macro_tick` — used to express civ founding (and the
/// lifespan-so-far) in THIS world's orbits (M75-ORBITAL-TIME), derived against the per-world
/// `orbital_period` planet-card scalar (only when the planet card is modeled).
fn render_civ_chapters(out: &mut String, final_tick: u64, state: &RenderStateView) {
    let _ = writeln!(out, "-- THE CIVILIZATIONS --");
    if state.civs.is_empty() {
        let _ = writeln!(out, "no civilizations arose\n");
        return;
    }
    // Per-world orbital period for the orbits-derivation — only when the planet card is modeled
    // (genesis `modeled == false` ⇒ no honest period ⇒ the orbits line is suppressed, D-001/D-056).
    let pc = &state.global.planet_card;
    let orbital_period = pc.modeled.then_some(pc.orbital_period);
    let n_civ = state.civs.len();
    for (idx, civ) in state.civs.iter().enumerate() {
        render_one_civ_chapter(
            out,
            idx,
            n_civ,
            civ,
            &state.standing_relations,
            final_tick,
            orbital_period,
        );
    }
}

/// Render a single civilization chapter.
fn render_one_civ_chapter(
    out: &mut String,
    idx: usize,
    n_civ: usize,
    civ: &CivRenderView,
    standing_relations: &[u8],
    final_tick: u64,
    orbital_period: Option<f64>,
) {
    let _ = writeln!(out, "Chapter {}: Civilization {idx}", idx + 1);

    // Founding (D-062): u32::MAX renders as "unfounded".
    if civ.state.founding_tick == FOUNDING_UNSET {
        let _ = writeln!(out, "  founding: not yet founded (unfounded slot)");
    } else {
        let _ = writeln!(out, "  founding tick: {}", civ.state.founding_tick);
        // M75-ORBITAL-TIME: ALSO express the founding (and the lifespan-so-far up to the final
        // committed tick) in THIS world's orbits — derived at render time from the per-world
        // `orbital_period`. APPROXIMATE / nominal-dt (D-001) — labelled `~`. Suppressed when the
        // planet card is un-modeled (no honest period to derive against).
        if let Some(period) = orbital_period {
            let founding = u64::from(civ.state.founding_tick);
            let founding_orbits = orbits_elapsed(founding, period);
            // Lifespan-so-far = the deep-time since founding, in orbits (final tick at-or-after
            // founding for any founded civ; saturating-sub guards a degenerate record, NF-7).
            let lived_orbits = orbits_elapsed(final_tick.saturating_sub(founding), period);
            let _ = writeln!(
                out,
                "  founding ~{} orbits / lived ~{} orbits of this world (approx framing, nominal-dt — D-001)",
                fmt_count(founding_orbits),
                fmt_count(lived_orbits)
            );
        }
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
    let mut ties = format!("  cohesion: {:.2}", civ.cohesion);
    if let Some(parent) = civ.parent {
        let _ = write!(ties, " | broke away from civilization {parent}");
    }
    if !civ.at_war_with.is_empty() {
        let foes: Vec<String> = civ
            .at_war_with
            .iter()
            .map(|c| format!("civilization {c}"))
            .collect();
        let _ = write!(ties, " | at war with {}", foes.join(", "));
    }
    let _ = writeln!(out, "{ties}");
    let _ = writeln!(
        out,
        "  population: {} | claimed cells: {} | tools: {}",
        fmt_f64(civ.population),
        civ.claimed_cell_count,
        civ.tool_count
    );
    // The ROAD this civ walked — classified from its committed capability bits (the depth-weighted
    // dominant relation form × the kernel's sense-parity channel split; labels.rs
    // `classify_tech_road`). Suppressed honestly when no distinct road is readable yet.
    if let Some(road) = classify_tech_road(&civ.capability) {
        let _ = writeln!(
            out,
            "  road: {} (read from its realized capability bits)",
            road.road()
        );
    }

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

/// The NOTABLE FIGURES section (DEPTH-FIGURE-ARCS) — each occupied cast slot rendered as an INDIVIDUAL
/// ARC (its archetype/role + the civ it belongs to + its prominence reach), not a bare census count.
///
/// PURE / DETERMINISTIC (AC-P4-01): a single fixed-order pass over the already-SPARSE `state.figures`
/// `Vec` (only filled slots reach the feed — the projection drops `Empty`), in file order (no clock /
/// RNG / HashMap). Total / no-panic (NF-7): the role / prominence tag strings are read VERBATIM from
/// the feed (the kernel's committed descriptors), and an empty cast renders the HONEST "no notable
/// figures" framing (NF-7 — never an invented arc).
fn render_figures_section(out: &mut String, state: &RenderStateView) {
    let _ = writeln!(out, "-- NOTABLE FIGURES --");
    if state.figures.is_empty() {
        let _ = writeln!(out, "no notable figures promoted (the cast stands empty)\n");
        return;
    }
    // Render each occupied slot as its own arc; tally the retired (record-referenced) ones.
    let mut live = 0u64;
    let mut retired = 0u64;
    for fig in &state.figures {
        match fig {
            FigureView::Live {
                civ,
                content_key,
                prominence,
                role,
                promoted_at,
            } => {
                live += 1;
                let _ = writeln!(
                    out,
                    "  {} the {role} of civilization {civ} — {prominence} prominence (promoted tick {promoted_at})",
                    figure_name(*content_key)
                );
            }
            FigureView::Retired { record_ref } => {
                retired += 1;
                let _ = writeln!(
                    out,
                    "  a retired figure, remembered in the record (ref {record_ref})"
                );
            }
            // FORWARD-COMPATIBLE: a figure kind this build does not recognize still counts as present.
            FigureView::Unknown => {
                let _ = writeln!(out, "  an unrecognized figure kind (forward-compatible)");
            }
        }
    }
    let _ = writeln!(
        out,
        "the cast holds {live} living figure(s) and {retired} remembered."
    );
    out.push('\n');
}

/// One war between a civ pair, assembled from its declared / battle / peace beats. `a < b`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct WarEpisode {
    pub a: u16,
    pub b: u16,
    /// The declaring civ and tick; `None` when the war predates the record.
    pub declared: Option<(u16, u64)>,
    /// Battles won by `a` and by `b`.
    pub battles_won: [u32; 2],
    /// The tick peace was made; `None` while the war runs on.
    pub peace: Option<u64>,
}

/// Group the war beats into episodes keyed by civ PAIR (`object_civ` carries the second civ), so two
/// concurrent wars never merge. A pair can fight several wars in sequence; each peace closes one.
pub(crate) fn war_episodes(record: &RecordView) -> Vec<WarEpisode> {
    let mut wars: Vec<WarEpisode> = Vec::new();
    for e in &record.events {
        let EventView::Beat {
            archetype_label,
            subject_civ,
            tick,
            object_civ,
            ..
        } = e
        else {
            continue;
        };
        let (subject, object) = (*subject_civ, *object_civ);
        if subject == NO_CIV || object == NO_CIV || subject == object {
            continue;
        }
        let (lo, hi) = (subject.min(object), subject.max(object));
        let open = wars
            .iter()
            .rposition(|war| war.a == lo && war.b == hi && war.peace.is_none());
        let fresh = WarEpisode {
            a: lo,
            b: hi,
            declared: None,
            battles_won: [0, 0],
            peace: None,
        };
        match *archetype_label {
            CIV_WAR_DECLARED => wars.push(WarEpisode {
                declared: Some((subject, *tick)),
                ..fresh
            }),
            CIV_BATTLE | CIV_PEACE => {
                let idx = open.unwrap_or_else(|| {
                    wars.push(fresh);
                    wars.len() - 1
                });
                let war = &mut wars[idx];
                if *archetype_label == CIV_PEACE {
                    war.peace = Some(*tick);
                } else {
                    war.battles_won[usize::from(subject != lo)] += 1;
                }
            }
            _ => {}
        }
    }
    wars
}

/// The WARS section — one line per war, grouped by civ pair. Omitted when the record holds no war.
fn render_wars_section(out: &mut String, record: &RecordView) {
    let wars = war_episodes(record);
    if wars.is_empty() {
        return;
    }
    let _ = writeln!(out, "-- WARS --");
    for w in &wars {
        let mut line = format!("  civilization {} vs civilization {}: ", w.a, w.b);
        match w.declared {
            Some((by, tick)) => {
                let _ = write!(line, "declared by civilization {by} at tick {tick}");
            }
            None => line.push_str("already at war when the record opens"),
        }
        let [won_a, won_b] = w.battles_won;
        if won_a + won_b > 0 {
            let _ = write!(
                line,
                "; {} battle(s) (civilization {} won {won_a}, civilization {} won {won_b})",
                won_a + won_b,
                w.a,
                w.b
            );
        }
        match w.peace {
            Some(tick) => {
                let _ = write!(line, "; peace at tick {tick}");
            }
            None => line.push_str("; still at war"),
        }
        let _ = writeln!(out, "{line}");
    }
    out.push('\n');
}

/// The BREAKAWAYS section — each child civ and the parent it left. Omitted when there were none.
fn render_breakaways_section(out: &mut String, record: &RecordView) {
    let mut lines = Vec::new();
    for e in &record.events {
        if let EventView::Beat {
            archetype_label: CIV_BREAKAWAY,
            subject_civ,
            tick,
            object_civ,
            ..
        } = e
        {
            if let Some(text) = civ_beat_sentence(CIV_BREAKAWAY, *subject_civ, *object_civ, 0) {
                lines.push(format!("  tick {tick}: {text}"));
            }
        }
    }
    if lines.is_empty() {
        return;
    }
    let _ = writeln!(out, "-- BREAKAWAYS --");
    for line in lines {
        let _ = writeln!(out, "{line}");
    }
    out.push('\n');
}

/// The BEATS section — the development-character / archetype stream surfaced VERBATIM via the label
/// table (an unrecognized id still prints, its raw value preserved by `archetype_label_text`).
fn render_beats_section(out: &mut String, record: &RecordView, lineage: TechLineage) {
    let _ = writeln!(out, "-- THE BEATS (development character) --");
    let beats = record.beats();
    if beats.is_empty() {
        let _ = writeln!(out, "no beats recorded");
        return;
    }
    for (i, b) in beats.iter().enumerate() {
        if let EventView::Beat {
            archetype_label,
            subject_civ,
            cause,
            object_civ,
            ..
        } = b
        {
            let detail = civ_beat_sentence(*archetype_label, *subject_civ, *object_civ, *cause)
                .map_or_else(String::new, |s| format!(" — {s}"));
            let _ = writeln!(
                out,
                "  beat {}: {} (0x{archetype_label:04X}){detail}",
                i + 1,
                archetype_label_text_in(lineage, *archetype_label)
            );
        }
    }
}

// `fmt_f64` is the shared `crate::fmt::fmt_f64` (M7-TELLINGS-FMT-CONSOLIDATE) — imported at the top.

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
        AtmosphereRenderView, CellBiosphereRenderView, CivStateView, GlobalRenderView, HeaderView,
        LineageRenderView, PerCellMapRenderView, PlanetCardView,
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
            feed_schema_version: 5,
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
            cohesion: 0.0,
            parent: None,
            at_war_with: vec![],
        }
    }

    /// A lineage slot at the given original committed `idx` with the given trophic level +
    /// population + biomass (traits irrelevant here). The `idx` is the SPARSE original-slot index
    /// (M75-SPARSE-BIOSPHERE); it is not load-bearing for the aggregate-biomass assertions below.
    fn slot(idx: u32, trophic: u8, population: f64, biomass: f64) -> LineageRenderView {
        LineageRenderView {
            slot: idx,
            trophic,
            population,
            biomass,
            traits: vec![],
        }
    }

    /// A biosphere cell with explicit producer/heterotroph biomass + the given lineage slots.
    fn bcell(
        producer_biomass: f64,
        heterotroph_biomass: f64,
        slots: Vec<LineageRenderView>,
    ) -> CellBiosphereRenderView {
        CellBiosphereRenderView {
            slots,
            focal_lineage: 0,
            producer_biomass,
            heterotroph_biomass,
            ..Default::default()
        }
    }

    /// A record with one populated keyframe carrying `n_civ` civilizations + a standing-relations
    /// matrix, a beat, and a RunEnd.
    fn record_with(n_civ: usize, standing_relations: Vec<u8>, foundings: &[u32]) -> RecordView {
        record_with_biosphere(n_civ, standing_relations, foundings, vec![])
    }

    /// As [`record_with`] but with an explicit biosphere.
    fn record_with_biosphere(
        n_civ: usize,
        standing_relations: Vec<u8>,
        foundings: &[u32],
        biosphere: Vec<CellBiosphereRenderView>,
    ) -> RecordView {
        let civs: Vec<CivRenderView> = (0..n_civ)
            .map(|i| seeded_civ(foundings.get(i).copied().unwrap_or(0)))
            .collect();
        let n_civ_u32 = u32::try_from(n_civ).unwrap_or(0);
        let state = RenderStateView {
            global: empty_global(n_civ_u32, 2),
            map: empty_map(),
            biosphere,
            civs,
            standing_relations,
            knowledge: vec![],
            figures: vec![],
        };
        RecordView {
            header: header(),
            events: vec![
                EventView::beat(0x5101),
                EventView::beat(0xFFFF),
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
    fn knowledge_section_renders_graph_topology_prose() {
        // PROJ-KNOWLEDGE-GRAPH (feed v5): the knowledge section surfaces the previously-DEAD topology —
        // confirmed/derived counts, max depth, dependency-edge totals, derived channels, and the
        // leading band/sign exemplar.
        use crate::feed_read::{KnowledgeNodeIdentityView, KnowledgeSummaryRenderView};
        let mut rec = record_with(1, vec![8], &[0]);
        if let EventView::Keyframe { render_state, .. } = &mut rec.events[2] {
            render_state.knowledge = vec![KnowledgeSummaryRenderView {
                confirmed: 5,
                overturned: 1,
                proposed: 2,
                mythologized: 0,
                corrupted: 0,
                unease: 0,
                entrenchment: 2,
                depends_on_edges: 7,
                refines_edges: 3,
                contradicts_edges: 1,
                derived_channels: 4,
                max_depth: 3,
                derived_node_count: 4,
                top_nodes: vec![KnowledgeNodeIdentityView {
                    band: 4,
                    sign: 1,
                    confirmation: 1,
                }],
            }];
        }
        let out = render_history(&rec);
        assert!(out.contains("-- THE KNOWLEDGE GRAPH --"), "{out}");
        assert!(
            out.contains("knowledge: 5 confirmed (4 derived, depth up to 3)"),
            "{out}"
        );
        assert!(
            out.contains(
                "dependency edges: 7 depends-on | 3 refines | 1 contradicts | 4 derived channels"
            ),
            "{out}"
        );
        assert!(
            out.contains(
                "leading relation: strength strong | sign positive (rises-with) | confirmed"
            ),
            "{out}"
        );
    }

    #[test]
    fn knowledge_section_handles_empty_graph() {
        // An empty knowledge feed renders the honest "no knowledge graph" framing (NF-7 total).
        let rec = record_with(1, vec![8], &[0]);
        let out = render_history(&rec);
        assert!(out.contains("no knowledge graph committed"), "{out}");
    }

    #[test]
    fn planet_section_shows_per_world_local_time_in_orbits_and_days() {
        // M75-ORBITAL-TIME: at macro_tick 42 with a baseline world (orbital_period 365 / day 24),
        // the deep-time renders in the world's OWN cycles: 42/365 ≈ 0.12 orbits, 42/24 = 1.75 days.
        let rec = record_with(1, vec![8], &[0]);
        let out = render_history(&rec);
        assert!(
            out.contains("local time: ~0.12 orbits / ~1.75 days of this world"),
            "{out}"
        );
        // HONESTY (D-001): the derived quantity is labelled approximate / nominal-dt.
        assert!(out.contains("approx framing"), "{out}");
    }

    #[test]
    fn civ_founding_and_lifespan_are_also_expressed_in_orbits() {
        // Civ 0 founded at tick 12; the final committed tick is 42 ⇒ founding 12/365 ≈ 0.03 orbits,
        // lived (42-12)/365 = 30/365 ≈ 0.08 orbits — derived per-world (M75-ORBITAL-TIME).
        let rec = record_with(1, vec![8], &[12]);
        let out = render_history(&rec);
        assert!(out.contains("founding tick: 12"), "{out}");
        assert!(
            out.contains("founding ~0.03 orbits / lived ~0.08 orbits of this world"),
            "{out}"
        );
    }

    #[test]
    fn unmodeled_planet_card_suppresses_the_orbits_lines() {
        // A genesis `modeled == false` has no honest period ⇒ neither the planet local-time line nor
        // the per-civ orbits line is emitted (D-001/D-056 — never fabricate against a baseline).
        let mut rec = record_with(1, vec![8], &[12]);
        if let Some(EventView::Keyframe { render_state, .. }) = rec
            .events
            .iter_mut()
            .find(|e| matches!(e, EventView::Keyframe { .. }))
        {
            render_state.global.planet_card.modeled = false;
        }
        let out = render_history(&rec);
        assert!(!out.contains("local time:"), "{out}");
        assert!(!out.contains("orbits of this world"), "{out}");
        assert!(out.contains("planet card: not modeled"), "{out}");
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

    fn pair_beat(label: u16, tick: u64, subject_civ: u16, object_civ: u16) -> EventView {
        EventView::Beat {
            archetype_label: label,
            subject_civ,
            tick,
            cause: 0,
            object_civ,
        }
    }

    #[test]
    fn concurrent_wars_are_grouped_by_pair_not_merged() {
        let mut rec = record_with(4, vec![8; 16], &[0, 0, 0, 0]);
        rec.events = vec![
            pair_beat(CIV_WAR_DECLARED, 10, 0, 1),
            pair_beat(CIV_WAR_DECLARED, 12, 3, 2),
            pair_beat(CIV_BATTLE, 15, 1, 0),
            pair_beat(CIV_BATTLE, 16, 2, 3),
            pair_beat(CIV_BATTLE, 17, 2, 3),
            pair_beat(CIV_PEACE, 20, 0, 1),
            pair_beat(CIV_WAR_DECLARED, 30, 1, 0),
            pair_beat(CIV_BREAKAWAY, 40, 3, 2),
        ];
        let wars = war_episodes(&rec);
        assert_eq!(
            wars,
            vec![
                WarEpisode {
                    a: 0,
                    b: 1,
                    declared: Some((0, 10)),
                    battles_won: [0, 1],
                    peace: Some(20),
                },
                WarEpisode {
                    a: 2,
                    b: 3,
                    declared: Some((3, 12)),
                    battles_won: [2, 0],
                    peace: None,
                },
                WarEpisode {
                    a: 0,
                    b: 1,
                    declared: Some((1, 30)),
                    battles_won: [0, 0],
                    peace: None,
                },
            ]
        );
        let out = render_history(&rec);
        assert!(out.contains("civilization 0 vs civilization 1: declared by civilization 0 at tick 10; 1 battle(s) (civilization 0 won 0, civilization 1 won 1); peace at tick 20"), "{out}");
        assert!(out.contains("civilization 2 vs civilization 3: declared by civilization 3 at tick 12; 2 battle(s) (civilization 2 won 2, civilization 3 won 0); still at war"), "{out}");
        assert!(
            out.contains(
                "-- BREAKAWAYS --\n  tick 40: civilization 3 broke away from civilization 2"
            ),
            "{out}"
        );
        assert!(
            out.contains("(0x5109) — civilization 3 declared war on civilization 2"),
            "{out}"
        );
    }

    #[test]
    fn collapse_reason_and_civ_ties_are_named() {
        let mut rec = record_with(2, vec![8; 4], &[0, 0]);
        if let EventView::Keyframe { render_state, .. } = &mut rec.events[2] {
            render_state.civs[1].cohesion = 0.4;
            render_state.civs[1].parent = Some(0);
            render_state.civs[1].at_war_with = vec![0];
        }
        rec.events.push(EventView::Beat {
            archetype_label: 0x5101,
            subject_civ: 1,
            tick: 50,
            cause: 8,
            object_civ: NO_CIV,
        });
        let out = render_history(&rec);
        assert!(
            out.contains("civilization 1 collapsed (food crisis)"),
            "{out}"
        );
        assert!(
            out.contains(
                "cohesion: 0.40 | broke away from civilization 0 | at war with civilization 0"
            ),
            "{out}"
        );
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
    fn planet_card_modeled_scalars_are_surfaced() {
        // PLANET-CARD-SCALARS (D-056/D-062, feed v3): a MODELED planet card surfaces the 4 committed
        // scalars (moon count / axial obliquity / day length / orbital period) with their real values
        // (read VERBATIM through fmt_f64 — deterministic). The fixture seeds moons 2, obliquity 23.5,
        // day length 24, orbital period 365.
        let rec = record_with(1, vec![8], &[0]);
        let out = render_history(&rec);
        assert!(
            out.contains(
                "planet card: moons 2 | axial obliquity 23.500000° | day length 24.000000 | orbital period 365.000000"
            ),
            "{out}"
        );
        // The honest free-oxygen value is surfaced too.
        assert!(out.contains("free-oxygen 0.210000"), "{out}");
    }

    #[test]
    fn planet_card_not_modeled_is_honest() {
        // A genesis `modeled == false` still renders the honest deferred-scalars framing (never
        // fabricating the scalars) — the modeled / not-modeled branch select is load-bearing.
        let mut g = empty_global(1, 2);
        g.planet_card = PlanetCardView {
            modeled: false,
            moon_count: 0,
            axial_obliquity_deg: 0.0,
            day_length: 0.0,
            orbital_period: 0.0,
        };
        let state = RenderStateView {
            global: g,
            map: empty_map(),
            biosphere: vec![],
            civs: vec![seeded_civ(0)],
            standing_relations: vec![8],
            knowledge: vec![],
            figures: vec![],
        };
        let rec = RecordView {
            header: header(),
            events: vec![
                EventView::Keyframe {
                    macro_tick: 1,
                    epoch: "civilizational".to_string(),
                    render_state: state,
                },
                EventView::RunEnd,
            ],
        };
        let out = render_history(&rec);
        assert!(out.contains("planet card: not modeled"), "{out}");
        assert!(!out.contains("planet card: moons"), "{out}");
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
        let bytes = ages_cli::run_to_bytes(
            7,
            Some(16),
            ages_cli::DEFAULT_STEPS,
            ages_cli::ConstantsProfile::Default,
        )
        .unwrap();
        let text = String::from_utf8(bytes).unwrap();
        let rec = crate::feed_read::parse_record(&text).unwrap();
        let a = render_history(&rec);
        let b = render_history(&rec);
        assert_eq!(a, b, "real-record history is byte-identical");
        assert!(a.contains("= WRITTEN HISTORY ="), "{a}");
        assert!(a.contains("-- THE PLANET --"), "{a}");
        assert!(a.contains("-- THE SPECIES (biosphere) --"), "{a}");
    }

    /// The SPECIES section aggregates (sums) biomass + per-trophic population across cells and counts
    /// filled slots EXACTLY. Pinning the EXACT summed values kills the `+=`→`-=`/`*=` accumulator
    /// mutants (168/169/172/174/176), BOTH `> 0.0` filled-slot guards AND the `||` between them (171),
    /// the trophic `== 0` branch select (173), and the focal-lineage `find(!empty)` `delete !` (203).
    #[test]
    fn species_section_aggregates_biomass_and_population_exactly() {
        // The slot set is engineered so each guard is INDEPENDENTLY load-bearing:
        //   - a biomass-ONLY slot (pop 0, biomass 7): filled via `biomass > 0.0` alone — an `||`→`&&`
        //     flip (needs BOTH) OR a `biomass > 0.0`→`< 0.0` flip drops it;
        //   - a population-ONLY slot (pop 50, biomass 0): filled via `population > 0.0` alone — an
        //     `||`→`&&` flip OR a `population > 0.0`→`< 0.0` flip drops it (and removes 50 from producers).
        // Cell A is FIRST and has EMPTY slots: the focal-lineage `find(|c| !c.slots.is_empty())` must
        // skip it and land on cell B (focal_lineage 9). Deleting the `!` finds cell A (focal 0) instead.
        // The slot set is engineered so EACH boundary flip of the `> 0.0` filled-guards changes the
        // EXACT filled count and/or the producer-pop sum: two biomass-only slots + one all-zero slot
        // means `<` drops both biomass-only (count -2), `==` swaps them for the all-zero (count -1),
        // and `>=` ADDS the all-zero (count +1) — three distinct deltas, so none survives.
        let biosphere = vec![
            bcell(10.0, 4.0, vec![]), // first cell, EMPTY slots, focal 0 (the delete-! decoy)
            {
                let mut c = bcell(
                    5.0,
                    2.0,
                    vec![
                        slot(0, 0, 100.0, 1.0), // producer, both > 0
                        slot(1, 1, 20.0, 1.0), // CONSUMER (trophic 1), pop 20 → non-zero consumer_pop
                        slot(2, 0, 50.0, 0.0), // producer, population-ONLY (biomass 0)
                        slot(3, 1, 7.0, 0.0), // consumer, population-ONLY → consumer_pop also via pop guard
                        slot(4, 0, 0.0, 9.0), // producer, biomass-ONLY #1 (pop 0)
                        slot(5, 0, 0.0, 3.0), // producer, biomass-ONLY #2 (pop 0)
                        slot(6, 0, 0.0, 0.0), // all-zero → unfilled with `>`, the `>=`/`==` discriminator
                    ],
                );
                c.focal_lineage = 9;
                c
            },
        ];
        let rec = record_with_biosphere(1, vec![8], &[0], biosphere);
        let out = render_history(&rec);
        // Producer biomass = 10 + 5 = 15; heterotroph biomass = 4 + 2 = 6 (kills 168/169 += mutants).
        assert!(
            out.contains("producer biomass: 15.000000 | heterotroph biomass: 6.000000"),
            "{out}"
        );
        // Producer population = 100 + 50 = 150 (trophic-0 slots; the biomass-only producers add 0);
        // consumer population = 20 + 7 = 27. The NON-ZERO consumer sum kills the 176 `+=`→`-=`/`*=`
        // mutants (a zero sum hid them); the 174 producer `+=` + the 173 trophic select are pinned by
        // producers=150. The pop-only slots land in their tiers ONLY if the `population > 0.0` guard holds.
        assert!(
            out.contains("trophic split (population): producers 150.000000 | consumers 27.000000"),
            "{out}"
        );
        // Exactly 6 filled slots (s0..s5); the 7th (all-zero) is unfilled. A `<` flip drops the two
        // biomass-only slots (→4), an `==` flip swaps them for the all-zero (→5), a `>=` flip adds the
        // all-zero (→7), and an `||`→`&&` flip drops every single-field slot (→2) — all ≠ 6.
        assert!(
            out.contains("living lineage slots across 2 cells: 6"),
            "{out}"
        );
        // The focal lineage comes from cell B (the first cell with NON-empty slots): focal 9. Deleting
        // the `!` in `find(|c| !c.slots.is_empty())` lands on cell A (focal 0) instead.
        assert!(out.contains("focal lineage slot: 9"), "{out}");
    }

    /// The belief paragraph: the worldview comma-join (273 `i > 0`) and the religion `== 0` branch
    /// (280) both change rendered TEXT. Assert the EXACT worldview string + each religion branch.
    #[test]
    fn belief_worldview_join_and_religion_branch_are_exact() {
        // religion 7 (non-zero) → "religion #7"; worldview [1,2,3] → "1,2,3" (comma between, not "12,3"
        // which a `i == 0` flip produces, nor "1,2,3," extremes).
        let rec = record_with(1, vec![8], &[0]);
        let out = render_history(&rec);
        assert!(out.contains("religion #7"), "{out}");
        assert!(out.contains("worldview [1,2,3]"), "{out}");
        assert!(
            !out.contains("worldview [12,3]"),
            "i>0 flipped to i==0: {out}"
        );

        // religion 0 → the secular branch (kills the 280 `== 0`→`!= 0` flip).
        let mut civ = seeded_civ(0);
        civ.belief.religion = 0;
        let state = RenderStateView {
            global: empty_global(1, 2),
            map: empty_map(),
            biosphere: vec![],
            civs: vec![civ],
            standing_relations: vec![8],
            knowledge: vec![],
            figures: vec![],
        };
        let rec2 = RecordView {
            header: header(),
            events: vec![
                EventView::Keyframe {
                    macro_tick: 1,
                    epoch: "civilizational".to_string(),
                    render_state: state,
                },
                EventView::RunEnd,
            ],
        };
        let out2 = render_history(&rec2);
        assert!(out2.contains("secular (none)"), "{out2}");
        assert!(!out2.contains("religion #0"), "{out2}");
    }

    /// The collapse memorial co-dominant detection (322 `*p == dominant`): with a tied dominant
    /// pressure the memorial names co-dominant pressures; with distinct pressures it does not. Flipping
    /// `==`→`!=` inverts which fixture produces the co-dominant clause.
    #[test]
    fn collapse_memorial_detects_co_dominant_pressures() {
        // Distinct pressures (seeded_civ): no co-dominant → "fell chiefly to <p>" with no "(and N ...)".
        let rec = record_with(1, vec![8], &[0]);
        let out = render_history(&rec);
        assert!(
            out.contains("memorial: fell chiefly to social_fracture"),
            "{out}"
        );
        assert!(
            !out.contains("co-dominant pressure"),
            "distinct pressures → no co-dominant: {out}"
        );

        // Tied dominant pressure: pressures[0] == pressures[1] → ONE co-dominant.
        let mut civ = seeded_civ(0);
        civ.collapse.pressures = vec![
            "famine".to_string(),
            "famine".to_string(),
            "war".to_string(),
        ];
        let state = RenderStateView {
            global: empty_global(1, 2),
            map: empty_map(),
            biosphere: vec![],
            civs: vec![civ],
            standing_relations: vec![8],
            knowledge: vec![],
            figures: vec![],
        };
        let rec2 = RecordView {
            header: header(),
            events: vec![
                EventView::Keyframe {
                    macro_tick: 1,
                    epoch: "civilizational".to_string(),
                    render_state: state,
                },
                EventView::RunEnd,
            ],
        };
        let out2 = render_history(&rec2);
        assert!(
            out2.contains("fell chiefly to famine (and 1 co-dominant pressure(s))"),
            "tied dominant → co-dominant clause: {out2}"
        );
    }

    /// standing-relations separator (352 `!line.is_empty()`): with THREE civs, civ 0's line lists two
    /// others joined by " | ". Deleting the `!` drops the separator (or doubles it). Assert the exact
    /// joined form so the guard is load-bearing.
    #[test]
    fn standing_relations_join_separator_is_load_bearing() {
        // 3 civs. civ 0 -> civ 1 = 12 (warm), civ 0 -> civ 2 = 2 (hostile). Matrix idx a*3+b.
        // Row 0: [-, 12, 2]; rows 1,2 neutral 8s.
        let matrix = vec![8, 12, 2, 8, 8, 8, 8, 8, 8];
        let rec = record_with(3, matrix, &[0, 0, 0]);
        let out = render_history(&rec);
        assert!(
            out.contains(
                "standing relations: civ 1: warm (trade partner) | civ 2: hostile (rivalry)"
            ),
            "the two stances must be joined by ' | ' (kills the delete-! separator mutant): {out}"
        );
    }

    /// `stance_band` arm 4..=6 ("cool") is the previously-unasserted band (371). Assert every band's
    /// representative level maps to its EXACT string so deleting any arm is caught.
    #[test]
    fn stance_band_every_range_maps_to_its_string() {
        assert_eq!(stance_band(0), "hostile (rivalry)");
        assert_eq!(stance_band(3), "hostile (rivalry)");
        assert_eq!(stance_band(4), "cool"); // arm 4..=6 — previously unasserted
        assert_eq!(stance_band(5), "cool");
        assert_eq!(stance_band(6), "cool");
        assert_eq!(stance_band(7), "neutral");
        assert_eq!(stance_band(9), "neutral");
        assert_eq!(stance_band(10), "warm (trade partner)");
        assert_eq!(stance_band(12), "warm (trade partner)");
        assert_eq!(stance_band(13), "allied");
    }

    #[test]
    fn figures_render_individual_arcs_and_an_honest_empty_fallback() {
        // DEPTH-FIGURE-ARCS: an empty cast renders the honest "no notable figures" framing (NF-7); a
        // populated cast renders each occupied slot as its OWN arc (archetype + civ + prominence), not a
        // bare census count, plus the live/remembered tally.
        // (1) Empty cast → honest fallback.
        let rec_empty = record_with(1, vec![8], &[0]);
        let out_empty = render_history(&rec_empty);
        assert!(out_empty.contains("-- NOTABLE FIGURES --"), "{out_empty}");
        assert!(
            out_empty.contains("no notable figures promoted"),
            "honest empty fallback: {out_empty}"
        );

        // (2) Populated cast → individual arcs (a Live prophet + a Retired record-ref).
        let state = RenderStateView {
            global: empty_global(1, 2),
            map: empty_map(),
            biosphere: vec![],
            civs: vec![seeded_civ(0)],
            standing_relations: vec![8],
            knowledge: vec![],
            figures: vec![
                FigureView::Live {
                    civ: 3,
                    content_key: 99,
                    promoted_at: 12,
                    role: "prophet".to_string(),
                    prominence: "epochal".to_string(),
                },
                FigureView::Retired { record_ref: 77 },
            ],
        };
        let rec = RecordView {
            header: header(),
            events: vec![
                EventView::Keyframe {
                    macro_tick: 12,
                    epoch: "civilizational".to_string(),
                    render_state: state,
                },
                EventView::RunEnd,
            ],
        };
        let out = render_history(&rec);
        // The Live arc surfaces the figure's NAME + archetype + civ + prominence VERBATIM (an individual
        // arc, not a count). The name is the deterministic decode of content_key 99.
        assert!(
            out.contains(&format!(
                "{} the prophet of civilization 3 — epochal prominence (promoted tick 12)",
                crate::fmt::figure_name(99)
            )),
            "{out}"
        );
        // The Retired slot is rendered + the live/remembered tally is exact.
        assert!(out.contains("a retired figure, remembered"), "{out}");
        assert!(
            out.contains("the cast holds 1 living figure(s) and 1 remembered."),
            "{out}"
        );
    }
}
