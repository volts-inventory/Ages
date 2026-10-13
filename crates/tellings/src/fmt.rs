//! Shared tellings-internal float formatting (M7-TELLINGS-FMT-CONSOLIDATE, W0 critic MINOR).
//!
//! `history.rs`, `prose.rs`, and `live.rs` each carried a near-duplicate `fmt_f64`/`fmt_planet_card_f64`
//! with DIVERGENT negative-zero normalization: the history/prose form string-compares the rendered
//! `"-0.000000"` (so it ALSO catches a sub-ulp negative that ROUNDS to zero), while the live form
//! normalized only an exact `x == 0.0` (which MISSES a sub-ulp negative — it would render `"-0.000000"`).
//! For the committed values the renderers see today these never diverge, but it was a latent re-render
//! BYTE-IDENTITY hazard (a committed sub-ulp negative would render differently across the three tellings).
//! This module hoists ONE shared, robust definition so every tellings renders a value byte-identically.

/// Format an `f64` to the tellings' fixed `{:.6}` projection with a STABLE sign on zero.
///
/// - non-finite: `NaN` / `+inf` / `-inf` (committed values are always finite — this is the total-fn
///   fallback, NF-7);
/// - finite: `format!("{x:.6}")`, then the rendered negative-zero `"-0.000000"` (reachable from a
///   committed `-0.0` OR a sub-ulp negative that rounds to zero) is normalized to `"0.000000"` so the
///   projection is byte-stable regardless of the committed sign bit.
pub(crate) fn fmt_f64(x: f64) -> String {
    if x.is_nan() {
        "NaN".to_string()
    } else if x.is_infinite() {
        if x > 0.0 {
            "+inf".to_string()
        } else {
            "-inf".to_string()
        }
    } else {
        let s = format!("{x:.6}");
        if s == "-0.000000" {
            "0.000000".to_string()
        } else {
            s
        }
    }
}

// ---- Notable-figure display NAMES (DEPTH-FIGURE-ARCS, the "named figures" render axis) ------------
//
// The kernel stores a figure only as a `content_key` (its stable identity in the record's content
// order — a small integer, never a string: the anti-omniscience science model objects never hold a
// name). The PLAYER-facing name is a pure render-axis derivation from that key, decoded HERE so the
// text reels read "Saren the Founder" rather than "figure #7". A name carries NO simulation quantity.
//
// MIRROR: the web viewer's `figureName` (web/src/lib/format.ts) decodes the SAME content_key with the
// SAME tables and the SAME successive-division order, so the live web cast and the text history name a
// figure IDENTICALLY. Keep the three tables and the division sequence in lock-step across the two.

/// Syllable onsets (lowercase; the final name is capitalized). 16 entries — indexed `content_key % 16`.
const FIGURE_ONSETS: [&str; 16] = [
    "b", "d", "k", "l", "m", "n", "r", "s", "t", "v", "z", "th", "br", "dr", "kr", "tr",
];
/// Syllable vowels. 8 entries.
const FIGURE_VOWELS: [&str; 8] = ["a", "e", "i", "o", "u", "ae", "ei", "ou"];
/// Syllable codas (one is empty — an open final syllable). 8 entries.
const FIGURE_CODAS: [&str; 8] = ["n", "r", "s", "l", "th", "x", "", "m"];

/// A deterministic, pronounceable display NAME for a notable figure, decoded purely from its
/// `content_key`. Two syllables (`onset+vowel` / `onset+vowel+coda`) selected by successive integer
/// division — TOTAL / no-panic (every index is a modulo into a fixed table), and a pure function of the
/// key (no clock / RNG). The result is ASCII, first letter capitalized. MIRRORS web `figureName`.
#[allow(clippy::many_single_char_names)]
pub(crate) fn figure_name(content_key: u32) -> String {
    let mut k = content_key;
    let a = (k % 16) as usize;
    k /= 16;
    let b = (k % 8) as usize;
    k /= 8;
    let c = (k % 16) as usize;
    k /= 16;
    let d = (k % 8) as usize;
    k /= 8;
    let e = (k % 8) as usize;
    let raw = [
        FIGURE_ONSETS[a],
        FIGURE_VOWELS[b],
        FIGURE_ONSETS[c],
        FIGURE_VOWELS[d],
        FIGURE_CODAS[e],
    ]
    .concat();
    // Capitalize the first letter (the tables are all ASCII, so a byte-wise upcase is exact).
    let mut chars = raw.chars();
    match chars.next() {
        Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
        None => raw,
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::{figure_name, fmt_f64};

    #[test]
    fn figure_name_is_deterministic_pronounceable_and_capitalized() {
        // Pure function of the key: same key → same name, always.
        assert_eq!(figure_name(7), figure_name(7));
        // First letter capitalized, ASCII, non-empty.
        for key in [0u32, 1, 7, 42, 99, 1000, u32::MAX] {
            let name = figure_name(key);
            assert!(!name.is_empty(), "key {key} produced an empty name");
            let first = name.chars().next().expect("non-empty");
            assert!(
                first.is_ascii_uppercase(),
                "key {key} → {name} not capitalized"
            );
            assert!(
                name.chars().all(|c| c.is_ascii_alphabetic()),
                "key {key} → {name} non-alpha"
            );
        }
        // Distinct keys generally give distinct names (the encoding is injective over the low digits).
        assert_ne!(figure_name(0), figure_name(1));
    }

    #[test]
    fn negative_zero_and_sub_ulp_negative_normalize_to_positive() {
        // The byte-identity hazard the consolidation closes: BOTH an exact -0.0 AND a sub-ulp negative
        // that rounds to "-0.000000" must render the positive form (the old live `x == 0.0` form missed
        // the latter).
        assert_eq!(fmt_f64(-0.0), "0.000000");
        assert_eq!(fmt_f64(-1.0e-12), "0.000000");
        assert_eq!(fmt_f64(0.0), "0.000000");
    }

    #[test]
    fn finite_values_and_non_finite_fallback() {
        assert_eq!(fmt_f64(1.5), "1.500000");
        assert_eq!(fmt_f64(-2.25), "-2.250000");
        assert_eq!(fmt_f64(f64::NAN), "NaN");
        assert_eq!(fmt_f64(f64::INFINITY), "+inf");
        assert_eq!(fmt_f64(f64::NEG_INFINITY), "-inf");
    }
}
