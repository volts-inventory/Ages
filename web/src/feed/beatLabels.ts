// Web mirror of the canonical Rust archetype-label table.
//
// MIRRORS crates/tellings/src/labels.rs (`archetype_label_text`). The two MUST be kept in
// sync: if an id/band/string changes there, change it here too. The Rust function is the
// source of truth (the FROZEN-at-P4 label table, AC-P4-04); this file only reproduces the
// same id -> human-string mapping so the web Chronicle renders readable beats instead of raw
// integers.
//
// Exact single-id beats (verbatim from labels.rs consts):
//   0x0B01 BELIEF_WORLDVIEW      "belief: worldview / religion emergence"
//   0x0C01 KNOWLEDGE_MYTHOLOGIZE "knowledge: mythologize / corrupt threshold"
//   0x11FE ABIOGENESIS           "life: abiogenesis"  (a SINGLE id, not a band)
//   0x5100 CIV_DEVELOPMENT       "civilization: development"
//   0x5101 CIV_COLLAPSE          "civilization: collapse"
//   0x5102 CIV_SUCCESSION        "civilization: succession"
//   0x5103 CIV_PROMOTION         "civilization: promotion"
//   0x5104 CIV_WAR               "civilization: war"
//   0x5105 CIV_KNOWLEDGE_TRADE   "civilization: knowledge-trade"
//   0x5106 CIV_RELATIONS_WARM    "civilization: standing relations warm to peace / alliance"
//   0x5107 CIV_RELATIONS_COOL    "civilization: standing relations cool to hostility"
//   0x5108 CIV_DYNASTY           "civilization: a dynasty rises where one had fallen"
//   0x5109 CIV_WAR_DECLARED      "civilization: war declared"
//   0x510A CIV_BATTLE            "civilization: battle (territory changes hands)"
//   0x510B CIV_PEACE             "civilization: peace"
//   0x510C CIV_BREAKAWAY         "civilization: breakaway"
//   0x510D CIV_ALLIANCE_DISSOLVED "civilization: alliance dissolved"
//   0x0701 KNOWLEDGE_CONFIRMED   "knowledge: hypothesis confirmed"
//   0x0702 KNOWLEDGE_OVERTURNED  "knowledge: confirmation overturned"
//   0x0D01 OXYGENATION           "geology: oxygenation transition (great oxidation event)"
//   0x7F00 CAPABILITY_RUNG       "technology: capability-rung emergence"  (moved here from 0x7E00 in D-065)
//
// Banded dispatchers (base + offset; the offset is a discriminant/draw):
//   0x1200 WORLD_ERA_BASE      width 6 -> "age: the world enters ..." (offsets 1..=5)
//   0x6000 MIND_AWAKENING_BASE width 3 -> "mind: <type> cognition awakens" (offsets 0..=2)
//   0x7C00 CLIMATE_BASE        width 4 -> "climate: tip to ..." (offsets 0..=3)
//   0x7D00 LIP_BASE            width 16 -> "geology: large-igneous-province emplacement (variant N)"
//   0x7E00 TECTONIC_BASE       width 3 -> "interior: tectonic-mode change to ..." (offsets 0..=2)
//   0x0000 STAR_PACEMAKER_BASE width 256 -> "stellar pacemaker (0xNNNN)" (draw-derived, unnamed)
//
// Fallback for any UNRECOGNIZED id: "unrecognized archetype (0x{id:04X})" — the raw id is
// always surfaced (the reader never drops or re-classifies a label the core emitted).
//
// NOTE on band probe ORDER: it mirrors labels.rs exactly — exact ids are matched first, then
// bands are probed in ascending base order (WORLD_ERA, MIND_AWAKENING, CLIMATE, LIP, TECTONIC,
// STAR_PACEMAKER). The STAR band (0x0000..0x0100) is probed LAST so the exact ids and other
// bands that fall outside it take precedence (none of the exact ids lie inside 0x0000..0x0100).

import { nationName } from "../lib/worldpaint";
import { lineage, type LineageId } from "./lineages";

// --- Exact single-id semantic beats ---
const BELIEF_WORLDVIEW = 0x0b01;
const KNOWLEDGE_MYTHOLOGIZE = 0x0c01;
const ABIOGENESIS = 0x11fe;
const CIV_DEVELOPMENT = 0x5100;
const CIV_COLLAPSE = 0x5101;
const CIV_SUCCESSION = 0x5102;
const CIV_PROMOTION = 0x5103;
const CIV_WAR = 0x5104;
const CIV_KNOWLEDGE_TRADE = 0x5105;
const CIV_RELATIONS_WARM = 0x5106;
const CIV_RELATIONS_COOL = 0x5107;
const CIV_DYNASTY = 0x5108;
// Civ-PAIR beats (D-136): the second civ rides `object_civ`.
const CIV_WAR_DECLARED = 0x5109;
const CIV_BATTLE = 0x510a;
const CIV_PEACE = 0x510b;
const CIV_BREAKAWAY = 0x510c;
const CIV_ALLIANCE_DISSOLVED = 0x510d;
const KNOWLEDGE_CONFIRMED = 0x0701;
const KNOWLEDGE_OVERTURNED = 0x0702;
const OXYGENATION = 0x0d01;
const CAPABILITY_RUNG = 0x7f00;

// --- Banded dispatchers (base + width) ---
const STAR_PACEMAKER_BASE = 0x0000;
const STAR_PACEMAKER_WIDTH = 256;
const WORLD_ERA_BASE = 0x1200;
const WORLD_ERA_WIDTH = 6;
const MIND_AWAKENING_BASE = 0x6000;
const MIND_AWAKENING_WIDTH = 3;
const CLIMATE_BASE = 0x7c00;
const CLIMATE_WIDTH = 4;
const LIP_BASE = 0x7d00;
const LIP_WIDTH = 16;
const TECTONIC_BASE = 0x7e00;
const TECTONIC_WIDTH = 3;

/** True iff `label` lies in the half-open band `[base, base + width)`. */
function inBand(label: number, base: number, width: number): boolean {
  return label >= base && label < base + width;
}

/** Render `label` as a 4-digit uppercase hex string, e.g. 0xFFFF (mirrors Rust `0x{id:04X}`). */
function hex(label: number): string {
  return "0x" + label.toString(16).toUpperCase().padStart(4, "0");
}

function climateBandText(disc: number): string {
  switch (disc) {
    case 0:
      return "climate: tip to temperate";
    case 1:
      return "climate: tip to runaway greenhouse";
    case 2:
      return "climate: tip to snowball";
    case 3:
      return "climate: tip to tide-locked";
    default:
      return `climate: tip (variant ${disc})`;
  }
}

function tectonicBandText(disc: number): string {
  switch (disc) {
    case 0:
      return "interior: tectonic-mode change to stagnant";
    case 1:
      return "interior: tectonic-mode change to episodic";
    case 2:
      return "interior: tectonic-mode change to mobile";
    default:
      return `interior: tectonic-mode change (variant ${disc})`;
  }
}

/**
 * Map a core-emitted `Event::Beat` archetype label id to its stable human display string.
 *
 * MIRRORS crates/tellings/src/labels.rs `archetype_label_text`. Pure / total: the return is a
 * function of `label` alone. An unrecognized id still renders, with its raw hex id surfaced.
 */
export function beatLabel(label: number): string {
  // Exact single-id semantic beats.
  switch (label) {
    case BELIEF_WORLDVIEW:
      return "belief: worldview / religion emergence";
    case KNOWLEDGE_MYTHOLOGIZE:
      return "knowledge: mythologize / corrupt threshold";
    case ABIOGENESIS:
      return "life: abiogenesis";
    case CIV_DEVELOPMENT:
      return "civilization: development";
    case CIV_COLLAPSE:
      return "civilization: collapse";
    case CIV_SUCCESSION:
      return "civilization: succession";
    case CIV_PROMOTION:
      return "civilization: promotion";
    case CIV_WAR:
      return "civilization: war";
    case CIV_KNOWLEDGE_TRADE:
      return "civilization: knowledge-trade";
    case CIV_RELATIONS_WARM:
      return "civilization: standing relations warm to peace / alliance";
    case CIV_RELATIONS_COOL:
      return "civilization: standing relations cool to hostility";
    case CIV_DYNASTY:
      return "civilization: a dynasty rises where one had fallen";
    case CIV_WAR_DECLARED:
      return "civilization: war declared";
    case CIV_BATTLE:
      return "civilization: battle (territory changes hands)";
    case CIV_PEACE:
      return "civilization: peace";
    case CIV_BREAKAWAY:
      return "civilization: breakaway";
    case CIV_ALLIANCE_DISSOLVED:
      return "civilization: alliance dissolved";
    case KNOWLEDGE_CONFIRMED:
      return "knowledge: hypothesis confirmed";
    case KNOWLEDGE_OVERTURNED:
      return "knowledge: confirmation overturned";
    case OXYGENATION:
      return "geology: oxygenation transition (great oxidation event)";
    case CAPABILITY_RUNG:
      return "technology: capability-rung emergence";
    default:
      break;
  }

  // Known base-bands (probed in ascending base order, mirroring labels.rs).
  if (inBand(label, WORLD_ERA_BASE, WORLD_ERA_WIDTH)) {
    switch (label - WORLD_ERA_BASE) {
      case 1:
        return "age: the world enters the Microbial era";
      case 2:
        return "age: the world enters the Age of Complex Life";
      case 3:
        return "age: the world enters the Age of Mind";
      case 4:
        return "age: the world enters the Age of Civilization";
      case 5:
        return "age: the world enters the Industrial Age";
      default:
        return `age: world era escalation (variant ${label - WORLD_ERA_BASE})`;
    }
  }
  if (inBand(label, MIND_AWAKENING_BASE, MIND_AWAKENING_WIDTH)) {
    switch (label - MIND_AWAKENING_BASE) {
      case 0:
        return "mind: solitary cognition awakens";
      case 1:
        return "mind: hive cognition awakens";
      case 2:
        return "mind: diffuse cognition awakens";
      default:
        return `mind: cognition awakens (variant ${label - MIND_AWAKENING_BASE})`;
    }
  }
  if (inBand(label, CLIMATE_BASE, CLIMATE_WIDTH)) {
    return climateBandText(label - CLIMATE_BASE);
  }
  if (inBand(label, LIP_BASE, LIP_WIDTH)) {
    return `geology: large-igneous-province emplacement (variant ${label - LIP_BASE})`;
  }
  if (inBand(label, TECTONIC_BASE, TECTONIC_WIDTH)) {
    return tectonicBandText(label - TECTONIC_BASE);
  }
  if (inBand(label, STAR_PACEMAKER_BASE, STAR_PACEMAKER_WIDTH)) {
    return `stellar pacemaker (${hex(label)})`;
  }

  // Verbatim fallback: an unrecognized id still prints, with the raw id surfaced.
  return `unrecognized archetype (${hex(label)})`;
}

// ---- who/why/when payload (feed_schema_version >= 9) -------------------------------------------

/** `subject_civ` sentinel: a planet-scale beat with no single civ subject. Mirrors NO_SUBJECT_CIV. */
export const NO_SUBJECT_CIV = 65535;

// CAUSE_* secondary classifiers, mirroring crates/world/src/event.rs.
const CAUSE_RESOURCE_EXHAUSTION = 1;
const CAUSE_COHESION_FRACTURE = 2;
const CAUSE_COMPOUNDING_PRESSURE = 3;
const CAUSE_RESOURCE_DEFICIT = 4;
// Named collapse reasons (D-136), codes 8..=13.
const CAUSE_FOOD_CRISIS = 8;
const CAUSE_KNOWLEDGE_PLATEAU = 9;
const CAUSE_CULTURAL_LOCK = 10;
const CAUSE_TERRITORY_TOO_SMALL = 11;
const CAUSE_CIVIL_WAR = 12;
const CAUSE_DEPOPULATION = 13;

/** A prose "why" clause for a collapse beat's `cause` code, or "" when there is no useful refinement. */
function causeClause(cause: number): string {
  switch (cause) {
    case CAUSE_RESOURCE_EXHAUSTION:
      return ", its resources spent";
    case CAUSE_COHESION_FRACTURE:
      return " as its society fractured";
    case CAUSE_COMPOUNDING_PRESSURE:
      return " under mounting pressures";
    case CAUSE_RESOURCE_DEFICIT:
      return " after a long decline";
    case CAUSE_FOOD_CRISIS:
      return " in a long famine";
    case CAUSE_KNOWLEDGE_PLATEAU:
      return " as its learning stalled";
    case CAUSE_CULTURAL_LOCK:
      return ", frozen in its own customs";
    case CAUSE_TERRITORY_TOO_SMALL:
      return ", its lands too few to sustain it";
    case CAUSE_CIVIL_WAR:
      return ", torn apart by civil war";
    case CAUSE_DEPOPULATION:
      return " as its people dwindled away";
    default:
      return "";
  }
}

/** `true` for the named collapse reasons (codes 8..=13), which outrank the ranked-pressure clause. */
function isNamedReason(cause: number): boolean {
  return cause >= CAUSE_FOOD_CRISIS && cause <= CAUSE_DEPOPULATION;
}

// ---- Narrative chronicle (prose, named nations, significance tiers) ----------------------------

/** How much a beat matters to the world's story — drives ordering/emphasis in the Chronicle. */
export type BeatTier = "epochal" | "notable" | "routine";

export interface BeatNarration {
  /** A finished prose sentence, e.g. "Caelwick collapses as its society fractured." */
  text: string;
  tier: BeatTier;
  /** Consecutive beats sharing a mergeKey collapse into one counted line (tames routine churn). */
  mergeKey: string;
  /** Pure-noise beats (the per-tick stellar pacemaker) are dropped from the chronicle entirely. */
  drop?: boolean;
}

const MIND_NAMES = ["solitary", "hive-mind", "diffuse"];

interface BeatLike {
  archetype_label: number;
  subject_civ: number;
  tick: number;
  cause: number;
  object_civ?: number;
}

/**
 * A snapshot of the subject civ's CURRENT committed state, lifted from the latest keyframe so a
 * civ-scoped beat can carry concrete detail (its realized tool count, how sophisticated it has
 * grown, what is actually killing it). All fields optional so narration degrades gracefully when
 * no keyframe has arrived yet. NOTE: the kernel models technology as an emergent capability COUNT,
 * not a ladder of authored named tools ("combustion is not a menu entry") — so the most specific
 * "tech" detail that exists is the count + the complexity band, never a named invention.
 */
export interface CivContext {
  /** Realized capability count (popcount of the capability bitset). */
  toolCount?: number;
  /** Sophistication band of the civ's institutions/complexity. */
  complexity?: "none" | "nascent" | "developed" | "advanced";
  /** Dominant ranked collapse pressure tag (pressures[0]), e.g. "social_fracture". */
  dominantPressure?: string;
}

/** A prose epithet for a civ's complexity band, e.g. "an advanced society". "" when unknown/none. */
function societyPhrase(band?: string): string {
  switch (band) {
    case "nascent":
      return "a fledgling society";
    case "developed":
      return "a developed society";
    case "advanced":
      return "an advanced society";
    default:
      return "";
  }
}

/** A prose "why" clause for a collapse's ranked dominant pressure, richer than the bare cause code. */
function pressureClause(tag?: string): string {
  switch (tag) {
    case "environmental":
      return " as its lands turned against it";
    case "resource_depletion":
      return ", its resources spent";
    case "social_fracture":
      return " as its society fractured";
    case "external":
      return ", overrun by its rivals";
    case "disease":
      return " as plague swept through its people";
    default:
      return "";
  }
}

/**
 * Turn a raw beat into a NARRATIVE chronicle line: a prose sentence that names the nation (via
 * `nationName`, the same names the map uses), reads like a history book, is ranked by significance,
 * and folds the routine churn (technology / development / trade) per-civ so milestones stand out.
 *
 * `civ` is the subject civ's latest keyframe snapshot (optional); when present it lets tech and
 * development beats report concrete progress — the realized tool count and the complexity band.
 */
export function narrateBeat(
  beat: BeatLike,
  ctx?: CivContext,
  lineageId: LineageId = "terran",
): BeatNarration {
  const label = beat.archetype_label;
  const civ = beat.subject_civ;
  const who = civ !== NO_SUBJECT_CIV ? nationName(civ) : "";
  const society = societyPhrase(ctx?.complexity);
  const other = beat.object_civ ?? NO_SUBJECT_CIV;
  const them = other !== NO_SUBJECT_CIV ? nationName(other) : "a rival";
  // Pair identity for merge keys, so two concurrent wars never fold into one line.
  const pair = `${Math.min(civ, other)}-${Math.max(civ, other)}`;

  switch (label) {
    // --- civilization milestones (named nation) ---
    case CIV_COLLAPSE: {
      // A named reason (codes 8..=13) is the most specific; otherwise prefer the ranked dominant
      // pressure (keyframe) over the bare cause code.
      const why = isNamedReason(beat.cause)
        ? causeClause(beat.cause)
        : pressureClause(ctx?.dominantPressure) || causeClause(beat.cause);
      return { text: `${who} collapses${why}.`, tier: "epochal", mergeKey: `collapse:${civ}` };
    }
    case CIV_SUCCESSION:
      return { text: `${who} rises anew from the ashes of collapse.`, tier: "notable", mergeKey: `succ:${civ}` };
    case CIV_DYNASTY:
      return { text: `A new dynasty rises in ${who}, where one had fallen.`, tier: "notable", mergeKey: `dyn:${civ}` };
    case CIV_WAR:
      // bucket by ~era so a long conflict folds into one line, but later wars are fresh entries
      return { text: `${who} marches to war.`, tier: "notable", mergeKey: `war:${civ}:${Math.floor(beat.tick / 16)}` };
    case CIV_PROMOTION:
      return { text: `A figure of renown rises to lead ${who}.`, tier: "notable", mergeKey: `fig:${civ}:${Math.floor(beat.tick / 16)}` };
    case CIV_RELATIONS_WARM:
      return { text: `${who} forges peace with a neighbour.`, tier: "notable", mergeKey: `warm:${civ}` };
    case CIV_RELATIONS_COOL:
      return { text: `${who} turns hostile toward a neighbour.`, tier: "notable", mergeKey: `cool:${civ}` };
    case CIV_WAR_DECLARED:
      return { text: `${who} declares war on ${them}.`, tier: "notable", mergeKey: `wardecl:${pair}:${beat.tick}` };
    case CIV_BATTLE:
      return { text: `${who} wins a battle against ${them}, taking ground.`, tier: "routine", mergeKey: `battle:${pair}:${civ}` };
    case CIV_PEACE:
      return { text: `${who} and ${them} make peace.`, tier: "notable", mergeKey: `peace:${pair}:${beat.tick}` };
    case CIV_BREAKAWAY:
      return { text: `${who} breaks away from ${them}.`, tier: "epochal", mergeKey: `break:${civ}` };
    case CIV_ALLIANCE_DISSOLVED:
      return { text: `The alliance between ${who} and ${them} dissolves.`, tier: "notable", mergeKey: `allyend:${pair}:${beat.tick}` };
    // --- per-civ progress (named nation + concrete detail when a keyframe snapshot is available) ---
    case CAPABILITY_RUNG:
      // The specific capability is NAMED from the per-civ keyframe bitset diff (see the store's
      // keyframe discovery pass + capabilityNames.ts), which knows WHICH bit was newly realized.
      // This opaque per-(cell,civ) rung beat carries no bit identity, so drop it to avoid a
      // duplicate, less-specific line.
      return { text: "", tier: "routine", mergeKey: `rung:${civ}`, drop: true };
    case CIV_DEVELOPMENT: {
      const subj = who || "Civilizations";
      const tail = society ? ` into ${society}` : " in power and sophistication";
      return { text: `${subj} grows${tail}.`, tier: "routine", mergeKey: `dev:${civ}` };
    }
    case CIV_KNOWLEDGE_TRADE: {
      const subj = who || "Peoples";
      return { text: `${subj} trades knowledge along the routes between neighbours.`, tier: "routine", mergeKey: `trade:${civ}` };
    }
    // --- planet-scale milestones ---
    case ABIOGENESIS:
      return { text: `Life stirs for the first time in the young seas.`, tier: "epochal", mergeKey: `abio` };
    case OXYGENATION:
      return { text: `The Great Oxidation — oxygen floods the air.`, tier: "epochal", mergeKey: `oxy` };
    case BELIEF_WORLDVIEW:
      return { text: `A new worldview takes hold among the peoples.`, tier: "notable", mergeKey: `belief:${Math.floor(beat.tick / 16)}` };
    case KNOWLEDGE_MYTHOLOGIZE:
      return { text: `Lost knowledge fades into myth and legend.`, tier: "routine", mergeKey: `myth` };
    case KNOWLEDGE_CONFIRMED:
      return { text: `A hypothesis is confirmed by patient inquiry.`, tier: "routine", mergeKey: `confirm` };
    case KNOWLEDGE_OVERTURNED:
      return { text: `A long-held belief is overturned.`, tier: "routine", mergeKey: `overturn` };
    default:
      break;
  }

  // --- banded beats ---
  if (inBand(label, WORLD_ERA_BASE, WORLD_ERA_WIDTH)) {
    const e = label - WORLD_ERA_BASE;
    const eraName = lineage(lineageId).eraNames[e] || "a new age";
    return { text: `The world enters ${eraName}.`, tier: "epochal", mergeKey: `era:${e}` };
  }
  if (inBand(label, MIND_AWAKENING_BASE, MIND_AWAKENING_WIDTH)) {
    const m = label - MIND_AWAKENING_BASE;
    return { text: `Minds awaken — ${MIND_NAMES[m] ?? "alien"} cognition stirs across the world.`, tier: "epochal", mergeKey: `mind:${m}` };
  }
  if (inBand(label, CLIMATE_BASE, CLIMATE_WIDTH)) {
    const d = label - CLIMATE_BASE;
    const dramatic = d === 1 || d === 2;
    const where =
      d === 1 ? "a runaway greenhouse" : d === 2 ? "a frozen snowball" : d === 3 ? "a tide-locked world" : "a temperate balance";
    return { text: `The climate tips toward ${where}.`, tier: dramatic ? "epochal" : "notable", mergeKey: `clim:${d}` };
  }
  if (inBand(label, LIP_BASE, LIP_WIDTH)) {
    return { text: `A vast volcanic province erupts, reshaping the land.`, tier: "notable", mergeKey: `lip:${Math.floor(beat.tick / 16)}` };
  }
  if (inBand(label, TECTONIC_BASE, TECTONIC_WIDTH)) {
    return { text: `The crust reorganizes as the plates shift.`, tier: "routine", mergeKey: `tect` };
  }
  if (inBand(label, STAR_PACEMAKER_BASE, STAR_PACEMAKER_WIDTH)) {
    return { text: "", tier: "routine", mergeKey: "star", drop: true }; // per-tick stellar pacemaker is noise
  }
  return { text: beatLabel(label), tier: "routine", mergeKey: `lbl:${label}` };
}
