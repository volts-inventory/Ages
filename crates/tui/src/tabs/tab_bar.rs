//! The L-4 TAB BAR — the one-row strip that names the 7 tabs and MARKS the active one (§3 L-4), with
//! the V-6(b) NARROW-terminal DEGRADE: full names → abbreviations → active-tab-name-plus-index only.
//!
//! # The V-6(b) degrade tiers (mirrors the sidebar's L-8 degrade)
//!
//! Exactly like the sidebar gives way under width pressure (L-8), the tab bar steps DOWN through three
//! display tiers, always choosing the WIDEST tier that fits the available columns:
//!
//! * **FULL** — every tab as `index + full name`, e.g. `1 World  2 Civ  …  7 Life`, the ACTIVE one
//!   wrapped in markers (`[2 Civ]`). The legible default at the design width (~74 cols, L-2).
//! * **ABBREV** — every tab as `index + a fixed 3-letter abbreviation`, e.g. `1 Wld 2 Civ … 7 Lif`,
//!   the active one still marked. The middle tier when the full names no longer fit.
//! * **ACTIVE-ONLY** — just the active tab as `N/7 Name` (e.g. `6/7 Culture`, V-6(b)'s worked
//!   example): the narrowest tier, which still names the active tab AND its position in the 7-tab set.
//!
//! # K-7 number-key access is NEVER gated by the bar (display-only, G-7)
//!
//! This module renders the bar's TEXT only — it is pure display (G-7). The number keys 1-7 (K-7) map to
//! tabs in [`crate::input::tabs::Tab::from_number_key`] regardless of what the bar shows: even in the
//! ACTIVE-ONLY tier, where only one tab name is painted, pressing `4` still jumps to Science. The bar's
//! visual degrade and the key bindings are independent axes, so the degrade NEVER removes a tab's
//! reachability (V-6(b) "with number-key access (K-7) unchanged throughout").
//!
//! # Discipline
//!
//! PURE / TOTAL / no-panic (D-4) and deterministic / byte-stable for identical `(active, width)`
//! (G-7 / D-3): the tier choice is a fixed width cascade (never a hash/map iteration), the tab order is
//! the fixed L-4 [`Tab::ALL`] sequence, and there is no clock / RNG. WIDTH-1-SAFE: the result is
//! hard-truncated to `width` columns via [`crate::width::truncate_to_width`], so even a 1-column
//! terminal yields a single clipped row that never bleeds (G-5/G-5a).
//!
//! `doc_markdown` (pedantic) fires on the dense requirement-ID jargon (L-4, V-6(b), K-7, G-7); a
//! module-scoped allow is cleaner than backticking every token (mirrors `crate::tabs::science`).
#![allow(clippy::doc_markdown)]
// Match the kernel robustness posture (D-4): no unwrap/expect/panic/todo in non-test code.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use crate::input::tabs::Tab;
use crate::width::{str_width, truncate_to_width};

/// The marker placed to the LEFT of the active tab's entry in the FULL / ABBREV tiers (V-6(b) "marks
/// the active tab"). A plain ASCII bracket is width-1 and fixed-cell-safe (G-5a).
const ACTIVE_OPEN: char = '[';
/// The marker placed to the RIGHT of the active tab's entry (the closing companion to [`ACTIVE_OPEN`]).
const ACTIVE_CLOSE: char = ']';
/// The column gap between adjacent tab entries in the FULL / ABBREV tiers.
const ENTRY_GAP: &str = " ";

/// The full display NAME of a tab (V-6(b) FULL tier). Short, scannable words — not the verbose §3 L-4
/// descriptions (those are doc-only). Total over the closed [`Tab`] enum.
#[must_use]
fn full_name(tab: Tab) -> &'static str {
    match tab {
        Tab::World => "World",
        Tab::Civilizations => "Civ",
        Tab::Planet => "Planet",
        Tab::Science => "Science",
        Tab::Technology => "Technology",
        Tab::Culture => "Culture",
        Tab::Life => "Life",
    }
}

/// The fixed 3-letter ABBREVIATION of a tab (V-6(b) ABBREV tier). Each is exactly 3 ASCII (width-1)
/// columns so the abbreviated bar stays predictably narrow. Total over the closed [`Tab`] enum.
#[must_use]
fn abbrev_name(tab: Tab) -> &'static str {
    match tab {
        Tab::World => "Wld",
        Tab::Civilizations => "Civ",
        Tab::Planet => "Plt",
        Tab::Science => "Sci",
        Tab::Technology => "Tch",
        Tab::Culture => "Cul",
        Tab::Life => "Lif",
    }
}

/// The 1-based tab NUMBER shown beside each entry (K-7 / L-4): `Tab::index() + 1`, so World is `1` …
/// Life is `7`. The same digit the number key presses (display-only — the binding is independent).
#[must_use]
fn tab_number(tab: Tab) -> usize {
    tab.index() + 1
}

/// Render ONE tab's entry for the FULL / ABBREV tiers: `"N Name"`, wrapped in the active markers when it
/// is the active tab (e.g. `"[2 Civ]"`), otherwise plain (`"2 Civ"`).
fn entry(tab: Tab, active: Tab, name: &str) -> String {
    let body = format!("{} {name}", tab_number(tab));
    if tab == active {
        format!("{ACTIVE_OPEN}{body}{ACTIVE_CLOSE}")
    } else {
        body
    }
}

/// Build a full bar line at one tier by joining every tab's [`entry`] with the column gap. `name_of`
/// selects the tier's per-tab label (full vs abbreviated).
fn tier_line(active: Tab, name_of: fn(Tab) -> &'static str) -> String {
    let mut out = String::new();
    for (i, &tab) in Tab::ALL.iter().enumerate() {
        if i > 0 {
            out.push_str(ENTRY_GAP);
        }
        out.push_str(&entry(tab, active, name_of(tab)));
    }
    out
}

/// The ACTIVE-ONLY tier line (V-6(b) narrowest tier): `"N/7 Name"`, e.g. `"6/7 Culture"`. Names ONLY
/// the active tab plus its position in the 7-tab set — the most compact form that still identifies it.
fn active_only_line(active: Tab) -> String {
    format!(
        "{}/{} {}",
        tab_number(active),
        Tab::ALL.len(),
        full_name(active)
    )
}

/// Render the L-4 TAB BAR for `active` into at most `width` columns, degrading by available WIDTH per
/// V-6(b): the WIDEST of the three tiers (FULL → ABBREV → ACTIVE-ONLY) that fits is chosen, and the
/// result is hard-truncated to `width` so it is always exactly one row and never wider than `width`
/// (WIDTH-1-SAFE, G-5/G-5a). The active tab is marked in the FULL / ABBREV tiers and named in the
/// ACTIVE-ONLY tier.
///
/// Number-key access (K-7) is UNCHANGED regardless of the tier rendered: this is display-only (G-7),
/// so pressing `1`-`7` still jumps to the matching tab even when the bar shows only the active name.
///
/// Pure / deterministic / byte-stable for identical `(active, width)` (G-7 / D-3): the tier choice is a
/// fixed width cascade, the tab order is the fixed [`Tab::ALL`] sequence, with no clock / RNG.
#[must_use]
pub fn render_tab_bar(active: Tab, width: usize) -> String {
    // WIDEST-that-fits cascade (V-6(b)): try FULL, then ABBREV, then ACTIVE-ONLY. The chosen line is
    // hard-truncated to `width` so even the narrowest tier can never overrun a 1-column terminal.
    let full = tier_line(active, full_name);
    if str_width(&full) <= width {
        return full;
    }
    let abbrev = tier_line(active, abbrev_name);
    if str_width(&abbrev) <= width {
        return abbrev;
    }
    // ACTIVE-ONLY is the floor; if even it does not fit, truncation clips it (still names as much of the
    // active tab as the columns allow — never a panic, never a bleed).
    truncate_to_width(&active_only_line(active), width)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    /// A width that comfortably fits the FULL tier (the design ~74 cols, L-2).
    const WIDE: usize = 74;

    #[test]
    fn wide_shows_full_names_with_the_active_marked() {
        // V-6(b) FULL tier: every tab as "N Name", the active one wrapped in markers.
        let bar = render_tab_bar(Tab::World, WIDE);
        assert!(str_width(&bar) <= WIDE);
        // Full names present.
        assert!(bar.contains("World"));
        assert!(bar.contains("Science"));
        assert!(bar.contains("Life"));
        // The active tab (World, index 1) is marked; an inactive one is not.
        assert!(bar.contains("[1 World]"), "active marked: {bar}");
        assert!(bar.contains("7 Life"));
        assert!(!bar.contains("[7 Life]"), "inactive not marked: {bar}");
    }

    #[test]
    fn the_active_marker_follows_the_active_tab() {
        // A different active tab is the one that gets the markers.
        let bar = render_tab_bar(Tab::Culture, WIDE);
        assert!(bar.contains("[6 Culture]"), "{bar}");
        assert!(!bar.contains("[1 World]"), "{bar}");
    }

    #[test]
    fn medium_width_shows_abbreviations() {
        // A width too narrow for the FULL names but wide enough for the 3-letter ABBREV tier.
        let abbrev = tier_line(Tab::World, abbrev_name);
        let full = tier_line(Tab::World, full_name);
        let w = str_width(&abbrev);
        // Pick a width between the two tiers' widths so FULL must give way to ABBREV.
        assert!(w < str_width(&full), "abbrev must be narrower than full");
        let bar = render_tab_bar(Tab::World, w);
        assert!(str_width(&bar) <= w);
        // Abbreviations present, FULL names gone.
        assert!(bar.contains("Wld"), "{bar}");
        assert!(bar.contains("Tch"), "{bar}");
        assert!(!bar.contains("Technology"), "full name dropped: {bar}");
        // The active tab is still marked in the ABBREV tier.
        assert!(bar.contains("[1 Wld]"), "{bar}");
    }

    #[test]
    fn narrow_shows_active_only_n_of_seven_name() {
        // V-6(b) ACTIVE-ONLY tier: too narrow for even the ABBREV tier -> "N/7 Name".
        let abbrev = tier_line(Tab::Culture, abbrev_name);
        // One column short of the ABBREV tier forces the active-only floor.
        let w = str_width(&abbrev) - 1;
        let bar = render_tab_bar(Tab::Culture, w);
        assert!(str_width(&bar) <= w);
        // The ABBREV tier really does not fit at this width, so we are in the active-only floor.
        assert!(str_width(&abbrev) > w, "abbrev would not fit at width {w}");
        assert!(bar.starts_with("6/7"), "active-only form: {bar}");
        assert!(bar.contains("Culture"), "{bar}");
    }

    #[test]
    fn active_only_example_matches_the_requirement() {
        // V-6(b)'s worked example: Culture (tab 6 of 7) renders exactly "6/7 Culture" when that fits but
        // the ABBREV tier does not.
        let line = active_only_line(Tab::Culture);
        assert_eq!(line, "6/7 Culture");
        // Render at exactly that width: it fits, so it is returned verbatim.
        let bar = render_tab_bar(Tab::Culture, str_width(&line));
        // Confirm the ABBREV tier would NOT have fit at this width (so we really are in the floor tier).
        assert!(str_width(&tier_line(Tab::Culture, abbrev_name)) > str_width(&line));
        assert_eq!(bar, "6/7 Culture");
    }

    #[test]
    fn width_one_safe_at_every_width() {
        // V-6(b) / G-5a: the bar is one row no wider than `width` for EVERY width, including 0 and 1.
        for active in Tab::ALL {
            for w in [0usize, 1, 2, 5, 11, 20, 40, WIDE, 200] {
                let bar = render_tab_bar(active, w);
                assert!(
                    str_width(&bar) <= w,
                    "active {active:?} width {w}: bar width {} exceeds {w} ({bar:?})",
                    str_width(&bar)
                );
                // Always a single row — no embedded newline could split the L-4 row.
                assert!(!bar.contains('\n'), "single row: {bar:?}");
            }
        }
    }

    #[test]
    fn byte_stable_for_identical_input() {
        // D-3 / G-7: identical (active, width) -> identical bytes.
        let a = render_tab_bar(Tab::Science, 50);
        let b = render_tab_bar(Tab::Science, 50);
        assert_eq!(a, b);
    }
}
