//! Shared deterministic number formatting for the dashboard cards (P-1..P-4 / C-13 / N-11).
//!
//! Every figure the planet / species cards print passes through this module so the rendered numbers
//! are BYTE-STABLE and LOCALE-INDEPENDENT (N-11(a)): no `format!("{:.1}", x)` rounding surprises, no
//! host-locale digit grouping, no float-format drift. The cards are a DISPLAY-ONLY view (G-7): nothing
//! here feeds back into the world — these functions only turn already-committed feed scalars into the
//! exact glyphs printed on screen.
//!
//! # Rounding mode: ROUND-HALF-TO-EVEN (banker's rounding), NOT ties-away
//!
//! N-11(c)/N-11(d) mandate round-half-to-even so the two narrator implementations (and the cards)
//! agree byte-for-byte. Rust's `f64::round` rounds half AWAY from zero (`0.5 -> 1`, `2.5 -> 3`), which
//! is the WRONG tie rule here, and `format!("{:.0}")` is also ties-away in practice — so this module
//! does the rounding itself with an explicit half-to-even decision ([`round_half_even`]):
//!   * `0.5 -> 0`, `1.5 -> 2`, `2.5 -> 2`, `3.5 -> 4` (ties go to the EVEN neighbour);
//!   * `288.5 -> 288` (the C-13 temperature example renders 288, never 289).
//!
//! # Temperature conversion (C-13)
//!
//! Surface temperatures are carried in the feed as KELVIN. [`format_temperature`] converts the canonical
//! Kelvin value to the configured display unit ([`TempUnit`], default Fahrenheit per C-13) as an
//! `f64`, rounds the RESULT half-to-even to a whole number, and suffixes the bare unit letter
//! (`288K` / `15C` / `59F` — N-11(d)). The conversion is display-only (K↔C↔F never re-enters the world).

use std::fmt::Write as _;

/// The C-13 temperature display unit (`--temperature-unit <f|c|k>`). DISPLAY-ONLY (G-7): it selects how
/// a canonical Kelvin scalar is rendered, never how the world is simulated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TempUnit {
    /// Fahrenheit — the C-13 DEFAULT.
    #[default]
    Fahrenheit,
    /// Celsius.
    Celsius,
    /// Kelvin (the feed's native scale; no conversion, only rounding + the `K` suffix).
    Kelvin,
}

impl TempUnit {
    /// Parse the C-13 `--temperature-unit <f|c|k>` flag value (case-insensitive over the first letter):
    /// `f`/`fahrenheit` → [`TempUnit::Fahrenheit`], `c`/`celsius` → [`TempUnit::Celsius`],
    /// `k`/`kelvin` → [`TempUnit::Kelvin`]. An unrecognized value returns `None` so the caller can fall
    /// back to the C-13 default rather than this module panicking (D-4).
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().chars().next().map(|c| c.to_ascii_lowercase()) {
            Some('f') => Some(Self::Fahrenheit),
            Some('c') => Some(Self::Celsius),
            Some('k') => Some(Self::Kelvin),
            _ => None,
        }
    }

    /// The bare unit suffix letter printed after the whole number (`F` / `C` / `K` — N-11(d)).
    #[must_use]
    pub const fn suffix(self) -> char {
        match self {
            Self::Fahrenheit => 'F',
            Self::Celsius => 'C',
            Self::Kelvin => 'K',
        }
    }
}

/// Round `x` to the nearest integer using ROUND-HALF-TO-EVEN (banker's rounding) — the N-11(c)/(d) tie
/// rule, NOT `f64::round`'s ties-away.
///
/// A value strictly closer to one integer rounds to it; an EXACT half rounds to the EVEN neighbour
/// (`0.5 -> 0`, `1.5 -> 2`, `2.5 -> 2`). Non-finite input (`NaN` / `±∞`) yields `0` rather than
/// panicking (D-4) — the cards never surface a non-finite scalar, and a deterministic fallback keeps
/// the formatter total.
///
/// The result is returned as `f64` (it is always integral) so callers can re-use it in further
/// arithmetic without a lossy round-trip; [`format_whole`] turns it into the printed digits.
#[must_use]
pub fn round_half_even(x: f64) -> f64 {
    if !x.is_finite() {
        return 0.0;
    }
    let floor = x.floor();
    let diff = x - floor;
    if diff < 0.5 {
        floor
    } else if diff > 0.5 {
        floor + 1.0
    } else {
        // Exact .5 tie: pick the EVEN neighbour. `floor` is integral; if it is even keep it, else step up.
        // `rem_euclid(2.0)` is 0.0 for an even integer and 1.0 for an odd one (well-defined for the
        // integral `floor`), avoiding an `as i64` cast that could overflow for huge magnitudes.
        if floor.rem_euclid(2.0) == 0.0 {
            floor
        } else {
            floor + 1.0
        }
    }
}

/// Format `x` as a whole number (round-half-to-even, [`round_half_even`]) with NO grouping separators —
/// the primitive the cards use for angles, day-length, counts, and the pre-suffix temperature digits.
///
/// Deterministic + locale-independent: the integral value is written through `{}` on an `i128` (which is
/// the C/POSIX integer rendering — no separators, ASCII minus for negatives), so it is byte-stable
/// across hosts. A magnitude beyond `i128` (unreachable for any physical card scalar) saturates rather
/// than panicking (D-4).
#[must_use]
pub fn format_whole(x: f64) -> String {
    let rounded = round_half_even(x);
    // `rounded` is integral and finite. Clamp into the i128 range before the cast so the conversion is
    // total (the cast itself is saturating in Rust 1.45+, but the explicit clamp documents the intent
    // and keeps the value exactly representable).
    let clamped = rounded.clamp(-1.0e38, 1.0e38);
    #[allow(clippy::cast_possible_truncation)]
    let as_int = clamped as i128;
    let mut out = String::new();
    // Writing to a String is infallible; the `_ =` discards the `fmt::Result` without an unwrap (D-4).
    let _ = write!(out, "{as_int}");
    out
}

/// Format `x` to a FIXED number of decimal places using round-half-to-even on the last kept digit
/// (N-11(c): ratios/fractions to a stated fixed number of decimals, `.` decimal mark). `decimals == 0`
/// delegates to [`format_whole`].
///
/// Byte-stable: the scaling + [`round_half_even`] decision is done in `f64`, then the integral scaled
/// value is split into its integer and fractional digit groups and written with an ASCII `.` — never
/// through `{:.N}` (whose tie rule is ties-away). Negative values keep a single ASCII `-` sign.
#[must_use]
pub fn format_fixed(x: f64, decimals: u32) -> String {
    if decimals == 0 {
        return format_whole(x);
    }
    if !x.is_finite() {
        // Total fallback (D-4): render a deterministic zero with the requested decimals.
        let mut out = String::from("0.");
        for _ in 0..decimals {
            out.push('0');
        }
        return out;
    }
    let negative = x.is_sign_negative() && x != 0.0;
    let magnitude = x.abs();
    // Scale, round half-even, then de-scale into integer + fractional digit groups.
    let scale = 10f64.powi(i32::try_from(decimals).unwrap_or(i32::MAX));
    let scaled = round_half_even(magnitude * scale);
    let scaled_clamped = scaled.clamp(0.0, 1.0e38);
    // Clamped non-negative + integral, so the cast neither truncates meaningfully nor loses a sign; the
    // reason-tagged allow documents that (clippy pedantic fires statically regardless).
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let scaled_int = scaled_clamped as u128;
    // `divisor == 10^decimals` as a u128 (decimals is small for any card field; saturate if absurd).
    let mut divisor: u128 = 1;
    for _ in 0..decimals {
        divisor = divisor.saturating_mul(10);
    }
    let int_part = scaled_int / divisor;
    let frac_part = scaled_int % divisor;
    let mut out = String::new();
    // Suppress the sign when ALL magnitude digits (integer + fractional) round to zero — otherwise a
    // tiny negative like `-0.001` at 2 decimals would print a spurious negative zero `"-0.00"`. Only
    // emit `-` when the rounded magnitude is actually non-zero.
    if negative && scaled_int != 0 {
        out.push('-');
    }
    // Integer part, then a zero-padded fractional group to exactly `decimals` digits.
    let _ = write!(
        out,
        "{int_part}.{frac_part:0width$}",
        width = decimals as usize
    );
    out
}

/// Convert a canonical KELVIN temperature to the display unit `unit` as an `f64` (DISPLAY-ONLY, C-13).
///
/// The conversion is exact-arithmetic over `f64` and reversible at the source: Kelvin is the feed's
/// native scale (identity), Celsius subtracts the ice-point offset, Fahrenheit applies the `9/5 + 32`
/// affine map. NO rounding happens here — the caller rounds the RESULT half-to-even so the rounding
/// decision is made ONCE on the displayed unit (N-11(d)).
#[must_use]
pub fn kelvin_to_unit(kelvin: f64, unit: TempUnit) -> f64 {
    match unit {
        TempUnit::Kelvin => kelvin,
        TempUnit::Celsius => kelvin - 273.15,
        // Plain affine arithmetic (NOT `mul_add`): display-only, and a single rounding step keeps the
        // worked example exact (14.85 °C → 58.73 °F → 59F). No fast-math / FMA contraction (L135).
        TempUnit::Fahrenheit => (kelvin - 273.15) * (9.0 / 5.0) + 32.0,
    }
}

/// Format a canonical KELVIN temperature as a whole number in the display `unit` followed by the bare
/// unit letter (`288K` / `15C` / `59F` — C-13 / N-11(d)).
///
/// The canonical Kelvin value is converted to `unit` ([`kelvin_to_unit`]) and only THEN rounded
/// half-to-even to a whole number ([`format_whole`]) — so `288.0K` renders `15C` (288 − 273.15 =
/// 14.85 → 15) and `59F` (14.85 °C → 58.73 °F → 59), each tie resolved on the displayed unit. Pure +
/// deterministic + byte-stable.
#[must_use]
pub fn format_temperature(kelvin: f64, unit: TempUnit) -> String {
    let converted = kelvin_to_unit(kelvin, unit);
    let mut out = format_whole(converted);
    out.push(unit.suffix());
    out
}

#[cfg(test)]
// `float_cmp`: the rounding fns return EXACT integer-valued / fixed-decimal f64s, so an exact `==` is
// the correct assertion (bit-exact determinism is the point), not an epsilon comparison.
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::float_cmp)]
mod tests {
    use super::*;

    #[test]
    fn round_half_even_breaks_ties_to_even() {
        // The canonical banker's-rounding ties (NOT ties-away): .5 goes to the EVEN neighbour.
        assert_eq!(round_half_even(0.5), 0.0);
        assert_eq!(round_half_even(1.5), 2.0);
        assert_eq!(round_half_even(2.5), 2.0);
        assert_eq!(round_half_even(3.5), 4.0);
        // Negative ties resolve to the even neighbour symmetrically.
        assert_eq!(round_half_even(-0.5), 0.0);
        assert_eq!(round_half_even(-1.5), -2.0);
        assert_eq!(round_half_even(-2.5), -2.0);
    }

    #[test]
    fn round_half_even_is_not_ties_away() {
        // The exact contrast with `f64::round` (ties-AWAY): 2.5 -> 3 there, 2 here.
        assert_eq!(2.5_f64.round(), 3.0);
        assert_eq!(round_half_even(2.5), 2.0);
        // Non-tie values round to the strictly-nearer integer regardless of mode.
        assert_eq!(round_half_even(2.4), 2.0);
        assert_eq!(round_half_even(2.6), 3.0);
    }

    #[test]
    fn round_half_even_handles_non_finite() {
        assert_eq!(round_half_even(f64::NAN), 0.0);
        assert_eq!(round_half_even(f64::INFINITY), 0.0);
        assert_eq!(round_half_even(f64::NEG_INFINITY), 0.0);
    }

    #[test]
    fn format_whole_is_grouping_free_and_signed() {
        assert_eq!(format_whole(0.0), "0");
        assert_eq!(format_whole(1234.0), "1234");
        assert_eq!(format_whole(-42.0), "-42");
        // Round-half-even applies before printing: 288.5 -> 288, not 289.
        assert_eq!(format_whole(288.5), "288");
        assert_eq!(format_whole(289.5), "290");
    }

    #[test]
    fn format_fixed_uses_half_even_on_last_digit() {
        // One decimal, half-even on the kept digit. Use binary-EXACT halves so the tie is real (0.25 and
        // 0.75 are exactly representable; their *10 products are exactly 2.5 and 7.5).
        assert_eq!(format_fixed(0.25, 1), "0.2"); // 2.5 -> even 2
        assert_eq!(format_fixed(0.75, 1), "0.8"); // 7.5 -> even 8
        assert_eq!(format_fixed(23.5, 1), "23.5");
        assert_eq!(format_fixed(1.0, 2), "1.00");
        assert_eq!(format_fixed(-1.5, 1), "-1.5");
        // decimals == 0 delegates to whole-number formatting.
        assert_eq!(format_fixed(2.5, 0), "2");
    }

    #[test]
    fn format_fixed_suppresses_negative_zero() {
        // A tiny negative magnitude that rounds to all-zero digits must NOT print a spurious `-` (no
        // negative zero): -0.001 at 2 decimals rounds to 0.00, printed WITHOUT a sign.
        assert_eq!(format_fixed(-0.001, 2), "0.00");
        // Exactly -0.0 is likewise sign-suppressed (it has no magnitude).
        assert_eq!(format_fixed(-0.0, 2), "0.00");
        // A REAL negative still keeps its sign (the suppression is only for all-zero magnitudes).
        assert_eq!(format_fixed(-1.5, 1), "-1.5");
        // A negative that rounds to a non-zero fractional digit keeps its sign.
        assert_eq!(format_fixed(-0.01, 2), "-0.01");
    }

    #[test]
    fn temperature_formats_288k_to_each_unit() {
        // The C-13 / N-11(d) worked example: 288K -> 15C -> 59F (each rounded half-to-even on its unit).
        assert_eq!(format_temperature(288.0, TempUnit::Kelvin), "288K");
        assert_eq!(format_temperature(288.0, TempUnit::Celsius), "15C");
        assert_eq!(format_temperature(288.0, TempUnit::Fahrenheit), "59F");
    }

    #[test]
    fn temperature_kelvin_tie_rounds_half_even() {
        // 288.5K is an exact half -> the EVEN neighbour 288 (NOT 289), per N-11(d).
        assert_eq!(format_temperature(288.5, TempUnit::Kelvin), "288K");
        // 289.5K -> 290 (even).
        assert_eq!(format_temperature(289.5, TempUnit::Kelvin), "290K");
    }

    #[test]
    fn temperature_conversions_are_display_only_affine() {
        // 0 °C is the ice point: 273.15 K and 32 F.
        assert_eq!(format_temperature(273.15, TempUnit::Celsius), "0C");
        assert_eq!(format_temperature(273.15, TempUnit::Fahrenheit), "32F");
        // 373.15 K is the steam point: 100 C / 212 F.
        assert_eq!(format_temperature(373.15, TempUnit::Celsius), "100C");
        assert_eq!(format_temperature(373.15, TempUnit::Fahrenheit), "212F");
    }

    #[test]
    fn temp_unit_parse_is_case_insensitive_with_fallback() {
        assert_eq!(TempUnit::parse("f"), Some(TempUnit::Fahrenheit));
        assert_eq!(TempUnit::parse("C"), Some(TempUnit::Celsius));
        assert_eq!(TempUnit::parse("kelvin"), Some(TempUnit::Kelvin));
        assert_eq!(TempUnit::parse("celsius"), Some(TempUnit::Celsius));
        assert_eq!(TempUnit::parse("x"), None);
        assert_eq!(TempUnit::parse(""), None);
        // The default is Fahrenheit (C-13).
        assert_eq!(TempUnit::default(), TempUnit::Fahrenheit);
    }
}
