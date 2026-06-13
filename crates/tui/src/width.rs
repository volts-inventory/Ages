//! Display-width + UTF-8 discipline for the dashboard (G-5 / G-5a).
//!
//! Two terminal-rendering hazards this module exists to defeat:
//!
//! * **G-5 — multi-byte safety.** A glyph such as `⚔` is several UTF-8 bytes; a write that splits it
//!   mid-byte corrupts the stream on a slow / mobile SSH terminal. Everything here measures and slices
//!   on GRAPHEME / character boundaries, never byte offsets, so a multi-byte glyph is never split.
//! * **G-5a — fixed-cell alignment.** The map alphabet (M-1 / M-4 / M-8) and per-cell fills (M-6) live
//!   in a FIXED-CELL grid where every glyph MUST occupy exactly one terminal column, or the grid
//!   misaligns. A width-2 glyph (`⚔`, emoji, a wide CJK code point) or a zero-width combining mark in
//!   that grid is a bug. This module provides the validator that catches one and the ASCII fallback
//!   that repairs it, plus the HARD-TRUNCATE for the fixed-width sidebar (~30 cols, L-8) that counts
//!   ACTUAL terminal width so no line — not even one whose width-2 glyph straddles the last cell —
//!   bleeds into the map column.
//!
//! Width measurement uses the `unicode-width` crate (the same table `ratatui` itself uses to lay out
//! its `Buffer`), so our truncation accounting and ratatui's blit agree to the column.

use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// The marker appended by [`truncate_to_width`] when content is clipped. One display column wide
/// (`…`, U+2026 HORIZONTAL ELLIPSIS is width-1), so the truncation budget arithmetic stays exact.
pub const ELLIPSIS: char = '…';

/// The width-1 ASCII glyph substituted for any non-width-1 code point found in a fixed-cell region
/// (G-5a fallback). `?` is unambiguous, width-1, and visually flags "a glyph that did not belong in
/// the fixed grid" without misaligning it.
pub const FIXED_CELL_FALLBACK: char = '?';

/// The S-3 "active war" mark (G-5a), as a STRING — the EMOJI-PRESENTATION form `U+2694 U+FE0F`, which
/// `unicode-width` (and therefore ratatui's own `Buffer` layout) measures as DISPLAY-WIDTH 2, so the
/// compositor accounts for its column span when placing following text. The BARE `U+2694` code point
/// is width-1 per the Unicode East-Asian-Width table; the variation selector `U+FE0F` is what requests
/// the width-2 emoji presentation the requirement's "width-2 war mark" intends. Per G-5a, this
/// variation-selector form is FORBIDDEN in the fixed-cell map/per-cell grids (where every glyph must be
/// width-1) and is used ONLY in the free-flowing sidebar/log text. Downstream panes (SIDEBAR,
/// MAP-MONO-LEGEND) MUST emit this constant rather than a bare `'⚔'` so the rendered width matches the
/// measured width.
pub const WAR_MARK: &str = "\u{2694}\u{FE0F}";

/// Measure the terminal display width of `s` in columns, accounting for width-2 glyphs (CJK, the `⚔`
/// war mark of S-3) and zero-width combining marks.
///
/// This is the authoritative width used by the truncation/budget logic so it agrees with how
/// `ratatui` lays the same string into its `Buffer`.
#[must_use]
pub fn str_width(s: &str) -> usize {
    UnicodeWidthStr::width(s)
}

/// Measure the terminal display width of a single `char` in columns.
///
/// Returns `0` for a zero-width / combining code point, `1` for a normal cell, `2` for a wide glyph.
/// A control character has no defined print width and yields `None`.
#[must_use]
pub fn char_width(c: char) -> Option<usize> {
    UnicodeWidthChar::width(c)
}

/// Is `c` a legal glyph for a FIXED-CELL region (G-5a)? True only for code points that occupy EXACTLY
/// one terminal column.
///
/// Rejects width-2 glyphs (`⚔`, emoji, wide CJK), zero-width / combining marks, and control
/// characters — every glyph that would misalign the map grid. Callers repair a rejected glyph with
/// [`FIXED_CELL_FALLBACK`] (see [`sanitize_fixed_cell`]).
#[must_use]
pub fn is_fixed_cell_glyph(c: char) -> bool {
    char_width(c) == Some(1)
}

/// Validate that every glyph of `s` is display-width-1 — the G-5a fixed-cell guarantee.
///
/// Returns `Ok(())` when `s` is safe to place in the map grid, or `Err(`[`FixedCellViolation`]`)`
/// naming the FIRST offending glyph (its char-index and the char) so a test or a debug assertion can
/// pinpoint the misaligning code point.
///
/// # Errors
///
/// Returns [`FixedCellViolation`] for the first glyph in `s` that is not display-width-1.
pub fn validate_fixed_cell(s: &str) -> Result<(), FixedCellViolation> {
    for (index, c) in s.chars().enumerate() {
        if !is_fixed_cell_glyph(c) {
            return Err(FixedCellViolation { index, glyph: c });
        }
    }
    Ok(())
}

/// The first non-width-1 glyph found by [`validate_fixed_cell`] in a fixed-cell string (G-5a).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FixedCellViolation {
    /// Char-index (NOT byte offset) of the offending glyph within the validated string.
    pub index: usize,
    /// The offending glyph itself (a width-2, combining, or control code point).
    pub glyph: char,
}

/// Rewrite `s` so every glyph is display-width-1, substituting [`FIXED_CELL_FALLBACK`] for any code
/// point that is not (G-5a ASCII fallback). The result is always safe for the map grid: it has the
/// same CHAR count as `s` and a display width equal to that char count.
///
/// Use this to repair untrusted text before it enters a fixed-cell region; trusted, vetted alphabets
/// should already pass [`validate_fixed_cell`] unchanged.
#[must_use]
pub fn sanitize_fixed_cell(s: &str) -> String {
    s.chars()
        .map(|c| {
            if is_fixed_cell_glyph(c) {
                c
            } else {
                FIXED_CELL_FALLBACK
            }
        })
        .collect()
}

/// HARD-TRUNCATE `s` to at most `max_width` terminal columns (G-5a / L-8), appending [`ELLIPSIS`] when
/// content is dropped, counting ACTUAL display width so the result NEVER exceeds `max_width` columns —
/// even when a width-2 glyph straddles the boundary.
///
/// Guarantees, for any input:
/// * the returned string's [`str_width`] is `<= max_width`;
/// * it is sliced on glyph boundaries (G-5: no multi-byte glyph is split);
/// * if `s` already fits, it is returned unchanged (no spurious ellipsis);
/// * if it does not fit, an [`ELLIPSIS`] is the last glyph and the total still fits — when a width-2
///   glyph would straddle the last column it is DROPPED whole (never half-painted) and the ellipsis
///   takes the freed cell.
///
/// `max_width == 0` yields an empty string (nothing, not even the ellipsis, can fit in zero columns).
#[must_use]
pub fn truncate_to_width(s: &str, max_width: usize) -> String {
    if str_width(s) <= max_width {
        return s.to_string();
    }
    if max_width == 0 {
        return String::new();
    }
    // We must leave room for the 1-column ellipsis, so fill up to `max_width - 1` columns of content,
    // then append the marker. Walk glyph-by-glyph (never byte offsets) accumulating display width; a
    // width-2 glyph that would cross the `budget` boundary is dropped WHOLE (never half-painted).
    let budget = max_width - 1;
    let mut out = String::new();
    let mut used = 0usize;
    for c in s.chars() {
        let w = char_width(c).unwrap_or(0);
        if used + w > budget {
            break;
        }
        out.push(c);
        used += w;
    }
    out.push(ELLIPSIS);
    out
}

/// Pad `s` on the right with spaces to EXACTLY `width` terminal columns, or hard-truncate it to fit
/// (via [`truncate_to_width`]) when it is too wide — the fixed-width field primitive the sidebar
/// (L-8) and any aligned column layout build on.
///
/// The returned string is always exactly `width` display columns (assuming the ASCII space is width-1,
/// which it is). When truncation occurs the ellipsis rule of [`truncate_to_width`] applies.
#[must_use]
pub fn fit_to_width(s: &str, width: usize) -> String {
    let truncated = truncate_to_width(s, width);
    let used = str_width(&truncated);
    let mut out = truncated;
    // `width >= used` always holds: truncate_to_width never exceeds `width`. Pad the remainder.
    for _ in 0..(width - used) {
        out.push(' ');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii_width_is_byte_count() {
        assert_eq!(str_width("hello"), 5);
    }

    #[test]
    fn multibyte_glyph_width_is_columns_not_bytes() {
        // U+00E9 `é` is 2 UTF-8 bytes but ONE display column.
        let e_acute = "\u{00E9}";
        assert_eq!(e_acute.len(), 2);
        assert_eq!(str_width(e_acute), 1);
        // The BARE U+2694 `⚔` is 3 bytes and width-1 per the Unicode table (a common pitfall — the
        // requirement's "width-2 war mark" is the EMOJI-PRESENTATION form, not the bare code point).
        let bare_swords = "\u{2694}";
        assert_eq!(bare_swords.len(), 3);
        assert_eq!(str_width(bare_swords), 1);
        // The width-2 war mark IS the FE0F emoji-presentation form (the single source of truth is
        // `WAR_MARK`), measured as 2 columns — matching ratatui's own Buffer layout.
        assert_eq!(str_width(WAR_MARK), 2);
        assert_eq!(str_width("\u{2694}\u{FE0F}"), 2);
        // A CJK ideograph is the canonical unambiguous width-2 glyph.
        assert_eq!(str_width("中"), 2);
        // A mixed string is measured by column, not byte length (G-5): `a` + width-2 mark + `b` = 4.
        assert_eq!(str_width("a中b"), 4);
    }

    #[test]
    fn fixed_cell_validator_accepts_width1_alphabet() {
        // A representative vetted map alphabet (box rules, hatches, ASCII) — all width-1.
        assert!(validate_fixed_cell("#.~^:+|-").is_ok());
    }

    #[test]
    fn fixed_cell_validator_catches_width2_glyph() {
        // A width-2 CJK glyph is illegal in the fixed grid (it would consume two columns); the
        // validator names the offending char + its index.
        let err = validate_fixed_cell("ab中c").unwrap_err();
        assert_eq!(err.index, 2);
        assert_eq!(err.glyph, '中');
    }

    #[test]
    fn fixed_cell_validator_catches_zero_width_mark() {
        // A combining acute accent is zero-width — also illegal (it would not advance the grid).
        let combining = "a\u{0301}";
        assert!(validate_fixed_cell(combining).is_err());
    }

    #[test]
    fn sanitize_replaces_offenders_with_width1_fallback() {
        let repaired = sanitize_fixed_cell("a中b");
        assert_eq!(repaired, "a?b");
        // Post-repair it MUST pass the validator and be exactly its char-count wide.
        assert!(validate_fixed_cell(&repaired).is_ok());
        assert_eq!(str_width(&repaired), repaired.chars().count());
    }

    #[test]
    fn truncate_leaves_fitting_string_untouched() {
        assert_eq!(truncate_to_width("abc", 5), "abc");
        assert_eq!(truncate_to_width("abc", 3), "abc");
    }

    #[test]
    fn truncate_appends_ellipsis_within_budget() {
        let out = truncate_to_width("abcdef", 4);
        // Exactly 4 columns: 3 content + 1 ellipsis.
        assert_eq!(out, "abc…");
        assert_eq!(str_width(&out), 4);
    }

    #[test]
    fn truncate_never_exceeds_width_with_straddling_width2_glyph() {
        // A 30-col sidebar line whose width-2 glyphs would straddle the last cell. The result must NOT
        // exceed 30 columns and must NOT split a glyph (G-5 / G-5a / L-8).
        let line = "Civ Aldari 中中中中中中中中中中中中中中中中";
        let out = truncate_to_width(line, 30);
        assert!(
            str_width(&out) <= 30,
            "width {} exceeded 30",
            str_width(&out)
        );
        assert!(out.ends_with(ELLIPSIS));
        // The width-2 glyph at the boundary is dropped whole — output width is even+1(ellipsis) or
        // less, never a half-glyph artifact. Re-validate it never crosses 30 under any prefix.
        assert!(str_width(&out) <= 30);
    }

    #[test]
    fn truncate_drops_straddling_glyph_whole() {
        // Budget leaves room for content width 3, but the next width-2 glyph would overflow -> it is
        // dropped whole, the ellipsis lands earlier, total == max but never a split glyph.
        let out = truncate_to_width("a中中z", 4); // max 4 -> budget 3 -> "a"(1) then 中(2)=3 fits, next 中 would be 5>3 stop
        assert_eq!(out, "a中…");
        assert_eq!(str_width(&out), 4);
    }

    #[test]
    fn war_mark_is_width_two_in_free_text() {
        // The S-3 war mark constant is the FE0F emoji-presentation form, width-2 (G-5a free text), and
        // is correctly forbidden in a fixed-cell region (the FE0F variation selector is zero-width).
        assert_eq!(str_width(WAR_MARK), 2);
        assert_eq!(str_width(&format!("at war {WAR_MARK}")), 9);
        assert!(validate_fixed_cell(WAR_MARK).is_err());
    }

    #[test]
    fn truncate_zero_width_is_empty() {
        assert_eq!(truncate_to_width("anything", 0), "");
    }

    #[test]
    fn fit_pads_to_exact_width() {
        assert_eq!(fit_to_width("ab", 5), "ab   ");
        assert_eq!(str_width(&fit_to_width("ab", 5)), 5);
    }

    #[test]
    fn fit_truncates_overlong() {
        let out = fit_to_width("abcdefgh", 4);
        assert_eq!(str_width(&out), 4);
        assert_eq!(out, "abc…");
    }
}
