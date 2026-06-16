//! The dashboard layout model — a PURE function of `(width, height, flags)` (L-1..L-8, G-7).
//!
//! [`Regions`] is the framed split every pane blits into: the three-region layout of L-1 (top =
//! planet-card + rolling log; middle = map (left) | sidebar (right), divided by a vertical rule;
//! bottom = full-width log fallback), with each region handed out as a [`ratatui::layout::Rect`].
//!
//! # Why this is a pure function (G-7 / D-3)
//!
//! Layout is computed ONLY from the terminal `(w, h)` and the DISPLAY-ONLY [`LayoutFlags`]. No world
//! quantity (cell count, tessellation, planet radius — G-3) ever feeds back from the canvas size into
//! the simulation, and no float `Layout` solver feedback enters: the arithmetic here is integer and
//! deterministic, so identical `(w, h, flags)` always yield identical rects (D-3 byte-stability rests
//! on this). The DEGRADE order is a fixed cascade, never a hash/map iteration.
//!
//! # The L-7 row budget (default 40 rows, top-to-bottom)
//!
//! ```text
//!   1   top border
//!   1   tab bar (L-4) + clock (C-17)
//!   6   planet-card region (P-1, incl. its 1-row lower divider) — freed whole by --no-planet-card
//!  22   middle band = map canvas (G-3) = sidebar height (L-2)
//!   1   divider below the middle band (DISTINCT row, not the card's divider)
//!   4   scrolling log (C-8/C-16 default 3 lines + 1-row header/border)
//!   3   legend (S-4)
//!   1   status / key-hint line
//!   1   bottom border
//!  --
//!  40   total
//! ```
//!
//! # The L-8 column budget (default ~74 cols, left-to-right, middle band)
//!
//! ```text
//!   1   left border
//!  38   map region = 36-col canvas (G-3) + 2 cols frame padding
//!   1   vertical rule between map and sidebar (L-1)
//!  30   sidebar (S-1..S-4)
//!   1   right border
//!  --
//!  71+3 → ~74 total (sidebar abbreviates/drops first under width pressure, map shrinks LAST)
//! ```
//!
//! # Degrade order (L-6 / L-7 / L-8), most-droppable FIRST
//!
//! Height: legend 3→1→0, then log shrinks toward its floor, then the planet card is hidden (frees 6),
//! then the middle band shrinks LAST and never below a one-line content height. Width: the sidebar
//! abbreviates, then drops (civ info migrates to the log), and the 36-col map canvas is the LAST to
//! shrink; below 36 columns the frame clips to the canvas and shows the L-6 banner only.

use ratatui::layout::Rect;

/// The default map canvas width in columns (G-3): a 36-col character grid.
pub const CANVAS_WIDTH: u16 = 36;
/// The default map canvas height in rows (G-3 / L-7 middle band): 22 rows.
pub const CANVAS_HEIGHT: u16 = 22;

/// Frame padding columns added around the 36-col canvas to form the map region (L-8: 36 + 2 = 38).
pub const MAP_PADDING: u16 = 2;
/// The map region width at the default frame: canvas + padding (L-8).
pub const MAP_REGION_WIDTH: u16 = CANVAS_WIDTH + MAP_PADDING; // 38
/// The default sidebar width in columns (L-2 / L-8): ~30 columns.
pub const SIDEBAR_WIDTH: u16 = 30;
/// The minimum width of the NARRATION column (the §11 live chronicle panel) before it is dropped (L-8).
/// The narration column is the third middle-band column on a WIDE terminal (`sidebar | map | narration`);
/// below the three-column budget it drops FIRST and the middle band falls back to the two-column
/// `map | sidebar` layout (the narration migrates to nothing — it is the most-droppable column).
pub const NARRATION_MIN_WIDTH: u16 = 24;
/// The PREFERRED (cap) width of the narration column on a wide terminal. In the three-column layout the
/// narration takes a gentle SHARE of the inner slack up to this cap, and the MAP takes ALL the rest — so
/// the map re-bins to fill the horizontal space as the terminal widens (responsive in both axes). A
/// chronicle line reads comfortably at this width; beyond it the extra space is better spent on the map.
pub const NARRATION_TARGET_WIDTH: u16 = 48;

/// The full default framed width in columns (L-2 / L-6 / L-8): ~74.
/// left border(1) + map region(38) + rule(1) + sidebar(30) + ... → with the two outer borders and
/// the rule this sums to the ~74 design width. We tally it explicitly in [`default_frame`].
pub const DEFAULT_WIDTH: u16 = 74;
/// The full default framed height in rows (L-2 / L-6 / L-7): 40.
pub const DEFAULT_HEIGHT: u16 = 40;

/// The L-6 compact-mode width threshold: below this the sidebar drops and civ info migrates to the
/// log (L-8). At/above it the framed sidebar is present.
pub const COMPACT_WIDTH_THRESHOLD: u16 = 60;
/// The L-6 banner floor width: below this the frame clips to the map canvas and shows the
/// "terminal too small" banner only (L-8: below 36 columns).
pub const BANNER_WIDTH_FLOOR: u16 = CANVAS_WIDTH; // 36

// ---- L-7 fixed row allocations (each region's nominal height) --------------------------------

/// Rows for the top border (L-7).
const ROW_TOP_BORDER: u16 = 1;
/// Rows for the tab bar + clock (L-4 / C-17 / L-7).
const ROW_TAB_BAR: u16 = 1;
/// Rows for the planet card incl. its own lower divider (P-1 / L-7) — freed whole by `no_planet_card`.
const ROW_PLANET_CARD: u16 = 6;
/// Rows for the divider below the middle band (L-7, a DISTINCT structural row).
const ROW_MIDDLE_DIVIDER: u16 = 1;
/// Default scrolling-log rows: 3 content lines + 1 header/border (C-8/C-16 / L-7).
const ROW_LOG_DEFAULT: u16 = 4;
/// Full legend rows (S-4 / L-7).
const ROW_LEGEND_FULL: u16 = 3;
/// Status / key-hint row (L-7).
const ROW_STATUS: u16 = 1;
/// Bottom border row (L-7).
const ROW_BOTTOM_BORDER: u16 = 1;

/// DISPLAY-ONLY layout knobs (G-7) — none of these ever touch a world quantity; they change only what
/// is shown. Mirrors the CLI display flags C-8 / C-10 / C-11 / C-12.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayoutFlags {
    /// Hide the planet card to free its 6 rows (C-10 / L-7).
    pub no_planet_card: bool,
    /// Opt out of compact (1-char/cell) degrade below the width threshold (C-11 / L-6).
    pub no_viewport_compact: bool,
    /// Rows reserved for the scrolling log content (C-8 / L-7); the region adds 1 header/border row
    /// when this is non-zero. `0` disables the log region entirely.
    pub viewport_log_lines: u16,
    /// DISPLAY-ONLY target map canvas width (C-12 / G-3 / G-7). Never changes the world; only re-bins
    /// the projection. Defaults to [`CANVAS_WIDTH`].
    pub grid_width: u16,
    /// DISPLAY-ONLY target map canvas height (C-12 / G-3 / G-7). Defaults to [`CANVAS_HEIGHT`].
    pub grid_height: u16,
    /// Show the bottom scrolling event-log region (L-3 / L-7). Default `true`. The dashboard sets this
    /// `false` on the World tab when the narration column is present (§11) — the narration carries the
    /// same significant beats, so the redundant log is dropped and its rows are reclaimed by the
    /// (height-filling) middle band. Display-only (G-7): it changes only what is shown.
    pub show_event_log: bool,
}

impl Default for LayoutFlags {
    fn default() -> Self {
        Self {
            no_planet_card: false,
            no_viewport_compact: false,
            viewport_log_lines: 3,
            grid_width: CANVAS_WIDTH,
            grid_height: CANVAS_HEIGHT,
            show_event_log: true,
        }
    }
}

impl LayoutFlags {
    /// The log REGION height implied by [`Self::viewport_log_lines`]: the requested content lines plus
    /// one header/border row, or `0` when the log is disabled (L-7).
    #[must_use]
    pub const fn log_region_rows(self) -> u16 {
        if self.viewport_log_lines == 0 {
            0
        } else {
            self.viewport_log_lines.saturating_add(1)
        }
    }
}

/// How far the layout degraded to fit the live terminal (L-6 / L-7 / L-8). Reported alongside the
/// rects so the render loop knows whether to draw the "too small" banner and which fields the sidebar
/// must abbreviate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DegradeMode {
    /// The full framed layout fits; every region is present at nominal size.
    Full,
    /// Vertical and/or horizontal space is tight: some regions collapsed/abbreviated per the L-7/L-8
    /// ladder, but the map canvas still has content height/width.
    Compact,
    /// Below the L-6 floor (width `< 36` or height too small for even a one-line map): the frame
    /// clips to the canvas and the caller paints the "terminal too small (need ≥74x40)" banner only.
    Banner,
}

/// The computed framed layout: one [`Rect`] per region of L-1, plus the degrade state.
///
/// Every rect is clamped inside the terminal `(0,0,width,height)` so no pane can be told to paint
/// outside the viewport (L-6). A region that degraded away has a zero-area rect ([`Rect::area`] == 0);
/// callers MUST skip painting a zero-area region.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Regions {
    /// The whole terminal area `(0, 0, width, height)`.
    pub frame: Rect,
    /// Tab bar + clock row (L-4 / C-17). Always present when any frame fits.
    pub tab_bar: Rect,
    /// Planet-card region (P-1 / L-7); zero-area when hidden (C-10) or collapsed under pressure.
    pub planet_card: Rect,
    /// Map region = canvas + padding (L-2 / L-8), the LEFT of the middle band.
    pub map: Rect,
    /// The vertical rule between map and sidebar (L-1 / L-8); zero-area when the sidebar drops.
    pub rule: Rect,
    /// Sidebar region (S-1..S-4 / L-8). On a WIDE terminal (three-column layout) this is the LEFT of the
    /// middle band; on a narrower two-column terminal it is the RIGHT of the map (the legacy position).
    /// Zero-area when dropped (L-8).
    pub sidebar: Rect,
    /// Narration region (§11 — the live chronicle panel), the RIGHT column of the middle band on a WIDE
    /// terminal (`sidebar | map | narration`). Zero-area on a narrower terminal that cannot fit the third
    /// column (the most-droppable middle-band column — L-8) and on every layout below the three-column
    /// width budget.
    pub narration: Rect,
    /// Scrolling-log region (C-8 / L-3 / L-7); rides beside/below the planet card per L-3.
    pub log: Rect,
    /// Legend region (S-4 / L-7); collapses 3→1→0 rows first under height pressure.
    pub legend: Rect,
    /// Status / key-hint row (L-7).
    pub status: Rect,
    /// How far the layout degraded (L-6).
    pub degrade: DegradeMode,
}

/// The full default frame `(74 x 40)` with default flags — the design size (L-2 / L-7 / L-8).
#[must_use]
pub fn default_frame() -> Regions {
    Regions::compute(DEFAULT_WIDTH, DEFAULT_HEIGHT, LayoutFlags::default())
}

impl Regions {
    /// Compute the framed layout for a live terminal `(width, height)` under DISPLAY-ONLY `flags`
    /// (the L-5 RECOMPOSE). Pure: identical inputs ⇒ identical output (D-3 / G-7).
    ///
    /// The vertical (L-7) and horizontal (L-8) budgets are solved independently then composed. Each
    /// follows its fixed degrade ladder, so the result is fully defined for EVERY size (L-6): no input
    /// can produce a rect outside the viewport or a corrupt frame.
    #[must_use]
    pub fn compute(width: u16, height: u16, flags: LayoutFlags) -> Self {
        let frame = Rect::new(0, 0, width, height);

        // --- L-6 banner floor: too narrow for even the bare map canvas -> banner only. ---
        if width < BANNER_WIDTH_FLOOR || height < MIN_BANNER_HEIGHT {
            return Self::banner(frame);
        }

        // ---- vertical solve (L-7) ------------------------------------------------------------
        let v = solve_rows(height, flags);
        if matches!(v.degrade, RowFit::Banner) {
            return Self::banner(frame);
        }

        // ---- horizontal solve (L-8) ----------------------------------------------------------
        let h = solve_cols(width, flags);

        let degrade = if v.degrade == RowFit::Full && !h.compact {
            DegradeMode::Full
        } else {
            DegradeMode::Compact
        };

        // ---- compose: stack the vertical bands, split the middle band horizontally. ----------
        let mut y = 0u16;
        // top border consumes a row but is not handed out as a content region.
        y = y.saturating_add(ROW_TOP_BORDER.min(height.saturating_sub(y)));

        let tab_bar = take_rows(0, &mut y, ROW_TAB_BAR, width, height);
        let planet_card = take_rows(0, &mut y, v.planet_card, width, height);

        // The middle band: `v.middle` rows, split horizontally by the L-8 solve.
        let middle_y = y;
        let middle_h = v.middle.min(height.saturating_sub(middle_y));
        y = middle_y.saturating_add(middle_h);

        let map = Rect::new(h.map_x, middle_y, h.map_w, middle_h);
        let rule = Rect::new(h.rule_x, middle_y, h.rule_w, middle_h);
        let sidebar = Rect::new(h.sidebar_x, middle_y, h.sidebar_w, middle_h);
        // The narration column (wide-terminal third column) spans the FULL middle band height (full-height
        // panel, §11); zero-width when the layout could not fit it (h.narration_w == 0 — the compositor
        // skips a zero-area region).
        let narration = Rect::new(h.narration_x, middle_y, h.narration_w, middle_h);

        // middle divider row (L-7) — structural, consumes a row, not a content region.
        y = y.saturating_add(v.middle_divider.min(height.saturating_sub(y)));

        let log = take_rows(0, &mut y, v.log, width, height);
        let legend = take_rows(0, &mut y, v.legend, width, height);
        let status = take_rows(0, &mut y, v.status, width, height);
        // bottom border consumes the final row implicitly (remaining y).

        Self {
            frame,
            tab_bar,
            planet_card,
            map,
            rule,
            sidebar,
            narration,
            log,
            legend,
            status,
            degrade,
        }
    }

    /// The L-6 banner state: the whole frame is the paint target for the "too small" banner; every
    /// content region is zero-area so no pane paints.
    fn banner(frame: Rect) -> Self {
        let zero = Rect::new(0, 0, 0, 0);
        Self {
            frame,
            tab_bar: zero,
            planet_card: zero,
            map: zero,
            rule: zero,
            sidebar: zero,
            narration: zero,
            log: zero,
            legend: zero,
            status: zero,
            degrade: DegradeMode::Banner,
        }
    }

    /// The minimum framed HEIGHT (rows) still present under `flags` — the sum of the regions that
    /// survive the L-7 degrade ladder for these knobs. L-6's banner threshold tracks this.
    #[must_use]
    pub fn minimum_frame_height(flags: LayoutFlags) -> u16 {
        // Most-degraded-but-still-framed: legend dropped to 0, log at its flag floor, middle band at a
        // one-line content height, borders/tab-bar/status/divider all mandatory.
        let planet = if flags.no_planet_card {
            0
        } else {
            ROW_PLANET_CARD
        };
        // Saturating: `flags.log_region_rows()` is a display knob (D-4 — never overflow-panic). The
        // legend is fully collapsed (0 rows) at the minimum, so it contributes nothing.
        let log = if flags.show_event_log {
            flags.log_region_rows()
        } else {
            0
        };
        ROW_TOP_BORDER
            .saturating_add(ROW_TAB_BAR)
            .saturating_add(planet)
            .saturating_add(MIN_MIDDLE_ROWS)
            .saturating_add(ROW_MIDDLE_DIVIDER)
            .saturating_add(log)
            .saturating_add(ROW_STATUS)
            .saturating_add(ROW_BOTTOM_BORDER)
    }

    /// The minimum framed WIDTH (cols) still present under `flags` — the sum of the columns that
    /// survive the L-8 degrade ladder. Below the [`COMPACT_WIDTH_THRESHOLD`] the sidebar has dropped,
    /// so the floor is the borders + rule + the 36-col canvas + padding (the map shrinks LAST).
    #[must_use]
    pub fn minimum_frame_width(_flags: LayoutFlags) -> u16 {
        // left border(1) + map region(canvas + padding) + right border(1); sidebar/rule dropped.
        1 + MAP_REGION_WIDTH + 1
    }

    /// The L-7 default-size assertion target: the exact 40-row budget at the design frame with default
    /// flags. Used by tests and as the documented authoritative tally.
    #[must_use]
    pub const fn default_row_budget() -> u16 {
        ROW_TOP_BORDER
            + ROW_TAB_BAR
            + ROW_PLANET_CARD
            + CANVAS_HEIGHT
            + ROW_MIDDLE_DIVIDER
            + ROW_LOG_DEFAULT
            + ROW_LEGEND_FULL
            + ROW_STATUS
            + ROW_BOTTOM_BORDER
    }
}

/// The absolute minimum middle-band content height (L-7: the map/sidebar never drop below one line).
const MIN_MIDDLE_ROWS: u16 = 1;

/// Overflow-safety ceiling for DISPLAY-ONLY dimension knobs (`grid_width` / `grid_height` /
/// `viewport_log_lines`). No real terminal approaches this; clamping here keeps every budget sum well
/// inside `u16` so the layout arithmetic never overflow-panics (D-4) on an absurd flag value.
const DISPLAY_DIM_CEILING: u16 = 4096;

/// Below this total height not even a one-line frame fits — the L-6 banner floor for height. It is the
/// mandatory chrome (borders + tab bar + status) plus a one-line middle band.
const MIN_BANNER_HEIGHT: u16 =
    ROW_TOP_BORDER + ROW_TAB_BAR + MIN_MIDDLE_ROWS + ROW_STATUS + ROW_BOTTOM_BORDER; // 5

/// How the vertical (L-7) solve classified the available height.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RowFit {
    /// Every L-7 region at nominal height.
    Full,
    /// Some region collapsed per the ladder, but the middle band still has content.
    Compact,
    /// Not even the one-line frame fits — caller shows the banner (L-6).
    Banner,
}

/// The resolved vertical band heights from the L-7 solve.
#[derive(Debug, Clone, Copy)]
struct RowSolve {
    planet_card: u16,
    middle: u16,
    middle_divider: u16,
    log: u16,
    legend: u16,
    status: u16,
    degrade: RowFit,
}

/// Solve the L-7 row budget for `height` under `flags`, applying the fixed degrade ladder
/// (legend 3→1→0, then log → floor, then planet card hidden, then middle band shrinks LAST).
fn solve_rows(height: u16, flags: LayoutFlags) -> RowSolve {
    // Mandatory chrome that is never dropped while a frame exists.
    let fixed = ROW_TOP_BORDER + ROW_TAB_BAR + ROW_MIDDLE_DIVIDER + ROW_STATUS + ROW_BOTTOM_BORDER;

    let planet_nominal = if flags.no_planet_card {
        0
    } else {
        ROW_PLANET_CARD
    };
    // Clamp the display-only log lines to a sane ceiling so the budget sums can never overflow u16
    // (D-4: arithmetic must not panic, even for an absurd --viewport-log-lines). No real terminal
    // approaches DISPLAY_DIM_CEILING rows. `show_event_log == false` drops the log region whole (§11 —
    // the World tab reclaims it for the narration-filled middle band).
    let log_nominal = if flags.show_event_log {
        flags.log_region_rows().min(DISPLAY_DIM_CEILING)
    } else {
        0
    };

    // The middle band wants the flag's grid height (display-only), clamped to MIN_MIDDLE_ROWS below
    // and to DISPLAY_DIM_CEILING above (overflow safety); it shrinks LAST.
    let middle_nominal = flags
        .grid_height
        .clamp(MIN_MIDDLE_ROWS, DISPLAY_DIM_CEILING);

    // Is there room for everything at nominal? (legend full)
    let want_full = fixed + planet_nominal + middle_nominal + log_nominal + ROW_LEGEND_FULL;
    if height >= want_full {
        // FILL HEIGHT: the middle band absorbs ALL surplus rows above the nominal budget, so a tall
        // terminal grows the map + sidebar + narration to fill the screen rather than leaving a blank
        // band below the status row. The surplus is `height - want_full` (>= 0 here); every other region
        // keeps its nominal size. Display-only (G-7): a taller map is a re-bin of the projection (M-1),
        // never a change to the world. The default 40-row frame has zero surplus, so it is unchanged.
        let surplus = height.saturating_sub(want_full);
        return RowSolve {
            planet_card: planet_nominal,
            middle: middle_nominal.saturating_add(surplus),
            middle_divider: ROW_MIDDLE_DIVIDER,
            log: log_nominal,
            legend: ROW_LEGEND_FULL,
            status: ROW_STATUS,
            degrade: RowFit::Full,
        };
    }

    // ---- DEGRADE LADDER, most-droppable first. Each step recomputes the remaining budget. ----
    // Step 1: legend 3 -> 1.
    let mut legend = ROW_LEGEND_FULL;
    if height < fixed + planet_nominal + middle_nominal + log_nominal + legend {
        legend = 1;
    }
    // Step 1b: legend 1 -> 0.
    if height < fixed + planet_nominal + middle_nominal + log_nominal + legend {
        legend = 0;
    }
    // Step 2: shrink the log toward 0 (its --viewport-log-lines floor is 0).
    let mut log = log_nominal;
    while log > 0 && height < fixed + planet_nominal + middle_nominal + log + legend {
        log -= 1; // each row removed; header/border row goes with the last content line.
    }
    // Step 3: hide the planet card (frees its 6 rows) if still over budget.
    let mut planet_card = planet_nominal;
    if planet_card > 0 && height < fixed + planet_card + middle_nominal + log + legend {
        planet_card = 0;
    }
    // Step 4: the middle band shrinks LAST, down to MIN_MIDDLE_ROWS but never below.
    let used_without_middle = fixed + planet_card + log + legend;
    let middle = height
        .saturating_sub(used_without_middle)
        .max(MIN_MIDDLE_ROWS)
        .min(middle_nominal);

    // If even the minimal frame does not fit, banner.
    if used_without_middle + MIN_MIDDLE_ROWS > height {
        return RowSolve {
            planet_card: 0,
            middle: MIN_MIDDLE_ROWS,
            middle_divider: ROW_MIDDLE_DIVIDER,
            log: 0,
            legend: 0,
            status: ROW_STATUS,
            degrade: RowFit::Banner,
        };
    }

    RowSolve {
        planet_card,
        middle,
        middle_divider: ROW_MIDDLE_DIVIDER,
        log,
        legend,
        status: ROW_STATUS,
        degrade: RowFit::Compact,
    }
}

/// The resolved horizontal column positions/widths from the L-8 solve.
#[derive(Debug, Clone, Copy)]
struct ColSolve {
    map_x: u16,
    map_w: u16,
    rule_x: u16,
    rule_w: u16,
    sidebar_x: u16,
    sidebar_w: u16,
    /// The narration column origin (§11 wide-terminal third column). Meaningful only when
    /// `narration_w > 0`; otherwise the column is absent (the two-column layouts set it to a valid
    /// in-bounds coordinate with a zero width).
    narration_x: u16,
    /// The narration column width (`0` when the layout could not fit the third column — the
    /// most-droppable middle-band column, L-8).
    narration_w: u16,
    /// True when the layout is in compact mode (sidebar abbreviated/dropped — L-6 / L-8).
    compact: bool,
}

/// Solve the L-8 column budget for `width` under `flags` (the sidebar abbreviates, then drops; the
/// map canvas + its 36 columns shrink LAST).
// `clippy::similar_names`: the parallel coordinate suffixes (`map_x`/`map_w`, `sidebar_x`/`sidebar_w`)
// are DELIBERATELY symmetric — they name the x-origin and width of the same region, mirroring the
// ColSolve fields. Renaming them to satisfy the lint would obscure that x/w pairing; a scoped,
// reason-tagged allow is clearer than coining asymmetric names.
#[allow(clippy::similar_names)]
fn solve_cols(width: u16, flags: LayoutFlags) -> ColSolve {
    // Clamp the display-only grid width to the overflow-safety ceiling (D-4) before adding padding, so
    // the column budget sums can never overflow u16 on an absurd --grid-width.
    let map_target = flags.grid_width.clamp(1, DISPLAY_DIM_CEILING) + MAP_PADDING;
    let left_border = 1u16;
    let right_border = 1u16;

    // WIDE-TERMINAL three-column layout (§11): sidebar | map | narration. The FIRST (widest) rung of the
    // L-8 column ladder — it activates only when the sidebar, the map canvas, the narration column at its
    // floor, and the two gap columns all fit. The narration column is the RIGHT column and takes the slack;
    // the map keeps its canvas width and the sidebar its nominal width. Below this budget we fall through to
    // the legacy two-column solve (narration dropped — the most-droppable middle-band column).
    let want_three =
        left_border + SIDEBAR_WIDTH + 1 + map_target + 1 + NARRATION_MIN_WIDTH + right_border;
    if width >= want_three {
        let sidebar_x = left_border;
        let sidebar_w = SIDEBAR_WIDTH;
        let rule_x = sidebar_x + sidebar_w; // the gap column between the sidebar and the map
        let map_x = rule_x + 1;
        // The inner width the map + narration share (everything but the borders, the sidebar, and the two
        // gap columns). `want_three` guarantees `available >= map_target + NARRATION_MIN_WIDTH`.
        let available = width
            .saturating_sub(left_border)
            .saturating_sub(sidebar_w)
            .saturating_sub(1) // gap: sidebar | map
            .saturating_sub(1) // gap: map | narration
            .saturating_sub(right_border);
        // RESPONSIVE SPLIT: the narration takes a GENTLE third-share of the inner width, clamped to its
        // [`NARRATION_MIN_WIDTH`, `NARRATION_TARGET_WIDTH`] band; the MAP takes ALL the rest, so it re-bins
        // to fill the horizontal space as the terminal widens (`--grid-width` is the map's floor via
        // `map_target`, not a hard size). The clamp + the `want_three` guard keep `map_w >= map_target`,
        // so the map never drops below its `--grid-width` canvas (verified in tests).
        let narration_w = (available / 3).clamp(NARRATION_MIN_WIDTH, NARRATION_TARGET_WIDTH);
        let map_w = available.saturating_sub(narration_w);
        let narration_x = map_x + map_w + 1; // a gap column sits between the map and the narration panel
        return ColSolve {
            map_x,
            map_w,
            rule_x,
            rule_w: 1,
            sidebar_x,
            sidebar_w,
            narration_x,
            narration_w,
            compact: false,
        };
    }

    // Nominal full layout: border + map + rule + sidebar + border.
    let want_full = left_border + map_target + 1 + SIDEBAR_WIDTH + right_border;

    if width >= want_full {
        let map_x = left_border;
        let map_w = map_target;
        let rule_x = map_x + map_w;
        let sidebar_x = rule_x + 1;
        let sidebar_w = width.saturating_sub(sidebar_x).saturating_sub(right_border); // sidebar takes the slack up to the right border
        return ColSolve {
            map_x,
            map_w,
            rule_x,
            rule_w: 1,
            sidebar_x,
            sidebar_w,
            // Two-column layout: no narration column (a valid in-bounds zero-width rect — L-8).
            narration_x: sidebar_x + sidebar_w,
            narration_w: 0,
            compact: false,
        };
    }

    // Below the compact threshold (or no room for a framed sidebar), DROP the sidebar (L-8): civ info
    // migrates to the log; the map keeps its columns and shrinks LAST. We honor --no-viewport-compact
    // by NOT abbreviating, but the sidebar still cannot be shown if it does not fit — dropping is the
    // only width-safe option, so compact-mode opt-out affects map binning, not this hard geometry.
    let drop_sidebar = width < COMPACT_WIDTH_THRESHOLD
        || width < left_border + map_target + 1 + MIN_SIDEBAR_WIDTH + right_border;

    if drop_sidebar {
        let map_x = left_border;
        // Map shrinks LAST: it takes whatever lies between the borders.
        let map_w = width
            .saturating_sub(left_border)
            .saturating_sub(right_border)
            .max(1);
        return ColSolve {
            map_x,
            map_w,
            rule_x: map_x + map_w,
            rule_w: 0, // no rule when the sidebar is gone
            sidebar_x: map_x + map_w,
            sidebar_w: 0, // dropped
            narration_x: map_x + map_w,
            narration_w: 0, // dropped (no third column below the three-column budget)
            compact: true,
        };
    }

    // Abbreviated sidebar: fits but is narrower than nominal (≥ MIN_SIDEBAR_WIDTH).
    let map_x = left_border;
    let map_w = map_target;
    let rule_x = map_x + map_w;
    let sidebar_x = rule_x + 1;
    let sidebar_w = width
        .saturating_sub(sidebar_x)
        .saturating_sub(right_border)
        .max(MIN_SIDEBAR_WIDTH);
    ColSolve {
        map_x,
        map_w,
        rule_x,
        rule_w: 1,
        sidebar_x,
        sidebar_w,
        // Abbreviated two-column layout: no narration column (a valid in-bounds zero-width rect — L-8).
        narration_x: sidebar_x + sidebar_w,
        narration_w: 0,
        compact: true,
    }
}

/// The minimum sidebar width before it is dropped entirely (L-8: name min 8, identifier 1, swatch 2,
/// a trend arrow, plus separators) — below this, abbreviation can no longer carry civ info, so the
/// sidebar drops and civ info migrates to the log.
const MIN_SIDEBAR_WIDTH: u16 = 12;

/// Carve `rows` rows off the top of the remaining vertical budget at column `x`, advancing the cursor
/// `y`. Returns the carved [`Rect`], clamped so it never exceeds the terminal `height`/`width`.
fn take_rows(x: u16, y: &mut u16, rows: u16, width: u16, height: u16) -> Rect {
    let avail = height.saturating_sub(*y);
    let h = rows.min(avail);
    let rect = Rect::new(x, *y, width, h);
    *y = y.saturating_add(h);
    rect
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_row_budget_sums_to_forty() {
        // L-7: the authoritative tally MUST be exactly 40.
        assert_eq!(Regions::default_row_budget(), DEFAULT_HEIGHT);
        assert_eq!(Regions::default_row_budget(), 40);
    }

    #[test]
    fn default_frame_is_full_and_has_canvas_sized_map() {
        let r = default_frame();
        assert_eq!(r.degrade, DegradeMode::Full);
        // Middle band height equals the canvas height (L-2 / L-7).
        assert_eq!(r.map.height, CANVAS_HEIGHT);
        assert_eq!(r.sidebar.height, CANVAS_HEIGHT);
        // Map region width is canvas + padding (L-8); sidebar present with the rule between.
        assert_eq!(r.map.width, MAP_REGION_WIDTH);
        assert_eq!(r.rule.width, 1);
        assert!(r.sidebar.width >= SIDEBAR_WIDTH);
        // The sidebar sits to the right of the rule, never overlapping the map (L-8).
        assert_eq!(r.rule.x, r.map.x + r.map.width);
        assert_eq!(r.sidebar.x, r.rule.x + r.rule.width);
    }

    #[test]
    fn default_frame_has_no_narration_column() {
        // The default ~74-col frame is the legacy TWO-column layout (map | sidebar); the wide-terminal
        // narration column is absent (zero-area) until the three-column width budget is met.
        let r = default_frame();
        assert_eq!(r.narration.area(), 0, "no narration column at the default width");
        // The map is still the LEFT of the two-column middle band (the legacy position).
        assert_eq!(r.map.x, 1);
    }

    #[test]
    fn wide_terminal_gets_the_three_column_sidebar_map_narration_layout() {
        // §11: on a wide terminal the middle band is sidebar | map | narration, left to right, each
        // spanning the FULL middle-band height (a full-height narration panel alongside the map).
        let r = Regions::compute(120, DEFAULT_HEIGHT, LayoutFlags::default());
        assert_eq!(r.degrade, DegradeMode::Full);
        // Sidebar is the LEFT column now (civ panel moved left), the map is the CENTER, narration the RIGHT.
        assert_eq!(r.sidebar.x, 1, "sidebar is the leftmost column");
        assert_eq!(r.sidebar.width, SIDEBAR_WIDTH);
        assert!(r.map.x > r.sidebar.right(), "map sits right of the sidebar");
        assert!(
            r.map.width >= MAP_REGION_WIDTH,
            "map is at least its --grid-width canvas floor: {}",
            r.map.width
        );
        assert!(
            r.narration.x > r.map.right(),
            "narration sits right of the map (alongside it)"
        );
        assert!(
            r.narration.width >= NARRATION_MIN_WIDTH,
            "narration column at least its floor width: {}",
            r.narration.width
        );
        // All three columns are full middle-band height (a full-height panel — §11 / L-7).
        assert_eq!(r.narration.height, CANVAS_HEIGHT);
        assert_eq!(r.narration.height, r.map.height);
        assert_eq!(r.narration.height, r.sidebar.height);
        // No region paints past the right edge.
        assert!(r.narration.right() <= 120);
    }

    #[test]
    fn the_map_fills_extra_width_in_the_three_column_layout() {
        // The map re-bins to fill horizontal slack: a wider terminal yields a strictly wider map canvas,
        // while the narration column grows only gently to its cap. The whole inner width is consumed (no
        // blank column) and the map never drops below its --grid-width floor.
        let narrow = Regions::compute(100, DEFAULT_HEIGHT, LayoutFlags::default());
        let wide = Regions::compute(180, DEFAULT_HEIGHT, LayoutFlags::default());
        assert!(
            wide.map.width > narrow.map.width,
            "map grows with width: {} -> {}",
            narrow.map.width,
            wide.map.width
        );
        assert!(narrow.map.width >= MAP_REGION_WIDTH);
        // The narration column stays within its preferred cap (the map, not narration, soaks the slack).
        assert!(wide.narration.width <= NARRATION_TARGET_WIDTH);
        // The whole frame is consumed: narration ends exactly at the right border (no blank column).
        assert_eq!(wide.narration.right(), 180 - 1);
        // --grid-width raises the map's FLOOR (preferred minimum), not a hard cap.
        let wide_map = Regions::compute(
            180,
            DEFAULT_HEIGHT,
            LayoutFlags {
                grid_width: 70,
                ..LayoutFlags::default()
            },
        );
        assert!(wide_map.map.width >= 70 + MAP_PADDING, "grid-width is the floor: {}", wide_map.map.width);
    }

    #[test]
    fn narration_column_drops_first_under_width_pressure() {
        // Just below the three-column budget the narration column drops and the middle band falls back to
        // the legacy two-column map | sidebar (narration is the most-droppable column — L-8).
        let r = Regions::compute(80, DEFAULT_HEIGHT, LayoutFlags::default());
        assert_eq!(r.narration.area(), 0, "narration dropped first");
        assert!(r.sidebar.width > 0, "sidebar still present at 80 cols");
        assert_eq!(r.map.x, 1, "back to the legacy map-left two-column layout");
    }

    #[test]
    fn no_planet_card_frees_exactly_six_rows_into_the_filling_middle_band() {
        // L-7: --no-planet-card frees EXACTLY 6 rows. With the FILL-HEIGHT band (§11) those freed rows are
        // reclaimed by the middle band (a taller map), not left blank — so the map grows by exactly 6.
        let flags = LayoutFlags {
            no_planet_card: true,
            ..LayoutFlags::default()
        };
        let full = default_frame();
        let hidden = Regions::compute(DEFAULT_WIDTH, DEFAULT_HEIGHT, flags);
        assert_eq!(full.planet_card.height, 6);
        assert_eq!(hidden.planet_card.height, 0);
        // The 6 freed rows flow into the height-filling middle band (the divider stays a distinct row).
        assert_eq!(hidden.map.height, CANVAS_HEIGHT + 6);
    }

    #[test]
    fn a_tall_terminal_fills_the_middle_band_to_the_full_height() {
        // §11 FILL HEIGHT: on a terminal taller than the nominal 40-row budget, the surplus rows flow
        // into the middle band (map + sidebar grow) rather than leaving a blank band at the bottom.
        let tall = Regions::compute(DEFAULT_WIDTH, 60, LayoutFlags::default());
        assert_eq!(tall.degrade, DegradeMode::Full);
        // 60 - 40 = 20 surplus rows added to the nominal 22-row band.
        assert_eq!(tall.map.height, CANVAS_HEIGHT + 20);
        assert_eq!(tall.sidebar.height, tall.map.height);
        // The band reaches down to the legend: nothing is left blank between the band and the status row.
        assert_eq!(tall.map.bottom() + 1 /*divider*/, tall.log.y);
        // The default 40-row frame still has zero surplus (unchanged — the design size is exact).
        assert_eq!(default_frame().map.height, CANVAS_HEIGHT);
    }

    #[test]
    fn dropping_the_event_log_reclaims_its_rows_for_the_band() {
        // §11: show_event_log == false drops the bottom log region whole, and the height-filling band
        // reclaims those rows (a taller map) — the World tab's reclaim once the narration column is shown.
        let with_log = default_frame();
        let no_log = Regions::compute(
            DEFAULT_WIDTH,
            DEFAULT_HEIGHT,
            LayoutFlags {
                show_event_log: false,
                ..LayoutFlags::default()
            },
        );
        assert!(with_log.log.height > 0, "log present by default");
        assert_eq!(no_log.log.height, 0, "log dropped");
        // The default log region is 4 rows (3 content + header); they flow into the middle band.
        assert_eq!(no_log.map.height, with_log.map.height + with_log.log.height);
    }

    #[test]
    fn recompose_degrades_legend_first_under_height_pressure() {
        // One row short of the full budget: the legend collapses 3 -> 1 BEFORE anything else shrinks.
        let r = Regions::compute(DEFAULT_WIDTH, DEFAULT_HEIGHT - 1, LayoutFlags::default());
        assert_eq!(r.degrade, DegradeMode::Compact);
        assert_eq!(r.legend.height, 1);
        // Map/sidebar (the middle band) are untouched — they shrink LAST.
        assert_eq!(r.map.height, CANVAS_HEIGHT);
        assert_eq!(r.planet_card.height, 6);
    }

    #[test]
    fn recompose_drops_legend_then_log_before_middle_band() {
        // Three rows short (40 -> 37): legend collapses fully to 0 (the 1-row legend fits at 38, so it
        // takes until 37 to drop), while the middle band and log are still untouched.
        let r2 = Regions::compute(DEFAULT_WIDTH, DEFAULT_HEIGHT - 3, LayoutFlags::default());
        assert_eq!(r2.legend.height, 0);
        assert_eq!(
            r2.map.height, CANVAS_HEIGHT,
            "middle band must not shrink before log"
        );
        // And at 38 (legend still fits at 1 row) it has NOT yet dropped — the ladder is monotone.
        let r1 = Regions::compute(DEFAULT_WIDTH, DEFAULT_HEIGHT - 2, LayoutFlags::default());
        assert_eq!(r1.legend.height, 1);
        // Much shorter: the log shrinks toward 0, then the planet card hides — middle band shrinks LAST.
        let r_short = Regions::compute(DEFAULT_WIDTH, 20, LayoutFlags::default());
        assert!(r_short.legend.height == 0);
        // Either the log shrank or the card hid before the map dropped below the canvas — assert the
        // map is the LAST to give: it only shrinks once log+card are already minimized.
        if r_short.map.height < CANVAS_HEIGHT {
            assert_eq!(r_short.legend.height, 0);
            assert!(r_short.log.height == 0 || r_short.planet_card.height == 0);
        }
        // The map never drops below one content line (L-7).
        assert!(r_short.map.height >= MIN_MIDDLE_ROWS);
    }

    #[test]
    fn sidebar_drops_below_compact_width_and_map_takes_columns() {
        // L-8: below 60 columns the sidebar drops; civ info migrates to the log. The map keeps its
        // columns and shrinks LAST.
        let r = Regions::compute(55, DEFAULT_HEIGHT, LayoutFlags::default());
        assert_eq!(
            r.sidebar.width, 0,
            "sidebar must drop below the compact threshold"
        );
        assert_eq!(r.rule.width, 0, "the rule goes with the dropped sidebar");
        assert!(r.map.width >= 1);
        assert_eq!(r.degrade, DegradeMode::Compact);
    }

    #[test]
    fn below_banner_floor_width_is_banner_only() {
        // L-6: below 36 columns the frame clips to the canvas and shows the banner only.
        let r = Regions::compute(
            BANNER_WIDTH_FLOOR - 1,
            DEFAULT_HEIGHT,
            LayoutFlags::default(),
        );
        assert_eq!(r.degrade, DegradeMode::Banner);
        // Every content region is zero-area so no pane paints.
        assert_eq!(r.map.area(), 0);
        assert_eq!(r.sidebar.area(), 0);
        assert_eq!(r.planet_card.area(), 0);
    }

    #[test]
    fn below_banner_floor_height_is_banner_only() {
        let r = Regions::compute(DEFAULT_WIDTH, MIN_BANNER_HEIGHT - 1, LayoutFlags::default());
        assert_eq!(r.degrade, DegradeMode::Banner);
    }

    #[test]
    fn minimum_frame_height_is_sum_of_surviving_regions() {
        let flags = LayoutFlags::default();
        let min_h = Regions::minimum_frame_height(flags);
        // At the minimum height the frame must still be classified Compact (not Banner) — it is the
        // smallest framed height before the banner takes over.
        let r = Regions::compute(DEFAULT_WIDTH, min_h, flags);
        assert_ne!(
            r.degrade,
            DegradeMode::Banner,
            "min frame height must still frame"
        );
        // One row below the minimum must NOT frame at the surviving-region sum (legend already 0).
        // (It may still frame by further shrinking the middle band, but the documented minimum is the
        // sum of survivors with the middle band at its one-line floor.)
        assert_eq!(
            min_h,
            ROW_TOP_BORDER
                + ROW_TAB_BAR
                + ROW_PLANET_CARD
                + MIN_MIDDLE_ROWS
                + ROW_MIDDLE_DIVIDER
                + flags.log_region_rows()
                + ROW_STATUS
                + ROW_BOTTOM_BORDER
        );
    }

    #[test]
    fn minimum_frame_width_floor_is_borders_plus_map_region() {
        assert_eq!(
            Regions::minimum_frame_width(LayoutFlags::default()),
            1 + MAP_REGION_WIDTH + 1
        );
    }

    #[test]
    fn layout_is_a_pure_deterministic_function() {
        // D-3 / G-7: identical (w, h, flags) -> identical Regions, no hidden state.
        let a = Regions::compute(80, 44, LayoutFlags::default());
        let b = Regions::compute(80, 44, LayoutFlags::default());
        assert_eq!(a, b);
    }

    #[test]
    fn no_region_paints_outside_the_viewport() {
        // L-6: every rect is clamped inside the terminal for a sweep of sizes.
        for w in [36u16, 40, 55, 60, 74, 100] {
            for h in [5u16, 10, 20, 34, 40, 60] {
                let r = Regions::compute(w, h, LayoutFlags::default());
                for rect in [
                    r.tab_bar,
                    r.planet_card,
                    r.map,
                    r.rule,
                    r.sidebar,
                    r.narration,
                    r.log,
                    r.legend,
                    r.status,
                ] {
                    assert!(rect.right() <= w, "rect {rect:?} right exceeds width {w}");
                    assert!(
                        rect.bottom() <= h,
                        "rect {rect:?} bottom exceeds height {h}"
                    );
                }
            }
        }
    }
}
