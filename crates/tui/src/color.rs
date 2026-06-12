//! The C-9 / E-5 COLOR model — terminal color-DEPTH detection and the band / territory color RAMPS that
//! degrade gracefully to the nearest supported tier (truecolor → 256 → 16 → mono).
//!
//! # Why color is a SEPARATE, display-only channel (G-7 / E-5)
//!
//! Color NEVER enters the fixed-cell glyph. The map alphabet (M-1 / M-4 / M-8), the M-6 population
//! digit, and the M-5a territory boundary are all width-1 glyphs chosen by SHAPE (`crate::panes::map`,
//! `crate::panes::map_overlay`, `crate::panes::territory`); this module only supplies the STYLE
//! (foreground color) a pane MAY apply on top. The shape carries the meaning, so stripping all color
//! (mono, or `--no-color`) never loses a discriminator (E-5): a claimed interior still survives because
//! the M-5a boundary brackets it (`crate::panes::territory`). Color is display-only (G-7) — it is a pure
//! function of the depth tier + the thing being keyed, and it never feeds back into the world.
//!
//! # The C-9 depth tiers + graceful degrade (E-5)
//!
//! [`ColorDepth`] is the detected (or forced) tier: [`ColorDepth::TrueColor`] (24-bit),
//! [`ColorDepth::Ansi256`] (the xterm 256-color cube), [`ColorDepth::Ansi16`] (the 16 base ANSI
//! colors), or [`ColorDepth::Mono`] (no color — shape only). [`detect_color_depth`] reads the terminal
//! capability from the environment (`COLORTERM` / `TERM` / `NO_COLOR`) and honours the explicit
//! `--no-color` flag (C-9), which FORCES [`ColorDepth::Mono`]. A ramp lookup ([`band_color`] /
//! [`territory_color`]) computes a 24-bit anchor color, then degrades it to the requested tier's nearest
//! representable color — and BELOW 16 colors there is no color at all, so the tier is [`ColorDepth::Mono`]
//! and every lookup returns [`None`] (the glyph's SHAPE is the only discriminator, M-5a / E-5).
//
// `doc_markdown` (pedantic) fires on the dense REQUIREMENTS jargon this module documents against
// (M-5a, M-4, C-9, E-5, G-7, …); a module-scoped allow is cleaner than backticking every ID
// (mirroring `crate::panes::map_overlay` and the crate-level allow in lib.rs).
#![allow(clippy::doc_markdown)]

/// A terminal color-DEPTH tier (C-9): the renderer detects the live terminal's capability (or is forced
/// to mono by `--no-color`) and degrades the ramps to the nearest tier it supports (E-5).
///
/// The tiers are ordered weakest-to-strongest by their `u8` discriminant so a `<` comparison reads as
/// "weaker than" — used by [`ColorDepth::degrade_to`] to step a richer detected depth DOWN to a forced
/// ceiling without ever stepping it UP (a mono terminal is never re-enabled to color).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ColorDepth {
    /// No color: the glyph SHAPE is the only discriminator (M-5a / E-5). The mono fallback for
    /// `--no-color` (C-9) and for any terminal below 16 colors.
    Mono = 0,
    /// The 16 base ANSI colors (8 normal + 8 bright) — the minimum tier that still carries color.
    Ansi16 = 1,
    /// The xterm 256-color cube (a `6x6x6` color cube + a grayscale ramp).
    Ansi256 = 2,
    /// 24-bit truecolor (`0..=255` per RGB channel), the richest tier.
    TrueColor = 3,
}

/// A 24-bit RGB color the ramps anchor on, degraded to the active tier by the lookup. Display-only
/// (G-7) — never a world quantity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb {
    /// Red channel `0..=255`.
    pub r: u8,
    /// Green channel `0..=255`.
    pub g: u8,
    /// Blue channel `0..=255`.
    pub b: u8,
}

impl Rgb {
    /// Construct a 24-bit color from its channels.
    #[must_use]
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

/// A color resolved to the active [`ColorDepth`] tier (E-5) — the STYLE a pane applies to a glyph. The
/// shape always carries the meaning; this is the display-only color channel on top (G-7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TierColor {
    /// 24-bit truecolor (the un-degraded anchor).
    Rgb(Rgb),
    /// An xterm 256-color cube index `0..=255` (the nearest cube/grayscale cell to the anchor).
    Ansi256(u8),
    /// An ANSI-16 palette index `0..=15` (the nearest of the 16 base colors to the anchor).
    Ansi16(u8),
}

impl ColorDepth {
    /// Degrade `self` so it is never STRONGER than `ceiling` (E-5): the result is the weaker of the two.
    ///
    /// Used to clamp a richly-detected terminal down to a forced ceiling — e.g. `--no-color` forces
    /// [`ColorDepth::Mono`], so the detected truecolor depth degrades to mono; it never UPGRADES a weak
    /// terminal (a 16-color terminal asked for truecolor stays at 16).
    #[must_use]
    pub fn degrade_to(self, ceiling: ColorDepth) -> ColorDepth {
        self.min(ceiling)
    }

    /// Resolve a 24-bit anchor `rgb` to a [`TierColor`] in this tier, or [`None`] in [`ColorDepth::Mono`]
    /// (no color — the glyph SHAPE is the only discriminator, M-5a / E-5). DETERMINISTIC: a fixed anchor
    /// maps to a fixed tier color, so a stored frame re-renders byte-identically.
    #[must_use]
    pub fn resolve(self, rgb: Rgb) -> Option<TierColor> {
        match self {
            ColorDepth::TrueColor => Some(TierColor::Rgb(rgb)),
            ColorDepth::Ansi256 => Some(TierColor::Ansi256(rgb_to_ansi256(rgb))),
            ColorDepth::Ansi16 => Some(TierColor::Ansi16(rgb_to_ansi16(rgb))),
            ColorDepth::Mono => None,
        }
    }
}

/// The `--no-color` / detection inputs the depth resolver reads (C-9). A PURE input record so detection
/// is testable without touching the process environment (the live path fills it from `std::env`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ColorEnv<'a> {
    /// `true` when the `--no-color` CLI flag (C-9) is set — FORCES [`ColorDepth::Mono`] regardless of the
    /// terminal's capability.
    pub no_color_flag: bool,
    /// The `NO_COLOR` environment variable's presence (the de-facto cross-tool convention): when SET (to
    /// any value, even empty) it forces mono, mirroring `--no-color`.
    pub no_color_env: bool,
    /// The `COLORTERM` value (`"truecolor"` / `"24bit"` advertise 24-bit color), if present.
    pub colorterm: Option<&'a str>,
    /// The `TERM` value (`"*-256color"` advertises 256; a bare `"dumb"` / empty advertises mono), if
    /// present.
    pub term: Option<&'a str>,
}

/// Detect the terminal [`ColorDepth`] from `env` (C-9 / E-5): honour `--no-color` / `NO_COLOR` (forced
/// mono) FIRST, then read `COLORTERM` (truecolor), then `TERM` (`256color` → 256, `dumb`/empty → mono),
/// defaulting to [`ColorDepth::Ansi16`] for an unrecognised but non-dumb terminal. PURE / deterministic —
/// a fixed `env` yields a fixed depth (D-3).
#[must_use]
pub fn detect_color_depth(env: ColorEnv<'_>) -> ColorDepth {
    // 1. The explicit kill-switches win unconditionally (C-9): mono, shape only (E-5).
    if env.no_color_flag || env.no_color_env {
        return ColorDepth::Mono;
    }
    // 2. COLORTERM advertises truecolor on capable terminals.
    if let Some(ct) = env.colorterm {
        let ct = ct.to_ascii_lowercase();
        if ct.contains("truecolor") || ct.contains("24bit") {
            return ColorDepth::TrueColor;
        }
    }
    // 3. TERM: a "dumb"/empty terminal is mono; a "*256color*" terminal is 256.
    match env.term {
        Some(t) if t.is_empty() || t == "dumb" => ColorDepth::Mono,
        Some(t) if t.to_ascii_lowercase().contains("256color") => ColorDepth::Ansi256,
        // A recognised-but-unremarkable terminal carries the 16 base ANSI colors (E-5 nearest tier).
        Some(_) => ColorDepth::Ansi16,
        // No TERM at all → assume mono (we cannot prove any color is safe).
        None => ColorDepth::Mono,
    }
}

/// Detect the live terminal's [`ColorDepth`] from the PROCESS environment (C-9), honouring the
/// `no_color_flag` (`--no-color`). Reads `NO_COLOR`, `COLORTERM`, and `TERM`. This is the only
/// environment-touching entry point; the pure core is [`detect_color_depth`] over a [`ColorEnv`].
#[must_use]
pub fn detect_from_process(no_color_flag: bool) -> ColorDepth {
    let no_color_env = std::env::var_os("NO_COLOR").is_some();
    let colorterm = std::env::var("COLORTERM").ok();
    let term = std::env::var("TERM").ok();
    detect_color_depth(ColorEnv {
        no_color_flag,
        no_color_env,
        colorterm: colorterm.as_deref(),
        term: term.as_deref(),
    })
}

// ---- The band / territory color RAMPS (M-3 / M-4 / M-5) ----------------------------------------------

/// The five-band BIOME color ramp anchors (M-3 / M-4), indexed by the biome band `0..=4`
/// (`crate::panes::map` keys off `ages_tellings::maps::biome_band`): dead gray → barren tan → sparse
/// olive → healthy green → lush deep-green. FIXED 24-bit anchors so the ramp is deterministic across
/// impls; the lookup degrades each anchor to the active tier (E-5).
const BAND_RAMP: [Rgb; 5] = [
    Rgb::new(0x55, 0x55, 0x55), // 0 dead — neutral gray
    Rgb::new(0xB0, 0x90, 0x50), // 1 barren — tan
    Rgb::new(0x88, 0x99, 0x33), // 2 sparse — olive
    Rgb::new(0x33, 0xAA, 0x33), // 3 healthy — green
    Rgb::new(0x10, 0x70, 0x10), // 4 lush — deep green
];

/// The 24-hue TERRITORY (civ) color ramp anchors (M-4 / M-5), indexed by `civ_index mod 24`. FIXED
/// 24-bit anchors evenly stepped around the hue wheel so two civs are visually distinct; the non-color
/// identifier (capital letter / boundary) is ALWAYS the survivor in mono (M-5 / M-5a), so a reused hue is
/// never the sole discriminator.
const TERRITORY_HUE_COUNT: usize = 24;

/// The neutral NOMAD gray (M-7) — distinct from the civ hues and the vegetation palette, the same dim
/// gray the legend keys for the nomad glyph.
pub const NOMAD_GRAY: Rgb = Rgb::new(0x80, 0x80, 0x80);

/// The biome-BAND color for band `band` (`0..=4`, the `ages_tellings::maps::biome_band` output) resolved
/// to `depth` (M-3 / M-4 / E-5), or [`None`] in mono (the glyph shape carries the band). An out-of-range
/// band clamps to `0` (dead) — total / no-panic.
#[must_use]
pub fn band_color(band: u8, depth: ColorDepth) -> Option<TierColor> {
    let idx = (band as usize).min(BAND_RAMP.len() - 1);
    depth.resolve(BAND_RAMP[idx])
}

/// The TERRITORY (civ) color for civ `civ_index` resolved to `depth` (M-4 / M-5 / E-5), or [`None`] in
/// mono (the M-5a boundary / capital letter is the survivor). The hue is `civ_index mod 24`, a pure
/// function so a civ's color is stable frame-to-frame. Total / no-panic.
#[must_use]
pub fn territory_color(civ_index: usize, depth: ColorDepth) -> Option<TierColor> {
    depth.resolve(territory_hue(civ_index))
}

/// The NOMAD-presence color resolved to `depth` (M-7 / E-5): the neutral [`NOMAD_GRAY`], or [`None`] in
/// mono (the `,` nomad glyph carries it).
#[must_use]
pub fn nomad_color(depth: ColorDepth) -> Option<TierColor> {
    depth.resolve(NOMAD_GRAY)
}

/// The 24-bit anchor hue for civ `civ_index` (`civ_index mod 24`), stepped evenly around the HSV hue
/// wheel at full saturation / value (M-4). PURE / deterministic.
fn territory_hue(civ_index: usize) -> Rgb {
    let slot = civ_index % TERRITORY_HUE_COUNT;
    // Even step around the 360° wheel; full saturation & value give a vivid, separable palette. `slot`
    // is `< 24`, so the `f64` conversion is exact (no precision loss); the step is a fixed f64 literal.
    #[allow(clippy::cast_precision_loss)]
    let hue = (slot as f64) * HUE_STEP_DEG;
    hsv_to_rgb(hue, 1.0, 1.0)
}

/// The fixed degrees-per-civ step around the 360° hue wheel (`360 / 24 = 15`), so the 24 territory hues
/// are evenly separated (M-4). A precomputed literal avoids a `usize → f64` cast.
const HUE_STEP_DEG: f64 = 15.0;

/// Convert an HSV color (`h` in `0..360`, `s`/`v` in `0..=1`) to 24-bit [`Rgb`]. PURE / total — used only
/// to bake the FIXED territory hue wheel; the result is deterministic for a fixed `(h, s, v)`.
#[allow(clippy::many_single_char_names)] // h/s/v/r/g/b/c/x/m are the canonical HSV-conversion names.
fn hsv_to_rgb(h: f64, s: f64, v: f64) -> Rgb {
    let c = v * s;
    let h6 = (h / 60.0).rem_euclid(6.0);
    let x = c * (1.0 - (h6 % 2.0 - 1.0).abs());
    let m = v - c;
    // `h6` is in `0.0..6.0`; the sextant is its floor as `0..=5`. The cast is range-checked by the clamp
    // (`h6 < 6.0` so the floor is `<= 5`), so it cannot truncate or lose sign.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let sextant = h6.floor() as u8;
    let (r1, g1, b1) = match sextant {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    Rgb::new(
        channel_u8((r1 + m) * 255.0),
        channel_u8((g1 + m) * 255.0),
        channel_u8((b1 + m) * 255.0),
    )
}

/// Clamp a float channel value to `0..=255` and round to the nearest `u8` — total / no-panic (NaN → 0).
fn channel_u8(v: f64) -> u8 {
    if !v.is_finite() {
        return 0;
    }
    // `.round()` ties-away is fine for a display-only color channel; the clamp keeps it in `u8` range
    // so the `as u8` cast cannot wrap (no truncation hazard).
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    {
        v.clamp(0.0, 255.0).round() as u8
    }
}

// ---- 24-bit → 256 / 16 nearest-color degrade (E-5) --------------------------------------------------

/// Degrade a 24-bit [`Rgb`] to the NEAREST xterm 256-color-cube index (E-5). Maps each channel onto the
/// `6`-step cube axis (`0,95,135,175,215,255`) and returns `16 + 36*r + 6*g + b`. PURE / deterministic.
fn rgb_to_ansi256(rgb: Rgb) -> u8 {
    let r = cube_axis(rgb.r);
    let g = cube_axis(rgb.g);
    let b = cube_axis(rgb.b);
    // 16 + 36r + 6g + b, each axis 0..=5 → the result is in 16..=231, well within u8.
    16 + 36 * r + 6 * g + b
}

/// Map a `0..=255` channel onto its nearest xterm-cube axis step `0..=5` (the cube levels are
/// `0,95,135,175,215,255`). PURE / total.
fn cube_axis(c: u8) -> u8 {
    const LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];
    let mut best = 0u8;
    let mut best_d = u16::MAX;
    for (i, &lvl) in LEVELS.iter().enumerate() {
        let d = u16::from(c.abs_diff(lvl));
        if d < best_d {
            best_d = d;
            // `i` is 0..=5 — the `as u8` cast is lossless.
            #[allow(clippy::cast_possible_truncation)]
            {
                best = i as u8;
            }
        }
    }
    best
}

/// Degrade a 24-bit [`Rgb`] to the NEAREST of the 16 base ANSI colors (E-5) by squared-distance in RGB
/// space. PURE / deterministic — a fixed anchor yields a fixed ANSI-16 index.
fn rgb_to_ansi16(rgb: Rgb) -> u8 {
    // The conventional 16-color ANSI palette (0..=7 normal, 8..=15 bright) RGB approximations.
    const PALETTE: [(u8, u8, u8); 16] = [
        (0x00, 0x00, 0x00), // 0 black
        (0x80, 0x00, 0x00), // 1 red
        (0x00, 0x80, 0x00), // 2 green
        (0x80, 0x80, 0x00), // 3 yellow
        (0x00, 0x00, 0x80), // 4 blue
        (0x80, 0x00, 0x80), // 5 magenta
        (0x00, 0x80, 0x80), // 6 cyan
        (0xC0, 0xC0, 0xC0), // 7 white (light gray)
        (0x80, 0x80, 0x80), // 8 bright black (gray)
        (0xFF, 0x00, 0x00), // 9 bright red
        (0x00, 0xFF, 0x00), // 10 bright green
        (0xFF, 0xFF, 0x00), // 11 bright yellow
        (0x00, 0x00, 0xFF), // 12 bright blue
        (0xFF, 0x00, 0xFF), // 13 bright magenta
        (0x00, 0xFF, 0xFF), // 14 bright cyan
        (0xFF, 0xFF, 0xFF), // 15 bright white
    ];
    let mut best = 0u8;
    let mut best_d = u32::MAX;
    for (i, &(pr, pg, pb)) in PALETTE.iter().enumerate() {
        let dr = u32::from(rgb.r.abs_diff(pr));
        let dg = u32::from(rgb.g.abs_diff(pg));
        let db = u32::from(rgb.b.abs_diff(pb));
        let d = dr * dr + dg * dg + db * db;
        if d < best_d {
            best_d = d;
            // `i` is 0..=15 — lossless.
            #[allow(clippy::cast_possible_truncation)]
            {
                best = i as u8;
            }
        }
    }
    best
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn detect_no_color_flag_forces_mono() {
        // C-9: --no-color FORCES mono regardless of a truecolor-capable terminal.
        let env = ColorEnv {
            no_color_flag: true,
            colorterm: Some("truecolor"),
            term: Some("xterm-256color"),
            ..ColorEnv::default()
        };
        assert_eq!(detect_color_depth(env), ColorDepth::Mono);
    }

    #[test]
    fn detect_no_color_env_forces_mono() {
        // The de-facto NO_COLOR convention forces mono just like the flag.
        let env = ColorEnv {
            no_color_env: true,
            colorterm: Some("truecolor"),
            term: Some("xterm-256color"),
            ..ColorEnv::default()
        };
        assert_eq!(detect_color_depth(env), ColorDepth::Mono);
    }

    #[test]
    fn detect_truecolor_then_256_then_16_then_mono() {
        // COLORTERM advertises truecolor.
        assert_eq!(
            detect_color_depth(ColorEnv {
                colorterm: Some("truecolor"),
                term: Some("xterm-256color"),
                ..ColorEnv::default()
            }),
            ColorDepth::TrueColor
        );
        // 256color terminal → 256.
        assert_eq!(
            detect_color_depth(ColorEnv {
                term: Some("xterm-256color"),
                ..ColorEnv::default()
            }),
            ColorDepth::Ansi256
        );
        // A plain recognised terminal → the 16 base colors.
        assert_eq!(
            detect_color_depth(ColorEnv {
                term: Some("xterm"),
                ..ColorEnv::default()
            }),
            ColorDepth::Ansi16
        );
        // A dumb / empty terminal → mono.
        assert_eq!(
            detect_color_depth(ColorEnv {
                term: Some("dumb"),
                ..ColorEnv::default()
            }),
            ColorDepth::Mono
        );
        assert_eq!(
            detect_color_depth(ColorEnv {
                term: Some(""),
                ..ColorEnv::default()
            }),
            ColorDepth::Mono
        );
        // No TERM at all → mono (cannot prove color is safe).
        assert_eq!(detect_color_depth(ColorEnv::default()), ColorDepth::Mono);
    }

    #[test]
    fn degrade_never_upgrades_a_weaker_terminal() {
        // E-5: degrade_to only steps DOWN. A 16-color terminal asked for truecolor stays 16.
        assert_eq!(
            ColorDepth::Ansi16.degrade_to(ColorDepth::TrueColor),
            ColorDepth::Ansi16
        );
        // A truecolor terminal forced to mono (--no-color) degrades to mono.
        assert_eq!(
            ColorDepth::TrueColor.degrade_to(ColorDepth::Mono),
            ColorDepth::Mono
        );
    }

    #[test]
    fn mono_strips_all_color_for_every_ramp() {
        // E-5 / M-5a: in mono EVERY lookup returns None — the glyph SHAPE is the only discriminator.
        for band in 0u8..=4 {
            assert_eq!(band_color(band, ColorDepth::Mono), None);
        }
        for civ in 0usize..30 {
            assert_eq!(territory_color(civ, ColorDepth::Mono), None);
        }
        assert_eq!(nomad_color(ColorDepth::Mono), None);
    }

    #[test]
    fn band_ramp_degrades_truecolor_to_256_to_16() {
        // The lush band (4) resolves to a TierColor in each non-mono tier; the variant tracks the tier.
        let lush = 4u8;
        assert!(matches!(
            band_color(lush, ColorDepth::TrueColor),
            Some(TierColor::Rgb(_))
        ));
        assert!(matches!(
            band_color(lush, ColorDepth::Ansi256),
            Some(TierColor::Ansi256(_))
        ));
        assert!(matches!(
            band_color(lush, ColorDepth::Ansi16),
            Some(TierColor::Ansi16(_))
        ));
        // An out-of-range band clamps to dead (no panic) and still resolves.
        assert!(band_color(99, ColorDepth::TrueColor).is_some());
    }

    #[test]
    fn ramps_are_deterministic() {
        // D-3: a fixed (key, depth) yields a fixed color, so a stored frame re-renders byte-identically.
        assert_eq!(
            band_color(3, ColorDepth::Ansi256),
            band_color(3, ColorDepth::Ansi256)
        );
        assert_eq!(
            territory_color(5, ColorDepth::TrueColor),
            territory_color(5, ColorDepth::TrueColor)
        );
        // The civ hue wraps at 24: civ 0 and civ 24 share a hue (M-4 mod-24), color is never the SOLE
        // discriminator (the capital letter / boundary survives, M-5 / M-5a).
        assert_eq!(territory_hue(0), territory_hue(24));
    }

    #[test]
    fn ansi256_cube_index_is_in_range() {
        // Every 24-bit anchor maps into the 16..=231 cube range (a valid xterm-256 index).
        for &anchor in &BAND_RAMP {
            let idx = rgb_to_ansi256(anchor);
            assert!((16..=231).contains(&idx), "cube index {idx} out of range");
        }
    }

    #[test]
    fn ansi16_nearest_picks_the_obvious_color() {
        // Pure red maps to a red palette slot (1 or 9), pure green to green (2 or 10).
        let red = rgb_to_ansi16(Rgb::new(0xFF, 0x00, 0x00));
        assert!(red == 1 || red == 9, "red mapped to {red}");
        let green = rgb_to_ansi16(Rgb::new(0x00, 0xFF, 0x00));
        assert!(green == 2 || green == 10, "green mapped to {green}");
        // Black maps to slot 0.
        assert_eq!(rgb_to_ansi16(Rgb::new(0, 0, 0)), 0);
    }

    #[test]
    fn cube_axis_snaps_to_nearest_level() {
        assert_eq!(cube_axis(0), 0);
        assert_eq!(cube_axis(255), 5);
        assert_eq!(cube_axis(95), 1);
        // A value between levels snaps to the nearest (120 is closer to 135 than to 95).
        assert_eq!(cube_axis(120), 2);
    }
}
