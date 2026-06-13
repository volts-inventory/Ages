//! The L-6 "terminal too small" BANNER content + degrade messaging.
//!
//! When the live terminal is smaller than the minimum frame, [`Regions::compute`] returns
//! [`DegradeMode::Banner`] and the compositor paints ONLY a single centered line (compositor.rs,
//! `paint_banner`). The compositor supplies the PAINT; this module supplies the TEXT: a
//! `"terminal too small — need ≥{min_w}×{min_h}, have {w}×{h}"` line built into a [`FrameContent`] the
//! compositor blits.
//!
//! # Reuse, not reimplementation
//!
//! The minimum frame size is NOT re-derived here — it is read from the layout ladder via
//! [`Regions::minimum_frame_width`] / [`Regions::minimum_frame_height`] (regions.rs), so the banner
//! always names the SAME threshold the degrade ladder used to decide it was a banner. The threshold
//! helper [`is_below_banner_threshold`] likewise READS [`Regions::compute`]'s own
//! [`DegradeMode::Banner`] verdict rather than re-checking widths/heights — one source of truth (D-3).
//!
//! # Display-only (G-7)
//!
//! Banner text is pure display: a function of `(w, h, flags)` only, touching no world quantity. Built
//! from those inputs alone it is byte-stable (D-3): identical size + flags ⇒ identical banner string.
//
// `doc_markdown` (pedantic): the prose is dense with domain jargon (L-6, D-3, G-7, FrameContent) — a
// module-scoped allow is cleaner than backticking every token (mirrors lib.rs / the sibling modules).
#![allow(clippy::doc_markdown)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use crate::compositor::FrameContent;
use crate::regions::{DegradeMode, LayoutFlags, Regions};

/// Build the single-line L-6 banner text for a terminal of `(width, height)` under display-only
/// `flags`. Names the MINIMUM frame the ladder requires and the CURRENT size, e.g.
/// `"terminal too small — need ≥74×40, have 30×12"`.
///
/// The minimum is read from the layout ladder ([`Regions::minimum_frame_width`] /
/// [`Regions::minimum_frame_height`]), never re-derived, so it tracks the active `flags` (a smaller
/// `--grid-height` lowers the required height — L-6 / L-7). Pure: identical `(width, height, flags)`
/// yield a byte-identical string (D-3).
#[must_use]
pub fn banner_text(width: u16, height: u16, flags: LayoutFlags) -> String {
    let min_w = Regions::minimum_frame_width(flags);
    let min_h = Regions::minimum_frame_height(flags);
    format!("terminal too small — need ≥{min_w}×{min_h}, have {width}×{height}")
}

/// Build a [`FrameContent`] carrying ONLY the L-6 banner line, ready for the compositor to blit (it
/// paints the `banner` field centered on the first row in [`DegradeMode::Banner`]). All region fields
/// stay empty: in banner mode the compositor skips them anyway, so no pane content is wasted.
///
/// Returns the content unconditionally; callers that want "banner only when actually too small" should
/// gate on [`is_below_banner_threshold`] (or on `regions.degrade`) first — see [`banner_for`].
#[must_use]
pub fn banner_content(width: u16, height: u16, flags: LayoutFlags) -> FrameContent {
    FrameContent {
        banner: banner_text(width, height, flags),
        ..FrameContent::default()
    }
}

/// Is the live `(width, height)` below the L-6 banner threshold for these `flags`? Reads the layout
/// ladder's OWN verdict — [`Regions::compute`] classifying the size as [`DegradeMode::Banner`] — rather
/// than re-checking dimension floors here, so this can never disagree with what the compositor draws.
#[must_use]
pub fn is_below_banner_threshold(width: u16, height: u16, flags: LayoutFlags) -> bool {
    Regions::compute(width, height, flags).degrade == DegradeMode::Banner
}

/// The banner [`FrameContent`] for `regions` IF it degraded to [`DegradeMode::Banner`], else `None`.
///
/// This is the convenience the render surface uses: it consults `regions.degrade` (already computed by
/// the ladder) and builds the banner only in banner mode, reading the current size from
/// `regions.frame`. In every non-banner mode it returns `None` so the caller renders real panes.
#[must_use]
pub fn banner_for(regions: &Regions, flags: LayoutFlags) -> Option<FrameContent> {
    if regions.degrade == DegradeMode::Banner {
        Some(banner_content(
            regions.frame.width,
            regions.frame.height,
            flags,
        ))
    } else {
        None
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::regions::{DEFAULT_HEIGHT, DEFAULT_WIDTH};

    #[test]
    fn banner_text_names_the_minimum_and_the_current_size() {
        let flags = LayoutFlags::default();
        let text = banner_text(30, 12, flags);
        let min_w = Regions::minimum_frame_width(flags);
        let min_h = Regions::minimum_frame_height(flags);
        // It must name BOTH the required minimum and what we actually have (L-6 message).
        assert!(text.contains(&min_w.to_string()), "names min width: {text}");
        assert!(
            text.contains(&min_h.to_string()),
            "names min height: {text}"
        );
        assert!(text.contains("30"), "names current width: {text}");
        assert!(text.contains("12"), "names current height: {text}");
    }

    #[test]
    fn banner_text_is_byte_stable_for_identical_size_and_flags() {
        // D-3: pure function of (w, h, flags).
        let a = banner_text(40, 20, LayoutFlags::default());
        let b = banner_text(40, 20, LayoutFlags::default());
        assert_eq!(a, b);
        // The bytes themselves are stable, not just structural equality.
        assert_eq!(a.as_bytes(), b.as_bytes());
    }

    #[test]
    fn threshold_tracks_the_ladder_verdict() {
        let flags = LayoutFlags::default();
        // A tiny terminal is below the banner threshold...
        assert!(is_below_banner_threshold(20, 12, flags));
        // ...and the full design frame is NOT.
        assert!(!is_below_banner_threshold(
            DEFAULT_WIDTH,
            DEFAULT_HEIGHT,
            flags
        ));
        // The helper agrees EXACTLY with the ladder it reads (one source of truth).
        for (w, h) in [(20u16, 12u16), (74, 40), (55, 40), (36, 5)] {
            let ladder = Regions::compute(w, h, flags).degrade == DegradeMode::Banner;
            assert_eq!(is_below_banner_threshold(w, h, flags), ladder, "{w}x{h}");
        }
    }

    #[test]
    fn banner_for_builds_only_in_banner_mode() {
        let flags = LayoutFlags::default();
        // Full frame -> no banner content (render real panes instead).
        let full = Regions::compute(DEFAULT_WIDTH, DEFAULT_HEIGHT, flags);
        assert!(banner_for(&full, flags).is_none());

        // Tiny frame -> banner content present, naming the tiny size.
        let tiny = Regions::compute(20, 12, flags);
        assert_eq!(tiny.degrade, DegradeMode::Banner);
        let content = banner_for(&tiny, flags).expect("banner in banner mode");
        assert!(
            content.banner.contains("20"),
            "banner names size: {}",
            content.banner
        );
        // All region fields stay empty — the compositor paints only the banner in this mode.
        assert!(content.map.is_empty());
        assert!(content.sidebar.is_empty());
        assert!(content.status.is_empty());
    }

    #[test]
    fn banner_content_carries_only_the_banner_field() {
        let c = banner_content(10, 4, LayoutFlags::default());
        assert!(!c.banner.is_empty());
        assert!(c.tab_bar.is_empty() && c.legend.is_empty() && c.log.is_empty());
    }
}
