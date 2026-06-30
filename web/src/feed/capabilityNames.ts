// Human-readable NAMES for the realized technology capabilities a civilization holds.
//
// MIRRORS the encoding in crates/engines/src/technology.rs (`capability_bit`). The kernel
// deliberately has NO authored tech tree — "combustion is not a menu entry". A capability is an
// emergent bit whose identity is a content-free reduction of the confirmed knowledge subgraph's
// SHAPE into the versioned basis:
//
//     bit = (form_id * DEPTH_BANDS + depth_band) * CHANNEL_BUCKETS + channel_bucket
//         = (form_id * 3       + depth_band) * 2             + channel_bucket
//
// with form_id the RelationType discriminant of the confirmed relation's canonical grammar form
// (None=0, MonotoneIncreasing=1, MonotoneDecreasing=2, Threshold=3, Conservation=4, Periodic=5 —
// crates/world/src/arena.rs), depth_band in 0..3 (foundational / applied / advanced), and
// channel_bucket in 0..2 (which observed channel-domain the relation binds). TECH_CAPABILITY_BASIS
// is 64 (raised 32 → 64 at M7.6 / D-116 so the DEEP-Periodic bits realize); the widest bit the
// formula actually reaches is Periodic@band2 = 35, so bits 36..63 are unused headroom. Deep-Periodic
// capabilities (bits 32..35) only realize under the civ_rich phase-lock + deep-publish levers.
//
// Because the encoding is invertible, a bit can be decoded back to (form, depth, channel) EXACTLY —
// so the name we give it is not invented fiction but a faithful description of what the civilization
// actually understands: a growth law it can exploit, a tipping regime it can ignite, a conserved
// trade-off it can engineer, a cycle it can keep time by. Two civs that realize the same bit really
// did discover the same KIND of capability; a different bit is a genuinely different road.

const DEPTH_BANDS = 3;
const CHANNEL_BUCKETS = 2;
const TECH_CAPABILITY_BASIS = 64; // mirrors crates/world/src/state.rs (raised 32 → 64 at M7.6)

/** What a relation FORM means — the kind of understanding the capability rests on (for tooltips). */
const FORM_KIND = [
  "an empirical regularity", // None (0): a raw observed pattern, no asserted law
  "a growth law (more drives more)", // MonotoneIncreasing (1)
  "a decline law (more suppresses)", // MonotoneDecreasing (2)
  "a tipping regime (a crossed threshold)", // Threshold (3)
  "a conserved trade-off (a balance)", // Conservation (4)
  "a cycle (a kept rhythm)", // Periodic (5)
];

// Name matrix: NAMES[form_id][depth_band][channel_bucket]. Each name is a "field of mastery" tied to
// the form's actual meaning and escalating with depth; the two channel variants are sibling roads
// (the relation bound a different observed channel). Periodic (form 5) only reaches depth band 0.
const NAMES: string[][][] = [
  // 0 — None: knowing-that without an asserted law (practical lore)
  [
    ["practical lore", "folk observation"],
    ["applied know-how", "craft tradition"],
    ["systematized empirics", "encyclopedic record-keeping"],
  ],
  // 1 — MonotoneIncreasing: "more yields more" (cultivation, amplification)
  [
    ["cultivation", "animal husbandry"],
    ["settled agriculture", "selective breeding"],
    ["industrial amplification", "mass production"],
  ],
  // 2 — MonotoneDecreasing: "more suppresses" (controlling loss and decline)
  [
    ["food preservation", "shelter & insulation"],
    ["medicine & sanitation", "spoilage & pest control"],
    ["refrigeration & damping", "attenuation engineering"],
  ],
  // 3 — Threshold: igniting / crossing a critical band (fire, metallurgy, engines)
  [
    ["firecraft", "threshold tool-making"],
    ["metallurgy & kilns", "ceramics & smelting"],
    ["combustion engines", "controlled detonation"],
  ],
  // 4 — Conservation: engineering a conserved trade-off (measurement, mechanics, power)
  [
    ["measurement & weights", "tallying & accounting"],
    ["mechanics & leverage", "hydraulics & balance"],
    ["thermodynamics & power", "energy conversion"],
  ],
  // 5 — Periodic: keeping time by a cycle. Bands 1-2 are the DEEP-Periodic capabilities (bits 32-35)
  // that only realize under the civ_rich phase-lock + deep-publish levers (M7.6 / D-116).
  [
    ["timekeeping & seasons", "calendars & navigation"],
    ["orbital reckoning", "celestial mechanics"],
    ["precision chronometry", "harmonic analysis"],
  ],
];

/** Decode a capability bit back into its (form_id, depth_band, channel_bucket) coordinates. */
function decode(bit: number): { form: number; band: number; channel: number } {
  const channel = bit % CHANNEL_BUCKETS;
  const shape = Math.floor(bit / CHANNEL_BUCKETS);
  const band = shape % DEPTH_BANDS;
  const form = Math.floor(shape / DEPTH_BANDS);
  return { form, band, channel };
}

/**
 * The human name of a realized capability bit, derived faithfully from what the civilization
 * actually understands (the relation FORM × depth × bound channel). Out-of-basis bits fall back to
 * a generic phrase so the function is total.
 */
export function capabilityName(bit: number): string {
  if (bit < 0 || bit >= TECH_CAPABILITY_BASIS) return "an emergent technique";
  const { form, band, channel } = decode(bit);
  return NAMES[form]?.[band]?.[channel] ?? "an emergent technique";
}

/** A short description of the KIND of law a capability rests on (the form), for tooltips/subtitles. */
export function capabilityKind(bit: number): string {
  if (bit < 0 || bit >= TECH_CAPABILITY_BASIS) return "an emergent regularity";
  return FORM_KIND[decode(bit).form] ?? "an emergent regularity";
}

/**
 * The set capability-bit indices of a civ's bitset words (the projected `capability: u64[]`, each
 * word split into low/high 32 bits since JS bitwise ops are 32-bit). Ascending bit order.
 */
export function listCapabilityBits(words: number[]): number[] {
  const bits: number[] = [];
  let base = 0;
  for (const w of words) {
    const halves = [w >>> 0, Math.floor(w / 0x100000000) >>> 0];
    for (const half of halves) {
      for (let b = 0; b < 32; b++) {
        if ((half & (1 << b)) !== 0) bits.push(base + b);
      }
      base += 32;
    }
  }
  return bits;
}
