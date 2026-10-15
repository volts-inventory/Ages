//! The ONE shared projection: committed [`Header`] / [`Event`] values → edge-local serializable
//! DTOs, serialized as a single NDJSON line by `serde_json` (ARCHITECTURE §3.9, AC-P0-07, NF-6).
//!
//! # Why edge-local DTOs (the serde boundary)
//!
//! `ages-world` owns the FROZEN `Header` / `Event` types and is a determinism-critical kernel
//! dependency; it must NOT gain a `serde` dependency (that would push serde into the kernel surface).
//! So the serializable shapes live HERE as `#[derive(serde::Serialize)]` DTOs, and a single
//! projection function maps each frozen value to its DTO. The live feed and the on-disk record use
//! the SAME projection fn → there is no dual-write / no divergent serialization path (the
//! "one shared projection" the architecture mandates).
//!
//! # Determinism of the byte stream (AC-P0-01 / AC-P0-07)
//!
//! Each DTO is a plain `#[derive(Serialize)]` STRUCT (or a tag-string-projected enum), so
//! `serde_json` emits fields in *declaration order* — a stable, source-pinned key order. We
//! deliberately use NO `serde_json::Map` / `HashMap` / `BTreeMap` anywhere (those reorder keys by
//! hash and would break byte-stability); every DTO below — `RenderStateLine` and the whole
//! `RenderState` sub-tree it mirrors — is a flat declaration-ordered struct or a `Vec`/slice of one.
//!
//! The event stream now DOES carry `f64`: a `Keyframe`'s committed `RenderState` payload surfaces the
//! per-cell map / biosphere / atmosphere quantities as `f64` copies (this is `feed_schema_version=2`,
//! grown in P4-FEED-SCHEMA — the earlier "no floats in the P0 event stream" claim is no longer true).
//! `serde_json` formats every `f64` via `ryu` (shortest round-trip), which is a deterministic PURE
//! FUNCTION of the bit pattern — the SAME bits always print the SAME digits within a build, so
//! serializing the same `RenderState` twice is byte-identical INCLUDING the float fields. This is
//! exactly the per-build/platform determinism contract (NF-1); the header floats (`planet_radius`,
//! `step_floor`) ride the same `ryu` path.
//!
//! # Feed schema versioning (NF-6)
//!
//! The JSON shape below IS the normative feed format; it is versioned by the header's
//! `feed_schema_version` (carried on the header line as `feed_schema_version`). Any change to a DTO's
//! field set / layout is a `feed_schema_version` bump (a re-render gate move, NOT a reproduce gate
//! move — NF-6). The variant tag strings below are part of that frozen-per-version contract.

use ages_world::{
    AbortCause, BeatKind, BeliefIntensity, BodyPlan, BodySizeClass, CivBand, CivPhase, ClimateMode,
    CollapseSeverity, CommittedEpochClass, Diagnostic, DynamoState, Event, FigureProminence,
    FigureRole, FigureSlot, FinalPopulation, Header, Keyframe, LifeExpectancyBand, LineageRender,
    MetabolicTempo, MindType, PressureKind, RenderState, SurplusReserveBand, SurvivorFraction,
    TectonicMode, WorldEra,
};

/// The serializable projection of a run [`Header`] — the LEADING NDJSON line (ARCHITECTURE §3.9).
///
/// A flat struct so `serde_json` emits keys in declaration order (byte-stable). The `record` tag
/// discriminates the header line from event lines for a streaming reader. All four identity axes are
/// projected verbatim so a stored record is self-describing for both gate keys (reproduce + render).
#[derive(serde::Serialize)]
pub struct HeaderLine {
    /// Line discriminator: always `"header"` (lets a reader tell the leading line from events).
    pub record: &'static str,
    /// `Header::header_schema_version` — versions the header line layout itself.
    pub header_schema_version: u16,
    /// The single run seed (the addressing primitive for the coordinate RNG).
    pub seed: u64,
    /// Grid cell count `N_cells`.
    pub n_cells: u32,
    /// Planet radius (length units).
    pub planet_radius: f64,
    /// The macro step-floor `Δt` pinned for this run.
    pub step_floor: f64,
    /// The macro-step COUNT (run length) pinned for this run (M75-TICK-BUDGET — header-encoded so a
    /// record reproduces bit-for-bit at ANY length). A run-length INPUT like `n_cells`: it perturbs
    /// only the loop count, NOT any identity axis (NOT in `reproduce_key` / `constants_content_fp`), so
    /// emitting it does NOT move any fingerprint; the `reproduce` path reads it back to re-run at the
    /// recorded length (a default-192 run is byte-identical modulo this field; old records lacking it
    /// fall back to 192 on read).
    pub n_steps: u64,
    /// The constants PROFILE selector tag (M75-RECALIBRATE, D-103 — `0` = default `provisional()`, `1` =
    /// `civ_rich()`/`--civ-rich`). A header-encoded SELECTOR so `reproduce` reconstructs the SAME table.
    /// A run INPUT like `n_steps`: NOT a reproduce identity axis (the table values it selects are already
    /// fingerprinted by `constants_content_fp`), so emitting it moves no gate key; old records lacking it
    /// read back as the default profile (byte-identical for any default-profile record).
    pub constants_profile: u16,
    /// FIXED header-recorded parallel-reduction partition count (NOT detected CPU count — AC-P0-05).
    pub reduction_partition_count: u32,
    /// The fixed engine + nesting order version tag (run-determining).
    pub engine_order_version: u16,
    /// Identity axis 1 (reproduce): RNG draw-schema version.
    pub draw_schema_version: u16,
    /// Identity axis 2 (reproduce): constants-content fingerprint.
    pub constants_content_fp: u64,
    /// Identity axis 3 (reproduce): build/platform fingerprint.
    pub build_platform_fp: u64,
    /// Identity axis 4 (re-render ONLY): event-field / keyframe-layout version (NF-6).
    pub feed_schema_version: u16,
}

/// Project a frozen [`Header`] onto its serializable [`HeaderLine`] DTO (the single projection).
///
/// Total / pure / no-panic (NF-7): a plain field copy. This is the ONLY place the header shape is
/// defined for the feed; both sinks (live + on-disk) serialize this same DTO.
#[must_use]
pub fn project_header(h: &Header) -> HeaderLine {
    HeaderLine {
        record: "header",
        header_schema_version: h.header_schema_version,
        seed: h.seed,
        n_cells: h.grid.n_cells,
        planet_radius: h.grid.planet_radius,
        step_floor: h.schedule.step_floor,
        n_steps: h.schedule.n_steps,
        constants_profile: h.constants_profile.as_tag(),
        reduction_partition_count: h.reduction_partition_count,
        engine_order_version: h.engine_order.order_version,
        draw_schema_version: h.draw_schema_version,
        constants_content_fp: h.constants_content_fp,
        build_platform_fp: h.build_platform_fp,
        feed_schema_version: h.feed_schema_version,
    }
}

/// The serializable projection of an [`Event`] — ONE per NDJSON line, in emit order (sparse, NF-4).
///
/// An internally-tagged enum: `serde_json` emits a `"type"` discriminator field plus the variant's
/// payload fields, in declaration order (byte-stable). The tag strings are part of the
/// feed-schema-versioned contract. The `Keyframe` variant carries `f64` (its committed
/// [`RenderStateLine`] payload); every `f64` rides the deterministic `ryu` path, so byte-stability
/// still holds (NF-1). The other variants are integer / enum-tag only.
///
/// `large_enum_variant`: the `Keyframe` variant is INTENTIONALLY large — it carries the complete
/// [`RenderStateLine`] snapshot (the grown `feed_schema_version=2` payload). Boxing would change the
/// shape and there is no benefit (keyframes are sparse — NF-4), so a scoped allow is correct.
#[allow(clippy::large_enum_variant)]
#[derive(serde::Serialize)]
#[serde(tag = "type")]
pub enum EventLine {
    /// A committed keyframe (re-render anchor) — committed epoch class + committed render-state.
    Keyframe {
        /// The macro-tick this keyframe committed at.
        macro_tick: u64,
        /// The committed epoch class (a stable tag string — see [`epoch_tag`]).
        epoch: &'static str,
        /// Committed render-state payload (`feed_schema_version=2` — the full [`RenderStateLine`]
        /// mirror).
        render_state: RenderStateLine,
    },
    /// A typed beat carrying the core-emitted archetype label (printed verbatim by the renderer)
    /// plus its who/why/when payload (P3-CIV-32 — `feed_schema_version` bumped).
    Beat {
        /// The core-emitted development-character / archetype label (carried VERBATIM).
        archetype_label: u16,
        /// WHO: the subject civ index, or `u16::MAX` (`NO_SUBJECT_CIV`) for a planet-scale beat.
        subject_civ: u16,
        /// WHEN: the committed macro-tick at emit.
        tick: u64,
        /// WHY: a secondary `CAUSE_*` classifier (0 = none).
        cause: u16,
        /// The second civ of a pair beat (war, battle, peace, breakaway parent, alliance), or
        /// `u16::MAX` (`NO_OBJECT_CIV`) — `feed_schema_version >= 12`.
        object_civ: u16,
    },
    /// A promotion was blocked and DEFERRED (recorded, never silent).
    PromotionDeferred {
        /// The civilization whose promotion was deferred.
        civ: u16,
    },
    /// A structured diagnostic the edge consumes (no in-kernel logging).
    Diagnostic {
        /// The structured diagnostic code.
        code: u16,
    },
    /// A clean end of run.
    RunEnd,
    /// An aborted run — the terminal line; carries the cause (see [`abort_cause_tag`]).
    RunAborted {
        /// The abort cause tag string.
        cause: &'static str,
    },
}

/// The serializable projection of the committed render-state payload (`feed_schema_version=2`).
///
/// A flat, declaration-ordered DTO TREE mirroring `ages_world::RenderState` and every sub-struct +
/// embedded kernel type. Each field is a plain `#[derive(Serialize)]` struct, a `Vec`/slice of one,
/// an integer/`f64` scalar, or a small enum-tag `&'static str` — there is NO `serde_json::Map` /
/// `HashMap` anywhere, so `serde_json` emits keys in declaration order (byte-stable, NF-6) and every
/// `f64` rides the deterministic `ryu` path (NF-1). This is the SINGLE projection target — the live
/// feed and the on-disk record serialize this same DTO (no dual-write).
#[derive(serde::Serialize)]
pub struct RenderStateLine {
    /// The once-per-keyframe global / aggregate facts. MIRRORS `RenderState::global`.
    pub global: GlobalRenderLine,
    /// The per-cell aggregate map fields (`SoA`, each `Vec` `len == n_cells`). MIRRORS
    /// `RenderState::map`.
    pub map: PerCellMapRenderLine,
    /// The per-cell biosphere composition (one fixed-`K` slot projection per cell). MIRRORS
    /// `RenderState::biosphere`.
    pub biosphere: Vec<CellBiosphereRenderLine>,
    /// The per-civilization group-level scalars (`Vec` bounded by `CIV_CEILING`). MIRRORS
    /// `RenderState::civs`.
    pub civs: Vec<CivRenderLine>,
    /// The directional standing-relations matrix (`len == n_civ * n_civ`, `a * n_civ + b`). MIRRORS
    /// `RenderState::standing_relations`.
    pub standing_relations: Vec<u8>,
    /// The bounded per-`(cell, civ)` knowledge-graph render summaries. MIRRORS `RenderState::knowledge`.
    pub knowledge: Vec<KnowledgeSummaryRenderLine>,
    /// The bounded notable-figures cast — ONLY the FILLED (`Live`/`Retired`) slots of the
    /// `FixedCap<FigureSlot, FIGURE_CAP>`; `Empty` slots are omitted. MIRRORS `RenderState::figures`.
    pub figures: Vec<FigureLine>,
}

/// The once-per-keyframe global / aggregate render facts. MIRRORS `ages_world` `GlobalRender`.
#[derive(serde::Serialize)]
pub struct GlobalRenderLine {
    /// Committed dynamical-activity scalar in `[0, 1]`.
    pub activity: f64,
    /// Committed open-catastrophe flag.
    pub catastrophe_open: bool,
    /// Committed tectonic mode (stable tag string — see [`tectonic_mode_tag`]).
    pub tectonic_mode: &'static str,
    /// Committed climate mode (stable tag string — see [`climate_mode_tag`]).
    pub climate_mode: &'static str,
    /// Committed planetary dynamo state (stable tag string — see [`dynamo_state_tag`]).
    pub dynamo_state: &'static str,
    /// Committed civilization count.
    pub n_civ: u32,
    /// Committed cell count.
    pub n_cells: u32,
    /// The aggregate atmospheric composition.
    pub atmosphere: AtmosphereRenderLine,
    /// The world's hydrosphere (liquid surface-water budget; oceans render from it).
    pub hydrosphere: f64,
    /// The world's developmental ERA — its peak stage on the civs-over-ages arc (stable tag string —
    /// see [`world_era_tag`]).
    pub world_era: &'static str,
    /// The planet-card framing placeholders (NOT-MODELED scalars).
    pub planet_card: PlanetCardLine,
}

/// The aggregate atmospheric composition. MIRRORS `ages_world` `AtmosphereRender`.
#[derive(serde::Serialize)]
pub struct AtmosphereRenderLine {
    /// Aggregate atmospheric volatile level.
    pub atmospheric_volatile: f64,
    /// The biogenic free-oxygen level.
    pub free_oxygen: f64,
    /// Aggregate atmospheric CO2 level.
    pub atmospheric_co2: f64,
    /// Mean committed surface pressure.
    pub mean_pressure: f64,
}

/// The once-per-run planet-card framing scalars. MIRRORS `ages_world` `PlanetCardScalars`
/// (DECISIONS D-056/D-062, `PLANET-CARD-SCALARS`, feed v3) — each is a deterministic projection of the
/// committed Star/Interior conserved-arm state (the renderer authors no kernel fact).
#[derive(serde::Serialize)]
pub struct PlanetCardLine {
    /// `true` ⇒ the planet-card scalars below are modeled; genesis `false` ⇒ the un-modeled default.
    pub modeled: bool,
    /// Modeled moon / companion count (from the committed companion angular-momentum arm).
    pub moon_count: u8,
    /// Modeled axial obliquity (tilt) in degrees, `[0, 90)` (from the spin-vs-orbital AM partition).
    pub axial_obliquity_deg: f64,
    /// Modeled rotation / day length (`> 0`; from the committed spin energy arm).
    pub day_length: f64,
    /// Modeled orbital period (`> 0`; from the committed orbital angular-momentum arm).
    pub orbital_period: f64,
}

/// The per-cell aggregate map fields (`SoA`, each `Vec` `len == n_cells`). MIRRORS `ages_world`
/// `PerCellMapRender` — a verbatim mirror of every per-cell render axis (read-only `f64`/`u8` copies).
#[derive(serde::Serialize)]
pub struct PerCellMapRenderLine {
    /// Per-cell surface temperature.
    pub surface_temp: Vec<f64>,
    /// Per-cell albedo.
    pub albedo: Vec<f64>,
    /// Per-cell atmospheric pressure.
    pub pressure: Vec<f64>,
    /// Per-cell sea level.
    pub sea_level: Vec<f64>,
    /// Per-cell continental area.
    pub continental_area: Vec<f64>,
    /// Per-cell orography (surface elevation; mountain ranges) — `feed_schema_version >= 10`.
    pub orography: Vec<f64>,
    /// Per-cell two-component radiation dose.
    pub radiation_dose: Vec<f64>,
    /// Per-cell surface mineral / resource-reservoir stocks.
    pub mineral_stocks: Vec<f64>,
    /// Per-cell available nutrient / resource-reservoir balance.
    pub nutrient: Vec<f64>,
    /// Per-cell gross-primary-productivity driver.
    pub gpp: Vec<f64>,
    /// Per-cell standing population.
    pub population: Vec<f64>,
    /// Per-cell carrying-capacity proxy.
    pub carrying_capacity: Vec<f64>,
    /// Per-cell civilization influence peak.
    pub influence_peak: Vec<u8>,
    /// Per-cell dominant civilization index (argmax influence; `-1` where unclaimed).
    pub influence_owner: Vec<i32>,
    /// Per-cell mortality field.
    pub mortality: Vec<f64>,
    /// Per-cell nomad standing (`0.0` where none) — `feed_schema_version >= 12`.
    pub nomads: Vec<f64>,
}

/// The per-cell biosphere composition. MIRRORS `ages_world` `CellBiosphereRender`.
#[derive(serde::Serialize)]
pub struct CellBiosphereRenderLine {
    /// The cell's FILLED lineage slots ONLY (SPARSE — M75-SPARSE-BIOSPHERE). Empty
    /// (`LineageRender::EMPTY`) slots are NOT emitted, so this `Vec` may be shorter than the committed
    /// fixed-`K` array; each retained slot carries its original index in [`LineageRenderLine::slot`]
    /// so a reader can reconstruct the sparse census unambiguously.
    pub slots: Vec<LineageRenderLine>,
    /// The focal lineage slot index for this cell.
    pub focal_lineage: u32,
    /// The cell's aggregate producer biomass.
    pub producer_biomass: f64,
    /// The cell's aggregate heterotroph biomass.
    pub heterotroph_biomass: f64,
    // --- Focal-lineage ORGANISM DESCRIPTORS (roadmap #10, feed_schema_version >= 11). Gated
    //     qualitative tags + a 16-bit modality bitset — anti-omniscience (AC-P2-04); never a fitted
    //     quantity. Surface WHY a civ walks a tech road (its sense modalities ARE the input). ---
    /// The focal lineage's body plan: `none | radial | bilateral | modular`.
    pub body_plan: &'static str,
    /// The focal lineage's body-size class: `none | micro | small | medium | large`.
    pub body_size: &'static str,
    /// The focal lineage's metabolic tempo: `none | slow | moderate | fast`.
    pub metabolic_tempo: &'static str,
    /// The focal lineage's realized sense-modality bitset (16 bits over the versioned grammar basis).
    pub sense_modalities: u16,
    /// The focal lineage's group mind type: `none | solitary | hive | diffuse`.
    pub mind_type: &'static str,
    /// The cell's manipulator capability BANDED to a qualitative tag: `none | limited | capable | dexterous`.
    pub manipulator: &'static str,
}

/// One lineage-slot's group-level render projection. MIRRORS `ages_world` `LineageRender`.
#[derive(serde::Serialize)]
pub struct LineageRenderLine {
    /// The slot's ORIGINAL index in the committed fixed-`K` lineage array (M75-SPARSE-BIOSPHERE). The
    /// sparse `slots` `Vec` retains only filled slots, so this index disambiguates which committed slot
    /// a projection corresponds to (in particular, lets a reader match the cell's `focal_lineage`).
    pub slot: u32,
    /// The slot's trophic level.
    pub trophic: u8,
    /// The slot's standing population.
    pub population: f64,
    /// The slot's biomass proxy (≡ the population balance).
    pub biomass: f64,
    /// The aggregate trait distribution over the versioned trait basis (`N_BINS` wide).
    pub traits: Vec<f64>,
}

/// The per-civilization group-level scalars. MIRRORS `ages_world` `CivRender`.
#[derive(serde::Serialize)]
pub struct CivRenderLine {
    /// The civ's qualitative civilization-state descriptor.
    pub state: CivStateLine,
    /// The civ's collapse-scalar descriptor.
    pub collapse: CollapseScalarLine,
    /// The civ's worldview / dogmatism cultural state at its home cell.
    pub belief: BeliefDescriptorLine,
    /// The civ's committed dogmatism leaky-accumulator level at its home cell.
    pub dogmatism_accumulator: u8,
    /// The civ's realized capability set (a fixed-width `[u64; basis.div_ceil(64)]` bitset, projected
    /// as a `Vec<u64>` — serde cannot derive `Serialize` for an arbitrary-length array).
    pub capability: Vec<u64>,
    /// The civ's claimed-cell count.
    pub claimed_cell_count: u32,
    /// The civ's tool count (popcount of the capability union).
    pub tool_count: u32,
    /// The civ's **per-civ population** (D-062) — the sum of the committed `lineage_population()` over
    /// the civ's claimed cells (DERIVED in `project_civ`; an `f64` COPY, never a `Stock`).
    pub population: f64,
    /// The civ's continuous cohesion in `[0, 1]` (D-136) — `feed_schema_version >= 12`.
    pub cohesion: f64,
    /// The civ this one broke away from, or `null`.
    pub parent: Option<u16>,
    /// The civs this one is currently at war with, ascending.
    pub at_war_with: Vec<u16>,
}

/// The qualitative civilization-state descriptor. MIRRORS `ages_world` `CivState`.
#[derive(serde::Serialize)]
pub struct CivStateLine {
    /// Institutional-development band (stable tag string — see [`civ_band_tag`]).
    pub institutions: &'static str,
    /// Social-cohesion band (stable tag string).
    pub cohesion: &'static str,
    /// Complexity band (stable tag string).
    pub complexity: &'static str,
    /// Coarse influence level.
    pub influence_level: u8,
    /// Lifecycle phase (stable tag string — see [`civ_phase_tag`]).
    pub phase: &'static str,
    /// Surplus-reserve band (D-062; stable tag string — see [`surplus_reserve_band_tag`]).
    pub surplus_reserve: &'static str,
    /// Life-expectancy band (D-062; stable tag string — see [`life_expectancy_band_tag`]).
    pub life_expectancy: &'static str,
    /// Founding tick (D-062) — the committed macro-tick the civ was founded at; `u32::MAX`
    /// (`FOUNDING_TICK_UNFOUNDED`) for a not-yet-founded (Dormant) civ slot.
    pub founding_tick: u32,
}

/// The per-civ collapse-scalar descriptor. MIRRORS `ages_world` `CollapseScalar`.
#[derive(serde::Serialize)]
pub struct CollapseScalarLine {
    /// Collapse-severity band (stable tag string — see [`collapse_severity_tag`]).
    pub severity: &'static str,
    /// Survivor-fraction band (stable tag string — see [`survivor_fraction_tag`]).
    pub survivor_fraction: &'static str,
    /// Final-population band (stable tag string — see [`final_population_tag`]).
    pub final_population: &'static str,
    /// The ranked dominant-pressure vector (`pressures[0]` = the dominant pressure; stable tag
    /// strings — see [`pressure_kind_tag`]).
    pub pressures: Vec<&'static str>,
}

/// The belief worldview / dogmatism descriptor. MIRRORS `ages_world` `BeliefDescriptor`.
#[derive(serde::Serialize)]
pub struct BeliefDescriptorLine {
    /// Coarse qualitative worldview-component levels over the versioned basis (fixed width).
    pub worldview: Vec<u8>,
    /// The civ's qualitative dogmatism band (stable tag string — see [`belief_intensity_tag`]).
    pub dogmatism: &'static str,
    /// The civ's qualitative cultural-distance band (stable tag string).
    pub cultural_distance: &'static str,
    /// The civ's religion id (`0` = none / secular).
    pub religion: u16,
}

/// A bounded knowledge-graph render summary for one `(cell, civ)`. MIRRORS `ages_world`
/// `KnowledgeSummaryRender`.
#[derive(serde::Serialize)]
pub struct KnowledgeSummaryRenderLine {
    /// Count of confirmed live hypothesis nodes.
    pub confirmed: u32,
    /// Count of overturned live hypothesis nodes.
    pub overturned: u32,
    /// Count of proposed (un-confirmed) live hypothesis nodes.
    pub proposed: u32,
    /// The mythologized myth-distortion rank (`0..=3`).
    pub mythologized: u32,
    /// The corrupted rank (`0..=3`).
    pub corrupted: u32,
    /// The cross-age unease band (`0..=3`).
    pub unease: u32,
    /// A coarse entrenchment rank in `0..=3`.
    pub entrenchment: u8,
    /// Count of live `DependsOn` dependency edges (PROJ-KNOWLEDGE-GRAPH topology, feed v5).
    pub depends_on_edges: u32,
    /// Count of live `Refines` edges.
    pub refines_edges: u32,
    /// Count of live `Contradicts` edges.
    pub contradicts_edges: u32,
    /// Count of live derived channels published by confirmed nodes.
    pub derived_channels: u32,
    /// The maximum dependency depth (longest `DependsOn` chain) over all live nodes.
    pub max_depth: u32,
    /// Count of confirmed live nodes that are derived (dependency depth `>= 1`).
    pub derived_node_count: u32,
    /// A FIXED-WIDTH sample of the per-node `(band, sign, confirmation)` identity for the first live
    /// nodes in canonical slot order. MIRRORS `ages_world` `KnowledgeSummaryRender::top_nodes`.
    pub top_nodes: Vec<KnowledgeNodeIdentityLine>,
}

/// A bounded per-node identity descriptor (PROJ-KNOWLEDGE-GRAPH, feed v5) — the gate-fitted qualitative
/// band + sign + confirmation rank for one hypothesis node. MIRRORS `ages_world`
/// `KnowledgeNodeIdentity`. Only OCCUPIED sample slots are emitted (empty trailing slots are dropped,
/// like the figures cast), so the line carries the live-node window without padding.
#[derive(serde::Serialize)]
pub struct KnowledgeNodeIdentityLine {
    /// The gate-fitted qualitative-strength band rank (`0` Unknown … `4` Strong).
    pub band: u8,
    /// The gate-fitted qualitative-sign rank (`0` Unknown, `1` Positive, `2` Negative).
    pub sign: u8,
    /// The confirmation-lifecycle rank (`0` Proposed, `1` Confirmed, `2` Overturned).
    pub confirmation: u8,
}

/// A FILLED notable-figures cast slot. MIRRORS the occupied variants of `ages_world` `FigureSlot`
/// (the `Empty` slots are omitted from the projected `Vec`). An internally-tagged enum: `serde_json`
/// emits a `"kind"` discriminator field plus the variant payload (declaration order, byte-stable).
#[derive(serde::Serialize)]
#[serde(tag = "kind")]
pub enum FigureLine {
    /// A currently-live notable figure (MIRRORS `FigureSlot::Live(FigureState)`).
    Live {
        /// Owning civilization index.
        civ: u16,
        /// Content-key placeholder (the figure's identity in the record's content order).
        content_key: u32,
        /// The macro-tick the figure was promoted at.
        promoted_at: u64,
        /// The figure's qualitative cultural role (stable tag string — see [`figure_role_tag`]).
        role: &'static str,
        /// The figure's qualitative prominence band (stable tag string — see [`figure_prominence_tag`]).
        prominence: &'static str,
    },
    /// A retired figure, referenced into the record by a small-integer record ref (MIRRORS
    /// `FigureSlot::Retired(RecordRef)`).
    Retired {
        /// The small-integer record reference (never a pointer).
        record_ref: u32,
    },
}

/// Project a frozen [`Event`] onto its serializable [`EventLine`] DTO (the single projection).
///
/// Total / pure / no-panic (NF-7). The SAME fn feeds both the live feed and the on-disk record (no
/// dual-write). Enum tags and field order here ARE the normative, feed-versioned JSON shape.
#[must_use]
pub fn project_event(e: &Event) -> EventLine {
    match e {
        Event::Keyframe(Keyframe {
            macro_tick,
            epoch,
            render_state,
        }) => EventLine::Keyframe {
            macro_tick: *macro_tick,
            epoch: epoch_tag(*epoch),
            render_state: project_render_state(render_state),
        },
        Event::Beat(BeatKind {
            archetype_label,
            subject_civ,
            tick,
            cause,
            object_civ,
        }) => EventLine::Beat {
            archetype_label: *archetype_label,
            subject_civ: *subject_civ,
            tick: *tick,
            cause: *cause,
            object_civ: *object_civ,
        },
        Event::PromotionDeferred { civ } => EventLine::PromotionDeferred { civ: *civ },
        Event::Diagnostic(Diagnostic { code }) => EventLine::Diagnostic { code: *code },
        Event::RunEnd => EventLine::RunEnd,
        Event::RunAborted(cause) => EventLine::RunAborted {
            cause: abort_cause_tag(*cause),
        },
    }
}

/// Project the committed render-state payload onto the full [`RenderStateLine`] DTO tree (the SINGLE
/// projection — the same fn feeds the live feed and the on-disk record). Total / pure / no-panic
/// (NF-7): every step is a field copy, an enum→tag `match`, or a bounded iteration. The output is a
/// flat declaration-ordered DTO tree (NO `serde_json::Map`/`HashMap`), so serialization is
/// byte-stable (NF-6) and float-deterministic via `ryu` (NF-1).
///
/// `too_many_lines`: this is ONE flat DTO-tree construction (the single shared projection — splitting
/// it across crate-private helpers would require NAMING the non-re-exported `ages_world` render
/// sub-struct element types, which is impossible from the edge; the per-element closures keep the
/// projection in one place and let the element types infer). A scoped allow is correct.
#[allow(clippy::too_many_lines)]
#[must_use]
fn project_render_state(rs: &RenderState) -> RenderStateLine {
    let global = GlobalRenderLine {
        activity: rs.global.activity,
        catastrophe_open: rs.global.catastrophe_open,
        tectonic_mode: tectonic_mode_tag(rs.global.tectonic_mode),
        climate_mode: climate_mode_tag(rs.global.climate_mode),
        dynamo_state: dynamo_state_tag(rs.global.dynamo_state),
        n_civ: rs.global.n_civ,
        n_cells: rs.global.n_cells,
        atmosphere: AtmosphereRenderLine {
            atmospheric_volatile: rs.global.atmosphere.atmospheric_volatile,
            free_oxygen: rs.global.atmosphere.free_oxygen,
            atmospheric_co2: rs.global.atmosphere.atmospheric_co2,
            mean_pressure: rs.global.atmosphere.mean_pressure,
        },
        hydrosphere: rs.global.hydrosphere,
        world_era: world_era_tag(rs.global.world_era),
        planet_card: PlanetCardLine {
            modeled: rs.global.planet_card.modeled,
            moon_count: rs.global.planet_card.moon_count,
            axial_obliquity_deg: rs.global.planet_card.axial_obliquity_deg,
            day_length: rs.global.planet_card.day_length,
            orbital_period: rs.global.planet_card.orbital_period,
        },
    };

    let map = PerCellMapRenderLine {
        surface_temp: rs.map.surface_temp.clone(),
        albedo: rs.map.albedo.clone(),
        pressure: rs.map.pressure.clone(),
        sea_level: rs.map.sea_level.clone(),
        continental_area: rs.map.continental_area.clone(),
        orography: rs.map.orography.clone(),
        radiation_dose: rs.map.radiation_dose.clone(),
        mineral_stocks: rs.map.mineral_stocks.clone(),
        nutrient: rs.map.nutrient.clone(),
        gpp: rs.map.gpp.clone(),
        population: rs.map.population.clone(),
        carrying_capacity: rs.map.carrying_capacity.clone(),
        influence_peak: rs.map.influence_peak.clone(),
        influence_owner: rs.map.influence_owner.clone(),
        mortality: rs.map.mortality.clone(),
        nomads: rs.map.nomads.clone(),
    };

    // The per-cell / per-civ / per-(cell,civ) element types (`CellBiosphereRender` / `CivRender` /
    // `KnowledgeSummaryRender`) are NOT re-exported from the `ages_world` crate root, so each is
    // projected by a CLOSURE that drills down via field access on the inferred reference type (the
    // element type flows from `rs.<field>.iter()` — no nameable foreign type needed).
    let biosphere = rs
        .biosphere
        .iter()
        .map(|b| {
            // SPARSE projection (M75-SPARSE-BIOSPHERE): emit ONLY non-empty slots, mirroring the
            // figures cast. An empty slot equals the `LineageRender::EMPTY` const verbatim (zero
            // population/biomass, baseline traits — `LineageRender` derives `PartialEq`); ~97% of the
            // fixed-`K` slots are empty in a civ-bearing world, so densely serializing all `K` blew up
            // keyframe size. Each retained slot carries its original index `i` so the reader can
            // reconstruct the census unambiguously.
            let slots = b
                .slots
                .iter()
                .enumerate()
                .filter(|(_, s)| **s != LineageRender::EMPTY)
                .map(|(i, s)| LineageRenderLine {
                    slot: u32::try_from(i).unwrap_or(u32::MAX),
                    trophic: s.trophic,
                    population: s.population,
                    biomass: s.biomass,
                    traits: s.traits.to_vec(),
                })
                .collect();
            CellBiosphereRenderLine {
                slots,
                focal_lineage: b.focal_lineage,
                producer_biomass: b.producer_biomass,
                heterotroph_biomass: b.heterotroph_biomass,
                body_plan: body_plan_tag(b.body_plan),
                body_size: body_size_tag(b.body_size),
                metabolic_tempo: metabolic_tempo_tag(b.metabolic_tempo),
                sense_modalities: b.sense_modalities.0,
                mind_type: mind_type_tag(b.mind_type),
                manipulator: manipulator_band_tag(b.manipulator_capability),
            }
        })
        .collect();

    let civs = rs
        .civs
        .iter()
        .map(|c| CivRenderLine {
            state: CivStateLine {
                institutions: civ_band_tag(c.state.institutions),
                cohesion: civ_band_tag(c.state.cohesion),
                complexity: civ_band_tag(c.state.complexity),
                influence_level: c.state.influence_level,
                phase: civ_phase_tag(c.state.phase),
                surplus_reserve: surplus_reserve_band_tag(c.state.surplus_reserve),
                life_expectancy: life_expectancy_band_tag(c.state.life_expectancy),
                founding_tick: c.state.founding_tick,
            },
            collapse: CollapseScalarLine {
                severity: collapse_severity_tag(c.collapse.severity),
                survivor_fraction: survivor_fraction_tag(c.collapse.survivor_fraction),
                final_population: final_population_tag(c.collapse.final_population),
                pressures: c
                    .collapse
                    .pressures
                    .iter()
                    .map(|p| pressure_kind_tag(*p))
                    .collect(),
            },
            belief: BeliefDescriptorLine {
                worldview: c.belief.worldview.to_vec(),
                dogmatism: belief_intensity_tag(c.belief.dogmatism),
                cultural_distance: belief_intensity_tag(c.belief.cultural_distance),
                religion: c.belief.religion,
            },
            dogmatism_accumulator: c.dogmatism_accumulator,
            capability: c.capability.to_vec(),
            claimed_cell_count: c.claimed_cell_count,
            tool_count: c.tool_count,
            population: c.population,
            cohesion: c.cohesion,
            parent: c.parent,
            at_war_with: c.at_war_with.clone(),
        })
        .collect();

    let knowledge = rs
        .knowledge
        .iter()
        .map(|k| KnowledgeSummaryRenderLine {
            confirmed: k.confirmed,
            overturned: k.overturned,
            proposed: k.proposed,
            mythologized: k.mythologized,
            corrupted: k.corrupted,
            unease: k.unease,
            entrenchment: k.entrenchment,
            depends_on_edges: k.depends_on_edges,
            refines_edges: k.refines_edges,
            contradicts_edges: k.contradicts_edges,
            derived_channels: k.derived_channels,
            max_depth: k.max_depth,
            derived_node_count: k.derived_node_count,
            // SPARSE: emit only OCCUPIED sample slots (the fixed-width array's live window), mirroring
            // the figures cast — an unoccupied trailing slot adds no signal.
            top_nodes: k
                .top_nodes
                .iter()
                .filter(|n| n.occupied != 0)
                .map(|n| KnowledgeNodeIdentityLine {
                    band: n.band,
                    sign: n.sign,
                    confirmation: n.confirmation,
                })
                .collect(),
        })
        .collect();

    let figures = rs.figures.iter().filter_map(project_figure).collect();

    RenderStateLine {
        global,
        map,
        biosphere,
        civs,
        standing_relations: rs.standing_relations.clone(),
        knowledge,
        figures,
    }
}

/// Project one figures-cast slot: a FILLED (`Live`/`Retired`) slot maps to a [`FigureLine`]; an
/// `Empty` slot yields `None` (so only the occupied cast members reach the projected `Vec` —
/// occupancy is the slot's own state, NF-3). Total / pure.
fn project_figure(slot: &FigureSlot) -> Option<FigureLine> {
    match slot {
        FigureSlot::Empty => None,
        FigureSlot::Live(f) => Some(FigureLine::Live {
            civ: f.civ,
            content_key: f.content_key,
            promoted_at: f.promoted_at,
            role: figure_role_tag(f.role),
            prominence: figure_prominence_tag(f.prominence),
        }),
        FigureSlot::Retired(r) => Some(FigureLine::Retired { record_ref: r.0 }),
    }
}

/// The stable feed tag string for a committed tectonic mode (part of the feed-versioned contract).
#[must_use]
fn tectonic_mode_tag(m: TectonicMode) -> &'static str {
    match m {
        TectonicMode::Mobile => "mobile",
        TectonicMode::Stagnant => "stagnant",
        TectonicMode::Episodic => "episodic",
    }
}

/// The stable feed tag string for a committed WORLD ERA (part of the feed-versioned contract).
#[must_use]
fn world_era_tag(e: WorldEra) -> &'static str {
    match e {
        WorldEra::Lifeless => "lifeless",
        WorldEra::Microbial => "microbial",
        WorldEra::Complex => "complex",
        WorldEra::Cognitive => "cognitive",
        WorldEra::Civilized => "civilized",
        WorldEra::Industrial => "industrial",
    }
}

/// The stable feed tag string for a committed climate mode (part of the feed-versioned contract).
#[must_use]
fn climate_mode_tag(m: ClimateMode) -> &'static str {
    match m {
        ClimateMode::Temperate => "temperate",
        ClimateMode::Runaway => "runaway",
        ClimateMode::Snowball => "snowball",
        ClimateMode::TideLocked => "tide_locked",
    }
}

/// The stable feed tag string for a committed dynamo state (part of the feed-versioned contract).
#[must_use]
fn dynamo_state_tag(d: DynamoState) -> &'static str {
    match d {
        DynamoState::Off => "off",
        DynamoState::On => "on",
    }
}

/// The stable feed tag string for a civilization band (part of the feed-versioned contract).
#[must_use]
fn civ_band_tag(b: CivBand) -> &'static str {
    match b {
        CivBand::None => "none",
        CivBand::Nascent => "nascent",
        CivBand::Developed => "developed",
        CivBand::Advanced => "advanced",
    }
}

/// The stable feed tag string for a civilization lifecycle phase (part of the feed-versioned contract).
#[must_use]
fn civ_phase_tag(p: CivPhase) -> &'static str {
    match p {
        CivPhase::Dormant => "dormant",
        CivPhase::Rising => "rising",
        CivPhase::Mature => "mature",
        CivPhase::Collapsing => "collapsing",
        CivPhase::Succeeded => "succeeded",
    }
}

/// The stable feed tag string for a civ surplus-reserve band (D-062; part of the feed-versioned
/// contract). Exhaustive over [`SurplusReserveBand`] (no `_` wildcard — a new variant must be tagged).
#[must_use]
fn surplus_reserve_band_tag(b: SurplusReserveBand) -> &'static str {
    match b {
        SurplusReserveBand::Exhausted => "exhausted",
        SurplusReserveBand::Deficit => "deficit",
        SurplusReserveBand::Stable => "stable",
        SurplusReserveBand::Surplus => "surplus",
    }
}

/// The stable feed tag string for a civ life-expectancy band (D-062; part of the feed-versioned
/// contract). Exhaustive over [`LifeExpectancyBand`] (no `_` wildcard — a new variant must be tagged).
#[must_use]
fn life_expectancy_band_tag(b: LifeExpectancyBand) -> &'static str {
    match b {
        LifeExpectancyBand::Low => "low",
        LifeExpectancyBand::Medium => "medium",
        LifeExpectancyBand::High => "high",
    }
}

/// The stable feed tag for a focal lineage's body plan (roadmap #10; feed-versioned contract).
/// Exhaustive over [`BodyPlan`] (no `_` wildcard — a new variant must be tagged).
#[must_use]
fn body_plan_tag(p: BodyPlan) -> &'static str {
    match p {
        BodyPlan::None => "none",
        BodyPlan::Radial => "radial",
        BodyPlan::Bilateral => "bilateral",
        BodyPlan::Modular => "modular",
    }
}

/// The stable feed tag for a focal lineage's body-size class (roadmap #10; feed-versioned contract).
#[must_use]
fn body_size_tag(s: BodySizeClass) -> &'static str {
    match s {
        BodySizeClass::None => "none",
        BodySizeClass::Micro => "micro",
        BodySizeClass::Small => "small",
        BodySizeClass::Medium => "medium",
        BodySizeClass::Large => "large",
    }
}

/// The stable feed tag for a focal lineage's metabolic tempo (roadmap #10; feed-versioned contract).
#[must_use]
fn metabolic_tempo_tag(t: MetabolicTempo) -> &'static str {
    match t {
        MetabolicTempo::None => "none",
        MetabolicTempo::Slow => "slow",
        MetabolicTempo::Moderate => "moderate",
        MetabolicTempo::Fast => "fast",
    }
}

/// The stable feed tag for a focal lineage's group mind type (roadmap #10; feed-versioned contract).
#[must_use]
fn mind_type_tag(m: MindType) -> &'static str {
    match m {
        MindType::None => "none",
        MindType::Solitary => "solitary",
        MindType::Hive => "hive",
        MindType::Diffuse => "diffuse",
    }
}

/// BAND the bounded `[0,1]` manipulator-capability scalar into a qualitative feed tag (roadmap #10;
/// anti-omniscience — a band index, never the fitted value). Thresholds partition `[0,1]` into four
/// coarse buckets; a non-finite/out-of-band value floors to `none` (totality).
#[must_use]
fn manipulator_band_tag(m: f64) -> &'static str {
    if m >= 0.75 {
        "dexterous"
    } else if m >= 0.4 {
        "capable"
    } else if m > 0.0 {
        "limited"
    } else {
        "none"
    }
}

/// The stable feed tag string for a collapse-severity band (part of the feed-versioned contract).
#[must_use]
fn collapse_severity_tag(s: CollapseSeverity) -> &'static str {
    match s {
        CollapseSeverity::None => "none",
        CollapseSeverity::Mild => "mild",
        CollapseSeverity::Moderate => "moderate",
        CollapseSeverity::Severe => "severe",
    }
}

/// The stable feed tag string for a survivor-fraction band (part of the feed-versioned contract).
#[must_use]
fn survivor_fraction_tag(s: SurvivorFraction) -> &'static str {
    match s {
        SurvivorFraction::None => "none",
        SurvivorFraction::Few => "few",
        SurvivorFraction::Some => "some",
        SurvivorFraction::Most => "most",
    }
}

/// The stable feed tag string for a final-population band (part of the feed-versioned contract).
#[must_use]
fn final_population_tag(f: FinalPopulation) -> &'static str {
    match f {
        FinalPopulation::None => "none",
        FinalPopulation::Negligible => "negligible",
        FinalPopulation::Low => "low",
        FinalPopulation::Moderate => "moderate",
        FinalPopulation::High => "high",
    }
}

/// The stable feed tag string for a collapse dominant-pressure kind (part of the feed-versioned
/// contract).
#[must_use]
fn pressure_kind_tag(p: PressureKind) -> &'static str {
    match p {
        PressureKind::None => "none",
        PressureKind::Environmental => "environmental",
        PressureKind::ResourceDepletion => "resource_depletion",
        PressureKind::SocialFracture => "social_fracture",
        PressureKind::External => "external",
        PressureKind::Disease => "disease",
    }
}

/// The stable feed tag string for a belief intensity band (part of the feed-versioned contract).
#[must_use]
fn belief_intensity_tag(b: BeliefIntensity) -> &'static str {
    match b {
        BeliefIntensity::None => "none",
        BeliefIntensity::Low => "low",
        BeliefIntensity::Moderate => "moderate",
        BeliefIntensity::High => "high",
    }
}

/// The stable feed tag string for a figure cultural role (part of the feed-versioned contract).
#[must_use]
fn figure_role_tag(r: FigureRole) -> &'static str {
    match r {
        FigureRole::None => "none",
        FigureRole::Founder => "founder",
        FigureRole::Ruler => "ruler",
        FigureRole::Sage => "sage",
        FigureRole::Prophet => "prophet",
        FigureRole::Rebel => "rebel",
    }
}

/// The stable feed tag string for a figure prominence band (part of the feed-versioned contract).
#[must_use]
fn figure_prominence_tag(p: FigureProminence) -> &'static str {
    match p {
        FigureProminence::None => "none",
        FigureProminence::Local => "local",
        FigureProminence::Regional => "regional",
        FigureProminence::Epochal => "epochal",
    }
}

/// The stable feed tag string for a committed epoch class (part of the feed-versioned contract).
#[must_use]
fn epoch_tag(e: CommittedEpochClass) -> &'static str {
    match e {
        CommittedEpochClass::SterileQuiescent => "sterile_quiescent",
        CommittedEpochClass::BiosphericQuiescent => "biospheric_quiescent",
        CommittedEpochClass::BiosphericActive => "biospheric_active",
        CommittedEpochClass::Civilizational => "civilizational",
        CommittedEpochClass::CatastropheActive => "catastrophe_active",
    }
}

/// The stable feed tag string for an abort cause (part of the feed-versioned contract).
#[must_use]
fn abort_cause_tag(c: AbortCause) -> &'static str {
    match c {
        AbortCause::ConservationResidual => "conservation_residual",
        AbortCause::AdmissibilityExhaustion => "admissibility_exhaustion",
        AbortCause::PanicUnwind => "panic_unwind",
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::float_cmp)]
mod tests {
    use super::*;
    use ages_constants::ConstantsTable;

    fn to_value<T: serde::Serialize>(v: &T) -> serde_json::Value {
        serde_json::to_value(v).expect("serializes")
    }

    #[test]
    fn header_projection_carries_every_axis_with_a_header_tag() {
        let h = Header::new(0xDEAD_BEEF, ConstantsTable::provisional(), 6.371e6);
        let j = to_value(&project_header(&h));
        assert_eq!(j["record"], "header");
        assert_eq!(j["seed"], 0xDEAD_BEEF_u64);
        assert_eq!(j["n_cells"], u64::from(h.grid.n_cells));
        // M75-TICK-BUDGET: the header-encoded run length is projected verbatim (default 192 here).
        assert_eq!(j["n_steps"], h.schedule.n_steps);
        // M75-RECALIBRATE: the constants PROFILE selector tag is projected verbatim (default = 0 here).
        assert_eq!(
            j["constants_profile"],
            u64::from(h.constants_profile.as_tag())
        );
        // The four identity axes are all projected verbatim (self-describing record).
        assert_eq!(j["draw_schema_version"], u64::from(h.draw_schema_version));
        assert_eq!(j["constants_content_fp"], h.constants_content_fp);
        assert_eq!(j["build_platform_fp"], h.build_platform_fp);
        assert_eq!(j["feed_schema_version"], u64::from(h.feed_schema_version));
    }

    #[test]
    fn planet_card_feed_layout_bump_is_feed_axis_only() {
        // PLANET-CARD-SCALARS AC #3 (the split version gate, NF-6): the planet-card feed-layout change
        // moves the FEED axis (render_key / projected feed_schema_version) ONLY — the reproduce axes
        // (draw_schema_version, constants_content_fp) are UNCHANGED. Proven on the projected header line
        // for two tables differing ONLY in feed_schema_version (the v2 layout vs the v3 planet-card
        // layout). The projection mirrors whatever feed version the header carries.
        let mut pre = ConstantsTable::provisional();
        pre.feed_schema_version = 2;
        let mut post = ConstantsTable::provisional();
        post.feed_schema_version = 3;
        let h_pre = Header::new(7, pre, 1.0);
        let h_post = Header::new(7, post, 1.0);
        let j_pre = to_value(&project_header(&h_pre));
        let j_post = to_value(&project_header(&h_post));

        // The feed axis moved on the wire ...
        assert_eq!(j_pre["feed_schema_version"], 2);
        assert_eq!(j_post["feed_schema_version"], 3);
        assert_eq!(h_pre.render_key(), 2);
        assert_eq!(h_post.render_key(), 3);
        // ... while the reproduce axes did NOT (D-054 / NF-6).
        assert_eq!(
            j_pre["constants_content_fp"],
            j_post["constants_content_fp"]
        );
        assert_eq!(j_pre["draw_schema_version"], j_post["draw_schema_version"]);
        assert_eq!(h_pre.reproduce_key(), h_post.reproduce_key());
    }

    #[test]
    fn planet_card_scalars_surface_in_the_projected_feed() {
        // PLANET-CARD-SCALARS AC #2: the planet-card scalars surface in the projected DTO with their
        // modeled values (here a genesis-zero-arm world → the documented baselines), and the
        // NOT-MODELED placeholder is gone (modeled is now true).
        let w = ages_world::WorldState::with_dims(2, 0);
        let rs = RenderState::from_committed(&w);
        let j = to_value(&project_render_state(&rs));
        let pc = &j["global"]["planet_card"];
        assert!(pc["modeled"].as_bool().expect("bool"));
        assert_eq!(pc["moon_count"], 0);
        assert_eq!(pc["axial_obliquity_deg"], 0.0);
        assert_eq!(pc["day_length"], 24.0);
        assert_eq!(pc["orbital_period"], 365.0);
        // Declaration-ordered keys inside the planet_card sub-object (NF-6 byte-stability).
        let s = serde_json::to_string(&project_render_state(&rs)).expect("json");
        let mut last = 0usize;
        for k in [
            "modeled",
            "moon_count",
            "axial_obliquity_deg",
            "day_length",
            "orbital_period",
        ] {
            let at = s
                .find(&format!("\"{k}\""))
                .expect("planet_card key present");
            assert!(at >= last, "planet_card key `{k}` in declaration order");
            last = at;
        }
    }

    #[test]
    fn keyframe_projection_carries_committed_epoch_and_render_state_tree() {
        // The Keyframe variant projects its committed epoch class as a stable tag plus the full
        // RenderState DTO tree (the genesis/empty payload still has every sub-tree key present —
        // a re-render anchor, SPEC §3.4). The `feed_schema_version=2` payload is NO LONGER empty.
        let kf = Event::Keyframe(Keyframe {
            macro_tick: 42,
            epoch: CommittedEpochClass::Civilizational,
            render_state: RenderState::default(),
        });
        let j = to_value(&project_event(&kf));
        assert_eq!(j["type"], "Keyframe");
        assert_eq!(j["macro_tick"], 42);
        assert_eq!(j["epoch"], "civilizational");
        let rs = j["render_state"]
            .as_object()
            .expect("render_state is an object");
        // The grown payload carries every top-level sub-tree key (no longer the empty `{}`).
        for key in [
            "global",
            "map",
            "biosphere",
            "civs",
            "standing_relations",
            "knowledge",
            "figures",
        ] {
            assert!(rs.contains_key(key), "render_state has `{key}`");
        }
        // Genesis: empty per-cell/per-civ vectors, an empty (all-Empty) figures cast → empty `Vec`.
        assert_eq!(j["render_state"]["global"]["n_cells"], 0);
        assert_eq!(j["render_state"]["global"]["n_civ"], 0);
        assert_eq!(
            j["render_state"]["biosphere"]
                .as_array()
                .expect("array")
                .len(),
            0
        );
        assert_eq!(
            j["render_state"]["figures"]
                .as_array()
                .expect("array")
                .len(),
            0
        );
    }

    /// Build a small hand-seeded committed world that exercises every render sub-tree, then project
    /// its `RenderState`. Returns the source world + the projected DTO so a test can assert on both.
    fn seeded_render_state() -> RenderState {
        let n_cells = 3usize;
        let n_civ = 2usize;
        let mut w = ages_world::WorldState::with_dims(n_cells, n_civ);
        // Global / mode scalars + a known f64 we round-trip exactly via ryu below.
        w.activity = 0.625;
        // D-092: catastrophe_open is DERIVED — the Snowball climate mode below drives the accessor
        // (and the projected JSON mirror at "catastrophe_open":true) true; no stored flag.
        w.tectonic_mode = ages_world::TectonicMode::Mobile;
        w.climate_mode = ages_world::ClimateMode::Snowball;
        w.dynamo_state = ages_world::DynamoState::On;
        // Per-cell map fields (the f64 stream the keyframe now carries).
        w.surface_temp = vec![288.5, 290.0, 300.25];
        w.albedo = vec![0.1, 0.2, 0.3];
        w.pressure = vec![1.0, 1.5, 2.0];
        w.gpp = vec![0.4, 0.5, 0.6];
        w.mortality = vec![0.01, 0.02, 0.03];
        // Per-civ qualitative state.
        w.civ_state[0].phase = ages_world::CivPhase::Mature;
        w.civ_state[0].institutions = ages_world::CivBand::Developed;
        // CIV-RENDER-SCALARS (D-062): the 3 committed per-civ render scalars on civ 0 (the per-civ
        // population derivation is exercised in ages-world's `project_civ` tests; here the DTO mirror of
        // its `f64` is asserted present below — genesis population is 0.0 with no seeded cohort).
        w.civ_state[0].surplus_reserve = ages_world::SurplusReserveBand::Surplus;
        w.civ_state[0].life_expectancy = ages_world::LifeExpectancyBand::High;
        w.civ_state[0].founding_tick = 12;
        w.civ_state[1].phase = ages_world::CivPhase::Collapsing;
        w.collapse[1].severity = ages_world::CollapseSeverity::Severe;
        w.collapse[1].pressures[0] = ages_world::PressureKind::SocialFracture;
        w.belief[0].dogmatism = ages_world::BeliefIntensity::High;
        w.belief[0].religion = 7;
        w.civ_cohesion = vec![0.75, 0.125];
        w.civ_parent[1] = 0;
        w.civ_war_since[1] = 30;
        let mut rs = RenderState::from_committed(&w);
        // SPARSE biosphere (M75-SPARSE-BIOSPHERE): mark two lineage slots (original committed indices
        // 2 and 5) of cell 1 as FILLED on the render mirror so the sparse projection has non-empty
        // slots to emit — every OTHER slot stays `LineageRender::EMPTY` and is omitted, and cell 0 /
        // cell 2 stay fully empty (empty `slots` Vec). This exercises the non-empty filter branch +
        // the carried original-`slot` index asserted below. (Mutating the render mirror directly,
        // rather than the committed `WorldState`, keeps the gated test-only seed API out of the edge
        // dep surface; `RenderState` mirrors committed state, so this is a faithful fixture.)
        rs.biosphere[1].slots[2] = LineageRender {
            population: 100.0,
            biomass: 100.0,
            ..LineageRender::EMPTY
        };
        rs.biosphere[1].slots[5] = LineageRender {
            population: 40.0,
            biomass: 40.0,
            ..LineageRender::EMPTY
        };
        rs
    }

    #[test]
    fn populated_render_state_projects_every_field_with_correct_values() {
        // A populated RenderState projects with EVERY sub-tree present with correct values (spot-check
        // global / atmosphere / map / biosphere / civs / standing_relations / knowledge / figures).
        let rs = seeded_render_state();
        let j = to_value(&project_render_state(&rs));

        // Global + the enum tags (the feed-versioned tag strings).
        assert_eq!(j["global"]["activity"], 0.625);
        assert_eq!(j["global"]["catastrophe_open"], serde_json::json!(true));
        assert_eq!(j["global"]["tectonic_mode"], "mobile");
        assert_eq!(j["global"]["climate_mode"], "snowball");
        assert_eq!(j["global"]["dynamo_state"], "on");
        assert_eq!(j["global"]["n_cells"], 3);
        assert_eq!(j["global"]["n_civ"], 2);
        // PLANET-CARD-SCALARS (D-056/D-062): the planet-card scalars are now MODELED and present in the
        // DTO. A genesis-zero-arm fixture surfaces the documented baselines (moon 0, obliquity 0,
        // day_length 24, orbital_period 365) — the renderer mirrors committed state, never invents one.
        assert!(j["global"]["planet_card"]["modeled"]
            .as_bool()
            .expect("bool"));
        assert_eq!(j["global"]["planet_card"]["moon_count"], 0);
        assert_eq!(j["global"]["planet_card"]["axial_obliquity_deg"], 0.0);
        assert_eq!(j["global"]["planet_card"]["day_length"], 24.0);
        assert_eq!(j["global"]["planet_card"]["orbital_period"], 365.0);
        // Atmosphere sub-tree present (four f64 axes).
        let atmo = j["global"]["atmosphere"].as_object().expect("atmosphere");
        for key in [
            "atmospheric_volatile",
            "free_oxygen",
            "atmospheric_co2",
            "mean_pressure",
        ] {
            assert!(atmo.contains_key(key), "atmosphere has `{key}`");
        }

        // Map SoA (the f64 stream): mirrors the committed per-cell fields.
        assert_eq!(j["map"]["surface_temp"][0], 288.5);
        assert_eq!(j["map"]["surface_temp"][2], 300.25);
        assert_eq!(j["map"]["albedo"][1], 0.2);
        // carrying_capacity surfaces the same committed gpp driver.
        assert_eq!(j["map"]["carrying_capacity"], j["map"]["gpp"]);

        // Biosphere: SPARSE per-cell slot vec (M75-SPARSE-BIOSPHERE) — ONLY non-empty slots emitted,
        // each carrying its original committed index. Cell 0 has NO standing lineage → an EMPTY slot
        // vec; cell 1 seeded slots 2 and 5 → exactly those two, in original-index order.
        assert_eq!(j["biosphere"].as_array().expect("array").len(), 3);
        assert!(
            j["biosphere"][0]["slots"]
                .as_array()
                .expect("array")
                .is_empty(),
            "empty cell emits no slots (sparse)"
        );
        let cell1_slots = j["biosphere"][1]["slots"].as_array().expect("array");
        assert_eq!(cell1_slots.len(), 2, "only the 2 filled slots emitted");
        assert_eq!(cell1_slots[0]["slot"], 2);
        assert_eq!(cell1_slots[0]["population"], 100.0);
        assert_eq!(cell1_slots[1]["slot"], 5);
        assert_eq!(cell1_slots[1]["population"], 40.0);

        // Civs + their enum tags.
        assert_eq!(j["civs"].as_array().expect("array").len(), 2);
        assert_eq!(j["civs"][0]["state"]["phase"], "mature");
        assert_eq!(j["civs"][0]["state"]["institutions"], "developed");
        assert_eq!(j["civs"][1]["state"]["phase"], "collapsing");
        assert_eq!(j["civs"][1]["collapse"]["severity"], "severe");
        assert_eq!(j["civs"][1]["collapse"]["pressures"][0], "social_fracture");
        assert_eq!(j["civs"][0]["belief"]["dogmatism"], "high");
        assert_eq!(j["civs"][0]["belief"]["religion"], 7);
        // CIV-RENDER-SCALARS (D-062): the 4 per-civ render scalars appear in the DTO JSON with correct
        // values — the 3 committed bands/tick on `state`, and the derived `population` on the civ line.
        assert_eq!(j["civs"][0]["state"]["surplus_reserve"], "surplus");
        assert_eq!(j["civs"][0]["state"]["life_expectancy"], "high");
        assert_eq!(j["civs"][0]["state"]["founding_tick"], 12);
        assert_eq!(j["civs"][0]["population"], 0.0); // genesis (no seeded cohort) — DTO mirror present
                                                     // A dormant civ slot carries the unfounded founding-tick sentinel in the DTO.
        assert_eq!(
            j["civs"][1]["state"]["founding_tick"],
            u64::from(ages_world::FOUNDING_TICK_UNFOUNDED)
        );
        // Capability bitset projected as a JSON array.
        assert!(
            j["civs"][0]["capability"].is_array(),
            "capability is an array"
        );
        // D-136 civ detail (feed v12): continuous cohesion, breakaway parent (null when none), wars.
        assert_eq!(j["civs"][0]["cohesion"], 0.75);
        assert_eq!(j["civs"][1]["cohesion"], 0.125);
        assert_eq!(j["civs"][0]["parent"], serde_json::Value::Null);
        assert_eq!(j["civs"][1]["parent"], 0);
        assert_eq!(j["civs"][0]["at_war_with"], serde_json::json!([1]));
        assert_eq!(j["civs"][1]["at_war_with"], serde_json::json!([0]));
        // Nomads off at the neutral levers: one zero per cell.
        assert_eq!(j["map"]["nomads"], serde_json::json!([0.0, 0.0, 0.0]));

        // standing_relations + knowledge are sized n_civ*n_civ / n_cells*n_civ.
        assert_eq!(
            j["standing_relations"].as_array().expect("array").len(),
            2 * 2
        );
        assert_eq!(j["knowledge"].as_array().expect("array").len(), 3 * 2);
        // figures: an all-Empty genesis cast projects to an EMPTY array (only filled slots emitted).
        assert_eq!(j["figures"].as_array().expect("array").len(), 0);
    }

    #[test]
    fn pair_beat_projects_object_civ() {
        let pair = ages_world::BeatKind::civ_pair(0x5109, 77, 3, 5, ages_world::CAUSE_WAR);
        let j = to_value(&project_event(&Event::Beat(pair)));
        assert_eq!(j["type"], "Beat");
        assert_eq!(j["archetype_label"], 0x5109);
        assert_eq!(j["subject_civ"], 3);
        assert_eq!(j["object_civ"], 5);
        assert_eq!(j["tick"], 77);
        assert_eq!(j["cause"], u64::from(ages_world::CAUSE_WAR));
        let single = to_value(&project_event(&Event::Beat(ages_world::BeatKind::at(
            0x5101, 9,
        ))));
        assert_eq!(j.as_object().map(serde_json::Map::len), Some(6));
        assert_eq!(single["object_civ"], u64::from(ages_world::NO_OBJECT_CIV));
    }

    #[test]
    fn render_state_serialization_is_byte_stable_including_floats() {
        // AC-P0-01 / NF-1: serializing the same RenderState twice is byte-IDENTICAL, INCLUDING the
        // f64 map / atmosphere fields (the `ryu` shortest-round-trip is a pure fn of the bit pattern).
        let rs = seeded_render_state();
        let a = serde_json::to_vec(&project_render_state(&rs)).expect("a");
        let b = serde_json::to_vec(&project_render_state(&rs)).expect("b");
        assert_eq!(a, b, "byte-identical including f64 fields");
    }

    #[test]
    fn known_f64_round_trips_to_the_expected_ryu_string() {
        // NF-1: a known f64 surfaces as its `ryu` shortest-round-trip string in the JSON bytes —
        // deterministic and identical across runs of the build. 300.25 is exactly representable.
        let rs = seeded_render_state();
        let bytes = serde_json::to_vec(&project_render_state(&rs)).expect("vec");
        let json = String::from_utf8(bytes).expect("utf8");
        assert!(
            json.contains("288.5"),
            "the known surface_temp f64 prints via ryu shortest round-trip"
        );
        assert!(json.contains("300.25"), "exact f64 prints exactly");
        // Confirm the round-trip is the canonical ryu form for the value (no trailing zeros / sci).
        assert_eq!(serde_json::to_string(&288.5_f64).expect("ryu"), "288.5");
    }

    #[test]
    fn render_state_json_key_order_is_declaration_order() {
        // NF-6: the JSON object key sequence is the DTO field declaration order (proving no
        // serde_json::Map / HashMap reordering anywhere). Assert the top-level + global key order on
        // a fixture by scanning the raw serialized string for first-occurrence positions.
        let rs = seeded_render_state();
        let json = serde_json::to_string(&project_render_state(&rs)).expect("json");
        let order_holds = |keys: &[&str]| {
            let mut last = 0usize;
            for k in keys {
                let needle = format!("\"{k}\"");
                let at = json.find(&needle).expect("key present in json");
                assert!(at >= last, "key `{k}` is in declaration order");
                last = at;
            }
        };
        // Top-level RenderStateLine declaration order.
        order_holds(&[
            "global",
            "map",
            "biosphere",
            "civs",
            "standing_relations",
            "knowledge",
            "figures",
        ]);
        // GlobalRenderLine declaration order (proves the nested struct is declaration-ordered too).
        order_holds(&[
            "activity",
            "catastrophe_open",
            "tectonic_mode",
            "climate_mode",
            "dynamo_state",
            "n_civ",
            "n_cells",
            "atmosphere",
            "planet_card",
        ]);
    }

    #[test]
    fn filled_figure_slots_project_with_stable_tags() {
        // The figures projection emits ONLY the FILLED slots (Empty omitted) as a tagged Vec, with
        // stable role / prominence tag strings (part of the feed-versioned contract).
        let mut w = ages_world::WorldState::with_dims(2, 1);
        // Seed one Live and one Retired figure into the cast (the rest stay Empty → omitted).
        assert!(w.figures.set(
            0,
            ages_world::FigureSlot::Live(ages_world::FigureState {
                civ: 3,
                content_key: 99,
                promoted_at: 12,
                role: ages_world::FigureRole::Prophet,
                prominence: ages_world::FigureProminence::Epochal,
            })
        ));
        assert!(w.figures.set(
            1,
            ages_world::FigureSlot::Retired(ages_world::RecordRef(77))
        ));
        let rs = RenderState::from_committed(&w);
        let j = to_value(&project_render_state(&rs));
        let figs = j["figures"].as_array().expect("array");
        assert_eq!(figs.len(), 2, "only the two FILLED slots are projected");
        assert_eq!(figs[0]["kind"], "Live");
        assert_eq!(figs[0]["civ"], 3);
        assert_eq!(figs[0]["content_key"], 99);
        assert_eq!(figs[0]["promoted_at"], 12);
        assert_eq!(figs[0]["role"], "prophet");
        assert_eq!(figs[0]["prominence"], "epochal");
        assert_eq!(figs[1]["kind"], "Retired");
        assert_eq!(figs[1]["record_ref"], 77);
    }

    #[test]
    fn every_render_enum_tag_is_stable() {
        // Each render enum projects to its stable feed tag string (part of the feed-versioned
        // contract). Spot-check one representative per helper (the full match arms are exercised by
        // construction — an added/renamed variant would fail to compile the exhaustive match).
        assert_eq!(tectonic_mode_tag(TectonicMode::Episodic), "episodic");
        assert_eq!(climate_mode_tag(ClimateMode::TideLocked), "tide_locked");
        assert_eq!(dynamo_state_tag(DynamoState::Off), "off");
        assert_eq!(civ_band_tag(CivBand::Advanced), "advanced");
        assert_eq!(civ_phase_tag(CivPhase::Succeeded), "succeeded");
        assert_eq!(
            collapse_severity_tag(CollapseSeverity::Moderate),
            "moderate"
        );
        assert_eq!(survivor_fraction_tag(SurvivorFraction::Most), "most");
        assert_eq!(
            final_population_tag(FinalPopulation::Negligible),
            "negligible"
        );
        assert_eq!(
            pressure_kind_tag(PressureKind::ResourceDepletion),
            "resource_depletion"
        );
        assert_eq!(belief_intensity_tag(BeliefIntensity::Moderate), "moderate");
        assert_eq!(figure_role_tag(FigureRole::Founder), "founder");
        assert_eq!(
            figure_prominence_tag(FigureProminence::Regional),
            "regional"
        );
        // CIV-RENDER-SCALARS (D-062): the 2 new band tag helpers.
        assert_eq!(
            surplus_reserve_band_tag(SurplusReserveBand::Surplus),
            "surplus"
        );
        assert_eq!(life_expectancy_band_tag(LifeExpectancyBand::High), "high");
    }

    #[test]
    fn civ_render_scalar_band_tags_are_exhaustive_and_stable() {
        // CIV-RENDER-SCALARS (D-062): the 2 new band tag helpers map EVERY variant to a distinct, stable
        // tag string (no `_` wildcard in the helpers — an added variant fails the exhaustive match). The
        // arrays below enumerate every variant; a new variant would break this list (compile or count).
        let surplus = [
            (SurplusReserveBand::Exhausted, "exhausted"),
            (SurplusReserveBand::Deficit, "deficit"),
            (SurplusReserveBand::Stable, "stable"),
            (SurplusReserveBand::Surplus, "surplus"),
        ];
        for (band, tag) in surplus {
            assert_eq!(surplus_reserve_band_tag(band), tag);
        }
        // All tags distinct.
        let mut s: Vec<&str> = surplus.iter().map(|(_, t)| *t).collect();
        s.sort_unstable();
        s.dedup();
        assert_eq!(s.len(), surplus.len(), "surplus-reserve tags are distinct");

        let life = [
            (LifeExpectancyBand::Low, "low"),
            (LifeExpectancyBand::Medium, "medium"),
            (LifeExpectancyBand::High, "high"),
        ];
        for (band, tag) in life {
            assert_eq!(life_expectancy_band_tag(band), tag);
        }
        let mut l: Vec<&str> = life.iter().map(|(_, t)| *t).collect();
        l.sort_unstable();
        l.dedup();
        assert_eq!(l.len(), life.len(), "life-expectancy tags are distinct");
    }

    #[test]
    fn every_epoch_tag_is_stable() {
        let cases = [
            (CommittedEpochClass::SterileQuiescent, "sterile_quiescent"),
            (
                CommittedEpochClass::BiosphericQuiescent,
                "biospheric_quiescent",
            ),
            (CommittedEpochClass::BiosphericActive, "biospheric_active"),
            (CommittedEpochClass::Civilizational, "civilizational"),
            (CommittedEpochClass::CatastropheActive, "catastrophe_active"),
        ];
        for (epoch, tag) in cases {
            assert_eq!(epoch_tag(epoch), tag);
        }
    }

    #[test]
    fn every_abort_cause_tag_is_stable() {
        let cases = [
            (AbortCause::ConservationResidual, "conservation_residual"),
            (
                AbortCause::AdmissibilityExhaustion,
                "admissibility_exhaustion",
            ),
            (AbortCause::PanicUnwind, "panic_unwind"),
        ];
        for (cause, tag) in cases {
            assert_eq!(abort_cause_tag(cause), tag);
            let j = to_value(&project_event(&Event::RunAborted(cause)));
            assert_eq!(j["type"], "RunAborted");
            assert_eq!(j["cause"], tag);
        }
    }

    #[test]
    fn projection_is_a_pure_function_same_input_same_bytes() {
        // The single projection is deterministic: serializing the same value twice is byte-identical.
        let e = Event::Beat(BeatKind::at(0xBEEF, 0));
        let a = serde_json::to_vec(&project_event(&e)).expect("a");
        let b = serde_json::to_vec(&project_event(&e)).expect("b");
        assert_eq!(a, b);
    }
}
