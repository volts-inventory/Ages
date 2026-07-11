// The "Cast of Lineages" species catalog (roadmap #11). A per-cell descriptor-bundle CLUSTERING —
// NOT a global phylogeny (honest scope): dedup each cell's focal-lineage organism descriptors
// (body_plan, body_size, metabolic_tempo, sense-modality set, mind_type) into distinct species TYPES,
// count how many cells each occupies, and tie each type to the tech road its senses would drive.
//
// The sense→road mapping mirrors the kernel's own sense basis (senses_minds.rs BIT_* indices) and the
// lineage vocabulary (lineages.ts): a specialized sense names the road it drives; vision/touch fall to
// the familiar terran default. This is the same claim the roadmap makes — "sense modalities ARE the
// road-determining input" — surfaced as a display-only view (the record/classifier are untouched).

import type { LineageId } from "./lineages";
import type { CellBiosphereRenderLine } from "./types";

/** The frozen sense-modality bit basis (mirrors crates/engines/src/senses_minds.rs BIT_*). */
export const SENSE_NAMES = ["vision", "mechano", "chemo", "thermo", "electro", "touch"] as const;

/** Which lineage road each sense modality drives (senses_minds.rs BIT_* → lineages.ts). Vision and
 *  touch have no dedicated road, so they read as the terran default. */
const SENSE_ROAD: readonly (LineageId | null)[] = [
  "terran", // 0 vision  — the familiar fire/metal road
  "resonant", // 1 mechano — sound, lattice, standing waves
  "chemotroph", // 2 chemo   — reagent & catalysis
  "ember", // 3 thermo  — gradients, heat flow
  "bioelectric", // 4 electro — fields, discharge
  null, // 5 touch   — no dedicated road (→ terran default)
];

/** Decode a 16-bit sense-modality bitset into the realized sense names, low bit first. */
export function decodeSenses(bits: number): string[] {
  const out: string[] = [];
  for (let b = 0; b < SENSE_NAMES.length; b++) {
    if ((bits >> b) & 1) out.push(SENSE_NAMES[b]);
  }
  return out;
}

/** The tech road a sense-modality set would drive. A SPECIALIZED sense (mechano/chemo/thermo/electro)
 *  names the road; when several are present the rarest-defined one wins by a fixed precedence
 *  (electro → chemo → mechano → thermo), since a distinctive sense shapes the road more than ubiquitous
 *  vision. An empty / vision-or-touch-only set reads as the terran default. Pure, total, display-only. */
export function sensesRoad(bits: number): LineageId {
  const precedence = [4, 2, 1, 3]; // electro, chemo, mechano, thermo
  for (const b of precedence) {
    if ((bits >> b) & 1) {
      const road = SENSE_ROAD[b];
      if (road) return road;
    }
  }
  return "terran";
}

/** One distinct species type: a descriptor bundle plus how much of the world it occupies. */
export interface SpeciesType {
  /** The clustering key `body_plan|body_size|tempo|senses|mind`. */
  key: string;
  bodyPlan: string;
  bodySize: string;
  metabolicTempo: string;
  /** The realized sense names (decoded from the bitset). */
  senses: string[];
  /** The raw sense-modality bitset (the exact clustering coordinate). */
  senseBits: number;
  mindType: string;
  /** How many cells this species type is the focal lineage of. */
  cells: number;
  /** The tech road this type's senses would drive. */
  road: LineageId;
}

/** Whether a cell carries a REALIZED macro-organism worth cataloguing (a body plan or any sense), vs a
 *  bare microbial / empty cell whose descriptors are all the genesis `none`/0 default. */
function hasOrganism(cell: CellBiosphereRenderLine): boolean {
  const plan = cell.body_plan ?? "none";
  const bits = cell.sense_modalities ?? 0;
  const mind = cell.mind_type ?? "none";
  return plan !== "none" || bits !== 0 || mind !== "none";
}

/**
 * Cluster the per-cell focal-lineage descriptors into distinct species types (roadmap #11). Returns the
 * types sorted by cell occupancy (descending), then by key for a stable tie-break. Cells without a
 * realized organism (all-default descriptors, or a pre-v11 record with no descriptor fields) are
 * skipped, so an empty result honestly means "no catalogued macro-life".
 */
export function speciesCatalog(biosphere: CellBiosphereRenderLine[]): SpeciesType[] {
  const byKey = new Map<string, SpeciesType>();
  for (const cell of biosphere) {
    if (!hasOrganism(cell)) continue;
    const bodyPlan = cell.body_plan ?? "none";
    const bodySize = cell.body_size ?? "none";
    const metabolicTempo = cell.metabolic_tempo ?? "none";
    const senseBits = cell.sense_modalities ?? 0;
    const mindType = cell.mind_type ?? "none";
    const key = `${bodyPlan}|${bodySize}|${metabolicTempo}|${senseBits}|${mindType}`;
    const existing = byKey.get(key);
    if (existing) {
      existing.cells += 1;
    } else {
      byKey.set(key, {
        key,
        bodyPlan,
        bodySize,
        metabolicTempo,
        senses: decodeSenses(senseBits),
        senseBits,
        mindType,
        cells: 1,
        road: sensesRoad(senseBits),
      });
    }
  }
  return [...byKey.values()].sort((a, b) => b.cells - a.cells || a.key.localeCompare(b.key));
}
