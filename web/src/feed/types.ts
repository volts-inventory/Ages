// TypeScript mirrors of the server's NDJSON feed DTOs (crates/edge/src/projection.rs) plus the
// server's own geometry/control envelopes (crates/server/src/feed.rs). These are the BYTE contract:
// field names and tag strings here must match the Rust `#[derive(Serialize)]` shapes exactly. The
// feed is byte-identical to a headless `ages run` of the same seed — the UI only draws it.
//
// Note on large integers: u64 fields (seed, the *_fp fingerprints) arrive as JSON numbers and may
// exceed JS's safe-integer range; they are display-only here, so the minor precision loss is benign.

// ---- The leading header line (record:"header") ------------------------------------------------

export interface HeaderLine {
  record: "header";
  header_schema_version: number;
  seed: number;
  n_cells: number;
  planet_radius: number;
  step_floor: number;
  n_steps: number;
  constants_profile: number;
  reduction_partition_count: number;
  engine_order_version: number;
  draw_schema_version: number;
  constants_content_fp: number;
  build_platform_fp: number;
  feed_schema_version: number;
}

// ---- Event lines (tag "type") -----------------------------------------------------------------

export type EventLine =
  | ({ type: "Keyframe" } & KeyframeLine)
  | {
      type: "Beat";
      archetype_label: number;
      // who/why/when payload (feed_schema_version >= 9). subject_civ === NO_SUBJECT_CIV (65535)
      // for a planet-scale beat; cause is a CAUSE_* code (0 = none).
      subject_civ: number;
      tick: number;
      cause: number;
      // The second civ of a pair beat (war / battle / peace / breakaway parent / alliance), or
      // NO_SUBJECT_CIV (65535) — feed_schema_version >= 12. Optional so older records typecheck.
      object_civ?: number;
    }
  | { type: "PromotionDeferred"; civ: number }
  | { type: "Diagnostic"; code: number }
  | { type: "RunEnd" }
  | { type: "RunAborted"; cause: string };

export interface KeyframeLine {
  macro_tick: number;
  epoch: EpochTag;
  render_state: RenderStateLine;
}

export type EpochTag =
  | "sterile_quiescent"
  | "biospheric_quiescent"
  | "biospheric_active"
  | "civilizational"
  | "catastrophe_active";

// ---- The committed render-state tree ----------------------------------------------------------

export interface RenderStateLine {
  global: GlobalRenderLine;
  map: PerCellMapRenderLine;
  biosphere: CellBiosphereRenderLine[];
  civs: CivRenderLine[];
  standing_relations: number[]; // len == n_civ*n_civ, row-major a*n_civ + b
  knowledge: KnowledgeSummaryRenderLine[];
  figures: FigureLine[];
}

export interface GlobalRenderLine {
  activity: number;
  catastrophe_open: boolean;
  tectonic_mode: "mobile" | "stagnant" | "episodic";
  climate_mode: "temperate" | "runaway" | "snowball" | "tide_locked";
  dynamo_state: "off" | "on";
  n_civ: number;
  n_cells: number;
  atmosphere: AtmosphereRenderLine;
  hydrosphere: number; // world liquid surface-water budget (oceans render from it)
  world_era: "lifeless" | "microbial" | "complex" | "cognitive" | "civilized" | "industrial";
  planet_card: PlanetCardLine;
}

export interface AtmosphereRenderLine {
  atmospheric_volatile: number;
  free_oxygen: number;
  atmospheric_co2: number;
  mean_pressure: number;
}

export interface PlanetCardLine {
  modeled: boolean;
  moon_count: number;
  axial_obliquity_deg: number;
  day_length: number;
  orbital_period: number;
}

export interface PerCellMapRenderLine {
  surface_temp: number[];
  albedo: number[];
  pressure: number[];
  sea_level: number[];
  continental_area: number[];
  orography: number[]; // per-cell surface elevation / mountain ranges (feed_schema_version >= 10)
  radiation_dose: number[];
  mineral_stocks: number[];
  nutrient: number[];
  gpp: number[];
  population: number[];
  carrying_capacity: number[];
  influence_peak: number[]; // u8 per cell
  influence_owner: number[]; // i32 per cell: dominant civ index, -1 if unclaimed
  mortality: number[];
  nomads?: number[]; // per-cell nomad standing, 0 where none (feed_schema_version >= 12)
}

export interface CellBiosphereRenderLine {
  slots: LineageRenderLine[];
  focal_lineage: number;
  producer_biomass: number;
  heterotroph_biomass: number;
  // Focal-lineage organism descriptors (feed_schema_version >= 11). Gated qualitative tags + a 16-bit
  // sense-modality bitset — anti-omniscience. Optional so pre-v11 records still typecheck.
  body_plan?: string; // none | radial | bilateral | modular
  body_size?: string; // none | micro | small | medium | large
  metabolic_tempo?: string; // none | slow | moderate | fast
  sense_modalities?: number; // 16-bit realized-modality bitset
  mind_type?: string; // none | solitary | hive | diffuse
  manipulator?: string; // none | limited | capable | dexterous
}

export interface LineageRenderLine {
  slot: number; // original committed slot index (sparse)
  trophic: number;
  population: number;
  biomass: number;
  traits: number[];
}

export interface CivRenderLine {
  state: CivStateLine;
  collapse: CollapseScalarLine;
  belief: BeliefDescriptorLine;
  dogmatism_accumulator: number;
  capability: number[]; // bitset words (u64) — popcount == tool_count
  claimed_cell_count: number;
  tool_count: number;
  population: number;
  // Civ detail (feed_schema_version >= 12).
  cohesion?: number; // continuous cohesion in [0, 1]; state.cohesion is its band
  parent?: number | null; // the civ this one broke away from
  at_war_with?: number[]; // civs currently at war with this one, ascending
}

export type CivBandTag = "none" | "nascent" | "developed" | "advanced";
export type CivPhaseTag = "dormant" | "rising" | "mature" | "collapsing" | "succeeded";

export interface CivStateLine {
  institutions: CivBandTag;
  cohesion: CivBandTag;
  complexity: CivBandTag;
  influence_level: number;
  phase: CivPhaseTag;
  surplus_reserve: "exhausted" | "deficit" | "stable" | "surplus";
  life_expectancy: "low" | "medium" | "high";
  founding_tick: number; // u32::MAX (4294967295) == unfounded
}

export interface CollapseScalarLine {
  severity: "none" | "mild" | "moderate" | "severe";
  survivor_fraction: "none" | "few" | "some" | "most";
  final_population: "none" | "negligible" | "low" | "moderate" | "high";
  pressures: string[]; // ranked; pressures[0] is dominant
}

export interface BeliefDescriptorLine {
  worldview: number[]; // u8 component levels over the versioned basis
  dogmatism: "none" | "low" | "moderate" | "high";
  cultural_distance: "none" | "low" | "moderate" | "high";
  religion: number; // 0 == secular/none
}

export interface KnowledgeSummaryRenderLine {
  confirmed: number;
  overturned: number;
  proposed: number;
  mythologized: number;
  corrupted: number;
  unease: number;
  entrenchment: number;
  depends_on_edges: number;
  refines_edges: number;
  contradicts_edges: number;
  derived_channels: number;
  max_depth: number;
  derived_node_count: number;
  top_nodes: KnowledgeNodeIdentityLine[];
}

export interface KnowledgeNodeIdentityLine {
  band: number; // 0 Unknown .. 4 Strong
  sign: number; // 0 Unknown, 1 Positive, 2 Negative
  confirmation: number; // 0 Proposed, 1 Confirmed, 2 Overturned
}

export type FigureLine =
  | {
      kind: "Live";
      civ: number;
      content_key: number;
      promoted_at: number;
      role: "none" | "founder" | "ruler" | "sage" | "prophet" | "rebel";
      prominence: "none" | "local" | "regional" | "epochal";
    }
  | { kind: "Retired"; record_ref: number };

// ---- Server envelopes (tag "kind") ------------------------------------------------------------

export type Envelope =
  | { kind: "geometry"; n_cells: number; lat: number[]; lon: number[] }
  | { kind: "stream_end" };

export interface Geometry {
  n_cells: number;
  lat: number[];
  lon: number[];
}

// ---- A discriminator over everything that can arrive on the socket ----------------------------

export type FeedMessage = HeaderLine | EventLine | Envelope;

/** The sentinel founding_tick value meaning "not yet founded". */
export const UNFOUNDED_TICK = 4294967295;
