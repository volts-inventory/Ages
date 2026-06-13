//! The per-civ SIDEBAR pane (S-1..S-5) — one line per active civ + the S-4 legend.
//!
//! # What this pane renders
//!
//! Per active civ (S-1), one HARD-TRUNCATED line carrying: a non-color capital-letter identity glyph
//! (M-5 — color is never the sole discriminator), the civ name, a status glyph, the population TREND
//! ARROW ([`crate::trend`], S-1/S-2), and key group-level aggregates (cohesion band, tool count,
//! claimed-cell count). When the civ sits in an active-war relation band (S-3) the line carries the
//! width-2 [`WAR_MARK`](crate::width::WAR_MARK), accounted for in the truncation budget so it never
//! bleeds into the map column (G-5a / L-8).
//!
//! Every value here is a renderer-side SUMMARY of the core's GROUP-LEVEL aggregates (cohesion band,
//! tool count, claimed cells, the stance bytes), NEVER a typed kernel fact (G-1 / N-9). The bands and
//! their thresholds are renderer templating choices.
//!
//! # The S-4 legend
//!
//! [`SidebarModel::legend_lines`] fills [`FrameContent::legend`](crate::compositor::FrameContent) with a
//! FIXED-ORDER key of the sidebar's status glyphs + the relation bands (S-4: the ordering is a canonical
//! declared order, NOT discovery order, so the legend is stable frame-to-frame and identical across
//! impls).
//!
//! # The 0-civ / 1-civ placeholder (S-5)
//!
//! With no civs, [`SidebarModel::sidebar_lines`] renders the `"No civilizations yet"` placeholder;
//! [`SidebarModel::select`] / [`SidebarModel::page`] are no-ops and the page math is DEFINED for 0 and 1
//! civ (no off-by-one, no division by zero in the page count — see [`SidebarModel::page_count`]).
//!
//! All paging / selection state lives here and is PURE display state (D-3 / G-7): it never touches the
//! feed or the run.

use ages_tellings::feed_read::CivRenderView;

use crate::trend::{population_trend, TrendArrow};
use crate::width::{fit_to_width, str_width, truncate_to_width, WAR_MARK};

/// The placeholder shown when no civ exists yet (S-5).
pub const NO_CIVS_PLACEHOLDER: &str = "No civilizations yet";

/// The number of civ rows shown per sidebar page (K-6 pagination). A render constant. Kept small so a
/// short sidebar panel never overflows its row budget; the orchestrator clips to the real row count
/// anyway (the compositor drops lines past the region height).
pub const CIVS_PER_PAGE: usize = 8;

/// A renderer-side STANDING-RELATION band (S-3 / E-1a) — a named band over the core's mirrored
/// leaky-accumulator stance byte, NOT a typed kernel relation fact (G-1). Ordered most-hostile first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelationBand {
    /// Active war — the most hostile band (carries the S-3 [`WAR_MARK`](crate::width::WAR_MARK)).
    War,
    /// A standing rivalry (hostile, short of open war).
    Rivalry,
    /// A neutral standing relation (the default band).
    Neutral,
    /// A standing trade-partner relation.
    TradePartner,
    /// A standing alliance — the most cooperative band.
    Alliance,
}

impl RelationBand {
    /// Classify a mirrored stance byte (`0` most hostile … `255` most cooperative) into a renderer-side
    /// band (E-1a). The thresholds are render constants (renderer templating, NOT kernel facts).
    ///
    /// The bands partition `0..=255` into five contiguous ranges so the classification is total and
    /// deterministic; a stance change only crosses a band boundary past these fixed thresholds, so
    /// leaky-accumulator noise inside a band does not flicker (the S-2 deadband idiom applied to bands).
    #[must_use]
    pub const fn from_stance(stance: u8) -> Self {
        match stance {
            0..=31 => RelationBand::War,
            32..=95 => RelationBand::Rivalry,
            96..=159 => RelationBand::Neutral,
            160..=223 => RelationBand::TradePartner,
            224..=255 => RelationBand::Alliance,
        }
    }

    /// The fixed renderer-side label for this band (S-3).
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            RelationBand::War => "WAR",
            RelationBand::Rivalry => "RIVALRY",
            RelationBand::Neutral => "NEUTRAL",
            RelationBand::TradePartner => "TRADE-PARTNER",
            RelationBand::Alliance => "ALLIANCE",
        }
    }

    /// Is this the active-war band (S-3 — the band that carries the [`WAR_MARK`])?
    #[must_use]
    pub const fn is_war(self) -> bool {
        matches!(self, RelationBand::War)
    }
}

/// The renderer-side non-color identity glyph for civ ordinal `index` (M-5) — `A`, `B`, … `Z`, then
/// `A`, `B`, … cyclically (the alphabet is the stable shape identity; color carries the rest).
///
/// Returns a single ASCII capital letter so the glyph is always display-width-1 (safe even where the
/// sidebar leads a tight column). Pure / total: any `usize` maps to a defined letter (no panic).
#[must_use]
pub fn civ_letter(index: usize) -> char {
    // 26 capital letters; cycle for the (rare) overflow case so the function stays total.
    // `index % 26` is in `0..26`, so `u8::try_from` always succeeds; the `unwrap_or` keeps the function
    // total (no panic, D-4) for the impossible failure branch.
    let offset = u8::try_from(index % 26).unwrap_or(0);
    char::from(b'A' + offset)
}

/// The renderer-side display NAME for civ ordinal `index` (the core carries no civ name — N-9). A stable
/// `"Civ <letter>"` label over the ordinal; the letter is the M-5 non-color identity.
#[must_use]
pub fn civ_name(index: usize) -> String {
    format!("Civ {}", civ_letter(index))
}

/// Classify the MOST HOSTILE standing-relation band this civ holds toward any OTHER civ (S-3), reading
/// the directional `standing_relations` matrix (`len == n_civ * n_civ`, indexed `a * n_civ + b`).
///
/// Returns the most-hostile band found (war beats rivalry beats neutral …), plus the ordinal of the
/// counterpart civ in that band (for the `war: <rival>` label). A self-pairing (`a == b`) is skipped.
/// With one civ (or a malformed-length matrix) there is no counterpart ⇒ `(Neutral, None)`.
#[must_use]
pub fn most_hostile_relation(
    civ_index: usize,
    n_civ: usize,
    standing_relations: &[u8],
) -> (RelationBand, Option<usize>) {
    // Guard the matrix shape: a malformed length (not n_civ^2) means we cannot index safely.
    if n_civ == 0 || standing_relations.len() != n_civ.saturating_mul(n_civ) || civ_index >= n_civ {
        return (RelationBand::Neutral, None);
    }
    let mut worst = RelationBand::Neutral; // a defined default if no OTHER civ is iterated.
                                           // Start above every band rank (the max is Alliance == 4) so the FIRST pairing — even an alliance —
                                           // registers a counterpart; subsequent more-hostile pairings then win the reduction.
    let mut worst_rank = u8::MAX;
    let mut counterpart = None;
    for other in 0..n_civ {
        if other == civ_index {
            continue;
        }
        // `civ_index * n_civ + other` is in-bounds: both `< n_civ` and len == n_civ^2.
        let stance = standing_relations[civ_index * n_civ + other];
        let band = RelationBand::from_stance(stance);
        let rank = relation_rank(band);
        if rank < worst_rank {
            worst_rank = rank;
            worst = band;
            counterpart = Some(other);
        }
    }
    // If everything was neutral-or-better and nothing more hostile than neutral was found, the
    // counterpart should only be surfaced for a NON-neutral band (S-3 lists notable NON-neutral pairs).
    if matches!(worst, RelationBand::Neutral) {
        (RelationBand::Neutral, None)
    } else {
        (worst, counterpart)
    }
}

/// A hostility rank (lower = more hostile) so the most-hostile band wins the [`most_hostile_relation`]
/// reduction deterministically.
const fn relation_rank(band: RelationBand) -> u8 {
    match band {
        RelationBand::War => 0,
        RelationBand::Rivalry => 1,
        RelationBand::Neutral => 2,
        RelationBand::TradePartner => 3,
        RelationBand::Alliance => 4,
    }
}

/// The per-civ sidebar pane model (S-1..S-5): the active civ list plus the PURE display selection /
/// pagination state (K-5 / K-6). Held by the orchestrator across frames; fed the latest mirrored civ
/// aggregates each frame.
///
/// Selection and page indices are CLAMPED on every render to the current civ count, so they are always
/// valid for 0, 1, or many civs (S-5 / S-6(c)). This struct stores NO world state — only the small
/// display cursors (G-7 / D-3).
#[derive(Clone, Debug, Default)]
pub struct SidebarModel {
    /// The selected civ ordinal (K-5). Clamped to `< civ_count` on render; meaningless (clamped to 0)
    /// when there are no civs.
    selected: usize,
    /// The current page index (K-6). Clamped to `< page_count` on render.
    page: usize,
}

impl SidebarModel {
    /// A fresh sidebar model — selection and page at the start.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The page count for `civ_count` civs (K-6) — DEFINED for 0 and 1 civ with NO division by zero
    /// (S-5). Zero civs ⇒ ONE (empty) page so the placeholder has a page to live on and `page` math
    /// never divides by zero.
    #[must_use]
    pub const fn page_count(civ_count: usize) -> usize {
        if civ_count == 0 {
            // One page even with no civs: the S-5 placeholder renders on it; page math stays defined
            // (no div-by-zero, no off-by-one). div_ceil below would also give 0 here, which we reject.
            return 1;
        }
        civ_count.div_ceil(CIVS_PER_PAGE)
    }

    /// The selected civ ordinal (K-5), clamped to the active set. `None` when there are no civs (the
    /// S-5 / S-6 "no selection" state).
    #[must_use]
    pub const fn selected(&self, civ_count: usize) -> Option<usize> {
        if civ_count == 0 {
            None
        } else if self.selected < civ_count {
            Some(self.selected)
        } else {
            // Re-clamp a stale selection to the LAST civ (S-6(c) — never points past the shrunk list).
            Some(civ_count - 1)
        }
    }

    /// The current page index (K-6), clamped to the page count for `civ_count`.
    #[must_use]
    pub const fn page(&self, civ_count: usize) -> usize {
        let pages = Self::page_count(civ_count);
        if self.page < pages {
            self.page
        } else {
            pages - 1 // `pages >= 1` always (page_count never returns 0), so no underflow.
        }
    }

    /// Move the selection to civ ordinal `index` (K-5). A NO-OP when there are no civs (S-5) or when
    /// `index` is out of range (defensive — the selection never lands past the active set). Also moves
    /// the page so the selected civ is visible.
    pub fn select(&mut self, index: usize, civ_count: usize) {
        if civ_count == 0 || index >= civ_count {
            return; // S-5: civ-select is a no-op with no civs / an out-of-range target.
        }
        self.selected = index;
        // Keep the selected civ on the visible page.
        self.page = index / CIVS_PER_PAGE;
    }

    /// Step the selection to the next civ (K-5), wrapping at the end. A NO-OP with no civs (S-5).
    pub fn select_next(&mut self, civ_count: usize) {
        if civ_count == 0 {
            return;
        }
        let current = self.selected.min(civ_count - 1);
        let next = (current + 1) % civ_count;
        self.select(next, civ_count);
    }

    /// Step the selection to the previous civ (K-5), wrapping at the start. A NO-OP with no civs (S-5).
    pub fn select_prev(&mut self, civ_count: usize) {
        if civ_count == 0 {
            return;
        }
        let current = self.selected.min(civ_count - 1);
        let prev = (current + civ_count - 1) % civ_count;
        self.select(prev, civ_count);
    }

    /// Turn to page `page` (K-6), clamped to the page count. A NO-OP with no civs (S-5: pagination is a
    /// no-op when the only page is the placeholder page).
    pub fn page_to(&mut self, page: usize, civ_count: usize) {
        if civ_count == 0 {
            return; // S-5: pagination is a no-op.
        }
        let pages = Self::page_count(civ_count);
        self.page = page.min(pages - 1); // pages >= 1, so no underflow.
    }

    /// Re-clamp the selection + page after the active set shrank (S-6(c)) — the selection stays at the
    /// same ORDINAL position in the new list (the civ that shifted into the slot), or is left clamped to
    /// the last civ; the page never points past the shrunk list. Idempotent; called each render.
    pub fn reclamp(&mut self, civ_count: usize) {
        if civ_count == 0 {
            self.selected = 0;
            self.page = 0;
            return;
        }
        if self.selected >= civ_count {
            self.selected = civ_count - 1;
        }
        let pages = Self::page_count(civ_count);
        if self.page >= pages {
            self.page = pages - 1;
        }
    }

    /// Render the sidebar LINES (S-1..S-5) for the current page, each HARD-TRUNCATED to `panel_width`
    /// columns (L-8) so NOTHING — not even a width-2 [`WAR_MARK`] near the edge — bleeds into the map
    /// column (G-5a). `civs` are the mirrored per-civ aggregates in ordinal order; `pop_history[i]` is
    /// civ `i`'s population over the last keyframes (OLDEST first, CURRENT last) for the S-1 trend arrow.
    /// `standing_relations` is the directional stance matrix (`len == civs.len()^2`) for the S-3 bands.
    ///
    /// With no civs this is the single [`NO_CIVS_PLACEHOLDER`] line (S-5). The selected civ's line is
    /// prefixed with `>` so the selection is visible without color (M-5).
    #[must_use]
    pub fn sidebar_lines(
        &self,
        civs: &[CivRenderView],
        pop_history: &[Vec<f64>],
        standing_relations: &[u8],
        panel_width: usize,
    ) -> Vec<String> {
        let n_civ = civs.len();
        if n_civ == 0 {
            // S-5: the placeholder, hard-truncated like any line (defensive at a tiny panel width).
            return vec![truncate_to_width(NO_CIVS_PLACEHOLDER, panel_width)];
        }

        let page = self.page(n_civ);
        let selected = self.selected(n_civ);
        let start = page * CIVS_PER_PAGE;
        let end = (start + CIVS_PER_PAGE).min(n_civ);

        let mut lines = Vec::with_capacity(end.saturating_sub(start) + 1);
        // A page header so multi-page navigation is legible (K-6). Pages are 1-based for the human.
        let pages = Self::page_count(n_civ);
        lines.push(truncate_to_width(
            &format!("Civilizations  {}/{}", page + 1, pages),
            panel_width,
        ));

        for (idx, civ) in civs.iter().enumerate().take(end).skip(start) {
            let history = pop_history.get(idx).map_or(&[][..], Vec::as_slice);
            let trend = population_trend(history);
            let (band, _counterpart) = most_hostile_relation(idx, n_civ, standing_relations);
            let is_selected = selected == Some(idx);
            lines.push(civ_line(idx, civ, trend, band, is_selected, panel_width));
        }
        lines
    }

    /// Render the S-4 LEGEND lines for the sidebar's glyph alphabet + relation bands, in a FIXED
    /// canonical order (S-4: declared order, never discovery order, so the legend is byte-stable
    /// frame-to-frame and identical across impls). Each line is hard-truncated to `panel_width`.
    ///
    /// The legend keys: the selection marker, the three trend arrows, the war mark, and the relation
    /// bands. It is a PURE function of the renderer's own glyph set (it does not depend on the civ list),
    /// so it is stable across frames at a fixed panel width.
    #[must_use]
    pub fn legend_lines(panel_width: usize) -> Vec<String> {
        // FIXED canonical order (S-4): the "Legend" title, then the selection marker, the trend arrows,
        // the war mark, and the relation bands — a declared order, never discovery order.
        let entries = [
            "Legend".to_string(),
            "> selected".to_string(),
            format!(
                "{} rising  {} falling  {} steady",
                TrendArrow::Rising.glyph(),
                TrendArrow::Falling.glyph(),
                TrendArrow::Steady.glyph(),
            ),
            format!("{WAR_MARK} active war"),
            format!(
                "{} / {} / {}",
                RelationBand::Alliance.label(),
                RelationBand::TradePartner.label(),
                RelationBand::Rivalry.label(),
            ),
        ];
        entries
            .iter()
            .map(|e| truncate_to_width(e, panel_width))
            .collect()
    }
}

/// Build ONE civ's sidebar line (S-1) and HARD-TRUNCATE it to `panel_width` (L-8). The line carries the
/// selection marker (M-5 non-color), the identity letter, the name, the trend arrow, the cohesion band,
/// the tool count, the claimed-cell count, and — when in the war band (S-3) — the width-2 [`WAR_MARK`].
///
/// The WAR_MARK is width-2 and appended INSIDE the truncation budget: [`truncate_to_width`] counts true
/// display width, so if the mark would straddle the panel edge the whole line (mark included) is
/// truncated rather than overflowing the map column (G-5a — see [`crate::width`]). We assemble the full
/// line first (mark included) and truncate ONCE, so the mark is never half-painted.
fn civ_line(
    index: usize,
    civ: &CivRenderView,
    trend: TrendArrow,
    band: RelationBand,
    is_selected: bool,
    panel_width: usize,
) -> String {
    let marker = if is_selected { '>' } else { ' ' };
    let letter = civ_letter(index);
    let name = civ_name(index);
    let cohesion = &civ.state.cohesion;
    // Assemble the free-text line. The trailing WAR_MARK (S-3) is width-2 and free text (G-5a permits
    // the FE0F form ONLY here, never the fixed-cell map). truncate_to_width below accounts for it.
    let mut line = format!(
        "{marker}{letter} {name} {arrow} {cohesion} t{tools} c{cells}",
        arrow = trend.glyph(),
        tools = civ.tool_count,
        cells = civ.claimed_cell_count,
    );
    if band.is_war() {
        line.push(' ');
        line.push_str(WAR_MARK);
    }
    truncate_to_width(&line, panel_width)
}

/// Format a civ name into a fixed-width name field of `width` columns (min 8 then ellipsized, S-1) — a
/// helper for any aligned-column sidebar layout. Pure (G-5a width accounting).
#[must_use]
pub fn name_field(index: usize, width: usize) -> String {
    fit_to_width(&civ_name(index), width)
}

/// The true display width of a civ line as it would be rendered — exposed so a test (or a caller) can
/// assert no line exceeds the panel (the WAR_MARK width-2 accounting is via [`str_width`]).
#[must_use]
pub fn line_width(line: &str) -> usize {
    str_width(line)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use ages_cli::{run_to_bytes, ConstantsProfile};
    use ages_tellings::feed_read::{parse_record, EventView, RenderStateView};

    /// The latest committed render snapshot from a freshly-run record (the keyframe payload). `None` if
    /// the record carried no keyframe.
    fn latest_snapshot(record_bytes: &[u8]) -> Option<RenderStateView> {
        let text = String::from_utf8(record_bytes.to_vec()).unwrap();
        let record = parse_record(&text).unwrap();
        record.events.into_iter().rev().find_map(|e| match e {
            EventView::Keyframe { render_state, .. } => Some(render_state),
            _ => None,
        })
    }

    /// A civ aggregate fixture (the canonical feed_read test civ shape) for unit tests that need a civ
    /// without running the kernel.
    fn dummy_civ() -> CivRenderView {
        let kf = r#"{"type":"Keyframe","macro_tick":42,"epoch":"civilizational","render_state":{"global":{"activity":0.625,"catastrophe_open":true,"tectonic_mode":"mobile","climate_mode":"snowball","dynamo_state":"on","n_civ":1,"n_cells":2,"atmosphere":{"atmospheric_volatile":0.1,"free_oxygen":0.2,"atmospheric_co2":0.3,"mean_pressure":1.0},"planet_card":{"modeled":true,"moon_count":2,"axial_obliquity_deg":23.5,"day_length":24.0,"orbital_period":365.0}},"map":{"surface_temp":[288.5,300.25],"albedo":[0.1,0.2],"pressure":[1.0,1.5],"sea_level":[0.0,0.0],"continental_area":[0.0,0.0],"radiation_dose":[0.0,0.0],"mineral_stocks":[0.0,0.0],"nutrient":[0.0,0.0],"gpp":[0.4,0.5],"population":[0.0,0.0],"carrying_capacity":[0.4,0.5],"influence_peak":[0,1],"mortality":[0.01,0.02]},"biosphere":[],"civs":[{"state":{"institutions":"developed","cohesion":"nascent","complexity":"nascent","influence_level":2,"phase":"mature","surplus_reserve":"surplus","life_expectancy":"high","founding_tick":12},"collapse":{"severity":"severe","survivor_fraction":"few","final_population":"low","pressures":["social_fracture","none"]},"belief":{"worldview":[1,2,3],"dogmatism":"high","cultural_distance":"low","religion":7},"dogmatism_accumulator":5,"capability":[255,0],"claimed_cell_count":2,"tool_count":8,"population":1234.5}],"standing_relations":[0],"knowledge":[],"figures":[]}}"#;
        let header = format!(
            r#"{{"record":"header","header_schema_version":1,"seed":7,"n_cells":2,"planet_radius":1.0,"step_floor":1.0,"reduction_partition_count":1,"engine_order_version":1,"draw_schema_version":1,"constants_content_fp":0,"build_platform_fp":0,"feed_schema_version":{}}}"#,
            ages_tellings::feed_read::supported_feed_schema_version()
        );
        // Build a 2-line record (header + keyframe) and pull the single civ out.
        let mini = format!("{header}\n{kf}\n");
        let record = parse_record(&mini).unwrap();
        let snap = record.events.into_iter().find_map(|e| match e {
            EventView::Keyframe { render_state, .. } => Some(render_state),
            _ => None,
        });
        snap.unwrap().civs.into_iter().next().unwrap()
    }

    #[test]
    fn real_record_renders_nonempty_sidebar() {
        // A real record drives the sidebar; if it has civs the list is non-empty, else it is the S-5
        // placeholder — either way a defined, non-empty render with no panic.
        let bytes = run_to_bytes(0x51, Some(16), 48, ConstantsProfile::CivRich).unwrap();
        let snap = latest_snapshot(&bytes).expect("a keyframe");
        let model = SidebarModel::new();
        let histories: Vec<Vec<f64>> = snap.civs.iter().map(|c| vec![c.population]).collect();
        let lines = model.sidebar_lines(&snap.civs, &histories, &snap.standing_relations, 30);
        assert!(!lines.is_empty());
        for line in &lines {
            assert!(line_width(line) <= 30, "line over panel: {line:?}");
        }
    }

    #[test]
    fn zero_civs_renders_placeholder_with_no_div_by_zero() {
        let model = SidebarModel::new();
        let lines = model.sidebar_lines(&[], &[], &[], 30);
        assert_eq!(lines.len(), 1);
        assert!(lines[0].contains("No civilizations"));
        // Page math is DEFINED for 0 civs: one page, no div-by-zero, all nav is a no-op.
        assert_eq!(SidebarModel::page_count(0), 1);
        assert_eq!(model.selected(0), None);
        assert_eq!(model.page(0), 0);
        let mut m = SidebarModel::new();
        m.select(3, 0); // no-op
        m.select_next(0); // no-op
        m.page_to(5, 0); // no-op
        assert_eq!(m.selected(0), None);
        assert_eq!(m.page(0), 0);
    }

    #[test]
    fn one_civ_page_math_is_defined() {
        // S-5: defined for exactly 1 civ — one page, selection clamps to the single civ.
        assert_eq!(SidebarModel::page_count(1), 1);
        let mut m = SidebarModel::new();
        m.select(0, 1);
        assert_eq!(m.selected(1), Some(0));
        m.select_next(1); // wraps back to the only civ
        assert_eq!(m.selected(1), Some(0));
    }

    #[test]
    fn war_band_line_carries_war_mark_within_panel_width() {
        // A civ in the war band gets the width-2 WAR_MARK; the line must NOT exceed the panel width even
        // at a tight width where the mark straddles the edge (G-5a / L-8).
        let civ = dummy_civ();
        for width in [10usize, 18, 24, 30, 31] {
            let line = civ_line(0, &civ, TrendArrow::Rising, RelationBand::War, true, width);
            assert!(
                line_width(&line) <= width,
                "war line width {} > {width}: {line:?}",
                line_width(&line)
            );
        }
    }

    #[test]
    fn relation_band_partitions_the_stance_byte() {
        assert_eq!(RelationBand::from_stance(0), RelationBand::War);
        assert_eq!(RelationBand::from_stance(31), RelationBand::War);
        assert_eq!(RelationBand::from_stance(64), RelationBand::Rivalry);
        assert_eq!(RelationBand::from_stance(128), RelationBand::Neutral);
        assert_eq!(RelationBand::from_stance(200), RelationBand::TradePartner);
        assert_eq!(RelationBand::from_stance(255), RelationBand::Alliance);
        assert!(RelationBand::War.is_war());
        assert!(!RelationBand::Neutral.is_war());
    }

    #[test]
    fn most_hostile_picks_war_over_alliance() {
        // 2 civs: civ 0 toward civ 1 is war (stance 0); the reduction returns War with counterpart 1.
        let n = 2;
        let stance = vec![160, 0, 0, 160]; // [0->0, 0->1, 1->0, 1->1]
        let (band, counterpart) = most_hostile_relation(0, n, &stance);
        assert_eq!(band, RelationBand::War);
        assert_eq!(counterpart, Some(1));
    }

    #[test]
    fn most_hostile_neutral_when_one_civ_or_malformed() {
        assert_eq!(
            most_hostile_relation(0, 1, &[128]),
            (RelationBand::Neutral, None)
        );
        // Malformed matrix length is rejected safely (no panic, neutral).
        assert_eq!(
            most_hostile_relation(0, 2, &[1, 2, 3]),
            (RelationBand::Neutral, None)
        );
    }

    #[test]
    fn legend_is_fixed_order_and_fits_panel() {
        let lines = SidebarModel::legend_lines(30);
        assert_eq!(lines[0], "Legend");
        assert!(lines[1].contains("selected"));
        for line in &lines {
            assert!(line_width(line) <= 30);
        }
        // Byte-stable: re-deriving gives the identical legend (S-4).
        assert_eq!(SidebarModel::legend_lines(30), lines);
    }

    #[test]
    fn civ_letter_is_stable_and_width1() {
        assert_eq!(civ_letter(0), 'A');
        assert_eq!(civ_letter(25), 'Z');
        assert_eq!(civ_letter(26), 'A'); // cycles, stays total
        assert_eq!(civ_name(1), "Civ B");
    }

    #[test]
    fn reclamp_after_shrink_keeps_selection_valid() {
        let mut m = SidebarModel::new();
        m.select(10, 12); // 12 civs, select #10 (page 1)
        assert_eq!(m.selected(12), Some(10));
        // The active set shrank to 4: selection re-clamps to the last civ, page to the last page.
        m.reclamp(4);
        assert_eq!(m.selected(4), Some(3));
        assert_eq!(m.page(4), 0);
    }
}
