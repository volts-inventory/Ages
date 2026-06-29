// Small formatting helpers shared across tabs.

/** Title-case a snake_case tag string ("social_fracture" -> "Social Fracture"). */
export function prettyTag(tag: string): string {
  return tag
    .split("_")
    .map((w) => (w.length ? w[0].toUpperCase() + w.slice(1) : w))
    .join(" ");
}

/** Format a number with a fixed number of significant-ish decimals, trimming trailing zeros. */
export function num(value: number, digits = 2): string {
  if (!Number.isFinite(value)) return "—";
  if (value === 0) return "0";
  const abs = Math.abs(value);
  if (abs >= 1e6 || abs < 1e-3) return value.toExponential(2);
  return Number(value.toFixed(digits)).toString();
}

/** Compact integer with thousands separators. */
export function int(value: number): string {
  if (!Number.isFinite(value)) return "—";
  return Math.round(value).toLocaleString("en-US");
}

/** A temperature in Kelvin rendered in Celsius (the sim's surface_temp is Kelvin-scaled). */
export function kelvinToC(k: number): string {
  return `${num(k - 273.15, 1)} °C`;
}

/** Mean of a numeric array (0 for empty). */
export function mean(xs: number[]): number {
  if (!xs.length) return 0;
  let s = 0;
  for (const x of xs) s += x;
  return s / xs.length;
}

/** [min, max] of a numeric array (both 0 for empty). */
export function extent(xs: number[]): [number, number] {
  if (!xs.length) return [0, 0];
  let lo = Infinity;
  let hi = -Infinity;
  for (const x of xs) {
    if (x < lo) lo = x;
    if (x > hi) hi = x;
  }
  return [lo, hi];
}

// Deterministic display NAMES for the notable-figures cast. The feed carries a figure only as a
// `content_key` (its stable identity in the record's content order); the player-facing name is decoded
// from that key here — a pure render-axis cosmetic that carries no simulation meaning. MIRROR: the Rust
// `figure_name` in crates/tellings/src/fmt.rs decodes the SAME key with the SAME tables and the SAME
// successive-division order, so the live web cast and the text history name a figure identically.
const FIGURE_ONSETS = ["b", "d", "k", "l", "m", "n", "r", "s", "t", "v", "z", "th", "br", "dr", "kr", "tr"];
const FIGURE_VOWELS = ["a", "e", "i", "o", "u", "ae", "ei", "ou"];
const FIGURE_CODAS = ["n", "r", "s", "l", "th", "x", "", "m"];

/** A deterministic, pronounceable display name for a notable figure, decoded from its content_key. */
export function figureName(contentKey: number): string {
  let k = Math.floor(contentKey) >>> 0; // treat as u32, matching the Rust mirror
  const a = k % 16;
  k = Math.floor(k / 16);
  const b = k % 8;
  k = Math.floor(k / 8);
  const c = k % 16;
  k = Math.floor(k / 16);
  const d = k % 8;
  k = Math.floor(k / 8);
  const e = k % 8;
  const raw = FIGURE_ONSETS[a] + FIGURE_VOWELS[b] + FIGURE_ONSETS[c] + FIGURE_VOWELS[d] + FIGURE_CODAS[e];
  return raw[0].toUpperCase() + raw.slice(1);
}

/** popcount over a Vec<u64> bitset (capability words), counting set bits. */
export function popcount(words: number[]): number {
  let n = 0;
  for (const w of words) {
    // JS bitwise is 32-bit; split the (possibly >2^32) word into halves.
    let lo = w >>> 0;
    let hi = Math.floor(w / 0x100000000) >>> 0;
    while (lo) {
      lo &= lo - 1;
      n++;
    }
    while (hi) {
      hi &= hi - 1;
      n++;
    }
  }
  return n;
}
