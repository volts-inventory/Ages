//! The selected-civ DETAIL pane (S-6) — culture / diplomacy labels over the mirrored civ aggregates,
//! plus the S-6 selection-lifecycle MEMORIAL.
//!
//! # What this pane renders
//!
//! For the SELECTED civ (K-5) it shows renderer-side derived labels (G-1 / N-9), NEVER typed kernel
//! facts:
//!
//! * culture (S-2): a dominant cosmology axis (slow-drift) and a dominant religion axis
//!   (fast-divergent), surfaced past a deadband so noise doesn't flicker — here the deadband is the
//!   coarse qualitative worldview band the feed already commits (the projection IS the band), so a
//!   sub-band wobble never changes the label;
//! * diplomacy (S-3): the civ's STANDING-RELATION bands toward other civs — ALLIANCE / RIVALRY /
//!   TRADE-PARTNER / NEUTRAL (E-1a) — listed as notable non-neutral pairs, plus the active-war marker;
//! * the mirrored aggregates (cohesion / life-expectancy / surplus-reserve bands, dogmatism, tool
//!   count, claimed cells), read VERBATIM as the renderer-side labels over the group aggregate.
//!
//! # The S-6 selection lifecycle (memorial)
//!
//! When the SELECTED civ leaves the active set (dies / collapses), the detail pane shows a ONE-BEAT
//! read-only memorial — `"‹civ› collapsed in ‹year›"` with the founding/collapse years, final-population
//! band, collapse SEVERITY, and the DOMINANT PRESSURE(S) (the top-ranked named pressures from the
//! collapse beat's deterministically-ordered pressure vector, NOT a singular cause). The memorial is
//! shown until the next selection move OR at most [`MEMORIAL_MAX_FRAMES`] UI frames, whichever first;
//! then the selection RE-CLAMPS to the same ordinal position in the new active list (handled by the
//! [`SidebarModel`](crate::panes::sidebar::SidebarModel)) or to `None` if the list is now empty (then
//! the S-5 placeholder path applies). In replay the same transition fires at the tick the collapse beat
//! is read — deterministically from the feed.
//!
//! This pane holds only the small memorial display cursor (D-3 / G-7): it never touches the feed or the
//! run.

use ages_tellings::feed_read::{CivRenderView, CollapseScalarView};

use crate::panes::sidebar::{civ_name, most_hostile_relation, RelationBand};
use crate::width::{truncate_to_width, WAR_MARK};

/// The bounded memorial interval N (S-6(b)) — the memorial is shown for at most this many UI poll
/// frames (default `90 ≈ 3s at 30fps`, a render constant) before the selection re-clamps.
pub const MEMORIAL_MAX_FRAMES: u32 = 90;

/// A captured one-beat MEMORIAL for a collapsed civ (S-6(a)) — the final committed state read from the
/// collapse beat, NOT a live detail. Held by [`DetailModel`] until the memorial interval elapses or the
/// selection moves.
#[derive(Clone, Debug, PartialEq)]
pub struct Memorial {
    /// The collapsed civ's ordinal at the moment it left the active set (for the title).
    pub civ_index: usize,
    /// The civ's founding year/tick (D-062), read from the final committed state.
    pub founding_tick: u32,
    /// The collapse year/tick — the macro-tick of the keyframe at which the civ left the active set.
    pub collapse_tick: u64,
    /// The collapse-severity band (tag string — read VERBATIM from the collapse scalar).
    pub severity: String,
    /// The final-population band (tag string — read VERBATIM).
    pub final_population: String,
    /// The DOMINANT PRESSURE(S): the top-ranked named pressures from the collapse beat's
    /// deterministically-ordered ranked pressure vector (NOT a singular cause). Bounded to a few.
    pub dominant_pressures: Vec<String>,
}

impl Memorial {
    /// Capture a memorial from a civ's FINAL committed aggregates at the collapse keyframe (S-6(a)).
    /// `collapse_tick` is that keyframe's macro-tick (the "collapsed in ‹year›" value).
    ///
    /// The dominant pressures are the LEADING entries of the collapse beat's ranked pressure vector,
    /// dropping the `"none"` sentinel and capping the list so the memorial stays bounded.
    #[must_use]
    pub fn capture(civ_index: usize, civ: &CivRenderView, collapse_tick: u64) -> Self {
        Self {
            civ_index,
            founding_tick: civ.state.founding_tick,
            collapse_tick,
            severity: civ.collapse.severity.clone(),
            final_population: civ.collapse.final_population.clone(),
            dominant_pressures: dominant_pressures(&civ.collapse),
        }
    }
}

/// Extract the DOMINANT PRESSURE(S) (S-6(a)) from a collapse scalar — the top-ranked named pressures in
/// the deterministically-ordered ranked vector, dropping the `"none"` sentinel, capped at 3 so the
/// memorial line stays bounded. The vector order IS the ranking (`pressures[0]` is dominant), so this
/// is a deterministic prefix, never a re-sort.
#[must_use]
pub fn dominant_pressures(collapse: &CollapseScalarView) -> Vec<String> {
    collapse
        .pressures
        .iter()
        .filter(|p| p.as_str() != "none")
        .take(3)
        .cloned()
        .collect()
}

/// The selected-civ detail pane model (S-6): the memorial display cursor. Held by the orchestrator
/// across frames. Stores NO world state — only the captured memorial (a snapshot of final committed
/// labels) and its remaining display frames (G-7 / D-3).
#[derive(Clone, Debug, Default)]
pub struct DetailModel {
    /// The active memorial, if a selected civ just collapsed (S-6(a)). `None` in the normal live-detail
    /// state.
    memorial: Option<Memorial>,
    /// Remaining UI frames the memorial is shown for (S-6(b)) — counts down to 0, then the memorial
    /// clears and the selection re-clamps. `0` when no memorial is active.
    memorial_frames_left: u32,
}

impl DetailModel {
    /// A fresh detail model — no memorial, live-detail state.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Begin a one-beat memorial for a collapsed selected civ (S-6(a)) — captured at the collapse
    /// keyframe, shown for [`MEMORIAL_MAX_FRAMES`] frames or until the next selection move.
    pub fn begin_memorial(&mut self, memorial: Memorial) {
        self.memorial = Some(memorial);
        self.memorial_frames_left = MEMORIAL_MAX_FRAMES;
    }

    /// Is a memorial currently being shown (S-6)?
    #[must_use]
    pub const fn has_memorial(&self) -> bool {
        self.memorial.is_some()
    }

    /// Advance one UI frame (the T-5 poll cadence). Counts the memorial down; when it reaches 0 the
    /// memorial CLEARS (S-6(b): "at most N frames"). Idempotent once cleared. The caller re-clamps the
    /// selection (via [`SidebarModel`](crate::panes::sidebar::SidebarModel)) once this returns the
    /// memorial has ended.
    ///
    /// Returns `true` when the memorial JUST ended on this tick (so the caller re-clamps the selection).
    pub fn tick(&mut self) -> bool {
        if self.memorial.is_none() {
            return false;
        }
        self.memorial_frames_left = self.memorial_frames_left.saturating_sub(1);
        if self.memorial_frames_left == 0 {
            self.memorial = None;
            return true; // memorial ended this tick.
        }
        false
    }

    /// Clear the memorial because the selection moved (S-6(b): "until the next selection move"). The
    /// caller calls this on any K-5/K-6 selection move.
    pub fn clear_memorial(&mut self) {
        self.memorial = None;
        self.memorial_frames_left = 0;
    }

    /// Render the detail-pane LINES for the current state, each HARD-TRUNCATED to `panel_width`.
    ///
    /// * A memorial is active ⇒ the read-only memorial card (S-6(a)) — never a live detail for a civ no
    ///   longer in the active set.
    /// * `selected` is `Some(civ)` ⇒ the live detail (culture + diplomacy labels over the aggregates).
    /// * `selected` is `None` ⇒ the S-5 / S-6 "no selection" placeholder.
    ///
    /// `civs` / `standing_relations` are the current mirrored aggregates (for the diplomacy bands).
    #[must_use]
    pub fn detail_lines(
        &self,
        selected: Option<usize>,
        civs: &[CivRenderView],
        standing_relations: &[u8],
        panel_width: usize,
    ) -> Vec<String> {
        if let Some(memorial) = &self.memorial {
            return memorial_lines(memorial, panel_width);
        }
        let Some(index) = selected else {
            return vec![truncate_to_width("No civ selected", panel_width)];
        };
        let Some(civ) = civs.get(index) else {
            // Defensive: a stale selection past the active set with no memorial — show nothing live.
            return vec![truncate_to_width("No civ selected", panel_width)];
        };
        live_detail_lines(index, civ, civs.len(), standing_relations, panel_width)
    }
}

/// Render the read-only MEMORIAL card (S-6(a)), hard-truncated to `panel_width`.
fn memorial_lines(memorial: &Memorial, panel_width: usize) -> Vec<String> {
    let name = civ_name(memorial.civ_index);
    let pressures = if memorial.dominant_pressures.is_empty() {
        "unattributed".to_string()
    } else {
        memorial.dominant_pressures.join(", ")
    };
    let raw = [
        format!("{name} collapsed in {}", memorial.collapse_tick),
        format!(
            "founded {} — fell {}",
            memorial.founding_tick, memorial.collapse_tick
        ),
        format!("severity {}", memorial.severity),
        format!("final pop {}", memorial.final_population),
        format!("pressures: {pressures}"),
    ];
    raw.iter()
        .map(|l| truncate_to_width(l, panel_width))
        .collect()
}

/// Render the LIVE detail (S-2 culture + S-3 diplomacy) for civ `index`, hard-truncated to
/// `panel_width`. Every label is a renderer-side name over the mirrored group aggregate (G-1 / N-9).
fn live_detail_lines(
    index: usize,
    civ: &CivRenderView,
    n_civ: usize,
    standing_relations: &[u8],
    panel_width: usize,
) -> Vec<String> {
    let name = civ_name(index);
    // S-2 culture: the dominant cosmology axis (slow-drift) is a renderer label over the worldview
    // aggregate; the dominant religion axis (fast-divergent) is the committed religion id surfaced as a
    // band. The coarse qualitative bands the feed commits ARE the deadband (a sub-band wobble can't
    // change the label).
    let cosmology = cosmology_axis_label(&civ.belief.worldview);
    let religion = religion_axis_label(civ.belief.religion);
    // S-3 diplomacy: the most-hostile non-neutral band toward another civ + the active-war marker.
    let (band, counterpart) = most_hostile_relation(index, n_civ, standing_relations);

    let mut lines = Vec::with_capacity(7);
    lines.push(truncate_to_width(&name, panel_width));
    lines.push(truncate_to_width(
        &format!("cohesion {}", civ.state.cohesion),
        panel_width,
    ));
    lines.push(truncate_to_width(
        &format!("life exp {}", civ.state.life_expectancy),
        panel_width,
    ));
    lines.push(truncate_to_width(
        &format!("surplus {}", civ.state.surplus_reserve),
        panel_width,
    ));
    lines.push(truncate_to_width(
        &format!("cosmology {cosmology}"),
        panel_width,
    ));
    lines.push(truncate_to_width(
        &format!("religion {religion}"),
        panel_width,
    ));
    lines.push(truncate_to_width(
        &diplomacy_line(band, counterpart),
        panel_width,
    ));
    lines
}

/// The S-3 diplomacy line — the most-hostile non-neutral band toward another civ, with the active-war
/// marker for the war band (the width-2 [`WAR_MARK`], free text, accounted by [`truncate_to_width`]).
fn diplomacy_line(band: RelationBand, counterpart: Option<usize>) -> String {
    match counterpart {
        Some(other) => {
            let rival = civ_name(other);
            if band.is_war() {
                // S-3 active war: `⚔ war: <rival>` — the FE0F width-2 mark in free text (G-5a).
                format!("{WAR_MARK} war: {rival}")
            } else {
                format!("{}: {rival}", band.label())
            }
        }
        None => "diplomacy: NEUTRAL".to_string(),
    }
}

/// A renderer-side DOMINANT COSMOLOGY AXIS label (S-2, slow-drift) over the committed coarse worldview
/// band vector — the index of the strongest component, named as an axis. Renderer templating (NOT a
/// kernel axis record): with an empty/flat worldview it reads "undefined".
#[must_use]
pub fn cosmology_axis_label(worldview: &[u8]) -> &'static str {
    // The dominant axis is the strongest committed worldview component (ties broken by lowest index for
    // determinism). The labels are a fixed renderer template over the versioned basis position.
    const AXES: [&str; 4] = ["material", "animist", "transcendent", "ancestral"];
    let mut best_idx = 0usize;
    let mut best_val = 0u8;
    let mut any = false;
    for (i, &v) in worldview.iter().enumerate() {
        if !any || v > best_val {
            best_val = v;
            best_idx = i;
            any = true;
        }
    }
    if !any || best_val == 0 {
        return "undefined";
    }
    AXES[best_idx % AXES.len()]
}

/// A renderer-side DOMINANT RELIGION AXIS label (S-2, fast-divergent) over the committed religion id —
/// `0` is the secular / none state, otherwise a named axis bucketed from the id. Renderer templating
/// (NOT a kernel axis record).
#[must_use]
pub fn religion_axis_label(religion: u16) -> &'static str {
    const AXES: [&str; 4] = ["folk", "organized", "mystic", "reformed"];
    if religion == 0 {
        return "secular";
    }
    AXES[usize::from(religion) % AXES.len()]
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use ages_tellings::feed_read::{parse_record, EventView, RenderStateView};

    fn snapshot_with_civ() -> RenderStateView {
        let kf = r#"{"type":"Keyframe","macro_tick":42,"epoch":"civilizational","render_state":{"global":{"activity":0.625,"catastrophe_open":true,"tectonic_mode":"mobile","climate_mode":"snowball","dynamo_state":"on","n_civ":1,"n_cells":2,"atmosphere":{"atmospheric_volatile":0.1,"free_oxygen":0.2,"atmospheric_co2":0.3,"mean_pressure":1.0},"planet_card":{"modeled":true,"moon_count":2,"axial_obliquity_deg":23.5,"day_length":24.0,"orbital_period":365.0}},"map":{"surface_temp":[288.5,300.25],"albedo":[0.1,0.2],"pressure":[1.0,1.5],"sea_level":[0.0,0.0],"continental_area":[0.0,0.0],"radiation_dose":[0.0,0.0],"mineral_stocks":[0.0,0.0],"nutrient":[0.0,0.0],"gpp":[0.4,0.5],"population":[0.0,0.0],"carrying_capacity":[0.4,0.5],"influence_peak":[0,1],"mortality":[0.01,0.02]},"biosphere":[],"civs":[{"state":{"institutions":"developed","cohesion":"nascent","complexity":"nascent","influence_level":2,"phase":"mature","surplus_reserve":"surplus","life_expectancy":"high","founding_tick":12},"collapse":{"severity":"severe","survivor_fraction":"few","final_population":"low","pressures":["social_fracture","none"]},"belief":{"worldview":[1,2,3],"dogmatism":"high","cultural_distance":"low","religion":7},"dogmatism_accumulator":5,"capability":[255,0],"claimed_cell_count":2,"tool_count":8,"population":1234.5}],"standing_relations":[128],"knowledge":[],"figures":[]}}"#;
        let header = format!(
            r#"{{"record":"header","header_schema_version":1,"seed":7,"n_cells":2,"planet_radius":1.0,"step_floor":1.0,"reduction_partition_count":1,"engine_order_version":1,"draw_schema_version":1,"constants_content_fp":0,"build_platform_fp":0,"feed_schema_version":{}}}"#,
            ages_tellings::feed_read::supported_feed_schema_version()
        );
        let mini = format!("{header}\n{kf}\n");
        let record = parse_record(&mini).unwrap();
        record
            .events
            .into_iter()
            .find_map(|e| match e {
                EventView::Keyframe { render_state, .. } => Some(render_state),
                _ => None,
            })
            .unwrap()
    }

    #[test]
    fn live_detail_renders_culture_and_diplomacy() {
        let snap = snapshot_with_civ();
        let model = DetailModel::new();
        let lines = model.detail_lines(Some(0), &snap.civs, &snap.standing_relations, 30);
        assert!(!lines.is_empty());
        assert!(lines.iter().any(|l| l.contains("cohesion")));
        assert!(lines.iter().any(|l| l.contains("cosmology")));
        assert!(lines.iter().any(|l| l.contains("religion")));
        for l in &lines {
            assert!(crate::width::str_width(l) <= 30);
        }
    }

    #[test]
    fn no_selection_renders_placeholder() {
        let model = DetailModel::new();
        let lines = model.detail_lines(None, &[], &[], 30);
        assert_eq!(lines.len(), 1);
        assert!(lines[0].contains("No civ selected"));
    }

    #[test]
    fn memorial_shows_pressures_and_years_then_expires() {
        let snap = snapshot_with_civ();
        let civ = &snap.civs[0];
        let mut model = DetailModel::new();
        model.begin_memorial(Memorial::capture(0, civ, 99));
        assert!(model.has_memorial());
        let lines = model.detail_lines(None, &[], &[], 40);
        assert!(lines[0].contains("collapsed in 99"));
        // The dominant pressure is surfaced (the "none" sentinel dropped).
        assert!(lines.iter().any(|l| l.contains("social_fracture")));
        assert!(!lines.iter().any(|l| l.contains("none")));
        // The memorial counts down and clears after exactly MEMORIAL_MAX_FRAMES ticks.
        for _ in 0..(MEMORIAL_MAX_FRAMES - 1) {
            assert!(!model.tick());
        }
        assert!(model.tick(), "memorial ends on the final tick");
        assert!(!model.has_memorial());
        // Ticking a cleared memorial is a defined no-op (no underflow).
        assert!(!model.tick());
    }

    #[test]
    fn selection_move_clears_memorial() {
        let snap = snapshot_with_civ();
        let mut model = DetailModel::new();
        model.begin_memorial(Memorial::capture(0, &snap.civs[0], 50));
        assert!(model.has_memorial());
        model.clear_memorial();
        assert!(!model.has_memorial());
    }

    #[test]
    fn axis_labels_are_renderer_side_and_total() {
        assert_eq!(cosmology_axis_label(&[]), "undefined");
        assert_eq!(cosmology_axis_label(&[0, 0, 0]), "undefined");
        assert_eq!(cosmology_axis_label(&[1, 5, 2]), "animist"); // index 1 dominant
        assert_eq!(religion_axis_label(0), "secular");
        assert_ne!(religion_axis_label(7), "secular");
    }

    #[test]
    fn dominant_pressures_drops_none_and_caps() {
        let snap = snapshot_with_civ();
        let p = dominant_pressures(&snap.civs[0].collapse);
        assert_eq!(p, vec!["social_fracture".to_string()]);
    }
}
