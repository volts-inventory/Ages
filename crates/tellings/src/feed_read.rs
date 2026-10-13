//! The tellings record reader (M6/P4, Wave 3 — P4-FEED-READ; DECISIONS D-064 Option B).
//!
//! This module owns the deterministic, version-gated record reader the three tellings (written
//! history + maps, terminal live view, template/grammar prose) consume directly. It does a
//! FIXED-ORDER pass over the stored canonical NDJSON record — the header line FIRST, then the event
//! lines IN FILE ORDER — deserializing each line via `serde_json` into tellings-local
//! `#[derive(serde::Deserialize)]` VIEW structs ([`HeaderView`], [`EventView`], the
//! [`RenderStateView`] sub-tree). Those view structs mirror the edge's `projection.rs` wire shape
//! FIELD-FOR-FIELD and TAG-FOR-TAG: serde matches by field name and by the internally-tagged
//! discriminator string, so the NAMES + the `type`/`kind` tag strings ARE the `feed_schema_version=2`
//! contract (DECISIONS D-064(b)).
//!
//! # Determinism (AC-P4-01): deserialize-into-typed-struct, never re-run the kernel
//!
//! The read path is a deterministic pure pass: NO clock / RNG / `HashMap`. Every line deserializes
//! INTO a typed struct — there is NO `serde_json::Value` / `serde_json::Map` on the read path, so JSON
//! key ORDER is irrelevant and parsing the same record twice yields byte-identical views (AC-P4-01).
//! Re-render reads STORED values; it NEVER re-runs the simulation kernel, so there is no FP-chaos.
//!
//! # Version gate (DECISIONS D-054 / D-064(e)): the split gate, render key ONLY
//!
//! [`parse_header`] (and `parse_record` through it) reads the header's `feed_schema_version` and
//! compares it against THIS build's supported version (`ages_constants::ConstantsTable::provisional`'s
//! `feed_schema_version`, currently 2 — the render key). A MISMATCH is REFUSED as a returned
//! [`FeedReadError::FeedSchemaMismatch`] VALUE (NF-7, never a panic) and the keyframe payload is NOT
//! deserialized. The gate keys ONLY on `feed_schema_version` (the render key) — NEVER the full
//! reproduce key: a draw-schema / constants-content / build difference does NOT block a re-render
//! (NF-6). All other failure modes (empty input, no header line, a malformed line) are likewise
//! returned [`FeedReadError`] VALUES — this module NEVER panics / unwraps / expects in lib code.
//!
//! # Structural firewall (AC-P4-03 / AC-P4-04)
//!
//! This reader carries NO LLM / no network / no subgraph-classifier (and no engine / edge / kernel)
//! dependency — proven STRUCTURALLY by the crate's `Cargo.toml` (verify with `cargo tree -p
//! ages-tellings -e normal`). `serde` / `serde_json` (the deserialize path — D-064) ARE present and
//! PERMITTED: serde is neither an LLM nor a network nor a classifier, so it does not breach the
//! firewall (LEARNINGS §F). The development-character / archetype label on a [`EventView::Beat`] is
//! read VERBATIM (its `u16` is surfaced for display via `crate::labels::archetype_label_text` — the
//! reader NEVER re-classifies it).
#![allow(clippy::doc_markdown)]

use std::collections::VecDeque;
use std::fmt;
use std::io::BufRead;

use ages_constants::ConstantsTable;

// =====================================================================================================
// View structs — a FIELD-FOR-FIELD / TAG-FOR-TAG mirror of `crates/edge/src/projection.rs`.
//
// serde matches by field NAME and by the internally-tagged discriminator STRING, so these names + tag
// strings ARE the feed_schema_version=2 wire contract. The small enum-tag `&'static str` fields the
// edge serializes (epoch / tectonic_mode / role / …) are read back VERBATIM as `String` — the reader
// surfaces the STORED tag, it never re-derives it (re-render reads stored values).
// =====================================================================================================

/// The leading header line — mirrors `projection.rs` `HeaderLine` (the `record:"header"` line).
///
/// Every identity axis is carried so the view is self-describing for the render gate; the gate keys on
/// [`HeaderView::feed_schema_version`] alone (the render key — D-054).
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct HeaderView {
    /// Line discriminator — always `"header"` (distinguishes the leading line from events).
    pub record: String,
    /// `Header::header_schema_version` — versions the header line layout itself.
    pub header_schema_version: u16,
    /// The single run seed.
    pub seed: u64,
    /// Grid cell count `N_cells`.
    pub n_cells: u32,
    /// Planet radius (length units).
    pub planet_radius: f64,
    /// The macro step-floor `Δt`.
    pub step_floor: f64,
    /// Header-recorded parallel-reduction partition count.
    pub reduction_partition_count: u32,
    /// The fixed engine + nesting order version tag.
    pub engine_order_version: u16,
    /// Identity axis 1 (reproduce): RNG draw-schema version.
    pub draw_schema_version: u16,
    /// Identity axis 2 (reproduce): constants-content fingerprint.
    pub constants_content_fp: u64,
    /// Identity axis 3 (reproduce): build/platform fingerprint.
    pub build_platform_fp: u64,
    /// Identity axis 4 (re-render ONLY): the render key the gate compares (NF-6).
    pub feed_schema_version: u16,
}

/// One event line — mirrors `projection.rs` `EventLine` (the internally-tagged `#[serde(tag="type")]`
/// enum). The `type` discriminator strings + the variant payload field names ARE the feed contract.
///
/// `Unknown` is the FORWARD-COMPATIBLE catch-all (`#[serde(other)]`): an event `type` this build does
/// not recognize deserializes to `Unknown` rather than failing the whole record — a future feed can add
/// event kinds and an old reader still parses the record (NF-7). (`#[serde(other)]` discards the
/// payload; the tag is unknown to this build by definition, so there is nothing typed to surface.)
///
/// `large_enum_variant`: the `Keyframe` variant is INTENTIONALLY large — it carries the full
/// [`RenderStateView`] snapshot (the `feed_schema_version=2` payload, mirroring `projection.rs`'s same
/// scoped allow). Boxing would change the deserialize shape and there is no benefit (keyframes are
/// sparse — NF-4), so a scoped allow is correct.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(tag = "type")]
pub enum EventView {
    /// A committed keyframe (re-render anchor) — committed epoch class + committed render-state.
    Keyframe {
        /// The macro-tick this keyframe committed at.
        macro_tick: u64,
        /// The committed epoch class tag string (read VERBATIM).
        epoch: String,
        /// The committed render-state payload (the full [`RenderStateView`] mirror).
        render_state: RenderStateView,
    },
    /// A typed beat carrying the core-emitted archetype label (read VERBATIM; display via
    /// `crate::labels::archetype_label_text`).
    Beat {
        /// The core-emitted development-character / archetype label id.
        archetype_label: u16,
        /// WHO: the subject civ, or [`NO_CIV`] for a planet-scale beat.
        #[serde(default = "no_civ")]
        subject_civ: u16,
        /// WHEN: the committed macro-tick at emit.
        #[serde(default)]
        tick: u64,
        /// WHY: the `CAUSE_*` code (0 = none); display via `crate::labels::cause_text`.
        #[serde(default)]
        cause: u16,
        /// The second civ of a pair beat (war, battle, peace, breakaway parent, alliance), or
        /// [`NO_CIV`] (`feed_schema_version >= 12`).
        #[serde(default = "no_civ")]
        object_civ: u16,
    },
    /// A promotion was blocked and DEFERRED.
    PromotionDeferred {
        /// The civilization whose promotion was deferred.
        civ: u16,
    },
    /// A structured diagnostic.
    Diagnostic {
        /// The structured diagnostic code.
        code: u16,
    },
    /// A clean end of run.
    RunEnd,
    /// An aborted run — carries the cause tag string (read VERBATIM).
    RunAborted {
        /// The abort cause tag string.
        cause: String,
    },
    /// FORWARD-COMPATIBLE catch-all: an event `type` this build does not recognize (NF-7).
    #[serde(other)]
    Unknown,
}

/// The `subject_civ` / `object_civ` sentinel: no civ (`ages_world::NO_SUBJECT_CIV` / `NO_OBJECT_CIV`).
pub const NO_CIV: u16 = u16::MAX;

const fn no_civ() -> u16 {
    NO_CIV
}

impl EventView {
    /// A beat with only a label (no civ, tick 0, no cause) — the shape of a pre-v9 beat line.
    #[must_use]
    pub const fn beat(archetype_label: u16) -> Self {
        Self::Beat {
            archetype_label,
            subject_civ: NO_CIV,
            tick: 0,
            cause: 0,
            object_civ: NO_CIV,
        }
    }
}

/// The committed render-state payload — mirrors `projection.rs` `RenderStateLine`.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct RenderStateView {
    /// The once-per-keyframe global / aggregate facts.
    pub global: GlobalRenderView,
    /// The per-cell aggregate map fields (SoA, each `Vec` `len == n_cells`).
    pub map: PerCellMapRenderView,
    /// The per-cell biosphere composition (one fixed-`K` slot projection per cell).
    pub biosphere: Vec<CellBiosphereRenderView>,
    /// The per-civilization group-level scalars.
    pub civs: Vec<CivRenderView>,
    /// The directional standing-relations matrix (`len == n_civ * n_civ`, `a * n_civ + b`).
    pub standing_relations: Vec<u8>,
    /// The bounded per-`(cell, civ)` knowledge-graph render summaries.
    pub knowledge: Vec<KnowledgeSummaryRenderView>,
    /// The bounded notable-figures cast (only FILLED slots).
    pub figures: Vec<FigureView>,
}

/// The once-per-keyframe global / aggregate render facts — mirrors `projection.rs` `GlobalRenderLine`.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct GlobalRenderView {
    /// Committed dynamical-activity scalar in `[0, 1]`.
    pub activity: f64,
    /// Committed open-catastrophe flag.
    pub catastrophe_open: bool,
    /// Committed tectonic mode (tag string — read VERBATIM).
    pub tectonic_mode: String,
    /// Committed climate mode (tag string — read VERBATIM).
    pub climate_mode: String,
    /// Committed planetary dynamo state (tag string — read VERBATIM).
    pub dynamo_state: String,
    /// Committed civilization count.
    pub n_civ: u32,
    /// Committed cell count.
    pub n_cells: u32,
    /// The aggregate atmospheric composition.
    pub atmosphere: AtmosphereRenderView,
    /// The world's hydrosphere (liquid surface-water budget; oceans render from it).
    pub hydrosphere: f64,
    /// The world's developmental ERA tag (peak stage on the civs-over-ages arc — e.g. "civilized").
    pub world_era: String,
    /// The planet-card framing placeholders.
    pub planet_card: PlanetCardView,
}

/// The aggregate atmospheric composition — mirrors `projection.rs` `AtmosphereRenderLine`.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct AtmosphereRenderView {
    /// Aggregate atmospheric volatile level.
    pub atmospheric_volatile: f64,
    /// The biogenic free-oxygen level.
    pub free_oxygen: f64,
    /// Aggregate atmospheric CO2 level.
    pub atmospheric_co2: f64,
    /// Mean committed surface pressure.
    pub mean_pressure: f64,
}

/// The once-per-run planet-card framing scalars — mirrors `projection.rs` `PlanetCardLine`
/// (DECISIONS D-056/D-062, `PLANET-CARD-SCALARS`, feed v3). The four scalars below are committed
/// render projections of the Star/Interior conserved-arm state (replacing the old `{modeled:false}`
/// placeholder, L89); they are READ verbatim and surfaced — the reader authors no kernel fact.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct PlanetCardView {
    /// `true` ⇒ the planet-card scalars below are modeled; genesis `false` ⇒ render "not modeled".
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

/// The per-cell aggregate map fields (SoA) — mirrors `projection.rs` `PerCellMapRenderLine`.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct PerCellMapRenderView {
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
    /// Per-cell nomad standing (`0.0` where none; `feed_schema_version >= 12`).
    #[serde(default)]
    pub nomads: Vec<f64>,
}

/// The per-cell biosphere composition — mirrors `projection.rs` `CellBiosphereRenderLine`.
#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
pub struct CellBiosphereRenderView {
    /// The cell's FILLED lineage slots ONLY (SPARSE — M75-SPARSE-BIOSPHERE). Empty slots are NOT
    /// emitted, so this `Vec` may be shorter than the committed fixed-`K` array (it is empty for a
    /// cell with no standing lineages). Each retained slot carries its original committed index in
    /// [`LineageRenderView::slot`] (slots appear in ascending original-index order), so a reader
    /// must LOOK UP the slot whose `.slot == focal_lineage` rather than index `slots[focal_lineage]`.
    pub slots: Vec<LineageRenderView>,
    /// The focal lineage slot index for this cell.
    pub focal_lineage: u32,
    /// The cell's aggregate producer biomass.
    pub producer_biomass: f64,
    /// The cell's aggregate heterotroph biomass.
    pub heterotroph_biomass: f64,
    // --- Focal-lineage ORGANISM DESCRIPTORS (roadmap #10, feed_schema_version >= 11). `#[serde(default)]`
    //     keeps the view tolerant if a field is absent (the version gate already rejects a stale record). ---
    /// The focal lineage's body plan tag (`none | radial | bilateral | modular`).
    #[serde(default)]
    pub body_plan: String,
    /// The focal lineage's body-size class tag (`none | micro | small | medium | large`).
    #[serde(default)]
    pub body_size: String,
    /// The focal lineage's metabolic-tempo tag (`none | slow | moderate | fast`).
    #[serde(default)]
    pub metabolic_tempo: String,
    /// The focal lineage's realized sense-modality bitset (16 bits).
    #[serde(default)]
    pub sense_modalities: u16,
    /// The focal lineage's group mind-type tag (`none | solitary | hive | diffuse`).
    #[serde(default)]
    pub mind_type: String,
    /// The cell's banded manipulator-capability tag (`none | limited | capable | dexterous`).
    #[serde(default)]
    pub manipulator: String,
}

/// One lineage-slot's group-level render projection — mirrors `projection.rs` `LineageRenderLine`.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct LineageRenderView {
    /// The slot's ORIGINAL index in the committed fixed-`K` lineage array (M75-SPARSE-BIOSPHERE) —
    /// disambiguates which committed slot this sparse projection corresponds to.
    pub slot: u32,
    /// The slot's trophic level.
    pub trophic: u8,
    /// The slot's standing population.
    pub population: f64,
    /// The slot's biomass proxy.
    pub biomass: f64,
    /// The aggregate trait distribution over the versioned trait basis.
    pub traits: Vec<f64>,
}

/// The per-civilization group-level scalars — mirrors `projection.rs` `CivRenderLine`.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct CivRenderView {
    /// The civ's qualitative civilization-state descriptor.
    pub state: CivStateView,
    /// The civ's collapse-scalar descriptor.
    pub collapse: CollapseScalarView,
    /// The civ's worldview / dogmatism cultural state at its home cell.
    pub belief: BeliefDescriptorView,
    /// The civ's committed dogmatism leaky-accumulator level at its home cell.
    pub dogmatism_accumulator: u8,
    /// The civ's realized capability set (a `[u64; basis.div_ceil(64)]` bitset projected as a `Vec`).
    pub capability: Vec<u64>,
    /// The civ's claimed-cell count.
    pub claimed_cell_count: u32,
    /// The civ's tool count (popcount of the capability union).
    pub tool_count: u32,
    /// The civ's per-civ population (D-062) — a stored `f64` COPY.
    pub population: f64,
    /// The civ's continuous cohesion in `[0, 1]` (D-136, `feed_schema_version >= 12`).
    #[serde(default)]
    pub cohesion: f64,
    /// The civ this one broke away from, or `None`.
    #[serde(default)]
    pub parent: Option<u16>,
    /// The civs this one is currently at war with, ascending.
    #[serde(default)]
    pub at_war_with: Vec<u16>,
}

/// The qualitative civilization-state descriptor — mirrors `projection.rs` `CivStateLine`.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct CivStateView {
    /// Institutional-development band (tag string — read VERBATIM).
    pub institutions: String,
    /// Social-cohesion band (tag string — read VERBATIM).
    pub cohesion: String,
    /// Complexity band (tag string — read VERBATIM).
    pub complexity: String,
    /// Coarse influence level.
    pub influence_level: u8,
    /// Lifecycle phase (tag string — read VERBATIM).
    pub phase: String,
    /// Surplus-reserve band (D-062; tag string — read VERBATIM).
    pub surplus_reserve: String,
    /// Life-expectancy band (D-062; tag string — read VERBATIM).
    pub life_expectancy: String,
    /// Founding tick (D-062) — `u32::MAX` for a not-yet-founded civ slot.
    pub founding_tick: u32,
}

/// The per-civ collapse-scalar descriptor — mirrors `projection.rs` `CollapseScalarLine`.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct CollapseScalarView {
    /// Collapse-severity band (tag string — read VERBATIM).
    pub severity: String,
    /// Survivor-fraction band (tag string — read VERBATIM).
    pub survivor_fraction: String,
    /// Final-population band (tag string — read VERBATIM).
    pub final_population: String,
    /// The ranked dominant-pressure vector (`pressures[0]` = the dominant pressure; tag strings).
    pub pressures: Vec<String>,
}

/// The belief worldview / dogmatism descriptor — mirrors `projection.rs` `BeliefDescriptorLine`.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct BeliefDescriptorView {
    /// Coarse qualitative worldview-component levels over the versioned basis.
    pub worldview: Vec<u8>,
    /// The civ's qualitative dogmatism band (tag string — read VERBATIM).
    pub dogmatism: String,
    /// The civ's qualitative cultural-distance band (tag string — read VERBATIM).
    pub cultural_distance: String,
    /// The civ's religion id (`0` = none / secular).
    pub religion: u16,
}

/// A bounded knowledge-graph render summary for one `(cell, civ)` — mirrors `projection.rs`
/// `KnowledgeSummaryRenderLine`.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct KnowledgeSummaryRenderView {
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
    /// A FIXED-WIDTH (sparse) sample of per-node `(band, sign, confirmation)` identities — mirrors
    /// `projection.rs` `KnowledgeSummaryRenderLine::top_nodes`.
    pub top_nodes: Vec<KnowledgeNodeIdentityView>,
}

/// A bounded per-node identity descriptor — mirrors `projection.rs` `KnowledgeNodeIdentityLine`.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct KnowledgeNodeIdentityView {
    /// The gate-fitted qualitative-strength band rank (`0` Unknown … `4` Strong).
    pub band: u8,
    /// The gate-fitted qualitative-sign rank (`0` Unknown, `1` Positive, `2` Negative).
    pub sign: u8,
    /// The confirmation-lifecycle rank (`0` Proposed, `1` Confirmed, `2` Overturned).
    pub confirmation: u8,
}

/// A FILLED notable-figures cast slot — mirrors `projection.rs` `FigureLine` (the internally-tagged
/// `#[serde(tag="kind")]` enum). The `kind` discriminator strings + payload field names ARE the feed
/// contract.
///
/// `Unknown` is the FORWARD-COMPATIBLE catch-all (`#[serde(other)]`): a `kind` this build does not
/// recognize deserializes to `Unknown` rather than failing the line (NF-7).
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(tag = "kind")]
pub enum FigureView {
    /// A currently-live notable figure.
    Live {
        /// Owning civilization index.
        civ: u16,
        /// Content-key placeholder (the figure's identity in the record's content order).
        content_key: u32,
        /// The macro-tick the figure was promoted at.
        promoted_at: u64,
        /// The figure's qualitative cultural role (tag string — read VERBATIM).
        role: String,
        /// The figure's qualitative prominence band (tag string — read VERBATIM).
        prominence: String,
    },
    /// A retired figure, referenced into the record by a small-integer record ref.
    Retired {
        /// The small-integer record reference (never a pointer).
        record_ref: u32,
    },
    /// FORWARD-COMPATIBLE catch-all: a figure `kind` this build does not recognize (NF-7).
    #[serde(other)]
    Unknown,
}

// =====================================================================================================
// The parsed record + the error type.
// =====================================================================================================

/// A fully parsed record: the [`HeaderView`] plus the ordered [`EventView`]s in FILE ORDER.
///
/// The construction is a deterministic fixed-order pass (header first, then events in file order), so
/// parsing the same record twice yields an identical [`RecordView`] (AC-P4-01). Convenience accessors
/// ([`RecordView::keyframes`] / [`RecordView::beats`]) project the event stream WITHOUT re-ordering it.
#[derive(Clone, Debug, PartialEq)]
pub struct RecordView {
    /// The leading header line.
    pub header: HeaderView,
    /// The events IN FILE ORDER (sparse — NF-4).
    pub events: Vec<EventView>,
}

impl RecordView {
    /// The committed keyframes, in file order (the re-render anchors).
    #[must_use]
    pub fn keyframes(&self) -> Vec<&EventView> {
        self.events
            .iter()
            .filter(|e| matches!(e, EventView::Keyframe { .. }))
            .collect()
    }

    /// The typed beats, in file order (the development-character / archetype stream).
    #[must_use]
    pub fn beats(&self) -> Vec<&EventView> {
        self.events
            .iter()
            .filter(|e| matches!(e, EventView::Beat { .. }))
            .collect()
    }
}

/// A record-read failure — a returned VALUE (NF-7), NEVER a panic / unwrap / expect.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FeedReadError {
    /// The input was empty (no lines at all).
    Empty,
    /// The first non-empty line was not a parseable header line (the leading line must be the header).
    NoHeader,
    /// A line failed to deserialize. `line_no` is 1-based (the header is line 1); `msg` is the
    /// serde_json error rendered to a string (it carries NO borrow — a returned value).
    MalformedLine {
        /// 1-based line number within the record.
        line_no: usize,
        /// The deserialize error, rendered.
        msg: String,
    },
    /// The record's `feed_schema_version` (the render key) does not match this build's supported
    /// version. The keyframe payload is NOT deserialized on a mismatch (the split gate — D-054).
    FeedSchemaMismatch {
        /// The version recorded in the header.
        recorded: u16,
        /// The version this build supports (the render key).
        supported: u16,
    },
    /// An underlying I/O read failed while STREAMING a record from a reader ([`read_window`] — the
    /// `&str` whole-record path cannot reach this). `msg` is the rendered `io::Error` (no borrow).
    Io {
        /// The rendered I/O error.
        msg: String,
    },
}

impl fmt::Display for FeedReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FeedReadError::Empty => write!(f, "empty record (no lines)"),
            FeedReadError::NoHeader => {
                write!(f, "record has no leading header line")
            }
            FeedReadError::MalformedLine { line_no, msg } => {
                write!(f, "malformed record line {line_no}: {msg}")
            }
            FeedReadError::FeedSchemaMismatch {
                recorded,
                supported,
            } => write!(
                f,
                "feed_schema_version mismatch: record is v{recorded}, this build supports v{supported}"
            ),
            FeedReadError::Io { msg } => write!(f, "I/O error streaming record: {msg}"),
        }
    }
}

impl std::error::Error for FeedReadError {}

/// The feed schema version (the render key) THIS build supports.
///
/// Sourced from `ages_constants::ConstantsTable::provisional().feed_schema_version` (currently 2) — the
/// render key the split gate compares (D-054). The reader READS this version; it never changes it.
#[must_use]
pub fn supported_feed_schema_version() -> u16 {
    ConstantsTable::provisional().feed_schema_version
}

/// Parse + version-gate a header line into a [`HeaderView`].
///
/// Deserializes `line` into a [`HeaderView`], then GATES on its `feed_schema_version` against
/// [`supported_feed_schema_version`] (the render key — D-054). A mismatch is refused as a
/// [`FeedReadError::FeedSchemaMismatch`] VALUE; the caller MUST NOT proceed to deserialize the
/// keyframe payload on a mismatch (`parse_record` enforces this — it gates BEFORE parsing events).
///
/// This shares the SAME parse + classification path as `parse_record`'s leading line (it delegates to
/// the private `parse_header_at` with the standalone line number 1), so a non-header `record`
/// discriminator is REJECTED here too (consistency with the in-record entry point).
///
/// The gate keys on `feed_schema_version` ALONE; a draw-schema / constants-content / build difference
/// in the header does NOT block the parse (NF-6 — only the render key gates a re-render).
///
/// # Errors
///
/// Returns [`FeedReadError::NoHeader`] if `line` is not header-shaped (not a JSON object, or an object
/// with no `record` discriminator field), [`FeedReadError::MalformedLine`] if `line` is record-shaped
/// but its discriminator is not `"header"` or it otherwise fails to deserialize into a header, or
/// [`FeedReadError::FeedSchemaMismatch`] if the header's render key does not match this build's.
pub fn parse_header(line: &str) -> Result<HeaderView, FeedReadError> {
    // Share the SAME parse + gate path as `parse_record`'s leading line (`parse_header_at`), so the
    // standalone and in-record entry points agree on EVERY discriminant — including the
    // `record == "header"` guard (a non-header record discriminator is REFUSED here too). The
    // standalone contract pins the physical line number to 1.
    parse_header_at(line, 1)
}

/// Parse a full NDJSON record into a [`RecordView`] — the fixed-order pass.
///
/// The pass: (1) skip leading blank lines; (2) the FIRST non-blank line is the header — parsed AND
/// version-gated by [`parse_header`] (a [`FeedReadError::FeedSchemaMismatch`] here STOPS the parse
/// BEFORE any event/keyframe payload is touched — the split gate, D-064(e)); (3) every subsequent
/// non-blank line is an event, deserialized IN FILE ORDER into an [`EventView`]. Order is preserved
/// exactly; nothing is re-sorted, so the SAME record always yields the SAME [`RecordView`] (AC-P4-01).
///
/// Blank lines are skipped (NDJSON tolerates a trailing newline / blank separators); an unrecognized
/// event `type` deserializes to [`EventView::Unknown`] (forward-compatible — NF-7), never an error.
///
/// # Errors
///
/// Returns [`FeedReadError::Empty`] (no lines), [`FeedReadError::NoHeader`] (the leading line is not a
/// header), [`FeedReadError::FeedSchemaMismatch`] (render-key mismatch), or
/// [`FeedReadError::MalformedLine`] (a line failed to deserialize).
pub fn parse_record(ndjson: &str) -> Result<RecordView, FeedReadError> {
    // Enumerate with 1-based physical line numbers so a MalformedLine points at the real line. We keep
    // the physical index even across skipped blank lines (a blank line still consumes a line number).
    let mut lines = ndjson.lines().enumerate().map(|(i, l)| (i + 1, l));

    // (1) The header: the FIRST non-blank line.
    let header = loop {
        match lines.next() {
            None => return Err(FeedReadError::Empty),
            Some((line_no, raw)) => {
                if raw.trim().is_empty() {
                    continue;
                }
                // Parse + GATE before touching any event payload (the split gate).
                break parse_header_at(raw, line_no)?;
            }
        }
    };

    // (3) The events, IN FILE ORDER.
    let mut events = Vec::new();
    for (line_no, raw) in lines {
        if raw.trim().is_empty() {
            continue;
        }
        let event: EventView =
            serde_json::from_str(raw).map_err(|e| FeedReadError::MalformedLine {
                line_no,
                msg: e.to_string(),
            })?;
        events.push(event);
    }

    Ok(RecordView { header, events })
}

/// A bounded sliding WINDOW over a record's event stream (CONT-STREAMING).
///
/// The header is ALWAYS retained; of the event stream only the most recent `capacity` events are kept
/// in a ring buffer ([`VecDeque`]), so reading a CONTINUOUS / unbounded record (CONT-LOOP — a run with
/// no fixed length) uses O(`capacity`) memory, NOT O(record). [`FeedWindow::dropped`] counts events that
/// slid out the FRONT, so a consumer (the TUI live view) can tell the window is a TAIL of the history,
/// not the whole record. Deterministic: the read path stays clock/RNG/`HashMap`-free and the ring
/// preserves file order, so streaming the same bytes yields the same window (AC-P4-01).
#[derive(Clone, Debug, PartialEq)]
pub struct FeedWindow {
    /// The leading header line (always retained, regardless of `capacity`).
    pub header: HeaderView,
    /// The ring-buffer bound — the maximum number of events retained.
    pub capacity: usize,
    /// The most-recent `≤ capacity` events, IN FILE ORDER (oldest first).
    events: VecDeque<EventView>,
    /// How many events slid out the FRONT of the window (a TAIL indicator: `> 0` ⇒ history was dropped).
    dropped: u64,
}

impl FeedWindow {
    /// The retained events (the most-recent `≤ capacity`), in file order (oldest → newest).
    pub fn events(&self) -> impl Iterator<Item = &EventView> {
        self.events.iter()
    }

    /// The retained keyframes, in file order (the re-render anchors within the window).
    #[must_use]
    pub fn keyframes(&self) -> Vec<&EventView> {
        self.events
            .iter()
            .filter(|e| matches!(e, EventView::Keyframe { .. }))
            .collect()
    }

    /// The retained beats, in file order (the development-character / archetype stream).
    #[must_use]
    pub fn beats(&self) -> Vec<&EventView> {
        self.events
            .iter()
            .filter(|e| matches!(e, EventView::Beat { .. }))
            .collect()
    }

    /// The MOST RECENT retained keyframe — the live render anchor for the TUI, if the window holds one.
    #[must_use]
    pub fn latest_keyframe(&self) -> Option<&EventView> {
        self.events
            .iter()
            .rev()
            .find(|e| matches!(e, EventView::Keyframe { .. }))
    }

    /// Count of events that slid out the FRONT of the window (`> 0` ⇒ the window is a TAIL, not the
    /// whole event history — the record was longer than `capacity`).
    #[must_use]
    pub fn dropped(&self) -> u64 {
        self.dropped
    }

    /// Total events that streamed through = [`Self::dropped`] + the retained count. The full event
    /// count of the record so far, even though only a window is held in memory.
    #[must_use]
    pub fn total_events(&self) -> u64 {
        self.dropped + self.events.len() as u64
    }
}

/// Stream a record from a line reader, retaining only a bounded WINDOW of the most recent events
/// (CONT-STREAMING) — the read-side counterpart to the streaming WRITE path (the edge writes each event
/// as it is produced over a bounded channel; nothing accumulates).
///
/// Reads the header (parsed AND version-gated EXACTLY as [`parse_record`] — the split gate stops the
/// stream before any event payload on a [`FeedReadError::FeedSchemaMismatch`]), then folds every
/// subsequent line into a `capacity`-bounded ring buffer. Memory is O(`capacity`) regardless of record
/// length, so a continuous run's ever-growing record is consumable by the TUI WITHOUT loading it whole.
/// `capacity == 0` retains no events (a pure pass that still counts the stream via
/// [`FeedWindow::total_events`]).
///
/// This complements [`parse_record`] (kept for FINITE records — tests, the finite reproduce/re-render
/// path — where the whole event vector is wanted); it does NOT replace it.
///
/// # Errors
///
/// Returns [`FeedReadError::Empty`] (no non-blank lines), [`FeedReadError::NoHeader`] (leading line is
/// not a header), [`FeedReadError::FeedSchemaMismatch`] (render-key mismatch — before any event is
/// read), [`FeedReadError::MalformedLine`] (a line failed to deserialize), or [`FeedReadError::Io`] (an
/// underlying read failed).
pub fn read_window<R: BufRead>(reader: R, capacity: usize) -> Result<FeedWindow, FeedReadError> {
    let mut header: Option<HeaderView> = None;
    let mut events: VecDeque<EventView> = VecDeque::new();
    let mut dropped: u64 = 0;

    for (idx, line) in reader.lines().enumerate() {
        let line_no = idx + 1;
        let raw = line.map_err(|e| FeedReadError::Io { msg: e.to_string() })?;
        if raw.trim().is_empty() {
            continue;
        }
        // The FIRST non-blank line is the header — parsed + version-gated BEFORE any event payload is
        // touched (the split gate, D-064(e)), identical to `parse_record`.
        if header.is_none() {
            header = Some(parse_header_at(&raw, line_no)?);
            continue;
        }
        let event: EventView =
            serde_json::from_str(&raw).map_err(|e| FeedReadError::MalformedLine {
                line_no,
                msg: e.to_string(),
            })?;
        if capacity == 0 {
            dropped += 1;
            continue;
        }
        if events.len() == capacity {
            // The ring is full: the oldest event slides out the front (it is DROPPED, counted).
            events.pop_front();
            dropped += 1;
        }
        events.push_back(event);
    }

    header.map_or(Err(FeedReadError::Empty), |header| {
        Ok(FeedWindow {
            header,
            capacity,
            events,
            dropped,
        })
    })
}

/// A minimal typed probe of the leading line's `record` DISCRIMINATOR only — just enough to tell a
/// genuinely-absent header (a line with NO `record` field, e.g. an event line) from a record-shaped
/// line whose discriminator is present-but-wrong / malformed (a CORRUPT header). It is a typed struct
/// (NOT `serde_json::Value`), so the read path stays Map-free and order-independent (AC-P4-01). serde
/// IGNORES unknown fields by default, so this deserializes off ANY JSON object.
#[derive(serde::Deserialize)]
struct HeaderDiscriminator {
    /// The `record` discriminator, if present. `None` ⇒ no `record` key at all (not header-shaped).
    record: Option<String>,
}

/// Parse + version-gate the header at a specific physical line number (so `parse_record` reports the
/// real line on a malformed leading line; `parse_header` pins it to line 1).
///
/// Failure classification (NF-7 — all VALUES, never a panic):
/// - the line is not a JSON object at all, OR is an object WITHOUT a `record` discriminator field
///   (e.g. an event line `{"type":...}`, or `{"foo":1}`) ⇒ [`FeedReadError::NoHeader`] (a genuinely
///   absent header — the leading line simply is not a header line);
/// - the line IS a record-shaped object (it HAS a `record` field) but its discriminator is not
///   `"header"`, OR it fails to deserialize into a full [`HeaderView`] (a corrupt / wrong header) ⇒
///   [`FeedReadError::MalformedLine`] (header-shaped but invalid — distinct from a missing header);
/// - the render key does not match ⇒ [`FeedReadError::FeedSchemaMismatch`].
fn parse_header_at(line: &str, line_no: usize) -> Result<HeaderView, FeedReadError> {
    // (1) Peek the discriminator to classify "absent header" vs "corrupt header". A line that is not a
    // JSON object (or is an object without a `record` key) is NOT a header line → NoHeader.
    let discriminator: HeaderDiscriminator = match serde_json::from_str(line) {
        Ok(d) => d,
        Err(_) => return Err(FeedReadError::NoHeader),
    };
    match discriminator.record.as_deref() {
        // No `record` field at all: a genuinely-absent header (e.g. an event line).
        None => return Err(FeedReadError::NoHeader),
        // A record-shaped line whose discriminator is present but not "header": a corrupt/wrong header.
        Some(tag) if tag != "header" => {
            return Err(FeedReadError::MalformedLine {
                line_no,
                msg: format!("leading line is record-shaped but its discriminator is {tag:?}, not \"header\""),
            });
        }
        Some(_) => {}
    }

    // (2) It IS a `record:"header"` line — deserialize the full header. A field-shape failure now is a
    // CORRUPT header (the discriminator already proved header intent), so it is MalformedLine.
    let header: HeaderView =
        serde_json::from_str(line).map_err(|e| FeedReadError::MalformedLine {
            line_no,
            msg: e.to_string(),
        })?;

    // (3) Gate on the render key (split gate — D-054).
    let supported = supported_feed_schema_version();
    if header.feed_schema_version != supported {
        return Err(FeedReadError::FeedSchemaMismatch {
            recorded: header.feed_schema_version,
            supported,
        });
    }
    Ok(header)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp
)]
mod tests {
    use super::*;

    /// Generate a REAL stored record to parse. Tellings cannot depend on the edge at the LIB level
    /// (the structural firewall), so the fixture is generated in the TEST target via the
    /// `ages-cli` DEV-dependency — its `run_to_bytes` writes the canonical NDJSON via the edge's ONE
    /// shared projection. A dev-dep does NOT enter the lib's structural-absence surface (`cargo tree -p
    /// ages-tellings -e normal` omits dev-deps), so this keeps the firewall intact (D-064).
    fn real_record() -> String {
        // A small multi-step run exercises the header + a keyframe stream + beats/terminal.
        let bytes = ages_cli::run_to_bytes(
            7,
            Some(16),
            ages_cli::DEFAULT_STEPS,
            ages_cli::ConstantsProfile::Default,
        )
        .unwrap();
        String::from_utf8(bytes).unwrap()
    }

    /// A minimal hand-written header line at the SUPPORTED feed version, with the given overrides
    /// spliced in. Built from the projection.rs field set (so it round-trips through `HeaderView`).
    fn header_line(feed_schema_version: u16, draw_schema_version: u16) -> String {
        format!(
            r#"{{"record":"header","header_schema_version":1,"seed":7,"n_cells":16,"planet_radius":6371000.0,"step_floor":1.0,"reduction_partition_count":1,"engine_order_version":1,"draw_schema_version":{draw_schema_version},"constants_content_fp":123,"build_platform_fp":456,"feed_schema_version":{feed_schema_version}}}"#
        )
    }

    #[test]
    fn supported_version_is_feed_v12() {
        // The render key this build gates on is the provisional table's feed_schema_version (= 12 after
        // the D-136 civ-detail bump; 11 after the organism descriptors; 10 after `orography`).
        assert_eq!(supported_feed_schema_version(), 12);
    }

    // ----- AC-P4-01: round-trip / determinism on a REAL record -----------------------------------

    #[test]
    fn parses_a_real_record_into_header_and_ordered_events() {
        let text = real_record();
        let rec = parse_record(&text).expect("a real record parses");
        assert_eq!(rec.header.record, "header");
        assert_eq!(rec.header.seed, 7);
        assert_eq!(rec.header.n_cells, 16);
        // The render key on a freshly-written record matches this build (v3).
        assert_eq!(
            rec.header.feed_schema_version,
            supported_feed_schema_version()
        );
        // The event stream is non-empty and the run terminates (RunEnd or RunAborted is the last
        // meaningful event); at least one keyframe anchors the re-render.
        assert!(!rec.events.is_empty(), "a run emits events");
        assert!(
            !rec.keyframes().is_empty(),
            "a run emits at least one keyframe anchor"
        );
    }

    #[test]
    fn parsing_the_same_record_twice_yields_identical_views() {
        // AC-P4-01: the read path is a deterministic pure pass (deserialize-into-typed-struct, no
        // serde_json::Map, no clock/RNG/HashMap) — the SAME record parses to IDENTICAL views.
        let text = real_record();
        let a = parse_record(&text).expect("a");
        let b = parse_record(&text).expect("b");
        assert_eq!(a, b, "parsing the same record twice is identical");
    }

    #[test]
    fn parse_is_independent_of_json_key_order() {
        // Deserialize-into-typed-struct is ORDER-INDEPENDENT: a header with its keys in a DIFFERENT
        // order parses to the SAME HeaderView (proving no serde_json::Map reordering hazard on read).
        let canonical = header_line(12, 1);
        // Same fields, reversed-ish order (record + feed_schema_version moved around).
        let shuffled = r#"{"feed_schema_version":12,"seed":7,"n_cells":16,"build_platform_fp":456,"constants_content_fp":123,"draw_schema_version":1,"engine_order_version":1,"reduction_partition_count":1,"step_floor":1.0,"planet_radius":6371000.0,"header_schema_version":1,"record":"header"}"#;
        assert_eq!(
            parse_header(&canonical).unwrap(),
            parse_header(shuffled).unwrap(),
            "key order does not change the parsed view"
        );
    }

    // ----- The version gate (D-054 / D-064(e)) ----------------------------------------------------

    #[test]
    fn version_mismatch_is_refused_as_a_value() {
        // A header at feed v1 (≠ the supported version) is REFUSED as a FeedSchemaMismatch VALUE — never
        // a panic, and the keyframe payload is NOT parsed (the split gate stops at the header).
        let line = header_line(1, 1);
        let err = parse_header(&line).unwrap_err();
        assert_eq!(
            err,
            FeedReadError::FeedSchemaMismatch {
                recorded: 1,
                supported: 12,
            }
        );
        // parse_record gates at the header too — a v1 record never reaches event parsing.
        let record = format!("{line}\n{{\"type\":\"RunEnd\"}}");
        assert_eq!(
            parse_record(&record).unwrap_err(),
            FeedReadError::FeedSchemaMismatch {
                recorded: 1,
                supported: 12,
            }
        );
    }

    #[test]
    fn matching_version_parses() {
        // A header at the supported feed version parses cleanly.
        let line = header_line(12, 1);
        let h = parse_header(&line).expect("matching version parses");
        assert_eq!(h.feed_schema_version, 12);
    }

    #[test]
    fn only_feed_schema_version_gates_not_the_reproduce_axes() {
        // D-054: a record differing ONLY in a REPRODUCE axis (e.g. draw_schema_version) STILL parses —
        // the gate keys on feed_schema_version (the render key) ALONE, never the full reproduce key.
        let base = header_line(12, 1);
        let other_draw = header_line(12, 999); // different draw-schema, SAME feed version
        let h_base = parse_header(&base).expect("base parses");
        let h_other =
            parse_header(&other_draw).expect("a draw-schema difference does NOT block render");
        assert_ne!(h_base.draw_schema_version, h_other.draw_schema_version);
        assert_eq!(h_base.feed_schema_version, h_other.feed_schema_version);
    }

    // ----- Robustness (NF-7) ----------------------------------------------------------------------

    #[test]
    fn empty_input_is_empty_error() {
        assert_eq!(parse_record("").unwrap_err(), FeedReadError::Empty);
        // Whitespace-only / blank-only input is also Empty (no header line found).
        assert_eq!(parse_record("\n\n   \n").unwrap_err(), FeedReadError::Empty);
    }

    #[test]
    fn missing_header_is_no_header_error() {
        // A leading line that is not a header (e.g. an event line first) → NoHeader.
        let record = "{\"type\":\"RunEnd\"}\n";
        assert_eq!(parse_record(record).unwrap_err(), FeedReadError::NoHeader);
        // A leading object that is not even header-shaped → NoHeader (not a panic).
        assert_eq!(
            parse_record("{\"foo\":1}\n").unwrap_err(),
            FeedReadError::NoHeader
        );
    }

    #[test]
    fn parse_header_rejects_a_non_header_record_discriminator() {
        // FINDING #2: the public `parse_header` is consistent with `parse_header_at` — a record-shaped
        // line whose discriminator is present-but-not-"header" is REJECTED (not silently parsed). It is
        // header-SHAPED but wrong, so the classification is MalformedLine (distinct from an absent
        // header), pinned at line 1 (the standalone contract). NF-7: a returned VALUE, never a panic.
        let not_header = r#"{"record":"event","type":"RunEnd"}"#;
        match parse_header(not_header).unwrap_err() {
            FeedReadError::MalformedLine { line_no, msg } => {
                assert_eq!(line_no, 1);
                // The classification is via the DISCRIMINATOR guard (`tag != "header"`), which produces
                // this DISTINCTIVE message. A `tag != "header"` → `false` mutant would instead fall
                // through to the full-header deserialize and yield a generic serde error message — so
                // pinning the discriminator-guard message kills that mutant (the two paths are otherwise
                // both MalformedLine at line 1).
                assert!(
                    msg.contains("record-shaped but its discriminator is")
                        && msg.contains("\"event\""),
                    "the discriminator-guard message must name the wrong tag, got: {msg}"
                );
            }
            other => panic!("expected MalformedLine, got {other:?}"),
        }
        // A genuinely-absent header (no `record` field at all) stays NoHeader, even via `parse_header`.
        assert_eq!(
            parse_header(r#"{"type":"RunEnd"}"#).unwrap_err(),
            FeedReadError::NoHeader
        );
    }

    #[test]
    fn corrupt_but_header_shaped_leading_line_is_malformed_not_no_header() {
        // FINDING #5: distinguish a record-shaped leading line whose discriminator is wrong from a
        // genuinely-absent header. A line with a present `record` field whose value is not "header" is a
        // CORRUPT header → MalformedLine (the discriminator proved header intent), NOT NoHeader. Verify
        // via BOTH entry points (parse_header pins line 1; parse_record reports the real line).
        let corrupt = r#"{"record":"hedaer","header_schema_version":1,"feed_schema_version":2}"#;
        match parse_header(corrupt).unwrap_err() {
            FeedReadError::MalformedLine { line_no, .. } => assert_eq!(line_no, 1),
            other => panic!("expected MalformedLine, got {other:?}"),
        }
        match parse_record(&format!("{corrupt}\n")).unwrap_err() {
            FeedReadError::MalformedLine { line_no, .. } => assert_eq!(line_no, 1),
            other => panic!("expected MalformedLine, got {other:?}"),
        }
        // Contrast: a leading line that is NOT record-shaped (no `record` key) is the absent-header case.
        assert_eq!(
            parse_record("{\"foo\":1}\n").unwrap_err(),
            FeedReadError::NoHeader
        );
    }

    #[test]
    fn malformed_event_line_is_a_returned_value_with_line_no() {
        // A malformed event line returns MalformedLine (a VALUE, never a panic), with the 1-based line.
        let line = header_line(12, 1);
        let record = format!("{line}\nthis is not json");
        match parse_record(&record).unwrap_err() {
            FeedReadError::MalformedLine { line_no, .. } => assert_eq!(line_no, 2),
            other => panic!("expected MalformedLine, got {other:?}"),
        }
    }

    #[test]
    fn unknown_event_tag_parses_to_unknown_without_panic() {
        // FORWARD-COMPATIBLE: an event `type` this build does not recognize deserializes to
        // EventView::Unknown (NF-7) — the record still parses, no panic.
        let line = header_line(12, 1);
        let record = format!("{line}\n{{\"type\":\"SomeFutureEvent\",\"payload\":42}}");
        let rec = parse_record(&record).expect("forward-compatible parse");
        assert_eq!(rec.events, vec![EventView::Unknown]);
    }

    #[test]
    fn unknown_figure_kind_parses_to_unknown_without_panic() {
        // FORWARD-COMPATIBLE: a figure `kind` this build does not recognize → FigureView::Unknown.
        let line = header_line(12, 1);
        // A keyframe whose figures carry a future `kind` — the rest of the render-state is minimal.
        let kf = r#"{"type":"Keyframe","macro_tick":0,"epoch":"sterile_quiescent","render_state":{"global":{"activity":0.0,"catastrophe_open":false,"tectonic_mode":"mobile","climate_mode":"temperate","dynamo_state":"off","n_civ":0,"n_cells":0,"atmosphere":{"atmospheric_volatile":0.0,"free_oxygen":0.0,"atmospheric_co2":0.0,"mean_pressure":0.0},"hydrosphere":0.0,"world_era":"lifeless","planet_card":{"modeled":true,"moon_count":2,"axial_obliquity_deg":23.5,"day_length":24.0,"orbital_period":365.0}},"map":{"surface_temp":[],"albedo":[],"pressure":[],"sea_level":[],"continental_area":[],"radiation_dose":[],"mineral_stocks":[],"nutrient":[],"gpp":[],"population":[],"carrying_capacity":[],"influence_peak":[],"influence_owner":[],"mortality":[]},"biosphere":[],"civs":[],"standing_relations":[],"knowledge":[],"figures":[{"kind":"FutureFigure","x":1}]}}"#;
        let record = format!("{line}\n{kf}");
        let rec = parse_record(&record).expect("forward-compatible figure parse");
        match &rec.events[0] {
            EventView::Keyframe { render_state, .. } => {
                assert_eq!(render_state.figures, vec![FigureView::Unknown]);
            }
            other => panic!("expected Keyframe, got {other:?}"),
        }
    }

    // ----- Faithful parse: a populated keyframe round-trips with correct values -------------------

    #[test]
    fn populated_keyframe_round_trips_with_correct_values() {
        // A populated keyframe (global / map / biosphere / civs / knowledge / figures) parses into the
        // view with correct values — spot-check the civ scalars, capability, and knowledge counts.
        let line = header_line(12, 1);
        let kf = r#"{"type":"Keyframe","macro_tick":42,"epoch":"civilizational","render_state":{"global":{"activity":0.625,"catastrophe_open":true,"tectonic_mode":"mobile","climate_mode":"snowball","dynamo_state":"on","n_civ":1,"n_cells":2,"atmosphere":{"atmospheric_volatile":0.1,"free_oxygen":0.2,"atmospheric_co2":0.3,"mean_pressure":1.0},"hydrosphere":0.0,"world_era":"civilized","planet_card":{"modeled":true,"moon_count":2,"axial_obliquity_deg":23.5,"day_length":24.0,"orbital_period":365.0}},"map":{"surface_temp":[288.5,300.25],"albedo":[0.1,0.2],"pressure":[1.0,1.5],"sea_level":[0.0,0.0],"continental_area":[0.0,0.0],"radiation_dose":[0.0,0.0],"mineral_stocks":[0.0,0.0],"nutrient":[0.0,0.0],"gpp":[0.4,0.5],"population":[0.0,0.0],"carrying_capacity":[0.4,0.5],"influence_peak":[0,1],"influence_owner":[-1,0],"mortality":[0.01,0.02]},"biosphere":[{"slots":[{"slot":0,"trophic":0,"population":1.0,"biomass":1.0,"traits":[0.5]}],"focal_lineage":0,"producer_biomass":1.0,"heterotroph_biomass":0.0}],"civs":[{"state":{"institutions":"developed","cohesion":"nascent","complexity":"nascent","influence_level":2,"phase":"mature","surplus_reserve":"surplus","life_expectancy":"high","founding_tick":12},"collapse":{"severity":"severe","survivor_fraction":"few","final_population":"low","pressures":["social_fracture","none"]},"belief":{"worldview":[1,2,3],"dogmatism":"high","cultural_distance":"low","religion":7},"dogmatism_accumulator":5,"capability":[255,0],"claimed_cell_count":2,"tool_count":8,"population":1234.5}],"standing_relations":[0],"knowledge":[{"confirmed":3,"overturned":1,"proposed":2,"mythologized":1,"corrupted":0,"unease":2,"entrenchment":1,"depends_on_edges":4,"refines_edges":1,"contradicts_edges":2,"derived_channels":3,"max_depth":2,"derived_node_count":2,"top_nodes":[{"band":4,"sign":1,"confirmation":1},{"band":2,"sign":2,"confirmation":0}]}],"figures":[{"kind":"Live","civ":3,"content_key":99,"promoted_at":12,"role":"prophet","prominence":"epochal"},{"kind":"Retired","record_ref":77}]}}"#;
        let record = format!("{line}\n{kf}");
        let rec = parse_record(&record).expect("populated keyframe parses");
        let EventView::Keyframe {
            macro_tick,
            epoch,
            render_state,
        } = &rec.events[0]
        else {
            panic!("expected a Keyframe");
        };
        assert_eq!(*macro_tick, 42);
        assert_eq!(epoch, "civilizational");

        // Global + tag strings read VERBATIM.
        assert_eq!(render_state.global.activity, 0.625);
        assert!(render_state.global.catastrophe_open);
        assert_eq!(render_state.global.tectonic_mode, "mobile");
        assert_eq!(render_state.global.climate_mode, "snowball");
        assert_eq!(render_state.global.dynamo_state, "on");
        assert_eq!(render_state.global.n_civ, 1);
        assert_eq!(render_state.global.n_cells, 2);
        assert_eq!(render_state.global.atmosphere.free_oxygen, 0.2);
        // PLANET-CARD-SCALARS (D-056/D-062, feed v3+): the 4 modeled scalars parse VERBATIM.
        let pc = &render_state.global.planet_card;
        assert!(pc.modeled);
        assert_eq!(pc.moon_count, 2);
        assert_eq!(pc.axial_obliquity_deg, 23.5);
        assert_eq!(pc.day_length, 24.0);
        assert_eq!(pc.orbital_period, 365.0);

        // Map SoA (the f64 stream): values + zmij-exact floats round-trip.
        assert_eq!(render_state.map.surface_temp, vec![288.5, 300.25]);
        assert_eq!(render_state.map.albedo[1], 0.2);
        assert_eq!(render_state.map.influence_peak, vec![0, 1]);
        assert_eq!(render_state.map.influence_owner, vec![-1, 0]);

        // Biosphere: SPARSE filled-slot vec per cell (M75-SPARSE-BIOSPHERE) — each slot carries its
        // original committed index.
        assert_eq!(render_state.biosphere.len(), 1);
        assert_eq!(render_state.biosphere[0].slots[0].slot, 0);
        assert_eq!(render_state.biosphere[0].slots[0].trophic, 0);
        assert_eq!(render_state.biosphere[0].slots[0].traits, vec![0.5]);

        // Civ scalars (D-062) + capability + the tag strings.
        let civ = &render_state.civs[0];
        assert_eq!(civ.state.institutions, "developed");
        assert_eq!(civ.state.phase, "mature");
        assert_eq!(civ.state.surplus_reserve, "surplus");
        assert_eq!(civ.state.life_expectancy, "high");
        assert_eq!(civ.state.founding_tick, 12);
        assert_eq!(civ.collapse.severity, "severe");
        assert_eq!(civ.collapse.pressures, vec!["social_fracture", "none"]);
        assert_eq!(civ.belief.dogmatism, "high");
        assert_eq!(civ.belief.religion, 7);
        assert_eq!(civ.capability, vec![255, 0]);
        assert_eq!(civ.tool_count, 8);
        assert_eq!(civ.population, 1234.5);

        // Knowledge counts.
        let k = &render_state.knowledge[0];
        assert_eq!(k.confirmed, 3);
        assert_eq!(k.overturned, 1);
        assert_eq!(k.proposed, 2);
        assert_eq!(k.entrenchment, 1);
        // Knowledge-graph TOPOLOGY (PROJ-KNOWLEDGE-GRAPH, feed v5): edges / derived / depth / the
        // per-node band-sign-confirmation sample parse VERBATIM (the previously-dead structure).
        assert_eq!(k.depends_on_edges, 4);
        assert_eq!(k.refines_edges, 1);
        assert_eq!(k.contradicts_edges, 2);
        assert_eq!(k.derived_channels, 3);
        assert_eq!(k.max_depth, 2);
        assert_eq!(k.derived_node_count, 2);
        assert_eq!(k.top_nodes.len(), 2);
        assert_eq!(
            k.top_nodes[0],
            KnowledgeNodeIdentityView {
                band: 4,
                sign: 1,
                confirmation: 1
            }
        );
        assert_eq!(k.top_nodes[1].sign, 2);

        // Figures: a Live + a Retired slot.
        assert_eq!(render_state.figures.len(), 2);
        assert_eq!(
            render_state.figures[0],
            FigureView::Live {
                civ: 3,
                content_key: 99,
                promoted_at: 12,
                role: "prophet".to_string(),
                prominence: "epochal".to_string(),
            }
        );
        assert_eq!(
            render_state.figures[1],
            FigureView::Retired { record_ref: 77 }
        );
    }

    /// Generate a keyframe record line from the REAL edge producer, closing the both-sides-hand-edited
    /// hole on the civ/figure sub-tree. We hand-seed a `WorldState` that HAS civs + figures populated
    /// (mirroring `crates/edge/src/projection.rs`'s `seeded_render_state` / `filled_figure_slots`
    /// tests), build its committed `RenderState`, then run it through edge's REAL `project_event` (the
    /// SAME projection production uses for the on-disk record) and serialize the resulting DTO with
    /// `serde_json`. Parsing THAT generated text — rather than a hand-written fixture — makes the test
    /// load-bearing: a producer-side field-name / tag drift in `projection.rs` now FAILS this reader
    /// test. `ages-edge` is a `[dev-dependencies]` entry ONLY (it never enters the lib's
    /// structural-absence surface — `cargo tree -p ages-tellings -e normal` omits dev-deps and shows NO
    /// ages-edge, keeping AC-P4-03 intact).
    fn edge_generated_keyframe_line() -> String {
        // A small populated committed world (2 cells, 1 civ) exercising the civ + figure sub-trees.
        let mut w = ages_world::WorldState::with_dims(2, 1);
        // Per-cell map fields (the f64 stream the keyframe carries).
        w.surface_temp = vec![288.5, 300.25];
        w.albedo = vec![0.1, 0.2];
        // Per-civ qualitative state — the civ sub-tree we round-trip.
        w.civ_state[0].phase = ages_world::CivPhase::Mature;
        w.civ_state[0].institutions = ages_world::CivBand::Developed;
        w.civ_state[0].surplus_reserve = ages_world::SurplusReserveBand::Surplus;
        w.civ_state[0].life_expectancy = ages_world::LifeExpectancyBand::High;
        w.civ_state[0].founding_tick = 12;
        w.collapse[0].severity = ages_world::CollapseSeverity::Severe;
        w.collapse[0].pressures[0] = ages_world::PressureKind::SocialFracture;
        w.belief[0].dogmatism = ages_world::BeliefIntensity::High;
        w.belief[0].religion = 7;
        // Seed one Live and one Retired figure into the cast (the rest stay Empty → omitted).
        assert!(w.figures.set(
            0,
            ages_world::FigureSlot::Live(ages_world::FigureState {
                civ: 0,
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
        let render_state = ages_world::RenderState::from_committed(&w);
        let event = ages_world::Event::Keyframe(ages_world::Keyframe {
            macro_tick: 42,
            epoch: ages_world::CommittedEpochClass::Civilizational,
            render_state,
        });
        // The REAL edge producer (the same projection production uses), serialized to a canonical line.
        let line = ages_edge::project_event(&event);
        serde_json::to_string(&line).expect("edge DTO serializes")
    }

    #[test]
    fn edge_generated_populated_keyframe_round_trips() {
        // FINDING #1: a populated-civ/figure keyframe produced by the REAL edge `project_event` parses
        // back through `parse_record` with the SEEDED values intact. This closes the
        // "both-sides-hand-edited" hole: a producer/reader field-name or tag drift now fails here.
        let header = header_line(12, 1);
        let kf = edge_generated_keyframe_line();
        let record = format!("{header}\n{kf}");
        let rec = parse_record(&record).expect("edge-generated keyframe parses");
        let EventView::Keyframe {
            macro_tick,
            epoch,
            render_state,
        } = &rec.events[0]
        else {
            panic!("expected a Keyframe");
        };
        assert_eq!(*macro_tick, 42);
        assert_eq!(epoch, "civilizational");

        // Map SoA produced by the edge round-trips with exact f64 values.
        assert_eq!(render_state.map.surface_temp, vec![288.5, 300.25]);
        assert_eq!(render_state.map.albedo, vec![0.1, 0.2]);

        // The civ sub-tree (the producer/reader contract under test): one civ with the seeded bands.
        assert_eq!(render_state.global.n_civ, 1);
        assert_eq!(render_state.civs.len(), 1);
        let civ = &render_state.civs[0];
        assert_eq!(civ.state.phase, "mature");
        assert_eq!(civ.state.institutions, "developed");
        assert_eq!(civ.state.surplus_reserve, "surplus");
        assert_eq!(civ.state.life_expectancy, "high");
        assert_eq!(civ.state.founding_tick, 12);
        assert_eq!(civ.collapse.severity, "severe");
        assert_eq!(civ.collapse.pressures[0], "social_fracture");
        assert_eq!(civ.belief.dogmatism, "high");
        assert_eq!(civ.belief.religion, 7);

        // The figures cast (the second half of the contract under test): a Live + a Retired slot,
        // ONLY the FILLED slots (Empty omitted by the edge), with the seeded values.
        assert_eq!(render_state.figures.len(), 2);
        assert_eq!(
            render_state.figures[0],
            FigureView::Live {
                civ: 0,
                content_key: 99,
                promoted_at: 12,
                role: "prophet".to_string(),
                prominence: "epochal".to_string(),
            }
        );
        assert_eq!(
            render_state.figures[1],
            FigureView::Retired { record_ref: 77 }
        );
    }

    #[test]
    fn edge_generated_civ_detail_and_pair_beat_round_trip() {
        let mut w = ages_world::WorldState::with_dims(2, 2);
        w.civ_cohesion = vec![0.5, 0.875];
        w.civ_parent[1] = 0;
        w.civ_war_since[1] = 9;
        let keyframe = ages_world::Event::Keyframe(ages_world::Keyframe {
            macro_tick: 10,
            epoch: ages_world::CommittedEpochClass::Civilizational,
            render_state: ages_world::RenderState::from_committed(&w),
        });
        let pair = ages_world::Event::Beat(ages_world::BeatKind::civ_pair(
            0x510C,
            11,
            1,
            0,
            ages_world::CAUSE_NONE,
        ));
        let line = |e: &ages_world::Event| {
            serde_json::to_string(&ages_edge::project_event(e)).expect("edge DTO serializes")
        };
        let record = format!(
            "{}\n{}\n{}",
            header_line(12, 1),
            line(&keyframe),
            line(&pair)
        );
        let rec = parse_record(&record).expect("edge-generated record parses");
        let EventView::Keyframe { render_state, .. } = &rec.events[0] else {
            panic!("expected a Keyframe");
        };
        assert_eq!(render_state.civs[0].cohesion, 0.5);
        assert_eq!(render_state.civs[1].cohesion, 0.875);
        assert_eq!(render_state.civs[0].parent, None);
        assert_eq!(render_state.civs[1].parent, Some(0));
        assert_eq!(render_state.civs[0].at_war_with, vec![1]);
        assert_eq!(render_state.civs[1].at_war_with, vec![0]);
        assert_eq!(render_state.map.nomads, vec![0.0, 0.0]);
        assert_eq!(
            rec.events[1],
            EventView::Beat {
                archetype_label: 0x510C,
                subject_civ: 1,
                tick: 11,
                cause: 0,
                object_civ: 0,
            }
        );
    }

    #[test]
    fn keyframes_and_beats_accessors_preserve_file_order() {
        // The convenience accessors project the stream WITHOUT re-ordering it (a deterministic view).
        let line = header_line(12, 1);
        let beat0 = r#"{"type":"Beat","archetype_label":2817}"#; // 0x0B01
        let end = r#"{"type":"RunEnd"}"#;
        let record = format!("{line}\n{beat0}\n{end}");
        let rec = parse_record(&record).expect("parses");
        assert_eq!(rec.events.len(), 2);
        assert_eq!(rec.beats().len(), 1);
        assert!(rec.keyframes().is_empty());
        // The beat label is carried VERBATIM (display is via labels::archetype_label_text — not here).
        let EventView::Beat {
            archetype_label, ..
        } = rec.beats()[0]
        else {
            panic!("expected a Beat");
        };
        assert_eq!(*archetype_label, 0x0B01);
    }

    // ----- CONT-STREAMING: the bounded windowed reader -------------------------------------------

    #[test]
    fn window_retains_only_the_last_capacity_events() {
        // A REAL record has more events than a small window; `read_window` keeps the most recent
        // `capacity` and DROPS the rest off the front, so memory is O(capacity), not O(record).
        const CAP: usize = 4;
        let text = real_record();
        let full = parse_record(&text).expect("real record parses");
        let total = full.events.len();
        assert!(
            total > CAP,
            "fixture must have enough events to slide a window"
        );

        let window = read_window(text.as_bytes(), CAP).expect("streams into a window");
        let retained: Vec<&EventView> = window.events().collect();
        assert_eq!(
            retained.len(),
            CAP,
            "window holds exactly `capacity` events"
        );
        assert_eq!(
            window.dropped(),
            (total - CAP) as u64,
            "the rest slid out the front (a TAIL)"
        );
        assert_eq!(
            window.total_events(),
            total as u64,
            "dropped + retained == the full event count, though only a window is held"
        );
        // The retained window is the SUFFIX of the full event stream, in file order.
        let full_suffix: Vec<&EventView> = full.events.iter().skip(total - CAP).collect();
        assert_eq!(
            retained, full_suffix,
            "window == last `capacity` events, in order"
        );
        // The header is always retained, identical to the whole-record parse.
        assert_eq!(window.header, full.header);
    }

    #[test]
    fn window_larger_than_record_keeps_everything() {
        // A window wider than the record drops nothing — it equals the whole-record parse's events.
        let text = real_record();
        let full = parse_record(&text).expect("parses");
        let window = read_window(text.as_bytes(), 100_000).expect("streams");
        assert_eq!(
            window.dropped(),
            0,
            "nothing dropped when capacity exceeds the record"
        );
        let retained: Vec<&EventView> = window.events().collect();
        let all: Vec<&EventView> = full.events.iter().collect();
        assert_eq!(
            retained, all,
            "the whole event stream is retained, in file order"
        );
        // The keyframe / beat projections match the whole-record parse (non-empty — a real record has
        // both), and the latest retained keyframe is the LAST keyframe (the live render anchor).
        assert_eq!(
            window.keyframes(),
            full.keyframes(),
            "keyframes() projects the same set"
        );
        assert!(
            !window.keyframes().is_empty(),
            "the fixture has keyframes (non-vacuous)"
        );
        assert_eq!(
            window.beats(),
            full.beats(),
            "beats() projects the same set"
        );
        assert!(
            !window.beats().is_empty(),
            "the fixture has beats (non-vacuous)"
        );
        assert_eq!(
            window.latest_keyframe(),
            full.keyframes().into_iter().last()
        );
    }

    #[test]
    fn window_capacity_zero_streams_without_retaining() {
        // capacity 0 keeps no events but still counts the whole stream (a pure pass) — bounded to the
        // header alone.
        let text = real_record();
        let total = parse_record(&text).expect("parses").events.len();
        let window = read_window(text.as_bytes(), 0).expect("streams");
        assert_eq!(window.events().count(), 0);
        assert_eq!(window.dropped(), total as u64);
        assert_eq!(window.total_events(), total as u64);
    }

    #[test]
    fn window_errors_mirror_parse_record() {
        // The streaming reader classifies the leading line + version exactly as `parse_record`.
        assert_eq!(read_window(b"" as &[u8], 8), Err(FeedReadError::Empty));
        assert_eq!(
            read_window(br#"{"type":"RunEnd"}"# as &[u8], 8),
            Err(FeedReadError::NoHeader),
            "a leading event line is not a header"
        );
        let stale = header_line(supported_feed_schema_version() + 1, 1);
        assert!(
            matches!(
                read_window(stale.as_bytes(), 8),
                Err(FeedReadError::FeedSchemaMismatch { .. })
            ),
            "the split gate refuses a render-key mismatch BEFORE any event"
        );
    }

    #[test]
    fn window_malformed_event_reports_its_one_based_line_number() {
        // The streaming reader reports the 1-based PHYSICAL line of a malformed event (the header is
        // line 1), so a bad 3rd line is `line_no == 3` — pins the `idx + 1` line-number arithmetic.
        let line = header_line(supported_feed_schema_version(), 1);
        let good = r#"{"type":"RunEnd"}"#;
        let bad = r#"{"type":"Keyframe","macro_tick":"not-a-number"}"#;
        let record = format!("{line}\n{good}\n{bad}");
        match read_window(record.as_bytes(), 8) {
            Err(FeedReadError::MalformedLine { line_no, .. }) => {
                assert_eq!(line_no, 3, "the malformed event is the 3rd physical line");
            }
            other => panic!("expected a MalformedLine at line 3, got {other:?}"),
        }
    }

    #[test]
    fn window_is_deterministic_over_the_same_bytes() {
        // AC-P4-01: streaming the same bytes twice yields the same window (no clock/RNG/Map).
        let text = real_record();
        let a = read_window(text.as_bytes(), 5).expect("streams");
        let b = read_window(text.as_bytes(), 5).expect("streams");
        assert_eq!(a, b);
    }
}
