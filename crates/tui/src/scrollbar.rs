//! `scrollbar` — the K-9 SCROLL-POSITION INDICATOR for a scrollable active pane (REQUIREMENTS-TUI.md §8
//! K-9, §16 D-3).
//!
//! A scrollable pane (a detail pane, the event log, or a data tab's list / matrix / detail — V-1) shows a
//! visible indicator of where the viewport sits in the content (K-9), so long lists and the V-4 diplomacy
//! matrix are navigable. This module computes that indicator as a PURE function of `(offset,
//! viewport_height, content_len)` — VIEW-STATE only (D-3): it is NEVER part of the feed, and identical
//! inputs always yield the identical indicator (deterministic).
//!
//! # Two forms (K-9)
//!
//! - a RIGHT-EDGE TRACK + THUMB: a vertical column of glyphs, `viewport_height` cells tall, with a
//!   proportional THUMB (the filled run) sized to the visible fraction and positioned by the scroll
//!   offset. The normal form, used whenever the track is tall enough to be meaningful.
//! - a `row r/N` MARKER: the compact fallback for a pane header when the pane is too SHORT for a
//!   meaningful track (a 1–2 row pane). `r` is the 1-based first-visible row, `N` the content length.
//!
//! Both clamp at the ends (offset `0` → thumb at the TOP; the last page → thumb at the BOTTOM), and a
//! pane whose content FITS (no scrolling possible) reports [`Scrollbar::is_scrollable`] `false` so the
//! caller can omit the indicator entirely.
//!
//! `doc_markdown` (pedantic) fires on the dense requirement-ID jargon (K-9, D-3, V-1/V-4); a module-scoped
//! allow is cleaner than backticking every token (mirrors the M8 siblings).
#![allow(clippy::doc_markdown)]
// Match the kernel robustness posture (D-4): no unwrap/expect/panic/todo in non-test code.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

/// The track THUMB glyph (the filled run marking the visible window).
pub const THUMB_GLYPH: char = '█';
/// The track GROOVE glyph (the unfilled run above / below the thumb).
pub const TRACK_GLYPH: char = '░';

/// The K-9 scroll-position indicator for one scrollable pane — a pure, deterministic VIEW-STATE value
/// (D-3) over `(offset, viewport_height, content_len)`.
///
/// Construct with [`Scrollbar::new`] (it CLAMPS the offset into the valid `0..=max_offset` range), then
/// read [`Scrollbar::track`] for the right-edge track+thumb glyph column or [`Scrollbar::marker`] for the
/// compact `row r/N` header form. A pane whose content fits the viewport is NOT scrollable
/// ([`Scrollbar::is_scrollable`] `false`) — the caller omits the indicator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scrollbar {
    /// The clamped top scroll offset (the index of the first VISIBLE content row), in `0..=max_offset`.
    offset: usize,
    /// The pane's visible height in rows (the track length). `0` is degenerate — no track is drawn.
    viewport_height: usize,
    /// The total content length in rows (`N` in the `row r/N` marker).
    content_len: usize,
}

impl Scrollbar {
    /// Build the indicator for a pane at scroll `offset` with `viewport_height` visible rows over
    /// `content_len` content rows. The `offset` is CLAMPED into `0..=max_offset` (the loop may hand a stale
    /// offset after a shrink — S-6(c) — so the indicator never points past the end).
    #[must_use]
    pub fn new(offset: usize, viewport_height: usize, content_len: usize) -> Self {
        let max = content_len.saturating_sub(viewport_height);
        Self {
            offset: offset.min(max),
            viewport_height,
            content_len,
        }
    }

    /// The clamped top scroll offset (the first visible content row index).
    #[must_use]
    pub fn offset(&self) -> usize {
        self.offset
    }

    /// The maximum valid top offset (`content_len - viewport_height`, or `0` when the content fits). The
    /// last page sits at this offset.
    #[must_use]
    pub fn max_offset(&self) -> usize {
        self.content_len.saturating_sub(self.viewport_height)
    }

    /// `true` when the content is TALLER than the viewport — i.e. scrolling is possible and the indicator
    /// is meaningful (K-9). When `false` the content fits and the caller omits the indicator.
    #[must_use]
    pub fn is_scrollable(&self) -> bool {
        self.content_len > self.viewport_height && self.viewport_height > 0
    }

    /// The thumb's `(start_row, len)` within the track (both in `0..viewport_height`), proportional to the
    /// visible fraction and positioned by the offset (K-9).
    ///
    /// The thumb length is `round(viewport_height * viewport_height / content_len)`, floored at `1` so it
    /// is always visible, and the start row is `round(offset * (viewport_height - thumb_len) / max_offset)`
    /// so offset `0` sits at the TOP and the last page sits flush at the BOTTOM (clamped at both ends).
    /// Returns `(0, 0)` for a non-scrollable / zero-height pane (no thumb).
    #[must_use]
    pub fn thumb(&self) -> (usize, usize) {
        if !self.is_scrollable() {
            return (0, 0);
        }
        let vh = self.viewport_height;
        // Thumb length ∝ the visible fraction, at least 1 and at most the full track. `vh*vh` is bounded by
        // the realistic pane area; the `min(vh)` and `max(1)` keep it in `1..=vh`.
        let thumb_len = ((vh * vh) / self.content_len).clamp(1, vh);
        let travel = vh - thumb_len; // rows the thumb can move
        let max_off = self.max_offset();
        // Position by the offset fraction. `max_off > 0` here (scrollable ⇒ content_len > vh). Round to the
        // nearest row so the ends sit flush; integer round-half-up via `+ max_off/2`.
        let start = if max_off == 0 {
            0
        } else {
            ((self.offset * travel) + (max_off / 2)) / max_off
        };
        (start.min(travel), thumb_len)
    }

    /// The right-edge TRACK+THUMB as a column of `viewport_height` glyph strings (one single-glyph string
    /// per row, top-to-bottom) — the normal K-9 indicator form. Thumb rows are [`THUMB_GLYPH`], groove
    /// rows are [`TRACK_GLYPH`]. An empty column when the pane is not scrollable (the caller omits it) or
    /// the viewport height is `0`.
    #[must_use]
    pub fn track(&self) -> Vec<String> {
        if !self.is_scrollable() {
            return Vec::new();
        }
        let (start, len) = self.thumb();
        let end = start.saturating_add(len);
        (0..self.viewport_height)
            .map(|row| {
                if row >= start && row < end {
                    THUMB_GLYPH.to_string()
                } else {
                    TRACK_GLYPH.to_string()
                }
            })
            .collect()
    }

    /// The COMPACT `row r/N` marker (K-9 fallback) for a pane header too short for a meaningful track. `r`
    /// is the 1-based first-VISIBLE row (`offset + 1`, clamped to `1..=N`), `N` the content length, e.g.
    /// `"row 12/240"`. For empty content this is `"row 0/0"`. Always available regardless of scrollability,
    /// so a narrow pane can show position even when [`Scrollbar::track`] is omitted.
    #[must_use]
    pub fn marker(&self) -> String {
        if self.content_len == 0 {
            return "row 0/0".to_string();
        }
        // 1-based first-visible row, clamped into 1..=content_len.
        let r = (self.offset + 1).min(self.content_len);
        format!("row {r}/{}", self.content_len)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn content_that_fits_is_not_scrollable() {
        // K-9: a pane whose content fits its viewport shows no indicator.
        let sb = Scrollbar::new(0, 10, 8);
        assert!(!sb.is_scrollable());
        assert!(sb.track().is_empty(), "no track when not scrollable");
        assert_eq!(sb.thumb(), (0, 0));
        assert_eq!(sb.max_offset(), 0);
    }

    #[test]
    fn offset_is_clamped_into_range() {
        // S-6(c): a stale offset past the end is clamped to the last page, never out of range.
        let sb = Scrollbar::new(1000, 10, 30);
        assert_eq!(sb.max_offset(), 20);
        assert_eq!(sb.offset(), 20, "offset clamped to max_offset");
    }

    #[test]
    fn thumb_sits_at_the_top_at_offset_zero_and_the_bottom_at_the_last_page() {
        // K-9: offset 0 -> thumb flush at the top; the last page -> thumb flush at the bottom.
        let top = Scrollbar::new(0, 10, 100);
        let (start, len) = top.thumb();
        assert_eq!(start, 0, "thumb flush at the top at offset 0");
        assert!((1..=10).contains(&len));

        let bottom = Scrollbar::new(90, 10, 100); // last page (max_offset = 90)
        let (bstart, blen) = bottom.thumb();
        assert_eq!(
            bstart + blen,
            10,
            "thumb flush at the bottom on the last page"
        );
    }

    #[test]
    fn thumb_length_is_proportional_and_at_least_one() {
        // The thumb is sized to the visible fraction, floored at 1 so it never vanishes.
        let half = Scrollbar::new(0, 10, 20); // half the content visible -> ~5-row thumb
        let (_s, len) = half.thumb();
        assert_eq!(len, 5);
        // A tiny visible fraction still shows a 1-row thumb.
        let tiny = Scrollbar::new(0, 2, 10_000);
        let (_s2, len2) = tiny.thumb();
        assert_eq!(len2, 1, "thumb floored at 1 row");
    }

    #[test]
    fn track_is_a_column_of_viewport_height_glyphs_with_a_contiguous_thumb() {
        let sb = Scrollbar::new(0, 8, 32);
        let track = sb.track();
        assert_eq!(track.len(), 8, "track is viewport_height rows tall");
        // The thumb run is contiguous; count the thumb glyphs and match thumb().
        let (start, len) = sb.thumb();
        let thumb = THUMB_GLYPH.to_string();
        let thumb_rows: Vec<usize> = track
            .iter()
            .enumerate()
            .filter(|(_, g)| *g == &thumb)
            .map(|(i, _)| i)
            .collect();
        assert_eq!(thumb_rows.first().copied(), Some(start));
        assert_eq!(thumb_rows.len(), len);
        // Contiguous: max - min + 1 == len.
        if let (Some(&first), Some(&last)) = (thumb_rows.first(), thumb_rows.last()) {
            assert_eq!(last - first + 1, len, "the thumb run is contiguous");
        }
    }

    #[test]
    fn marker_is_one_based_and_clamps() {
        // K-9 fallback: "row r/N", 1-based, clamped into 1..=N.
        assert_eq!(Scrollbar::new(0, 2, 240).marker(), "row 1/240");
        assert_eq!(Scrollbar::new(11, 2, 240).marker(), "row 12/240");
        // A stale offset past the end is clamped (the new() clamp pins it to the last page first).
        let sb = Scrollbar::new(1000, 2, 240);
        assert_eq!(
            sb.marker(),
            "row 239/240",
            "first visible row on the last page"
        );
        // Empty content.
        assert_eq!(Scrollbar::new(0, 5, 0).marker(), "row 0/0");
    }

    #[test]
    fn indicator_is_deterministic_for_identical_inputs() {
        // D-3: identical (offset, viewport, content_len) -> identical indicator.
        let a = Scrollbar::new(7, 10, 50);
        let b = Scrollbar::new(7, 10, 50);
        assert_eq!(a.track(), b.track());
        assert_eq!(a.marker(), b.marker());
        assert_eq!(a.thumb(), b.thumb());
    }
}
