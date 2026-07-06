// Technology LINEAGES — alternate vocabularies for the SAME emergent capability bits.
//
// The kernel deliberately has NO authored tech tree ("combustion is not a menu entry",
// crates/engines/src/technology.rs): a capability is an emergent bit whose identity is a content-free
// reduction of the confirmed knowledge subgraph's SHAPE,
//
//     bit = (form_id * DEPTH_BANDS + depth_band) * CHANNEL_BUCKETS + channel_bucket
//
// so the bit says WHAT KIND of law a civilization mastered (a growth law, a tipping regime, a
// conserved trade-off, a kept cycle), at what dependency depth, through which bound channel-domain —
// and NOTHING about the Earth-historical road that law was walked on. "Firecraft" was only ever ONE
// faithful rendering of Threshold@band0. A lineage is a complete alternate rendering of the same
// coordinates: a civilization that walked the resonance road, the catalysis road, the field road…
// The kernel state, the record bytes, and the classifier are untouched — a lineage is a VIEW.
//
// Seven lineages ship, each keyed to a real kernel lever:
//   terran      — the familiar fire/metal/engine road (the historical default vocabulary).
//   resonant    — mechano-reception (senses_minds.rs BIT_MECHANO): sound, lattice, standing waves.
//   chemotroph  — chemo-reception (BIT_CHEMO) + the Carbon/Redox/Phosphorus arms: reagent & catalysis.
//   bioelectric — electro-reception (BIT_ELECTRO): fields, discharge, conduction.
//   ember       — thermo-reception (BIT_THERMO): gradients, heat flow, insulation.
//   cultivated  — the Carbon arm + growth-law (MonotoneIncreasing) roads: everything is grown.
//   rhythmic    — the Periodic form's deep road (orbital reckoning → harmonic analysis): kept time.
//
// AUTO-CLASSIFICATION: `classifyLineage` reads a civ's realized bits and names the road it ACTUALLY
// walked — the dominant relation FORM (depth-weighted), channel-split where two lineages share a
// form. Deterministic, pure, total; a civ with no bits (or a lore-dominant one) reads as terran.

// --- The capability-bit encoding (mirrors crates/engines/src/technology.rs `capability_bit`). ---

export const DEPTH_BANDS = 3;
export const CHANNEL_BUCKETS = 2;
/** Mirrors crates/world/src/state.rs TECH_CAPABILITY_BASIS (raised 32 → 64 at M7.6 / D-116). */
export const TECH_CAPABILITY_BASIS = 64;

/** Decode a capability bit back into its (form_id, depth_band, channel_bucket) coordinates. */
export function decodeCapabilityBit(bit: number): { form: number; band: number; channel: number } {
  const channel = bit % CHANNEL_BUCKETS;
  const shape = Math.floor(bit / CHANNEL_BUCKETS);
  const band = shape % DEPTH_BANDS;
  const form = Math.floor(shape / DEPTH_BANDS);
  return { form, band, channel };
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

// --- The lineage registry. ---

export type LineageId =
  | "terran"
  | "resonant"
  | "chemotroph"
  | "bioelectric"
  | "ember"
  | "cultivated"
  | "rhythmic";

/** What the user picks: a specific lineage, or "auto" (classify each civ from its realized bits). */
export type LineageSelection = LineageId | "auto";

export interface Lineage {
  id: LineageId;
  /** Display name, e.g. "Resonant". */
  label: string;
  /** Short epithet for badges/chronicle, e.g. "the resonant road". */
  road: string;
  /** One-line description for tooltips/selectors. */
  blurb: string;
  /** What a relation FORM means under this lineage — indexed by form_id 0..5 (tooltips). */
  formKind: string[];
  /** Name matrix: names[form_id][depth_band][channel_bucket]. */
  names: string[][][];
  /**
   * Chronicle era names by WorldEra discriminant 1..=5 (index 0 unused) — used in sentences like
   * "The world enters {name}." Eras 1–2 are pre-mind biology and stay shared across lineages.
   */
  eraNames: string[];
  /** WorldTab card titles by discriminant 0..=5 ("Lifeless World" at 0). */
  eraTitles: string[];
}

const SHARED_FORM_KIND = [
  "an empirical regularity", // None (0): a raw observed pattern, no asserted law
  "a growth law (more drives more)", // MonotoneIncreasing (1)
  "a decline law (more suppresses)", // MonotoneDecreasing (2)
  "a tipping regime (a crossed threshold)", // Threshold (3)
  "a conserved trade-off (a balance)", // Conservation (4)
  "a cycle (a kept rhythm)", // Periodic (5)
];

const TERRAN: Lineage = {
  id: "terran",
  label: "Terran",
  road: "the fire road",
  blurb: "The familiar road: fire, metal, engines — thresholds ignited and fuels spent.",
  formKind: SHARED_FORM_KIND,
  names: [
    [
      ["practical lore", "folk observation"],
      ["applied know-how", "craft tradition"],
      ["systematized empirics", "encyclopedic record-keeping"],
    ],
    [
      ["cultivation", "animal husbandry"],
      ["settled agriculture", "selective breeding"],
      ["industrial amplification", "mass production"],
    ],
    [
      ["food preservation", "shelter & insulation"],
      ["medicine & sanitation", "spoilage & pest control"],
      ["refrigeration & damping", "attenuation engineering"],
    ],
    [
      ["firecraft", "threshold tool-making"],
      ["metallurgy & kilns", "ceramics & smelting"],
      ["combustion engines", "controlled detonation"],
    ],
    [
      ["measurement & weights", "tallying & accounting"],
      ["mechanics & leverage", "hydraulics & balance"],
      ["thermodynamics & power", "energy conversion"],
    ],
    [
      ["timekeeping & seasons", "calendars & navigation"],
      ["orbital reckoning", "celestial mechanics"],
      ["precision chronometry", "harmonic analysis"],
    ],
  ],
  eraNames: [
    "",
    "the Microbial Age",
    "the Age of Complex Life",
    "the Age of Mind",
    "the Age of Civilization",
    "the Industrial Age",
  ],
  eraTitles: [
    "Lifeless World",
    "Microbial Era",
    "Age of Complex Life",
    "Age of Mind",
    "Age of Civilization",
    "Industrial Age",
  ],
};

const RESONANT: Lineage = {
  id: "resonant",
  label: "Resonant",
  road: "the resonant road",
  blurb:
    "A civilization of sound and vibration: tuned fracture instead of knapping, lattice-fusing " +
    "tuning halls instead of forges, standing-wave computation instead of electronics.",
  formKind: SHARED_FORM_KIND,
  names: [
    [
      ["echo lore", "cave-song tradition"],
      ["applied chamber-tuning", "acoustic craft tradition"],
      ["systematized wave empirics", "codified tone archives"],
    ],
    [
      ["sound-coaxed cultivation", "vibratory husbandry"],
      ["ground-sung agriculture", "resonant selective breeding"],
      ["resonance amplification", "mass oscillation works"],
    ],
    [
      ["hush-craft & damping", "shelter against dissonance"],
      ["dissonance medicine", "pest-tone control"],
      ["attenuation engineering", "engineered silence"],
    ],
    [
      ["tuned fracture striking", "threshold tone-tools"],
      ["sonolithic lattice-fusing", "shatter-tuning halls"],
      ["resonant engines", "controlled cavitation"],
    ],
    [
      ["pitch weights & interval measures", "beat tallying"],
      ["pendulum mechanics", "standing-wave hydraulics"],
      ["vibrational thermodynamics", "phononic energy conversion"],
    ],
    [
      ["tide-song timekeeping", "echo-line navigation"],
      ["orbital chord reckoning", "celestial harmonics"],
      ["precision phase chronometry", "standing-wave computation"],
    ],
  ],
  eraNames: [
    "",
    "the Microbial Age",
    "the Age of Complex Life",
    "the Age of Listening",
    "the Harmonic Age",
    "the Phononic Age",
  ],
  eraTitles: [
    "Lifeless World",
    "Microbial Era",
    "Age of Complex Life",
    "Age of Listening",
    "Harmonic Age",
    "Phononic Age",
  ],
};

const CHEMOTROPH: Lineage = {
  id: "chemotroph",
  label: "Chemotroph",
  road: "the catalysis road",
  blurb:
    "A civilization that tastes the world: fermentation and catalysis instead of fire, " +
    "reaction fronts instead of engines, gradients instead of circuits.",
  formKind: SHARED_FORM_KIND,
  names: [
    [
      ["taste lore", "scent-trail tradition"],
      ["applied reagent know-how", "brewing tradition"],
      ["systematized assay empirics", "codified formularies"],
    ],
    [
      ["ferment cultivation", "culture husbandry"],
      ["vat agriculture", "strain breeding"],
      ["catalytic amplification", "mass synthesis"],
    ],
    [
      ["pickling & preservation", "antiseptic shelter"],
      ["chemical medicine", "spoilage & pest suppression"],
      ["inhibitor engineering", "reaction quenching"],
    ],
    [
      ["catalysis", "threshold reagent-craft"],
      ["solvent leaching & plating", "reagent kilns"],
      ["reaction engines", "controlled exothermic cascade"],
    ],
    [
      ["stoichiometric weights", "assay accounting"],
      ["equilibrium mechanics", "osmotic hydraulics"],
      ["chemical thermodynamics", "gradient energy conversion"],
    ],
    [
      ["ferment calendars", "bloom-cycle navigation"],
      ["reaction-clock reckoning", "oscillating-reaction astronomy"],
      ["precision reaction chronometry", "reaction-diffusion computation"],
    ],
  ],
  eraNames: [
    "",
    "the Microbial Age",
    "the Age of Complex Life",
    "the Age of Taste",
    "the Alchemical Age",
    "the Catalytic Age",
  ],
  eraTitles: [
    "Lifeless World",
    "Microbial Era",
    "Age of Complex Life",
    "Age of Taste",
    "Alchemical Age",
    "Catalytic Age",
  ],
};

const BIOELECTRIC: Lineage = {
  id: "bioelectric",
  label: "Bioelectric",
  road: "the field road",
  blurb:
    "A civilization that senses and shapes electric fields: discharge speech, electroformed " +
    "tools, computation in living conductors — the electrical age arriving first, not last.",
  formKind: SHARED_FORM_KIND,
  names: [
    [
      ["field lore", "charge-sense tradition"],
      ["applied conductor know-how", "insulator craft"],
      ["systematized field empirics", "codified potential maps"],
    ],
    [
      ["field-coaxed cultivation", "electrotropic husbandry"],
      ["current-fed agriculture", "galvanic breeding"],
      ["field amplification", "mass induction works"],
    ],
    [
      ["grounding & field shelter", "insulation craft"],
      ["galvanic medicine", "discharge pest control"],
      ["shielding engineering", "dielectric damping"],
    ],
    [
      ["spark-craft", "threshold discharge tools"],
      ["arc-shaping & electroforming", "electrolytic smelting"],
      ["discharge engines", "controlled lightning"],
    ],
    [
      ["charge measurement", "potential tallying"],
      ["circuit mechanics", "electro-hydraulics"],
      ["field thermodynamics", "charge-flux conversion"],
    ],
    [
      ["pulse timekeeping", "field-line navigation"],
      ["magnetospheric reckoning", "auroral mechanics"],
      ["precision pulse chronometry", "oscillator-lattice computation"],
    ],
  ],
  eraNames: [
    "",
    "the Microbial Age",
    "the Age of Complex Life",
    "the Age of the Field-Sense",
    "the Galvanic Age",
    "the Age of Currents",
  ],
  eraTitles: [
    "Lifeless World",
    "Microbial Era",
    "Age of Complex Life",
    "Age of the Field-Sense",
    "Galvanic Age",
    "Age of Currents",
  ],
};

const EMBER: Lineage = {
  id: "ember",
  label: "Ember",
  road: "the gradient road",
  blurb:
    "A civilization that reads the world as heat: thermodynamics as native intuition, cities on " +
    "the terminator line, energy stored and moved as managed gradients.",
  formKind: SHARED_FORM_KIND,
  names: [
    [
      ["warmth lore", "heat-trail tradition"],
      ["applied hearth know-how", "gradient craft"],
      ["systematized thermal empirics", "codified heat maps"],
    ],
    [
      ["warm-bed cultivation", "brood-heat husbandry"],
      ["geothermal agriculture", "heat-line breeding"],
      ["thermal amplification", "mass heat-works"],
    ],
    [
      ["cold-craft & insulation", "shade shelter"],
      ["fever medicine", "chill pest control"],
      ["refrigeration engineering", "gradient damping"],
    ],
    [
      ["ember-keeping", "threshold heat-tools"],
      ["melt-shaping & annealing", "vent kilns"],
      ["heat engines", "controlled eruption taps"],
    ],
    [
      ["degree measurement", "flux tallying"],
      ["convection mechanics", "thermosiphon hydraulics"],
      ["gradient thermodynamics", "heat-flux conversion"],
    ],
    [
      ["thaw calendars", "terminator navigation"],
      ["insolation reckoning", "orbital heat mechanics"],
      ["precision thermal chronometry", "heat-lattice computation"],
    ],
  ],
  eraNames: [
    "",
    "the Microbial Age",
    "the Age of Complex Life",
    "the Age of Felt Warmth",
    "the Hearth Age",
    "the Gradient Age",
  ],
  eraTitles: [
    "Lifeless World",
    "Microbial Era",
    "Age of Complex Life",
    "Age of Felt Warmth",
    "Hearth Age",
    "Gradient Age",
  ],
};

const CULTIVATED: Lineage = {
  id: "cultivated",
  label: "Cultivated",
  road: "the grown road",
  blurb:
    "A civilization that grows everything and forges nothing: bred load-bearing tissue for " +
    "metallurgy, muscle engines for industry, engineered nervous tissue for computation.",
  formKind: SHARED_FORM_KIND,
  names: [
    [
      ["growers' lore", "seed-line tradition"],
      ["applied grafting know-how", "orchard tradition"],
      ["systematized breeding empirics", "codified pedigrees"],
    ],
    [
      ["tended cultivation", "companion husbandry"],
      ["settled agriculture", "deep selective breeding"],
      ["living amplification", "grown mass production"],
    ],
    [
      ["living preservation", "grown shelter"],
      ["herbal medicine & symbiosis", "predator-partner pest control"],
      ["decay-halt engineering", "senescence damping"],
    ],
    [
      ["germination triggers", "threshold graft-craft"],
      ["bone-and-timber shaping", "grown ceramics"],
      ["muscle engines", "controlled bloom cascade"],
    ],
    [
      ["harvest weights & measures", "seed accounting"],
      ["sinew mechanics", "sap hydraulics"],
      ["metabolic thermodynamics", "biomass energy conversion"],
    ],
    [
      ["season keeping", "migration navigation"],
      ["generation reckoning", "planting-star mechanics"],
      ["precision phenology", "neural-tissue computation"],
    ],
  ],
  eraNames: [
    "",
    "the Microbial Age",
    "the Age of Complex Life",
    "the Age of Tending",
    "the Sown Age",
    "the Grown Age",
  ],
  eraTitles: [
    "Lifeless World",
    "Microbial Era",
    "Age of Complex Life",
    "Age of Tending",
    "Sown Age",
    "Grown Age",
  ],
};

const RHYTHMIC: Lineage = {
  id: "rhythmic",
  label: "Rhythmic",
  road: "the kept-time road",
  blurb:
    "A civilization organized around cycles: tides, orbits and seasons as fundamental physics, " +
    "escapements before furnaces, computation that keeps time rather than charge.",
  formKind: SHARED_FORM_KIND,
  names: [
    [
      ["cycle lore", "tide-count tradition"],
      ["applied rhythm know-how", "beat-keeping craft"],
      ["systematized cycle empirics", "codified ephemerides"],
    ],
    [
      ["pulse-timed cultivation", "cycle husbandry"],
      ["calendar agriculture", "phased breeding"],
      ["cadence amplification", "phase-locked mass production"],
    ],
    [
      ["fallow-keeping", "storm-season shelter"],
      ["circadian medicine", "cycle-break pest control"],
      ["counter-phase damping", "interference attenuation"],
    ],
    [
      ["moment-craft", "threshold tide-tools"],
      ["syzygy engineering", "spring-tide works"],
      ["cycle engines", "cascade timing"],
    ],
    [
      ["interval measurement", "period tallying"],
      ["escapement mechanics", "tidal hydraulics"],
      ["cycle thermodynamics", "flywheel energy conversion"],
    ],
    [
      ["great-year keeping", "star-road navigation"],
      ["orbital reckoning", "celestial mechanics"],
      ["precision chronometry", "harmonic epoch computation"],
    ],
  ],
  eraNames: [
    "",
    "the Microbial Age",
    "the Age of Complex Life",
    "the Age of the Kept Beat",
    "the Calendar Age",
    "the Clockwork Age",
  ],
  eraTitles: [
    "Lifeless World",
    "Microbial Era",
    "Age of Complex Life",
    "Age of the Kept Beat",
    "Calendar Age",
    "Clockwork Age",
  ],
};

/** The full registry, in stable display order. */
export const LINEAGES: readonly Lineage[] = [
  TERRAN,
  RESONANT,
  CHEMOTROPH,
  BIOELECTRIC,
  EMBER,
  CULTIVATED,
  RHYTHMIC,
];

const BY_ID: ReadonlyMap<LineageId, Lineage> = new Map(LINEAGES.map((l) => [l.id, l]));

/** Look a lineage up by id (total — an unknown id falls back to terran). */
export function lineage(id: LineageId): Lineage {
  return BY_ID.get(id) ?? TERRAN;
}

// --- Auto-classification: name the road a civ ACTUALLY walked from its realized bits. ---

/**
 * Classify a civ's realized capability bits into the lineage whose road it walked. Deterministic,
 * pure, total. The dominant relation FORM (depth-weighted, so a deep road outweighs shallow lore)
 * picks the family; the majority channel bucket splits siblings.
 *
 * The channel bucket is SENSE-FAITHFUL, not arbitrary: the kernel reduces a bound channel by
 * sense-id parity (`channel_bucket = (sense ^ phenomenon) % 2`, technology.rs; raw channels carry
 * phenomenon 0), and the frozen sense basis (science.rs / senses_minds.rs) puts
 *
 *   bucket 0 (even senses): VISION (0), CHEMO (2), ELECTRO (4)
 *   bucket 1 (odd senses):  MECHANO (1), THERMO (3), TOUCH (5)
 *
 * so the split below names the sense family that actually drove the road:
 *
 *   form 1 (growth laws)     → cultivated (either bucket — "more drives more" IS the grown road)
 *   form 2 (decline laws)    → chemotroph (bkt 0: chemical suppression — antisepsis, preservation)
 *                            | ember      (bkt 1: insulation, damping — the managed-gradient road)
 *   form 3 (tipping regimes) → terran     (bkt 0: the familiar ignition road)
 *                            | resonant   (bkt 1: tuned fracture / melt thresholds — mechano/thermo)
 *   form 4 (conservation)    → bioelectric (bkt 0: field/charge balance — electro is an even sense)
 *                            | rhythmic    (bkt 1: escapements, tidal hydraulics — kept balance)
 *   form 5 (kept cycles)     → rhythmic   (bkt 0: celestial cycles — watched, vision)
 *                            | resonant   (bkt 1: standing waves — felt, mechano)
 *
 * A civ with no bits — or one still on undifferentiated lore (form 0) — reads as terran, the
 * neutral default vocabulary.
 */
export function classifyLineage(bits: number[]): LineageId {
  return classifyRoad(bits) ?? "terran";
}

/**
 * The DISTINCT road a civ's bits actually name, or `null` when none is readable (no bits, or only
 * undifferentiated form-0 lore) — the honest-claim variant of `classifyLineage` (which falls back to
 * the terran VOCABULARY for naming). Chronicle road-emergence lines and any surface making a claim
 * about the civ (rather than picking a vocabulary) should use this. Mirrors the Rust tellings'
 * `classify_tech_road` (crates/tellings/src/labels.rs).
 */
export function classifyRoad(bits: number[]): LineageId | null {
  if (bits.length === 0) return null;
  const score = [0, 0, 0, 0, 0, 0];
  const chanOne = [0, 0, 0, 0, 0, 0];
  const chanTotal = [0, 0, 0, 0, 0, 0];
  for (const bit of bits) {
    if (bit < 0 || bit >= TECH_CAPABILITY_BASIS) continue;
    const { form, band, channel } = decodeCapabilityBit(bit);
    if (form < 0 || form > 5) continue;
    score[form] += band + 1; // depth-weighted: the deep road defines the civilization
    chanTotal[form] += 1;
    if (channel === 1) chanOne[form] += 1;
  }
  let best = 0;
  for (let f = 1; f <= 5; f++) {
    // Ties break toward the HIGHER form id (the deeper grammar form wins the name).
    if (score[f] >= score[best]) best = f;
  }
  if (best === 0 || score[best] === 0) return null;
  const oneMajority = chanOne[best] * 2 > chanTotal[best];
  switch (best) {
    case 1:
      return "cultivated";
    case 2:
      return oneMajority ? "ember" : "chemotroph";
    case 3:
      return oneMajority ? "resonant" : "terran";
    case 4:
      return oneMajority ? "rhythmic" : "bioelectric";
    case 5:
      return oneMajority ? "resonant" : "rhythmic";
    default:
      return null;
  }
}

/** Resolve the effective lineage for ONE civ: the manual override, or its own classified road. */
export function civLineage(selection: LineageSelection, bits: number[]): LineageId {
  return selection === "auto" ? classifyLineage(bits) : selection;
}

/**
 * Resolve the effective lineage for WORLD-scale strings (era names): the manual override, or the
 * classified road of the leading civ (most realized bits — the civilization writing the age).
 */
export function worldLineage(
  selection: LineageSelection,
  civs: ReadonlyArray<{ capability: number[] }>,
): LineageId {
  if (selection !== "auto") return selection;
  let leadBits: number[] = [];
  for (const c of civs) {
    const bits = listCapabilityBits(c.capability);
    if (bits.length > leadBits.length) leadBits = bits;
  }
  return classifyLineage(leadBits);
}
