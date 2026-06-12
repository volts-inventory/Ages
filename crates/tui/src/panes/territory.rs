//! The MONO territory-rendering POLICY (M-5a / E-5): when the renderer DRAWS the M-5a territory boundary
//! (mono / <16-color tiers, where it is the claimed-cell discriminator) versus SUPPRESSES it and lets the
//! civ color carry the territory (full color).
//!
//! # The mono-safety property (M-5a / E-5)
//!
//! A claimed INTERIOR cell renders the M-6 population digit (`1..=9`); a NOMAD cell renders `,` (M-7); an
//! unclaimed populated cell is also just a digit-or-terrain. With ALL COLOR STRIPPED those would collide
//! — a civ's `5` and a nomad's `5`-shaped fill are the same glyph. The M-5a fix is GEOGRAPHIC: a claimed
//! cell on its civ's territory EDGE renders a FIXED width-1 boundary glyph (`│ ─ ┼ ╌`, the ONLY permitted
//! boundary alphabet — `crate::panes::map_overlay::M5A_BOUNDARY`), so every contiguous claimed region is
//! BRACKETED by a boundary that nomad / unclaimed cells NEVER draw. The enclosing boundary therefore
//! distinguishes territory from nomad / unclaimed presence with no color at all (E-5) — the digit-in-
//! civ-color is never the SOLE discriminator.
//!
//! # This module owns the POLICY, not the boundary alphabet
//!
//! `crate::panes::map_overlay` already owns the boundary alphabet ([`M5A_BOUNDARY`]) and the per-cell
//! glyph SELECTION ([`boundary_glyph`] / [`overlay_glyph`] / [`overlay_glyphs`]) — this module does NOT
//! redefine any of that. It adds the COLOR-DEPTH policy on top: [`draw_boundary_in`] decides, for a given
//! [`crate::color::ColorDepth`], whether the boundary is DRAWN (mono / Ansi16, where color cannot
//! distinguish territory) or MAY be SUPPRESSED (truecolor / 256, where the civ color already does — M-5a:
//! "in full color the boundary may be suppressed"). It also re-exports the boundary-glyph set
//! [`legend_boundary_glyphs`] the S-4 legend keys in the mono tiers. PURE / deterministic / display-only
//! (G-7).
//
// `doc_markdown` (pedantic) fires on the dense REQUIREMENTS jargon (M-5a, M-6, M-7, E-5, G-7, …); a
// module-scoped allow mirrors `crate::panes::map_overlay` and the crate-level allow in lib.rs.
#![allow(clippy::doc_markdown)]

use crate::color::ColorDepth;
use crate::panes::map_overlay::M5A_BOUNDARY;

/// Does the active `depth` require the M-5a territory boundary to be DRAWN as the claimed-cell
/// discriminator (M-5a / E-5)?
///
/// `true` in [`ColorDepth::Mono`] and [`ColorDepth::Ansi16`] — the mono / `<16-color` tiers (C-9) where
/// the civ color cannot reliably distinguish territory, so the boundary glyph MUST carry it (the
/// mono-safety property). `false` in [`ColorDepth::Ansi256`] / [`ColorDepth::TrueColor`], where the civ
/// color already distinguishes territory and the boundary MAY be suppressed (M-5a: "in full color the
/// boundary may be suppressed"). PURE / total.
#[must_use]
pub fn draw_boundary_in(depth: ColorDepth) -> bool {
    matches!(depth, ColorDepth::Mono | ColorDepth::Ansi16)
}

/// The fixed M-5a boundary micro-alphabet the S-4 legend keys (`│ ─ ┼ ╌`) — a re-export of the single
/// source of truth [`M5A_BOUNDARY`] so the legend never redefines the boundary glyphs (M-5a). PURE.
#[must_use]
pub fn legend_boundary_glyphs() -> [char; 4] {
    M5A_BOUNDARY
}

/// Is `g` one of the four permitted M-5a boundary glyphs (`│ ─ ┼ ╌`)? Used by the legend / tests to
/// recognise an on-canvas boundary glyph against the SINGLE source of truth (M-5a). PURE / total.
#[must_use]
pub fn is_boundary_glyph(g: char) -> bool {
    M5A_BOUNDARY.contains(&g)
}

/// Is a contiguous CLAIMED region BRACKETED by an M-5a boundary in `glyphs` — the mono-safety property
/// (M-5a / E-5)?
///
/// `glyphs` is one canvas row's resolved overlay glyphs (`crate::panes::map_overlay::overlay_glyphs`,
/// per cell). The discriminator holds when AT LEAST ONE boundary glyph appears wherever claimed territory
/// exists — i.e. the claimed region is enclosed by a boundary that nomad / unclaimed cells never draw, so
/// with all color stripped the territory is still distinguishable. A row with NO boundary glyph at all
/// has no bracketed territory (nomad / unclaimed / interior-only-without-edge), which is correct: a fully
/// interior single-civ closed world draws no boundary (mirrors
/// `crate::panes::map_overlay`'s geographic test). PURE / total / no-panic.
///
/// MONO-SAFETY in the no-boundary case rests on a SECOND, load-bearing invariant (documented here so it
/// is not silently broken upstream): a bare population DIGIT (`1..=9`) is drawn ONLY for a CLAIMED
/// interior cell (`map_overlay::overlay_glyph` calls `population_digit` only inside the `claimed` arm);
/// an unclaimed-but-populated cell renders the nomad `,`, never a digit. So even a fully-claimed closed
/// world with no boundary stays mono-distinguishable: a digit means "claimed", a `,` means "nomad". If a
/// future feed ever rendered an unclaimed-populated cell as a digit, this invariant — and with it the
/// no-boundary mono-safety — would break; the boundary is the discriminator ONLY when an edge exists.
#[must_use]
pub fn has_bracketing_boundary(glyphs: &[Option<char>]) -> bool {
    glyphs
        .iter()
        .filter_map(|g| *g)
        .any(|g| M5A_BOUNDARY.contains(&g))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::panes::map_overlay::{boundary_glyph, NOMAD};

    #[test]
    fn boundary_is_drawn_only_in_mono_and_16_color() {
        // M-5a / E-5: the boundary is the discriminator in the color-poor tiers; it MAY be suppressed in
        // the color-rich tiers (where the civ color distinguishes territory).
        assert!(draw_boundary_in(ColorDepth::Mono));
        assert!(draw_boundary_in(ColorDepth::Ansi16));
        assert!(!draw_boundary_in(ColorDepth::Ansi256));
        assert!(!draw_boundary_in(ColorDepth::TrueColor));
    }

    #[test]
    fn legend_boundary_glyphs_are_exactly_the_four_permitted() {
        // The legend keys EXACTLY the M-5a micro-alphabet (REUSED, not redefined): │ ─ ┼ ╌.
        let g = legend_boundary_glyphs();
        assert_eq!(g, ['\u{2502}', '\u{2500}', '\u{253C}', '\u{254C}']);
        // And nothing outside the alphabet is recognised as a boundary.
        for c in g {
            assert!(is_boundary_glyph(c));
        }
        assert!(!is_boundary_glyph('#'));
        assert!(!is_boundary_glyph(NOMAD));
        assert!(!is_boundary_glyph('5'));
    }

    #[test]
    fn claimed_interior_is_bracketed_by_a_boundary_nomad_never_draws() {
        // The mono discriminator (M-5a): a claimed region's row carries a boundary glyph; a nomad /
        // unclaimed row never does — so with all color stripped the two are distinguishable.
        // Claimed edge (boundary) + claimed interior digit:
        let claimed_row = vec![
            Some(boundary_glyph(0)), // territory edge — a boundary glyph
            Some('5'),               // claimed interior population digit
            Some(boundary_glyph(1)), // the other edge — brackets the interior
        ];
        assert!(
            has_bracketing_boundary(&claimed_row),
            "claimed territory must be bracketed by an M-5a boundary"
        );
        // A nomad / unclaimed row: nomad glyphs + digits, NO boundary glyph — the discriminator is absent,
        // which is exactly how nomad presence stays distinct from claimed territory in mono.
        let nomad_row = vec![Some(NOMAD), Some('3'), Some(NOMAD), None];
        assert!(
            !has_bracketing_boundary(&nomad_row),
            "nomad / unclaimed cells never draw the M-5a boundary"
        );
    }

    #[test]
    fn every_boundary_glyph_is_one_of_the_permitted_four() {
        // Sweep all boundary kinds: each is from the FIXED M-5a micro-alphabet (REUSED from map_overlay).
        for k in 0u8..=255 {
            assert!(is_boundary_glyph(boundary_glyph(k)));
        }
    }
}
