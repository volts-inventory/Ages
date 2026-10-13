//! [`Event`] — the in-memory event / keyframe value the kernel emits (ARCHITECTURE §3.8, SPEC §3.4,
//! NF-4).
//!
//! The kernel emits a `Vec<Event>`; the edge (the only I/O crate) serializes it as NDJSON. The
//! stream is **sparse** — never a dense per-step dump (NF-4). FROZEN (ARCHITECTURE §3.8): the
//! enumerated variants. PROVISIONAL: the payload LAYOUT of each variant, which is versioned by the
//! header's `feed_schema_version` (a layout change bumps that axis and gates re-render only — NF-6).
//!
//! The RenderState-payload docs are jargon-heavy (`SoA`, `n_cells`, `RenderState`, the per-engine
//! field names) — a module-scoped `doc_markdown` allow is cleaner than backticking every prose token
//! (LEARNINGS §D), keeping the FROZEN doc comments readable.
#![allow(clippy::doc_markdown)]

/// The committed epoch class carried by a [`Keyframe`].
///
/// This MIRRORS `ages_schedule::EpochClass` (which cannot be imported here — `ages-schedule` depends
/// on `ages-world`, so importing it would be a dependency cycle, ARCHITECTURE §7). The keyframe
/// carries the *committed* class only — the render-determining classification — never the
/// scheduler's pending-integration state, so a keyframe is a re-render point, not a reproduce restart
/// point (SPEC §3.4). FROZEN variant set (matches `EpochClass`); the scheduler is the source of the
/// value.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CommittedEpochClass {
    /// Sterile, quiescent world.
    SterileQuiescent,
    /// Biospheric but quiescent.
    BiosphericQuiescent,
    /// Biospheric and active.
    BiosphericActive,
    /// Civilizational.
    Civilizational,
    /// An active catastrophe.
    CatastropheActive,
}

/// A committed keyframe: render-state at a committed macro-step transition (SPEC §3.4).
///
/// Carries the committed render-state INCLUDING the committed epoch class but EXCLUDING any
/// scheduler / pending-integration state — so it supports **re-render only**, never a reproduce
/// restart point. FROZEN: that it carries committed render-state + the committed epoch class and
/// excludes scheduler state. PROVISIONAL: the concrete render-state payload (grows with the engines;
/// versioned by `feed_schema_version`).
#[derive(Clone, PartialEq, Debug)]
pub struct Keyframe {
    /// The macro-tick this keyframe was committed at (stable render-time coordinate).
    pub macro_tick: u64,
    /// The committed epoch class at this transition (render-determining; NOT scheduler state).
    pub epoch: CommittedEpochClass,
    /// PROVISIONAL committed render-state payload (per-engine projections land in P1+; the layout is
    /// versioned by the header's `feed_schema_version`). Empty in P0.
    pub render_state: RenderState,
}

/// PROVISIONAL committed render-state payload (M6/P4, P4-FEED-SCHEMA — DECISIONS D-054/D-056).
///
/// A **read-only PROJECTION** of committed [`crate::WorldState`] for the tellings: every field below
/// MIRRORS an existing committed `WorldState` field/accessor (the source is cited in each doc comment)
/// — the feed AUTHORS NO new kernel facts (REQUIREMENTS L2651). It is a SNAPSHOT VALUE: it holds
/// `f64`/scalar COPIES of committed quantities, NEVER a [`ages_conserve::Stock`] / `&mut`-to-stock /
/// any route that could move conserved quantity off-book (the §C encapsulation rule — RenderState is a
/// read-only projection, never a second writer of committed state).
///
/// # Bounded growth (NF-3)
///
/// Every array is bounded at the type level: the per-cell SoA vectors have `len == n_cells`, the
/// per-civ vector is bounded by `CIV_CEILING`, each cell's biosphere is the fixed-`K` lineage-slot
/// array, and the figures cast is the `FixedCap<_, FIGURE_CAP>` clone (the ONE per-entity surface —
/// everything else is group-level/cell aggregate, NF-3). No field is an unbounded counter.
///
/// # Determinism / emit-policy
///
/// Derives `Clone, PartialEq, Debug, Default`: the emit policy `.clone()`s it into a [`Keyframe`], the
/// determinism gate compares two committed payloads with `==`, and the genesis/empty keyframe is built
/// via [`RenderState::default`] (an all-empty payload — `n_cells == n_civ == 0`).
///
/// FROZEN: that it is a read-only projection of committed state carrying every aggregate field a
/// telling reads (REQUIREMENTS L2655-2719). PROVISIONAL: the concrete field LAYOUT, versioned by the
/// header's `feed_schema_version` (P4-FEED-SCHEMA bumps it 1 → 2). The variant set of [`Event`] /
/// [`Beat`] / [`Keyframe`] is UNCHANGED (D-039) — only this payload LAYOUT grows.
///
/// `Default` is implemented MANUALLY (not derived): the `figures` field is a `FixedCap` whose only
/// constructor is [`crate::FixedCap::filled`], so the empty cast is built explicitly. Every other
/// field is its own (derived/manual) `Default` — an all-empty payload (`n_cells == n_civ == 0`).
#[derive(Clone, PartialEq, Debug)]
pub struct RenderState {
    /// The once-per-keyframe **global / aggregate** facts (activity, catastrophe, the committed modes,
    /// civ/cell counts, the aggregate atmospheric composition incl. biogenic free-oxygen, and the
    /// planet-card placeholders). MIRRORS the committed `WorldState` scalar fields + arm accessors.
    pub global: GlobalRender,
    /// The **per-cell aggregate map fields** a spatial view needs — SoA, each `Vec` `len == n_cells`,
    /// a typed mirror of the committed `WorldState` per-cell SoA fields + the per-cell lineage census.
    pub map: PerCellMapRender,
    /// The **per-cell biosphere composition** — one fixed-`K` lineage-slot projection per cell (a
    /// `Vec` `len == n_cells` of `[LineageRender; K]`), mirroring `WorldState::biosphere` +
    /// `WorldState::lineage_population()`. Group-level aggregate only (never per-organism).
    pub biosphere: Vec<CellBiosphereRender>,
    /// The **per-civilization group-level scalars** a sidebar reads — `Vec` bounded by `CIV_CEILING`,
    /// one [`CivRender`] per stable civ index, mirroring `WorldState::civ_state` / `collapse` /
    /// `belief` / `dogmatism_accumulator`.
    pub civs: Vec<CivRender>,
    /// The **standing-relations** directional stance matrix between civ pairs (a `Vec` `len ==
    /// n_civ * n_civ`, indexed `a * n_civ + b`), mirroring `WorldState::standing_relations`.
    pub standing_relations: Vec<u8>,
    /// A **bounded knowledge-graph render summary** per `(cell, civ)` (a `Vec` `len ==
    /// n_cells * n_civ`, indexed `cell * n_civ + civ`), an aggregate projection of
    /// `WorldState::knowledge` + the inheritance descriptors. Group-level aggregate, bounded.
    pub knowledge: Vec<KnowledgeSummaryRender>,
    /// The **bounded notable-figures cast** — a CLONE of `WorldState::figures` (the ONE per-entity
    /// surface, NF-3; capped at `FIGURE_CAP` by the `FixedCap` bound).
    pub figures: crate::FixedCap<crate::FigureSlot, { crate::FIGURE_CAP }>,
}

impl Default for RenderState {
    /// The all-empty genesis render-state (`n_cells == n_civ == 0`): every per-cell/per-civ `Vec` is
    /// empty and the figures cast is an empty `FixedCap`. This is the payload the genesis keyframe
    /// carries (every consumer constructs `RenderState::default()` for the empty/P0 case).
    fn default() -> Self {
        Self {
            global: GlobalRender::default(),
            map: PerCellMapRender::default(),
            biosphere: Vec::new(),
            civs: Vec::new(),
            standing_relations: Vec::new(),
            knowledge: Vec::new(),
            figures: crate::FixedCap::filled(crate::FigureSlot::Empty),
        }
    }
}

/// The once-per-keyframe **global / aggregate** render facts (M6/P4 — D-054/D-056). Each field MIRRORS
/// a committed `WorldState` scalar field or a derived aggregate over the committed arm accessors. A
/// read-only projection (scalar copies only — no `Stock`).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct GlobalRender {
    /// Committed dynamical-activity scalar in `[0, 1]`. MIRRORS `WorldState::activity`.
    pub activity: f64,
    /// Committed open-catastrophe flag. MIRRORS the DERIVED `WorldState::catastrophe_open()` accessor
    /// (D-092 — derived from the current climate/tectonic mode + impact TTL, no longer a stored field).
    pub catastrophe_open: bool,
    /// Committed tectonic mode. MIRRORS `WorldState::tectonic_mode`.
    pub tectonic_mode: crate::TectonicMode,
    /// Committed climate mode. MIRRORS `WorldState::climate_mode`.
    pub climate_mode: crate::ClimateMode,
    /// Committed planetary dynamo state (the magnetosphere planet-card scalar). MIRRORS
    /// `WorldState::dynamo_state`.
    pub dynamo_state: crate::DynamoState,
    /// Committed civilization count. MIRRORS `WorldState::n_civ` (clamped into `u32`).
    pub n_civ: u32,
    /// Committed cell count (the run constant the map is sized to). MIRRORS `WorldState::n_cells`
    /// (clamped into `u32`).
    pub n_cells: u32,
    /// The aggregate atmospheric composition incl. the biogenic free-oxygen level — DERIVED from the
    /// committed `Volatile` / `Redox` / `Carbon` arm accessors + `pressure` (see [`AtmosphereRender`]).
    pub atmosphere: AtmosphereRender,
    /// The world's **hydrosphere** (liquid surface-water budget). MIRRORS `WorldState::hydrosphere`
    /// (`0.0` on a dry world). The map renders oceans/coastlines from it — water is a represented world
    /// quantity, not a pinned-zero reservoir. Display-only (feed_schema_version axis).
    pub hydrosphere: f64,
    /// The world's **era** — its PEAK developmental stage on the "civilizations over ages" arc (a
    /// monotonic ratchet). MIRRORS `WorldState::world_era`. Display-only (feed_schema_version axis) so the
    /// UI can surface the current age ("Age of Civilization").
    pub world_era: crate::WorldEra,
    /// The once-per-run **planet-card framing scalars** (moon count / axial obliquity / day length /
    /// orbital period) — now MODELED (DECISIONS D-056/D-062, `PLANET-CARD-SCALARS`, feed v3). Each is a
    /// deterministic DERIVATION over the committed Star/Interior conserved-arm state (the same
    /// derive-from-committed-arms pattern as [`AtmosphereRender`]) — see [`PlanetCardScalars`]. The
    /// renderer still authors NO kernel fact (REQUIREMENTS L2651): the underlying conserved quantities
    /// (orbital / spin / companion angular momentum + spin energy) ARE committed by the Star/Interior
    /// engines; these scalars are read-only `f64`/`u8` projections of them.
    pub planet_card: PlanetCardScalars,
}

/// The aggregate **atmospheric composition** the planet-card / oxygenation telling reports (M6/P4 —
/// D-056). DERIVED from the committed conserved-arm accessors (`WorldState::volatile_arms()` /
/// `redox_arms()` / `carbon_arms()`) + the per-cell `pressure` aggregate. Scalar COPIES only — a
/// read-only projection, NEVER a `Stock` (the conserved quantity stays in `WorldState`, §C).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct AtmosphereRender {
    /// Aggregate atmospheric volatile level — a COPY of the committed
    /// `WorldState::volatile_arms()[VOLATILE_ARM_ATMOSPHERE]` balance.
    pub atmospheric_volatile: f64,
    /// The **biogenic free-oxygen** level — a COPY of the committed
    /// `WorldState::redox_arms()[REDOX_ARM_ATM_O2]` balance (the biogenic O2 the Redox arm tracks).
    pub free_oxygen: f64,
    /// Aggregate atmospheric CO2 level — a COPY of the committed
    /// `WorldState::carbon_arms()[CARBON_ARM_ATM_CO2]` balance.
    pub atmospheric_co2: f64,
    /// Mean committed surface pressure — the per-cell-mean of `WorldState::pressure` (the planet-card
    /// framing scalar D-056 says to render from MODELED state).
    pub mean_pressure: f64,
}

/// The once-per-run **planet-card framing scalars** (DECISIONS D-056/D-062, `PLANET-CARD-SCALARS`).
///
/// Formerly a NOT-MODELED placeholder (`modeled:false`); now MODELED — each scalar is a deterministic,
/// total DERIVATION over the committed Star/Interior conserved-arm state (the renderer authors NO
/// kernel fact, REQUIREMENTS L2651 — the underlying conserved quantities ARE committed; these are
/// read-only projections, mirroring [`AtmosphereRender`]). The derivations (see
/// [`PlanetCardScalars::from_committed`]) tie each framing scalar to the genuine P1 quantity:
///
/// - `moon_count` ← the Star-owned **companion** angular-momentum arm magnitude
///   ([`crate::ANGMOM_ARM_COMPANION`]). A genesis-zero companion arm honestly yields `0` (D-001 — a
///   scalar with no committed source is `0`, never invented).
/// - `axial_obliquity_deg` ← the spin-vs-orbital angular-momentum partition (Interior/geophysical —
///   axial tilt reflects the spin-axis tilt relative to the orbit), in `[0, 90)`.
/// - `day_length` ← the Star-owned **spin** energy arm ([`crate::ENERGY_ARM_SPIN`]): more spin energy
///   ⇒ faster rotation ⇒ shorter day. Always `> 0`.
/// - `orbital_period` ← the Star-owned **orbital** angular-momentum arm ([`crate::ANGMOM_ARM_ORBITAL`]):
///   more orbital angular momentum ⇒ a wider/slower orbit ⇒ a longer period. Always `> 0`.
///
/// Provisional / qualitative (D-006): the maps are DIRECTIONALLY sensible, not P5-calibrated.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct PlanetCardScalars {
    /// `true` ⇒ the four scalars below are modeled (always `true` now — `PLANET-CARD-SCALARS`).
    /// Retained so a downstream view can branch on it (and so the field-disjoint placeholder history
    /// stays auditable; genesis [`Default`] is `false`, the only un-modeled state).
    pub modeled: bool,
    /// Modeled moon / companion count — DERIVED from the committed companion angular-momentum arm.
    pub moon_count: u8,
    /// Modeled axial obliquity (tilt) in degrees, `[0, 90)` — DERIVED from the spin-vs-orbital
    /// angular-momentum partition.
    pub axial_obliquity_deg: f64,
    /// Modeled rotation / day length (`> 0`, arbitrary time units) — DERIVED from the committed spin
    /// energy arm (faster spin ⇒ shorter day).
    pub day_length: f64,
    /// Modeled orbital period (`> 0`, arbitrary time units) — DERIVED from the committed orbital
    /// angular-momentum arm (more orbital AM ⇒ longer period).
    pub orbital_period: f64,
}

/// The **per-cell aggregate map fields** (SoA, M6/P4). Every `Vec` is `len == n_cells` (the type-level
/// bound is the cell count, NF-3). Each field is a typed COPY-mirror of a committed `WorldState`
/// per-cell SoA field, or a per-cell aggregate over the committed lineage/influence arenas (cited per
/// field). NO `Stock` — read-only `f64`/scalar copies.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct PerCellMapRender {
    /// Per-cell surface temperature. MIRRORS `WorldState::surface_temp`.
    pub surface_temp: Vec<f64>,
    /// Per-cell albedo. MIRRORS `WorldState::albedo`.
    pub albedo: Vec<f64>,
    /// Per-cell atmospheric pressure. MIRRORS `WorldState::pressure`.
    pub pressure: Vec<f64>,
    /// Per-cell sea level (the solvent-budget land/ocean partition driver). MIRRORS
    /// `WorldState::sea_level`.
    pub sea_level: Vec<f64>,
    /// Per-cell continental area (the land-vs-ocean partition + coastline). MIRRORS
    /// `WorldState::continental_area`.
    pub continental_area: Vec<f64>,
    /// Per-cell orography (surface elevation; mountain ranges). MIRRORS `WorldState::orography`.
    pub orography: Vec<f64>,
    /// Per-cell two-component radiation dose. MIRRORS `WorldState::radiation_dose`.
    pub radiation_dose: Vec<f64>,
    /// Per-cell surface mineral / resource-reservoir stocks (the per-cell stocks a tool-using people
    /// draws down — read as the same per-cell stocks the engines own). MIRRORS
    /// `WorldState::mineral_stocks`.
    pub mineral_stocks: Vec<f64>,
    /// Per-cell available nutrient / resource-reservoir balance — a COPY of the committed per-cell
    /// `WorldState::nutrient()` reservoir balance (read-only `f64`, never the `Stock` itself, §C).
    pub nutrient: Vec<f64>,
    /// Per-cell gross-primary-productivity driver (producer biomass driver). MIRRORS `WorldState::gpp`.
    pub gpp: Vec<f64>,
    /// Per-cell standing **population** — the per-cell SUM over the committed
    /// `WorldState::lineage_population()` cell arena (read-only `f64` copies of the conserved stock
    /// balances; never a `Stock`).
    pub population: Vec<f64>,
    /// Per-cell **carrying-capacity** proxy — a COPY of the committed `WorldState::gpp` (the producer
    /// productivity that sets the cohort's carrying capacity — REQUIREMENTS L2666 "population against
    /// carrying capacity"). The SAME committed driver, surfaced as the capacity axis.
    pub carrying_capacity: Vec<f64>,
    /// Per-cell **civilization influence** peak — the MAX over civs of the committed
    /// `WorldState::influence` field at the cell (the per-cell civ influence/territory level). A `u8`
    /// COPY of the committed bounded intensity.
    pub influence_peak: Vec<u8>,
    /// Per-cell **dominant civilization** — the index of the civ with the strongest committed
    /// `WorldState::influence` at the cell (ties broken to the lowest canonical civ index), or `-1`
    /// where no civ holds any influence. Pairs with `influence_peak` so a renderer can colour each
    /// civilization's territory by owner. Display-only projection (feed_schema_version axis).
    pub influence_owner: Vec<i32>,
    /// Per-cell **mortality** field (the single committed death magnitude). MIRRORS
    /// `WorldState::mortality`.
    pub mortality: Vec<f64>,
    /// Per-cell **nomad** standing (D-136): the committed Life FOCAL balance on a mind-bearing cell no
    /// civ claims, `0.0` elsewhere or when nomads are off (`nomad_cap_fraction == 0`).
    pub nomads: Vec<f64>,
}

/// The **per-cell biosphere composition** projection (M6/P4). One fixed-`K` lineage-slot array per
/// cell (the type-level bound is `K`, NF-3) + the cell's focal lineage slot index. MIRRORS
/// `WorldState::biosphere` (the slot descriptors) + `WorldState::lineage_population()` (the population
/// balances). Group-level aggregate only (never per-organism — NF-3).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CellBiosphereRender {
    /// One projection per fixed-`K` lineage slot (the array bound IS the lineage-slot cap — NF-3).
    pub slots: [LineageRender; crate::K],
    /// The **focal lineage** slot index for this cell — the slot with the largest committed
    /// population (the group-level "focal lineage" a telling summarizes; `0` when the cell is empty).
    pub focal_lineage: u32,
    /// The cell's aggregate **producer biomass** — the sum of slot `biomass` over PRODUCER slots
    /// (`LineageSlot::trophic == 0`, the primary-producer trophic level). A read-only `f64` aggregate
    /// over the committed population balances (REQUIREMENTS L2665-2666 "producer biomass AND
    /// heterotroph biomass and trophic split"); never a `Stock`.
    pub producer_biomass: f64,
    /// The cell's aggregate **heterotroph biomass** — the sum of slot `biomass` over
    /// HETEROTROPH / higher-consumer slots (`LineageSlot::trophic >= 1`). A read-only `f64` aggregate
    /// over the committed population balances (REQUIREMENTS L2665-2666 trophic split); never a `Stock`.
    pub heterotroph_biomass: f64,
    // --- Focal-lineage ORGANISM DESCRIPTORS (M6-SENSES/MINDS, D-031, roadmap #10). The gated
    //     qualitative body/mind form of the cell's dominant lineage, mirrored from the WorldState
    //     per-cell SoA (state.rs:1657-1674). Anti-omniscience (AC-P2-04): small closed enums + a
    //     16-bit modality bitset only — NEVER a fitted quantity. These surface WHY a civ walks a tech
    //     road (its sense modalities ARE the road-determining input). ---
    /// The focal lineage's structural **body plan** (radial / bilateral / modular / none).
    pub body_plan: crate::BodyPlan,
    /// The focal lineage's coarse **body-size class** (micro … large / none).
    pub body_size: crate::BodySizeClass,
    /// The focal lineage's **metabolic tempo** (slow / moderate / fast / none).
    pub metabolic_tempo: crate::MetabolicTempo,
    /// The focal lineage's realized **sense-modality** bitset (16 bits; the versioned grammar basis).
    pub sense_modalities: crate::SenseModalitySet,
    /// The focal lineage's group **mind type** (solitary / hive / diffuse / none).
    pub mind_type: crate::MindType,
    /// The cell's **manipulator capability** in `[0, 1]` (a bounded scalar). Kept raw in this committed
    /// mirror; the render projection BANDS it to a qualitative tag for the feed (anti-omniscience).
    pub manipulator_capability: f64,
}

impl Default for CellBiosphereRender {
    // The fixed-`K` lineage-slot array IS the type-level bounded-growth discipline (NF-3); its
    // stack size is an intrinsic consequence of the frozen `K` cap (it mirrors the committed
    // `CellArena<LineageSlot, K>` per cell), not an accidental large local.
    #[allow(clippy::large_stack_arrays)]
    fn default() -> Self {
        Self {
            slots: [LineageRender::EMPTY; crate::K],
            focal_lineage: 0,
            producer_biomass: 0.0,
            heterotroph_biomass: 0.0,
            body_plan: crate::BodyPlan::None,
            body_size: crate::BodySizeClass::None,
            metabolic_tempo: crate::MetabolicTempo::None,
            sense_modalities: crate::SenseModalitySet::EMPTY,
            mind_type: crate::MindType::None,
            manipulator_capability: 0.0,
        }
    }
}

/// One lineage-slot's group-level render projection (M6/P4). A read-only aggregate of one committed
/// `WorldState::biosphere` slot + its `WorldState::lineage_population()` balance — trophic level,
/// biomass/population, and the aggregate trait distribution over the versioned trait basis. NEVER a
/// `Stock`: `population` is an `f64` COPY of the committed balance.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct LineageRender {
    /// The slot's trophic level (producer / herbivore / higher consumer). MIRRORS
    /// `LineageSlot::trophic`.
    pub trophic: u8,
    /// The slot's standing **population** — a COPY of the committed
    /// `WorldState::lineage_population()[cell][slot]` balance (read-only `f64`, never a `Stock`).
    pub population: f64,
    /// The slot's **biomass** proxy — the same committed population balance surfaced as the biomass
    /// axis (REQUIREMENTS L2671 "its biomass and population"); a read-only `f64` copy. NOTE: biomass
    /// ≡ the committed population balance — the kernel has NO separate biomass stock, so this mirrors
    /// `population` exactly (honest projection, never an invented kernel fact — §C / REQUIREMENTS L2651).
    pub biomass: f64,
    /// The aggregate **trait distribution** over the versioned trait-axis basis — a COPY of the
    /// committed `LineageSlot::traits` bins (`N_BINS`-wide; the array bound IS the basis, NF-3).
    pub traits: [f64; crate::N_BINS],
}

impl LineageRender {
    /// The empty lineage-slot projection (a dead / unoccupied slot — genesis default).
    pub const EMPTY: Self = Self {
        trophic: 0,
        population: 0.0,
        biomass: 0.0,
        traits: [0.0; crate::N_BINS],
    };
}

/// The **per-civilization group-level scalars** a sidebar reads (M6/P4). One per stable civ index
/// (the `Vec` is bounded by `CIV_CEILING`, NF-3). MIRRORS `WorldState::civ_state` (the bands + phase),
/// `WorldState::collapse` (the collapse scalar), `WorldState::belief` (worldview / dogmatism), and
/// `WorldState::dogmatism_accumulator`. All qualitative bands / small copies — no `Stock`.
///
/// `Default` is implemented MANUALLY: `CivState` / `CollapseScalar` / `BeliefDescriptor` expose an
/// `EMPTY` const (the genesis-default) rather than deriving `Default`, so the dormant civ-render is
/// built from those consts.
#[derive(Clone, PartialEq, Debug)]
pub struct CivRender {
    /// The civ's qualitative civilization-state descriptor (institutions / cohesion / complexity /
    /// influence level / phase). MIRRORS `WorldState::civ_state[civ]`.
    pub state: crate::CivState,
    /// The civ's collapse-scalar descriptor (severity / survivor-fraction / final-population +
    /// the ranked dominant-pressure vector). MIRRORS `WorldState::collapse[civ]`.
    pub collapse: crate::CollapseScalar,
    /// The civ's worldview / dogmatism cultural state at its home cell — MIRRORS the committed
    /// `WorldState::belief[home_cell * n_civ + civ]` descriptor (worldview vector + dogmatism /
    /// cultural-distance bands + religion id).
    pub belief: crate::BeliefDescriptor,
    /// The civ's committed dogmatism leaky-accumulator level at its home cell — a `u8` COPY of
    /// `WorldState::dogmatism_accumulator[home_cell * n_civ + civ]`.
    pub dogmatism_accumulator: u8,
    /// The civ's **realized capability set** — the bitwise-OR (UNION) of the committed
    /// `WorldState::tech_capability[cell * n_civ + civ].bits` over the cells the civ CLAIMS
    /// (claimed = `WorldState::influence[cell * n_civ + civ] > 0`). This IS the set of capabilities
    /// the people holds, so a telling can name them (REQUIREMENTS L2684/L2713 "technology and
    /// capability unlocks" / "accumulated science AND capability state"). A fixed-width
    /// `[u64; TECH_CAPABILITY_BASIS.div_ceil(64)]` bitset — the array bound IS the versioned basis
    /// (NF-3); a read-only COPY/OR over the committed `TechCapabilitySet`, never a `Stock`.
    pub capability: [u64; crate::TECH_CAPABILITY_BASIS.div_ceil(64)],
    /// The civ's **claimed-cell count** — the number of cells where the committed
    /// `WorldState::influence[cell * n_civ + civ] > 0` (the per-civ territory extent, REQUIREMENTS
    /// L2674/L2715). A bounded `u32` aggregate (≤ `n_cells`) over the committed influence field.
    pub claimed_cell_count: u32,
    /// The civ's **tool count** — the popcount of the realized [`Self::capability`] union (the number
    /// of distinct capabilities / tools the civ holds, REQUIREMENTS L2674). A bounded `u32`
    /// (≤ `TECH_CAPABILITY_BASIS`) `count_ones()` aggregate over the capability-union bits.
    pub tool_count: u32,
    /// The civ's **per-civ population** (M6/P4, CIV-RENDER-SCALARS — D-062). The sum of the committed
    /// `lineage_population()` over the cells the civ CLAIMS (claimed = `influence[cell * n_civ + civ] > 0`,
    /// the SAME claimed predicate `claimed_cell_count` uses). DERIVED here in `project_civ` — NO new
    /// kernel field (per-civ population is not committed; it is a read-only aggregate of the conserved
    /// per-`(cell, slot)` `Stock` balances, surfaced as one `f64` COPY per civ, never a `Stock`).
    ///
    /// CAVEAT (PROVISIONAL, flagged for the auditor): this sums the WHOLE-cell biosphere population over
    /// the claimed cells (territory-population ≈ biosphere population) — an OVER-attribution of non-civ
    /// biomass to the civ, since the kernel commits NO per-civ cohort (D-059). It is the best derivable
    /// proxy and acceptable per D-062.
    pub population: f64,
    /// The civ's authoritative continuous **cohesion** in `[0, 1]` (D-136). MIRRORS
    /// `WorldState::civ_cohesion[civ]`; [`crate::CivState::cohesion`] is the band derived from it.
    pub cohesion: f64,
    /// The civ this one **broke away from** (D-136), or `None`. MIRRORS `WorldState::civ_parent[civ]`
    /// (`NO_CIV_PARENT` ⇒ `None`).
    pub parent: Option<u16>,
    /// The civs this one is currently **at war with**, ascending (D-136). Derived from
    /// `WorldState::civ_war_since` (a pair is at war when either direction is not `SINCE_INACTIVE`).
    pub at_war_with: Vec<u16>,
}

impl Default for CivRender {
    /// The dormant-civ render (genesis): the `EMPTY` consts of each descriptor + a zero dogmatism.
    fn default() -> Self {
        Self {
            state: crate::CivState::EMPTY,
            collapse: crate::CollapseScalar::EMPTY,
            belief: crate::BeliefDescriptor::EMPTY,
            dogmatism_accumulator: 0,
            capability: [0; crate::TECH_CAPABILITY_BASIS.div_ceil(64)],
            claimed_cell_count: 0,
            tool_count: 0,
            population: 0.0,
            cohesion: 0.0,
            parent: None,
            at_war_with: Vec::new(),
        }
    }
}

/// A **bounded knowledge-graph render summary** for one `(cell, civ)` (M6/P4). An AGGREGATE projection
/// of the committed `WorldState::knowledge[cell * n_civ + civ]` arena + the per-`(cell, civ)`
/// `WorldState::inheritance` descriptor — confirmed / overturned / proposed node counts (the
/// science-and-knowledge lifecycle), the DISTINCT mythologized / corrupted / unease myth-distortion
/// ranks (one per committed [`crate::MythTag`] kind — NOT summed, REQUIREMENTS L2685 keeps them
/// distinct), and a coarse entrenchment summary. Group-level aggregate, bounded by the arena cap `H`
/// — NO per-node detail, NO `Stock`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct KnowledgeSummaryRender {
    /// Count of **confirmed** live hypothesis nodes — a bounded aggregate over
    /// `WorldState::knowledge[idx].nodes` (`Node::Live { confirmation: Confirmed, .. }`). Bounded by
    /// the arena cap `H` (NF-3).
    pub confirmed: u32,
    /// Count of **overturned** live hypothesis nodes (`confirmation: Overturned`). Bounded aggregate.
    pub overturned: u32,
    /// Count of **proposed** (un-confirmed) live hypothesis nodes (`confirmation: Proposed`). Bounded
    /// aggregate.
    pub proposed: u32,
    /// The **mythologized** myth-distortion rank entering the successor — the committed
    /// `WorldState::inheritance[idx].mythologize` tag rank (`0..=3`). REQUIREMENTS L2685 lists
    /// "mythologized" as a DISTINCT lifecycle state; kept SEPARATE from `corrupted` / `unease` (a
    /// breadth × severity decoupled threshold — AC-P3-05).
    pub mythologized: u32,
    /// The **corrupted** rank entering the successor — the committed
    /// `WorldState::inheritance[idx].corrupt` tag rank (`0..=3`). A DISTINCT myth-distortion signal
    /// (infrastructure-dependence decoupled threshold — AC-P3-05), decoupled from `mythologized`.
    pub corrupted: u32,
    /// The cross-age **unease** band re-entering the successor worldview — the committed
    /// `WorldState::inheritance[idx].unease` tag rank (`0..=3`). A DISTINCT signal (AC-P3-05), kept
    /// separate (faithful transmission vs myth-distortion are opposite signals — REQUIREMENTS L2685).
    pub unease: u32,
    // NOTE on REQUIREMENTS L2685 "transmitted": there is NO distinct committed "transmitted" relation
    // state in the `WorldState::knowledge` arena (its `Node` lifecycle exposes only
    // Proposed/Confirmed/Overturned `ConfirmationState`s — see [`crate::ConfirmationState`]) and no
    // dedicated transmitted MythTag, so it is NOT projected here (the feed authors no kernel fact — §C).
    /// A coarse **entrenchment** rank in `0..=3` — the aggregate over the confirmed nodes'
    /// `institutional_breadth` collapse tag (REQUIREMENTS L2686 "each relation's entrenchment carried
    /// as part of the exposed knowledge-graph state"). `0` when the arena is empty.
    pub entrenchment: u8,

    // --- Knowledge-graph TOPOLOGY (PROJ-KNOWLEDGE-GRAPH, DEAD-CODE §E, D-108) ---
    // The arena's edge/derived/depth/per-node band-sign structure was computed every step by the
    // Science engine but never projected — collapsed to bare confirmation counts above. These bounded,
    // fixed-width aggregates surface that topology to the record (read-only, NF-1 canonical slot order,
    // NF-3 bounded by the arena caps `H`/`E`/`D`). Feed-layout only (NF-6 re-render axis).
    /// Count of live **`DependsOn`** dependency edges — the prerequisite / antecedent topology.
    /// Bounded by the edge cap `E` (NF-3).
    pub depends_on_edges: u32,
    /// Count of live **`Refines`** edges (refinement / specialization relations). Bounded by `E`.
    pub refines_edges: u32,
    /// Count of live **`Contradicts`** edges (the consensus/anomaly topology). Bounded by `E`.
    pub contradicts_edges: u32,
    /// Count of live (active or deprecated) **derived channels** published by confirmed nodes.
    /// Bounded by the derived-channel cap `D` (NF-3).
    pub derived_channels: u32,
    /// The **maximum dependency depth** over all live nodes — the longest `DependsOn` chain (the
    /// graph's current depth). Bounded by the node cap `H` (a cycle saturates to `H`, NF-3).
    pub max_depth: u32,
    /// Count of confirmed live nodes that are **derived** (dependency depth `>= 1`) — confirmed
    /// knowledge built ON other knowledge. Bounded by `H`.
    pub derived_node_count: u32,
    /// A FIXED-WIDTH sample of the per-node `(band, sign, confirmation)` identity for the first
    /// [`KNOWLEDGE_TOPOLOGY_SAMPLE`] live nodes in canonical (ascending slot) order — the committed
    /// arena order (NF-1). Empty trailing slots are [`KnowledgeNodeIdentity::EMPTY`]. NO `Stock`.
    pub top_nodes: [KnowledgeNodeIdentity; KNOWLEDGE_TOPOLOGY_SAMPLE],
}

/// The fixed width of the per-`(cell, civ)` knowledge-node identity sample projected in
/// [`KnowledgeSummaryRender::top_nodes`] (NF-3 — a fixed array bound, never a counter). A small,
/// bounded window into the per-node band/sign/confirmation identity that the old projection collapsed.
pub const KNOWLEDGE_TOPOLOGY_SAMPLE: usize = 4;

/// A bounded **per-node identity descriptor** (PROJ-KNOWLEDGE-GRAPH) — the gate-fitted qualitative
/// band + sign + confirmation lifecycle for one hypothesis node, as small integer RANKS (kernel facts,
/// never a fitted coefficient — anti-omniscience). An `EMPTY` slot (all-zero) is an unoccupied sample
/// position (fewer than [`KNOWLEDGE_TOPOLOGY_SAMPLE`] live nodes).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct KnowledgeNodeIdentity {
    /// `1` iff this sample slot names a live node (`0` = unoccupied trailing slot).
    pub occupied: u8,
    /// The gate-fitted qualitative-strength band rank (`0` Unknown … `4` Strong).
    pub band: u8,
    /// The gate-fitted qualitative-sign rank (`0` Unknown, `1` Positive, `2` Negative).
    pub sign: u8,
    /// The confirmation-lifecycle rank (`0` Proposed, `1` Confirmed, `2` Overturned).
    pub confirmation: u8,
}

impl KnowledgeNodeIdentity {
    /// The unoccupied (all-zero) sample slot.
    pub const EMPTY: Self = Self {
        occupied: 0,
        band: 0,
        sign: 0,
        confirmation: 0,
    };
}

impl RenderState {
    /// Build the committed render-state PROJECTION from a committed [`crate::WorldState`] (M6/P4 —
    /// the read-only mirror, REQUIREMENTS L2651). PURE / read-only: it only READS committed
    /// `WorldState` fields + accessors and COPIES the scalars — it moves NO conserved quantity and
    /// holds NO `Stock`. Every field maps to its cited committed source (§G mirror discipline). The
    /// per-cell `Vec`s are sized to `n_cells`, the per-civ `Vec` to `n_civ`, so the bounded-growth
    /// (NF-3) invariant holds against the committed counts.
    #[must_use]
    pub fn from_committed(world: &crate::WorldState) -> Self {
        let n_cells = world.n_cells;
        let n_civ = world.n_civ;

        let global = GlobalRender {
            activity: world.activity,
            // D-092: catastrophe_open is now DERIVED-not-stored on WorldState — call the accessor to
            // populate the render mirror (the projection's bool interface is preserved).
            catastrophe_open: world.catastrophe_open(),
            tectonic_mode: world.tectonic_mode,
            climate_mode: world.climate_mode,
            dynamo_state: world.dynamo_state,
            n_civ: u32::try_from(n_civ).unwrap_or(u32::MAX),
            n_cells: u32::try_from(n_cells).unwrap_or(u32::MAX),
            atmosphere: AtmosphereRender::from_committed(world),
            hydrosphere: world.hydrosphere,
            world_era: world.world_era,
            // D-056/D-062 (`PLANET-CARD-SCALARS`): the planet-card framing scalars are now MODELED —
            // each is a deterministic projection of the committed Star/Interior conserved-arm state
            // (same derive-from-arms pattern as `atmosphere`; the renderer authors no kernel fact).
            planet_card: PlanetCardScalars::from_committed(world),
        };

        // Per-cell population sum over the committed lineage-population arena (read-only `f64` copies
        // of the conserved stock balances — never a `Stock`).
        let population: Vec<f64> = world
            .lineage_population()
            .iter()
            .map(|cell| cell.iter().map(ages_conserve::Stock::value).sum())
            .collect();
        // Per-cell influence peak = MAX over civs of the committed influence field at the cell, and
        // the owning civ (argmax, ties to the lowest civ index; -1 where no civ holds the cell).
        let mut influence_peak: Vec<u8> = Vec::with_capacity(n_cells);
        let mut influence_owner: Vec<i32> = Vec::with_capacity(n_cells);
        for cell in 0..n_cells {
            let mut best_val: u8 = 0;
            let mut best_civ: i32 = -1;
            for civ in 0..n_civ {
                let v = world
                    .influence
                    .get(cell * n_civ + civ)
                    .copied()
                    .unwrap_or(0);
                if v > best_val {
                    best_val = v;
                    // n_civ is bounded far below i32::MAX (a fixed-cap arena), so the cast is exact.
                    best_civ = i32::try_from(civ).unwrap_or(i32::MAX);
                }
            }
            influence_peak.push(best_val);
            influence_owner.push(best_civ);
        }
        let map = PerCellMapRender {
            surface_temp: world.surface_temp.clone(),
            albedo: world.albedo.clone(),
            pressure: world.pressure.clone(),
            sea_level: world.sea_level.clone(),
            continental_area: world.continental_area.clone(),
            orography: world.orography.clone(),
            radiation_dose: world.radiation_dose.clone(),
            mineral_stocks: world.mineral_stocks.clone(),
            nutrient: world
                .nutrient()
                .iter()
                .map(ages_conserve::Stock::value)
                .collect(),
            gpp: world.gpp.clone(),
            carrying_capacity: world.gpp.clone(),
            population,
            influence_peak,
            influence_owner,
            mortality: world.mortality.clone(),
            nomads: (0..n_cells)
                .map(|cell| nomad_presence(world, cell))
                .collect(),
        };

        let biosphere: Vec<CellBiosphereRender> = (0..n_cells)
            .map(|cell| project_cell_biosphere(world, cell))
            .collect();

        let civs: Vec<CivRender> = (0..n_civ)
            .map(|civ| project_civ(world, civ, n_cells, n_civ))
            .collect();

        let knowledge: Vec<KnowledgeSummaryRender> = (0..world.knowledge.len())
            .map(|idx| project_knowledge(world, idx))
            .collect();

        Self {
            global,
            map,
            biosphere,
            civs,
            standing_relations: world.standing_relations.clone(),
            knowledge,
            figures: world.figures.clone(),
        }
    }

    /// Extract the cheap [`RenderDigest`] of this projection's **DISCRETE, panel-significant** facts —
    /// the WITHIN-epoch keyframe trigger's carried state. Derived from the ALREADY-BUILT projection (no
    /// re-derivation of the committed arms), and small (bounded by `n_civ`), so the kernel can carry it
    /// across macro-steps and diff it WITHOUT cloning the fat `RenderState` on the hot path. Pure.
    #[must_use]
    pub fn render_digest(&self) -> RenderDigest {
        RenderDigest {
            n_civ: self.global.n_civ,
            world_era: self.global.world_era,
            catastrophe_open: self.global.catastrophe_open,
            climate_mode: self.global.climate_mode,
            tectonic_mode: self.global.tectonic_mode,
            dynamo_state: self.global.dynamo_state,
            civs: self
                .civs
                .iter()
                .map(|c| CivDigest {
                    capability: c.capability,
                    tool_count: c.tool_count,
                    claimed_cell_count: c.claimed_cell_count,
                    state: c.state,
                    collapse: c.collapse,
                    belief: c.belief,
                    dogmatism_accumulator: c.dogmatism_accumulator,
                    parent: c.parent,
                    at_war_with: c.at_war_with.clone(),
                })
                .collect(),
            knowledge: self.knowledge_fingerprint(),
            life: self.life_fingerprint(),
        }
    }

    /// Fold the per-`(cell, civ)` knowledge summaries into a small [`KnowledgeFingerprint`] — the
    /// ScienceTab reads `rs.knowledge` (confirmed / proposed / overturned counts + graph topology), so
    /// the science panel must refresh when the graph moves even absent a capability unlock. Summed
    /// aggregates (O(1) carried, O(n) to fold), all discrete, and all-zero when no civ holds knowledge
    /// ⇒ a quiescent world stays sparse. Any lifecycle transition changes at least one sum (a proposed
    /// node confirming moves BOTH `proposed` and `confirmed`), so offsetting churn cannot hide it.
    fn knowledge_fingerprint(&self) -> KnowledgeFingerprint {
        let mut f = KnowledgeFingerprint::default();
        for k in &self.knowledge {
            f.confirmed += u64::from(k.confirmed);
            f.proposed += u64::from(k.proposed);
            f.overturned += u64::from(k.overturned);
            f.edges += u64::from(k.depends_on_edges)
                + u64::from(k.refines_edges)
                + u64::from(k.contradicts_edges);
            f.derived_channels += u64::from(k.derived_channels);
            f.derived_nodes += u64::from(k.derived_node_count);
            f.max_depth = f.max_depth.max(k.max_depth);
            f.entrenchment += u64::from(k.entrenchment);
            f.distortion +=
                u64::from(k.mythologized) + u64::from(k.corrupted) + u64::from(k.unease);
        }
        f
    }

    /// Fold the per-cell biosphere into a small [`LifeFingerprint`] — the LifeTab reads `rs.biosphere`.
    /// Only STABLE DISCRETE facts: how many cells bear life, how many lineage slots are occupied, and
    /// the trophic-level histogram. These move when life SPREADS / a niche fills / the trophic
    /// structure shifts (render-significant ecology events the panel should track), but do NOT flicker
    /// with smooth population magnitude (occupancy is a `> 0` threshold the kernel keeps strictly
    /// positive while alive) — and are argmax-INDEPENDENT, so the focal-lineage tie-break cannot churn
    /// them. All-zero on a sterile world ⇒ deep-time sparsity holds. (The CONTINUOUS population /
    /// biomass magnitudes and the focal-lineage organism descriptors are deliberately NOT fingerprinted
    /// — the former would trip a keyframe every tick, the latter can flip on a population tie.)
    fn life_fingerprint(&self) -> LifeFingerprint {
        let mut f = LifeFingerprint::default();
        for cell in &self.biosphere {
            let mut occupied = false;
            for slot in &cell.slots {
                if slot.population > 0.0 {
                    occupied = true;
                    f.occupied_slots += 1;
                    f.trophic[(slot.trophic as usize).min(3)] += 1;
                }
            }
            if occupied {
                f.inhabited_cells += 1;
            }
        }
        f
    }
}

/// A cheap DISCRETE fingerprint of the **panel-significant** committed facts of a [`RenderState`] — the
/// carried state the WITHIN-epoch keyframe trigger diffs (the "panels lag the chronicle" fix: a
/// keyframe is the ONLY event that refreshes the technology / civ-roster / era / collapse panels, so
/// without an extra keyframe the moment the discrete story moves, those panels freeze between the
/// periodic + epoch-class anchors while beats keep scrolling). DELIBERATELY excludes every CONTINUOUS
/// quantity (per-cell `surface_temp`/`albedo`/…, per-civ `population`, atmosphere/hydrosphere floats,
/// `activity`) so smooth drift and the once-per-tick stellar pacemaker never trip it — deep-time
/// quiescent spans stay keyframe-sparse (NF-4). `PartialEq` IS the trigger: a changed digest ⇒ a
/// render-significant transition. Built cheaply from an already-projected [`RenderState`] via
/// [`RenderState::render_digest`] so the hot path never clones the fat projection.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct RenderDigest {
    n_civ: u32,
    world_era: crate::WorldEra,
    catastrophe_open: bool,
    climate_mode: crate::ClimateMode,
    tectonic_mode: crate::TectonicMode,
    dynamo_state: crate::DynamoState,
    /// One entry per committed civ (bounded by `CIV_CEILING`) — the discrete per-civ story.
    civs: Vec<CivDigest>,
    /// Summed knowledge-graph aggregates (the ScienceTab surface).
    knowledge: KnowledgeFingerprint,
    /// Stable discrete biosphere aggregates (the LifeTab surface).
    life: LifeFingerprint,
}

/// The DISCRETE knowledge-graph aggregates inside a [`RenderDigest`] — summed over all `(cell, civ)`
/// [`KnowledgeSummaryRender`] lines so the ScienceTab refreshes on graph motion. All-zero when no civ
/// holds knowledge (⇒ sparse on a quiescent world).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
struct KnowledgeFingerprint {
    confirmed: u64,
    proposed: u64,
    overturned: u64,
    edges: u64,
    derived_channels: u64,
    derived_nodes: u64,
    max_depth: u32,
    entrenchment: u64,
    distortion: u64,
}

/// The STABLE DISCRETE biosphere aggregates inside a [`RenderDigest`] — the LifeTab surface. Occupancy
/// counts + trophic histogram only (no continuous population/biomass, no argmax-sensitive focal
/// descriptor). All-zero on a sterile world (⇒ sparse).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
struct LifeFingerprint {
    inhabited_cells: u32,
    occupied_slots: u32,
    trophic: [u32; 4],
}

/// The DISCRETE per-civ facts inside a [`RenderDigest`] — EVERY [`CivRender`] field EXCEPT the
/// continuous `population` and `cohesion` (its band is in `state`). A change in any one (a tool/tech
/// unlock, territory extent, a qualitative state / collapse / belief band, a breakaway, a war) is
/// render-significant.
#[derive(Clone, PartialEq, Debug)]
struct CivDigest {
    capability: [u64; crate::TECH_CAPABILITY_BASIS.div_ceil(64)],
    tool_count: u32,
    claimed_cell_count: u32,
    state: crate::CivState,
    collapse: crate::CollapseScalar,
    belief: crate::BeliefDescriptor,
    dogmatism_accumulator: u8,
    parent: Option<u16>,
    at_war_with: Vec<u16>,
}

impl AtmosphereRender {
    /// Derive the aggregate atmospheric composition from the committed conserved-arm accessors +
    /// the per-cell pressure mean (read-only scalar copies — never a `Stock`).
    fn from_committed(world: &crate::WorldState) -> Self {
        let atmospheric_volatile = world
            .volatile_arms()
            .get(crate::VOLATILE_ARM_ATMOSPHERE)
            .map_or(0.0, ages_conserve::Stock::value);
        let free_oxygen = world
            .redox_arms()
            .get(crate::REDOX_ARM_ATM_O2)
            .map_or(0.0, ages_conserve::Stock::value);
        let atmospheric_co2 = world
            .carbon_arms()
            .get(crate::CARBON_ARM_ATM_CO2)
            .map_or(0.0, ages_conserve::Stock::value);
        let mean_pressure = if world.pressure.is_empty() {
            0.0
        } else {
            let sum: f64 = world.pressure.iter().sum();
            // The cell count is a small grid size (< 2^53); the cast is exact (the mean is a render
            // projection, not a conserved quantity).
            #[allow(clippy::cast_precision_loss)]
            let n = world.pressure.len() as f64;
            sum / n
        };
        Self {
            atmospheric_volatile,
            free_oxygen,
            atmospheric_co2,
            mean_pressure,
        }
    }
}

// --- Provisional / qualitative planet-card derivation constants (D-006 — DIRECTIONALLY sensible, NOT
//     P5-calibrated). They tie each framing scalar to a genuine committed Star/Interior conserved arm
//     while keeping the maps total, finite, and monotone (PLANET-CARD-SCALARS). ---

/// Baseline (companion-free) day length — the modeled rotation period when the spin energy arm is
/// genesis-zero. Faster spin shortens the day below this floor.
const DAY_LENGTH_BASELINE: f64 = 24.0;
/// Spin-energy → rotation-rate coupling: `day = BASELINE / (1 + k·|spin_energy|)`. Larger spin energy
/// ⇒ a shorter day (a monotone-decreasing, always-positive map).
const DAY_LENGTH_SPIN_COUPLING: f64 = 0.5;
/// Baseline (genesis) orbital period — the modeled period when the orbital angular-momentum arm is
/// genesis-zero. More orbital angular momentum lengthens the period above this floor.
const ORBITAL_PERIOD_BASELINE: f64 = 365.0;
/// Orbital-AM → period coupling: `period = BASELINE · (1 + k·|orbital_L|)`. More orbital angular
/// momentum ⇒ a wider/slower orbit ⇒ a longer period (a monotone-increasing, always-positive map).
const ORBITAL_PERIOD_AM_COUPLING: f64 = 0.01;
/// Companion-AM → moon-count coupling: `moons = floor(k·|companion_L|)`, capped at [`MOON_CAP`]. A
/// genesis-zero companion arm ⇒ `0` moons (D-001 — never invented).
const MOON_COUNT_AM_COUPLING: f64 = 0.1;
/// The modeled moon-count cap (a small bounded count — the framing scalar, not a dynamical entity).
const MOON_CAP: u8 = 8;
/// Maximum modeled axial obliquity in degrees (the map is `[0, 90)` — a tilt never reaches a full
/// pole-in-plane 90°). The spin-vs-orbital AM partition scales this band.
const OBLIQUITY_MAX_DEG: f64 = 89.0;

impl PlanetCardScalars {
    /// Derive the once-per-run planet-card framing scalars from the committed Star/Interior
    /// conserved-arm state (read-only scalar copies — never a `Stock`; the same derive-from-committed
    /// pattern as [`AtmosphereRender::from_committed`]). PURE / total / deterministic (NF-1): every map
    /// is a bounded rational function of the committed arm magnitudes (no transcendental, no panic).
    ///
    /// The four derivations (DECISIONS D-056/D-062, `PLANET-CARD-SCALARS`):
    /// - `orbital_period` ← `|`orbital angular-momentum arm`|` (Star-owned) — more orbital AM ⇒ longer
    ///   period; genesis-zero ⇒ the baseline.
    /// - `day_length` ← `|`spin energy arm`|` (Star-owned) — more spin energy ⇒ shorter day;
    ///   genesis-zero ⇒ the baseline.
    /// - `moon_count` ← `|`companion angular-momentum arm`|` (Star-owned) — genesis-zero ⇒ `0` (D-001).
    /// - `axial_obliquity_deg` ← the spin-vs-orbital AM partition (Interior/geophysical) — genesis-zero
    ///   ⇒ `0`.
    ///
    /// `modeled` is `true`: the underlying conserved quantities ARE committed; only their snapshot
    /// values are projected (the renderer authors no kernel fact — REQUIREMENTS L2651).
    #[must_use]
    fn from_committed(world: &crate::WorldState) -> Self {
        let spin_energy = world
            .energy_arms()
            .get(crate::ENERGY_ARM_SPIN)
            .map_or(0.0, ages_conserve::Stock::value)
            .abs();
        let orbital_l = world
            .angular_momentum_arms()
            .get(crate::ANGMOM_ARM_ORBITAL)
            .map_or(0.0, ages_conserve::Stock::value)
            .abs();
        let spin_l = world
            .angular_momentum_arms()
            .get(crate::ANGMOM_ARM_SPIN)
            .map_or(0.0, ages_conserve::Stock::value)
            .abs();
        let companion_l = world
            .angular_momentum_arms()
            .get(crate::ANGMOM_ARM_COMPANION)
            .map_or(0.0, ages_conserve::Stock::value)
            .abs();

        Self {
            modeled: true,
            moon_count: moon_count_from_companion(companion_l),
            axial_obliquity_deg: obliquity_from_spin_orbital(spin_l, orbital_l),
            day_length: day_length_from_spin_energy(spin_energy),
            orbital_period: orbital_period_from_am(orbital_l),
        }
    }
}

/// Modeled rotation / day length from the committed spin energy arm magnitude: a monotone-decreasing,
/// always-positive rational map (faster spin ⇒ shorter day). Total / finite: a non-finite input maps
/// to the baseline (defensive — the committed arm is always finite).
#[must_use]
fn day_length_from_spin_energy(spin_energy_abs: f64) -> f64 {
    if !spin_energy_abs.is_finite() {
        return DAY_LENGTH_BASELINE;
    }
    DAY_LENGTH_BASELINE / (1.0 + DAY_LENGTH_SPIN_COUPLING * spin_energy_abs.max(0.0))
}

/// Modeled orbital period from the committed orbital angular-momentum arm magnitude: a
/// monotone-increasing, always-positive rational map (more orbital AM ⇒ longer period). Total /
/// finite: a non-finite input maps to the baseline.
#[must_use]
fn orbital_period_from_am(orbital_l_abs: f64) -> f64 {
    if !orbital_l_abs.is_finite() {
        return ORBITAL_PERIOD_BASELINE;
    }
    ORBITAL_PERIOD_BASELINE * (1.0 + ORBITAL_PERIOD_AM_COUPLING * orbital_l_abs.max(0.0))
}

/// Modeled moon / companion count from the committed companion angular-momentum arm magnitude:
/// `floor(k·|companion_L|)`, capped at [`MOON_CAP`]. A genesis-zero companion arm ⇒ `0` (D-001 — a
/// scalar with no committed source is `0`, never invented). Total / finite.
#[must_use]
fn moon_count_from_companion(companion_l_abs: f64) -> u8 {
    if !companion_l_abs.is_finite() || companion_l_abs <= 0.0 {
        return 0;
    }
    let raw = (MOON_COUNT_AM_COUPLING * companion_l_abs).floor();
    // `raw` is finite and >= 0 here; clamp into the cap band, then the cast is in range (0..=MOON_CAP).
    let capped = raw.clamp(0.0, f64::from(MOON_CAP));
    // `capped` is an integer-valued f64 in [0, MOON_CAP], so the cast is exact and never truncates.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let n = capped as u8;
    n.min(MOON_CAP)
}

/// Modeled axial obliquity (tilt) in degrees from the spin-vs-orbital angular-momentum partition:
/// `OBLIQUITY_MAX · |spin_L| / (|spin_L| + |orbital_L|)`, in `[0, OBLIQUITY_MAX]` (a bounded `[0, 90)`
/// tilt). A genesis-zero spin AND orbital arm ⇒ `0` (no committed partition). Total / finite: a
/// degenerate (zero-sum) partition maps to `0`.
#[must_use]
fn obliquity_from_spin_orbital(spin_l_abs: f64, orbital_l_abs: f64) -> f64 {
    let spin = if spin_l_abs.is_finite() {
        spin_l_abs.max(0.0)
    } else {
        0.0
    };
    let orbital = if orbital_l_abs.is_finite() {
        orbital_l_abs.max(0.0)
    } else {
        0.0
    };
    let total = spin + orbital;
    // An exact-zero partition (genesis or both-zero) has no committed tilt → 0 (mask the sign bit to
    // detect exact +0.0 / -0.0 without tripping `float_cmp`).
    if (total.to_bits() & !(1u64 << 63)) == 0 {
        return 0.0;
    }
    OBLIQUITY_MAX_DEG * (spin / total)
}

/// Project one cell's committed biosphere arena + lineage-population balances into a fixed-`K`
/// [`CellBiosphereRender`] (read-only aggregate; the focal lineage is the largest-population slot).
#[allow(clippy::large_stack_arrays)] // the fixed-K lineage-slot array IS the NF-3 bound (frozen `K`).
fn project_cell_biosphere(world: &crate::WorldState, cell: usize) -> CellBiosphereRender {
    let slots_arena = world.biosphere.get(cell);
    let pop_arena = world.lineage_population().get(cell);
    let mut slots = [LineageRender::EMPTY; crate::K];
    let mut focal_lineage = 0u32;
    let mut focal_pop = f64::NEG_INFINITY;
    // Trophic split (MINOR, REQUIREMENTS L2665-2666): the per-cell producer biomass aggregate is the
    // sum of slot `biomass` over PRODUCER slots (`LineageSlot::trophic == 0`), heterotroph biomass the
    // sum over HETEROTROPH / higher-consumer slots (`trophic >= 1`). A read-only `f64` sum over the
    // same committed population balances the slots carry — never a `Stock`.
    let mut producer_biomass = 0.0f64;
    let mut heterotroph_biomass = 0.0f64;
    for (s, slot) in slots.iter_mut().enumerate() {
        let trophic = slots_arena
            .and_then(|a| a.get(s))
            .map_or(0, |ls| ls.trophic);
        let traits = slots_arena
            .and_then(|a| a.get(s))
            .map_or([0.0; crate::N_BINS], |ls| ls.traits.bins);
        let population = pop_arena
            .and_then(|a| a.get(s))
            .map_or(0.0, ages_conserve::Stock::value);
        *slot = LineageRender {
            trophic,
            population,
            biomass: population,
            traits,
        };
        if trophic == 0 {
            producer_biomass += population;
        } else {
            heterotroph_biomass += population;
        }
        if population > focal_pop {
            focal_pop = population;
            focal_lineage = u32::try_from(s).unwrap_or(0);
        }
    }
    // Focal-lineage organism descriptors: read the cell's per-cell SoA (totality — a short SoA yields
    // the genesis-default descriptor rather than panicking, NF-7).
    CellBiosphereRender {
        slots,
        focal_lineage,
        producer_biomass,
        heterotroph_biomass,
        body_plan: world.body_plan.get(cell).copied().unwrap_or_default(),
        body_size: world.body_size.get(cell).copied().unwrap_or_default(),
        metabolic_tempo: world.metabolic_tempo.get(cell).copied().unwrap_or_default(),
        sense_modalities: world
            .sense_modalities
            .get(cell)
            .copied()
            .unwrap_or_default(),
        mind_type: world.mind_type.get(cell).copied().unwrap_or_default(),
        manipulator_capability: world
            .manipulator_capability
            .get(cell)
            .copied()
            .unwrap_or(0.0),
    }
}

/// Project one civ's committed per-civ + home-cell descriptors into a [`CivRender`] (read-only). The
/// belief / dogmatism are read at the civ's stable HOME cell (`civ % n_cells`, the Civ engine's home
/// convention — L61) in the per-`(cell, civ)` arenas.
fn project_civ(world: &crate::WorldState, civ: usize, n_cells: usize, n_civ: usize) -> CivRender {
    let state = world
        .civ_state
        .get(civ)
        .copied()
        .unwrap_or(crate::CivState::EMPTY);
    let collapse = world
        .collapse
        .get(civ)
        .copied()
        .unwrap_or(crate::CollapseScalar::EMPTY);
    let (belief, dogmatism_accumulator) = if n_cells == 0 {
        (crate::BeliefDescriptor::EMPTY, 0)
    } else {
        let idx = (civ % n_cells) * n_civ + civ;
        (
            world
                .belief
                .get(idx)
                .copied()
                .unwrap_or(crate::BeliefDescriptor::EMPTY),
            world.dogmatism_accumulator.get(idx).copied().unwrap_or(0),
        )
    };
    // Realized capability state (BLOCKER-1) + claimed-cell count (BLOCKER-2): aggregate the
    // committed per-(cell, civ) `tech_capability` / `influence` over the cells this civ CLAIMS
    // (claimed = `influence[cell * n_civ + civ] > 0`). The capability set is the bitwise-OR UNION of
    // the realized `TechCapabilitySet::bits` across those claimed cells — a fixed-width read-only
    // copy/OR over committed state (NF-3); claimed_cell_count is the count of those claimed cells.
    let mut capability = [0u64; crate::TECH_CAPABILITY_BASIS.div_ceil(64)];
    let mut claimed_cells = 0u32;
    // Per-civ population (D-062): the sum of the committed `lineage_population()` over the cells this civ
    // CLAIMS (same claimed predicate as `claimed_cell_count`). A read-only `f64` sum over the conserved
    // per-`(cell, slot)` `Stock` balances (Σ over the cell's `K` lineage slots via `Stock::value`) — NO
    // new kernel field, never a `Stock`. Mirrors the `claimed_cell_count` derivation pattern.
    let mut population = 0.0f64;
    let lineage = world.lineage_population();
    for cell in 0..n_cells {
        let cc_idx = cell * n_civ + civ;
        let claimed = world.influence.get(cc_idx).copied().unwrap_or(0) > 0;
        if claimed {
            claimed_cells += 1;
            if let Some(set) = world.tech_capability.get(cc_idx) {
                for (word, src) in capability.iter_mut().zip(set.bits.iter()) {
                    *word |= *src;
                }
            }
            if let Some(arena) = lineage.get(cell) {
                for s in 0..crate::K {
                    population += arena.get(s).map_or(0.0, ages_conserve::Stock::value);
                }
            }
        }
    }
    // Tool count (MAJOR-1): the popcount of the realized capability union — the number of distinct
    // capabilities / tools the civ holds.
    let tool_count: u32 = capability.iter().map(|w| w.count_ones()).sum();
    let parent = world
        .civ_parent
        .get(civ)
        .copied()
        .filter(|&p| p != crate::NO_CIV_PARENT);
    let war_at = |i: usize| {
        world
            .civ_war_since
            .get(i)
            .is_some_and(|&t| t != crate::SINCE_INACTIVE)
    };
    let at_war_with: Vec<u16> = (0..n_civ)
        .filter(|&other| {
            other != civ && (war_at(civ * n_civ + other) || war_at(other * n_civ + civ))
        })
        .filter_map(|other| u16::try_from(other).ok())
        .collect();
    CivRender {
        state,
        collapse,
        belief,
        dogmatism_accumulator,
        capability,
        claimed_cell_count: claimed_cells,
        tool_count,
        population,
        cohesion: world.civ_cohesion.get(civ).copied().unwrap_or(0.0),
        parent,
        at_war_with,
    }
}

/// The committed nomad standing at `cell` (D-136): Life's FOCAL balance where the cell is mind-bearing
/// and no civ claims it (no influence, and not the home of a civ that has not fallen) — the same
/// predicate the Life engine's nomad step uses. `0.0` when nomads are off.
fn nomad_presence(world: &crate::WorldState, cell: usize) -> f64 {
    let lever = world.civ_levers.nomad_cap_fraction;
    if !(lever.is_finite() && lever > 0.0) {
        return 0.0;
    }
    if matches!(
        world.mind_type.get(cell).copied().unwrap_or_default(),
        crate::MindType::None
    ) {
        return 0.0;
    }
    let n_civ = world.n_civ;
    let influenced = (0..n_civ).any(|civ| {
        world
            .influence
            .get(cell * n_civ + civ)
            .copied()
            .unwrap_or(0)
            > 0
    });
    let live_home = (0..n_civ).any(|civ| {
        world.civ_home_cell(civ) == Some(cell)
            && world.civ_state.get(civ).is_some_and(|s| {
                !matches!(
                    s.phase,
                    crate::CivPhase::Collapsing | crate::CivPhase::Succeeded
                )
            })
    });
    if influenced || live_home {
        return 0.0;
    }
    world
        .lineage_population()
        .get(cell)
        .and_then(|arena| arena.get(crate::FOCAL_SLOT))
        .map_or(0.0, ages_conserve::Stock::value)
        .max(0.0)
}

/// Project one `(cell, civ)` knowledge arena + inheritance descriptor into a bounded
/// [`KnowledgeSummaryRender`] (read-only aggregate counts; bounded by the arena cap `H`).
fn project_knowledge(world: &crate::WorldState, idx: usize) -> KnowledgeSummaryRender {
    use crate::{CollapseTag, ConfirmationState, Node};
    let mut confirmed = 0u32;
    let mut overturned = 0u32;
    let mut proposed = 0u32;
    let mut entrench_rank = 0u8;
    // Topology aggregates (PROJ-KNOWLEDGE-GRAPH §E): edge-kind counts, derived channels, max
    // dependency depth, count of confirmed DERIVED (depth>=1) nodes, and a fixed-width per-node
    // band/sign/confirmation sample — all bounded by the arena caps and in canonical slot order (NF-1).
    let mut depends_on_edges = 0u32;
    let mut refines_edges = 0u32;
    let mut contradicts_edges = 0u32;
    let mut derived_channels = 0u32;
    let mut max_depth = 0u32;
    let mut derived_node_count = 0u32;
    let mut top_nodes = [KnowledgeNodeIdentity::EMPTY; KNOWLEDGE_TOPOLOGY_SAMPLE];
    if let Some(arena) = world.knowledge.get(idx) {
        // Per-node longest-DependsOn-chain memo (depth), bounded by the live-node count `H` (a cycle
        // saturates to that bound). Built ONCE; canonical (ascending slot) iteration only — NF-1.
        let depth = knowledge_depth_memo(arena);
        let mut sample_filled = 0usize;
        for (slot, node) in arena.nodes.iter().enumerate() {
            if let Node::Live {
                band,
                sign,
                confirmation,
                institutional_breadth,
                ..
            } = node
            {
                match confirmation {
                    ConfirmationState::Confirmed => confirmed += 1,
                    ConfirmationState::Overturned => overturned += 1,
                    ConfirmationState::Proposed => proposed += 1,
                }
                let node_depth = depth.get(slot).copied().unwrap_or(0);
                max_depth = max_depth.max(node_depth);
                if *confirmation == ConfirmationState::Confirmed {
                    let rank = match institutional_breadth {
                        CollapseTag::Unknown => 0,
                        CollapseTag::Low => 1,
                        CollapseTag::Medium => 2,
                        CollapseTag::High => 3,
                    };
                    entrench_rank = entrench_rank.max(rank);
                    if node_depth >= 1 {
                        derived_node_count += 1;
                    }
                }
                if sample_filled < KNOWLEDGE_TOPOLOGY_SAMPLE {
                    top_nodes[sample_filled] = KnowledgeNodeIdentity {
                        occupied: 1,
                        band: qual_band_rank(*band),
                        sign: qual_sign_rank(*sign),
                        confirmation: confirmation_rank(*confirmation),
                    };
                    sample_filled += 1;
                }
            }
        }
        for edge in &arena.edges {
            if let crate::Edge::Live { kind, .. } = edge {
                match kind {
                    crate::EdgeKind::DependsOn => depends_on_edges += 1,
                    crate::EdgeKind::Refines => refines_edges += 1,
                    crate::EdgeKind::Contradicts => contradicts_edges += 1,
                }
            }
        }
        for ch in &arena.derived {
            if matches!(ch, crate::DerivedChannel::Live { .. }) {
                derived_channels += 1;
            }
        }
    }
    // DISTINCT myth-lifecycle ranks from the committed inheritance descriptor (MAJOR-3): mythologize
    // / corrupt / unease are THREE SEPARATE committed `MythTag`s (faithful transmission vs
    // myth-distortion are opposite signals — REQUIREMENTS L2685), so they are projected as separate
    // ranks, NOT summed into one count.
    let (mythologized, corrupted, unease) = world.inheritance.get(idx).map_or((0, 0, 0), |inh| {
        (
            u32::from(myth_rank(inh.mythologize)),
            u32::from(myth_rank(inh.corrupt)),
            u32::from(myth_rank(inh.unease)),
        )
    });
    KnowledgeSummaryRender {
        confirmed,
        overturned,
        proposed,
        mythologized,
        corrupted,
        unease,
        entrenchment: entrench_rank,
        depends_on_edges,
        refines_edges,
        contradicts_edges,
        derived_channels,
        max_depth,
        derived_node_count,
        top_nodes,
    }
}

/// The qualitative-strength band rank (`0` Unknown … `4` Strong) of a committed [`crate::QualBand`] —
/// a small ordinal kernel fact (anti-omniscience: a rank over closed buckets, never a coefficient).
fn qual_band_rank(band: crate::QualBand) -> u8 {
    match band {
        crate::QualBand::Unknown => 0,
        crate::QualBand::Negligible => 1,
        crate::QualBand::Weak => 2,
        crate::QualBand::Moderate => 3,
        crate::QualBand::Strong => 4,
    }
}

/// The qualitative-sign rank (`0` Unknown, `1` Positive, `2` Negative) of a committed
/// [`crate::QualSign`] — a small ordinal over the closed three-state sign enum.
fn qual_sign_rank(sign: crate::QualSign) -> u8 {
    match sign {
        crate::QualSign::Unknown => 0,
        crate::QualSign::Positive => 1,
        crate::QualSign::Negative => 2,
    }
}

/// The confirmation-lifecycle rank (`0` Proposed, `1` Confirmed, `2` Overturned) of a committed
/// [`crate::ConfirmationState`].
fn confirmation_rank(c: crate::ConfirmationState) -> u8 {
    match c {
        crate::ConfirmationState::Proposed => 0,
        crate::ConfirmationState::Confirmed => 1,
        crate::ConfirmationState::Overturned => 2,
    }
}

/// Build the per-node longest-`DependsOn`-chain depth memo for one knowledge arena (a READ-ONLY
/// projection mirror of `ages_science::graph::dependency_depth_memo` — that crate depends on
/// `ages_world`, so this layer cannot depend back on it; the algorithm is reproduced here for the
/// projection). Returns one depth per node slot (a node with no incoming `DependsOn` chain has depth
/// `0`; depth `k` means a `DependsOn` chain of length `k` reaches it). Determinism (NF-1): the result
/// is the order-independent MAX of predecessor chains; iteration is ascending slot order. Bounded
/// (NF-3): a fixed `Vec` sized to the arena's node capacity; a cycle saturates each member's depth to
/// the node-count bound (no unbounded recursion — an explicit visited guard). Total / no panic.
fn knowledge_depth_memo<const H: usize, const E: usize, const D: usize>(
    arena: &crate::KnowledgeArena<H, E, D>,
) -> Vec<u32> {
    let n = arena.nodes.capacity();
    let edge_cap = arena.edges.capacity();
    // Adjacency: for each `DependsOn` edge `from -> to`, `from` depends on `to`, so `from`'s chain is
    // 1 + `to`'s chain. We compute each node's longest chain over its outgoing DependsOn edges.
    let live = |slot: usize| matches!(arena.nodes.get(slot), Some(crate::Node::Live { .. }));
    let mut depth = vec![0u32; n];
    // Iterative longest-chain with memoization + an explicit on-stack guard (cycle -> saturate to the
    // node-count cap `n`). The cap bounds the value so a cyclic edge set cannot diverge (NF-3).
    let cap = u32::try_from(n).unwrap_or(u32::MAX);
    // 0 = unvisited, 1 = on-stack (gray), 2 = done (black).
    let mut color = vec![0u8; n];
    // Explicit DFS stack of (node, next-edge-cursor) — no recursion (NF-3 bounded depth). The cursor
    // is mutated by INDEX (`stack[top]`), never via a held `last_mut` borrow, so `stack.push` below is
    // free of a borrow conflict.
    let mut stack: Vec<(usize, usize)> = Vec::with_capacity(n);
    for start in 0..n {
        if !live(start) || color[start] == 2 {
            continue;
        }
        stack.clear();
        stack.push((start, 0));
        color[start] = 1;
        while let Some(&(node, _)) = stack.last() {
            // Advance `node`'s edge cursor to its next outgoing live DependsOn edge.
            let mut descended = false;
            loop {
                let top = stack.len() - 1;
                let e = stack[top].1;
                if e >= edge_cap {
                    break;
                }
                stack[top].1 = e + 1;
                if let Some(crate::Edge::Live {
                    from,
                    to,
                    kind: crate::EdgeKind::DependsOn,
                }) = arena.edges.get(e)
                {
                    let (f, t) = (from.0 as usize, to.0 as usize);
                    if f == node && t < n && live(t) {
                        match color[t] {
                            0 => {
                                color[t] = 1;
                                stack.push((t, 0));
                                descended = true;
                                break;
                            }
                            // Back-edge to an on-stack node -> reachable cycle -> saturate to cap.
                            1 => depth[node] = depth[node].max(cap),
                            _ => {
                                depth[node] = depth[node].max(depth[t].saturating_add(1).min(cap));
                            }
                        }
                    }
                }
            }
            if !descended {
                // All edges of `node` consumed: finalize, pop, and fold into the parent's chain.
                color[node] = 2;
                stack.pop();
                if let Some(&(parent, _)) = stack.last() {
                    depth[parent] = depth[parent].max(depth[node].saturating_add(1).min(cap));
                }
            }
        }
    }
    depth
}

/// The rank (`0..=3`) of a committed [`crate::MythTag`] — the bounded aggregate weight a myth tag
/// contributes to the transmitted/mythologized count.
fn myth_rank(tag: crate::MythTag) -> u8 {
    match tag {
        crate::MythTag::None => 0,
        crate::MythTag::Low => 1,
        crate::MythTag::Medium => 2,
        crate::MythTag::High => 3,
    }
}

/// A typed beat event carrying the **core-emitted archetype label** field (SPEC §3.4, AC-P4-04).
///
/// The archetype/development-character label is emitted BY THE CORE here and printed verbatim by the
/// renderer (no renderer-side classifier — AC-P4-04). FROZEN: that the beat carries the core-emitted
/// archetype label field. PROVISIONAL: the label encoding (a small integer id here; the label table
/// is versioned).
///
/// # P3 REUSE (M5/P3, D-039 — no new variants needed)
///
/// The P3 engines' beats (Civilizations collapse / succession / capability-rung emergence / Belief
/// worldview-religion emergence / Knowledge mythologize-or-corrupt threshold crossing — M5-PLAN §2)
/// all REUSE this `Beat`: the `archetype_label` id distinguishes the event KIND (a versioned label
/// table, frozen at P4). A full figures cast REUSES [`Event::PromotionDeferred`]. So P3-SCHEMA adds NO
/// new `Event` / `BeatKind` variant — the frozen variant set already suffices (reuse preferred over a
/// schema widening that would bump the feed axis — NF-6).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BeatKind {
    /// The core-emitted development-character / archetype label, printed VERBATIM by the renderer
    /// (AC-P4-04 — an unrecognized label still prints verbatim). PROVISIONAL encoding (label id).
    pub archetype_label: u16,
    /// WHO the beat is about: the stable civ index this beat concerns, or [`NO_SUBJECT_CIV`] for a
    /// beat with no single civ subject (climate tips, geology, abiogenesis, era ratchets — the
    /// planet-scale beats). Lets the narrator say "Civ 3 …" instead of an anonymous archetype.
    /// PROVISIONAL (P3-CIV-32): a who/why/when payload the core already computes at emit.
    pub subject_civ: u16,
    /// WHEN the beat fired: the committed macro-tick at emit (`StepCtx::macro_tick`). Lets the
    /// narrator date a beat ("… fell at year 80") without the renderer reconstructing emit order.
    pub tick: u64,
    /// WHY the beat fired: a secondary classifier (`CAUSE_*`) interpreted in light of
    /// `archetype_label` — e.g. for a collapse beat it distinguishes resource exhaustion from a
    /// cohesion fracture from compounding pressure. [`CAUSE_NONE`] when the kind needs no refinement.
    pub cause: u16,
    /// The OTHER civ of a pair beat (war, peace, battle, breakaway parent, alliance dissolved), or
    /// [`NO_OBJECT_CIV`] when the beat concerns a single civ or none.
    pub object_civ: u16,
}

/// [`BeatKind::object_civ`] sentinel: the beat has no second civ.
pub const NO_OBJECT_CIV: u16 = u16::MAX;

/// [`BeatKind::subject_civ`] sentinel: the beat is planet-scale / has no single civ subject.
pub const NO_SUBJECT_CIV: u16 = u16::MAX;

/// [`BeatKind::cause`]: no secondary refinement (the `archetype_label` alone says why).
pub const CAUSE_NONE: u16 = 0;
/// [`BeatKind::cause`] for a collapse beat: the civ ran its limiting resource to exhaustion.
pub const CAUSE_RESOURCE_EXHAUSTION: u16 = 1;
/// [`BeatKind::cause`] for a collapse beat: social cohesion failed (incl. #40 elite overproduction).
pub const CAUSE_COHESION_FRACTURE: u16 = 2;
/// [`BeatKind::cause`] for a collapse beat: compounding multi-pressure overwhelmed resilience (#39).
pub const CAUSE_COMPOUNDING_PRESSURE: u16 = 3;
/// [`BeatKind::cause`] for a collapse beat: a sustained resource deficit tipped a stressed society.
pub const CAUSE_RESOURCE_DEFICIT: u16 = 4;
/// [`BeatKind::cause`] for a war / conquest beat.
pub const CAUSE_WAR: u16 = 5;
/// [`BeatKind::cause`] for a succession (a civ recovered from collapse into a successor).
pub const CAUSE_SUCCESSION: u16 = 6;
/// [`BeatKind::cause`] for a dynasty (a successor rose where a predecessor had fallen).
pub const CAUSE_DYNASTY: u16 = 7;
/// [`BeatKind::cause`] for a collapse beat: a sustained food crisis (V1 reason, D-136).
pub const CAUSE_FOOD_CRISIS: u16 = 8;
/// [`BeatKind::cause`] for a collapse beat: no discovery or refinement for too long (V1, D-136).
pub const CAUSE_KNOWLEDGE_PLATEAU: u16 = 9;
/// [`BeatKind::cause`] for a collapse beat: dogma locked the culture for too long (V1, D-136).
pub const CAUSE_CULTURAL_LOCK: u16 = 10;
/// [`BeatKind::cause`] for a collapse beat: the territory stayed too small (V1, D-136).
pub const CAUSE_TERRITORY_TOO_SMALL: u16 = 11;
/// [`BeatKind::cause`] for a collapse beat: cohesion stayed in civil-war range (V1, D-136).
pub const CAUSE_CIVIL_WAR: u16 = 12;
/// [`BeatKind::cause`] for a collapse beat: the population fell below the floor (V1, D-136).
pub const CAUSE_DEPOPULATION: u16 = 13;

impl BeatKind {
    /// A planet-scale beat with no single civ subject and no secondary cause (climate/geology/era/
    /// abiogenesis/star). Carries only the archetype label and the emit tick.
    #[must_use]
    pub const fn at(archetype_label: u16, tick: u64) -> Self {
        Self {
            archetype_label,
            subject_civ: NO_SUBJECT_CIV,
            tick,
            cause: CAUSE_NONE,
            object_civ: NO_OBJECT_CIV,
        }
    }

    /// A civ-scoped beat: WHO (`subject_civ`), WHEN (`tick`), and WHY (`cause`, a `CAUSE_*` code).
    #[must_use]
    pub const fn civ(archetype_label: u16, tick: u64, subject_civ: u16, cause: u16) -> Self {
        Self {
            archetype_label,
            subject_civ,
            tick,
            cause,
            object_civ: NO_OBJECT_CIV,
        }
    }

    /// A civ-PAIR beat: `subject_civ` acts on `object_civ` (war declared, battle, peace, breakaway
    /// from parent, alliance dissolved).
    #[must_use]
    pub const fn civ_pair(
        archetype_label: u16,
        tick: u64,
        subject_civ: u16,
        object_civ: u16,
        cause: u16,
    ) -> Self {
        Self {
            archetype_label,
            subject_civ,
            tick,
            cause,
            object_civ,
        }
    }
}

/// A structured diagnostic the edge consumes (no in-kernel logging — NF-7). PROVISIONAL payload.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Diagnostic {
    /// A structured diagnostic code (PROVISIONAL encoding).
    pub code: u16,
}

/// The cause an aborted run carries, rendered by the edge as a `RunAborted` (ARCHITECTURE §3.8,
/// NF-7). FROZEN.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AbortCause {
    /// A committed transition's conservation closure exceeded tolerance.
    ConservationResidual,
    /// The scheduler reached the step-floor still inadmissible.
    AdmissibilityExhaustion,
    /// A panic was caught at the edge's `catch_unwind` boundary (rendered, never propagated).
    PanicUnwind,
}

/// The in-memory event / keyframe value (engine 12's output value — ARCHITECTURE §3.8, SPEC §3.4).
///
/// Sparse (NF-4): the kernel emits these in emit order; the edge serializes them as NDJSON with the
/// header leading. FROZEN variant set (ARCHITECTURE §3.8); PROVISIONAL payload layouts (versioned by
/// `feed_schema_version`).
///
/// `large_enum_variant`: the `Keyframe` variant is INTENTIONALLY large — it carries the complete
/// `RenderState` render-snapshot (REQUIREMENTS L2706 "complete enough"), grown at P4-FEED-SCHEMA. The
/// variant set is FROZEN (D-039), so boxing the keyframe would change the frozen payload type that
/// consumers pattern-match; the size asymmetry is by design (keyframes are sparse — NF-4 — so the
/// per-event footprint is dominated by the rare keyframe regardless).
#[allow(clippy::large_enum_variant)]
#[derive(Clone, PartialEq, Debug)]
pub enum Event {
    /// Committed render-state incl. committed epoch class; EXCLUDES scheduler/pending-integration
    /// state ⇒ re-render only (SPEC §3.4).
    Keyframe(Keyframe),
    /// A typed beat event carrying the core-emitted archetype label field.
    Beat(BeatKind),
    /// The figures cast is full ⇒ a promotion was blocked and DEFERRED (recorded, never silent — §6).
    PromotionDeferred {
        /// The civilization whose promotion was deferred.
        civ: u16,
    },
    /// A structured diagnostic channel the edge consumes (no in-kernel logging — NF-7).
    Diagnostic(Diagnostic),
    /// A clean end of run.
    RunEnd,
    /// An aborted run; the edge renders this from a returned [`crate::StepError`] (NF-7).
    RunAborted(AbortCause),
}

#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;
    use crate::{
        CivPhase, ClimateMode, DynamoState, FigureSlot, InheritanceDescriptor, MythTag,
        TechCapabilitySet, TectonicMode, WorldState, CIV_CEILING, FIGURE_CAP, K, N_BINS,
        TECH_CAPABILITY_BASIS,
    };

    #[test]
    fn default_render_state_is_an_empty_payload() {
        // The genesis/empty payload (every consumer builds `RenderState::default()`): all per-cell /
        // per-civ vectors empty, the figures cast an empty FixedCap of FIGURE_CAP.
        let rs = RenderState::default();
        assert!(rs.map.surface_temp.is_empty());
        assert!(rs.biosphere.is_empty());
        assert!(rs.civs.is_empty());
        assert!(rs.standing_relations.is_empty());
        assert!(rs.knowledge.is_empty());
        assert_eq!(rs.figures.capacity(), FIGURE_CAP);
        assert_eq!(rs.global, GlobalRender::default());
    }

    #[test]
    fn render_state_is_clone_partialeq_debug() {
        // The emit policy `.clone()`s RenderState into a Keyframe; the determinism gate compares with
        // `==`; Debug is needed for assertion messages. (A compile-level check + a value round-trip.)
        let w = WorldState::with_dims(4, 2);
        let rs = RenderState::from_committed(&w);
        let cloned = rs.clone();
        assert_eq!(rs, cloned); // PartialEq
        let _ = format!("{rs:?}"); // Debug
    }

    #[test]
    fn from_committed_mirrors_global_aggregate_fields() {
        // Field-presence (global): every global aggregate MIRRORS its committed WorldState source.
        let mut w = WorldState::with_dims(3, 2);
        w.activity = 0.7;
        // D-092: catastrophe_open is now DERIVED — the Snowball climate_mode below makes the accessor
        // (and thus the render mirror) read true; no stored flag to set.
        w.tectonic_mode = TectonicMode::Mobile;
        w.climate_mode = ClimateMode::Snowball;
        w.dynamo_state = DynamoState::On;

        let rs = RenderState::from_committed(&w);
        assert_eq!(rs.global.activity, 0.7);
        assert!(rs.global.catastrophe_open);
        assert_eq!(rs.global.tectonic_mode, TectonicMode::Mobile);
        assert_eq!(rs.global.climate_mode, ClimateMode::Snowball);
        assert_eq!(rs.global.dynamo_state, DynamoState::On);
        assert_eq!(rs.global.n_cells, 3);
        assert_eq!(rs.global.n_civ, 2);
        // D-056/D-062 (PLANET-CARD-SCALARS): the planet-card scalars are now MODELED — derived from the
        // committed Star/Interior conserved arms (genesis-zero arms ⇒ the documented baselines / 0).
        assert!(rs.global.planet_card.modeled);
    }

    /// Seed the Star-owned angular-momentum + spin-energy arms with non-zero quantity via the ONLY
    /// mutation route (`with_reservoirs` + paired `transfer_arm`) so the planet-card derivations are
    /// OBSERVABLE. We credit orbital/spin/companion AM (and spin Energy) by debiting their partner arms
    /// (which legitimately go negative — positivity is an upstream scheduler concern, §C).
    fn seed_planet_card_arms(w: &mut WorldState) {
        w.with_reservoirs(|_next, arms| {
            // spin -> orbital AM gives orbital_L = +200 (spin_L = -200 after this leg)...
            let _ = arms.transfer_arm(
                crate::Invariant::AngularMomentum,
                crate::ANGMOM_ARM_SPIN,
                crate::ANGMOM_ARM_ORBITAL,
                200.0,
            );
            // ...companion -> spin gives spin_L = -200 + 50 = -150 and companion_L = -50 (|·| used).
            let _ = arms.transfer_arm(
                crate::Invariant::AngularMomentum,
                crate::ANGMOM_ARM_COMPANION,
                crate::ANGMOM_ARM_SPIN,
                50.0,
            );
            // orbital -> spin Energy gives spin Energy = +4 (orbital Energy = -4).
            let _ = arms.transfer_arm(
                crate::Invariant::Energy,
                crate::ENERGY_ARM_ORBITAL,
                crate::ENERGY_ARM_SPIN,
                4.0,
            );
        });
    }

    #[test]
    fn planet_card_genesis_is_modeled_with_documented_baselines() {
        // PLANET-CARD-SCALARS: a genesis world (genesis-zero arms) yields modeled:true with the
        // documented baselines — moon_count 0, obliquity 0 (no committed AM partition), day_length the
        // baseline, orbital_period the baseline. Honest (D-001): a scalar with no committed source is 0
        // / the baseline, never invented.
        let w = WorldState::with_dims(4, 0);
        let pc = RenderState::from_committed(&w).global.planet_card;
        assert!(pc.modeled);
        assert_eq!(pc.moon_count, 0);
        assert_eq!(pc.axial_obliquity_deg, 0.0);
        assert_eq!(pc.day_length, DAY_LENGTH_BASELINE);
        assert_eq!(pc.orbital_period, ORBITAL_PERIOD_BASELINE);
    }

    #[test]
    fn planet_card_scalars_derive_from_committed_arms_exact_values() {
        // PLANET-CARD-SCALARS: with the Star-owned arms seeded, each scalar takes its EXACT derived
        // value, tied to the relevant committed conserved arm (the derive-from-arms contract).
        let mut w = WorldState::with_dims(4, 0);
        seed_planet_card_arms(&mut w);

        // Confirm the committed arm magnitudes the derivations read (the genuine P1 quantities).
        let spin_energy = w.energy_arms()[crate::ENERGY_ARM_SPIN].value().abs();
        let orbital_l = w.angular_momentum_arms()[crate::ANGMOM_ARM_ORBITAL]
            .value()
            .abs();
        let spin_l = w.angular_momentum_arms()[crate::ANGMOM_ARM_SPIN]
            .value()
            .abs();
        let companion_l = w.angular_momentum_arms()[crate::ANGMOM_ARM_COMPANION]
            .value()
            .abs();
        assert_eq!(spin_energy, 4.0);
        assert_eq!(orbital_l, 200.0);
        assert_eq!(spin_l, 150.0);
        assert_eq!(companion_l, 50.0);

        let pc = RenderState::from_committed(&w).global.planet_card;
        assert!(pc.modeled);
        // day_length = BASELINE / (1 + 0.5·4) = 24 / 3 = 8.
        assert_eq!(pc.day_length, DAY_LENGTH_BASELINE / (1.0 + 0.5 * 4.0));
        // orbital_period = BASELINE · (1 + 0.01·200) = 365 · 3 = 1095.
        assert_eq!(
            pc.orbital_period,
            ORBITAL_PERIOD_BASELINE * (1.0 + 0.01 * 200.0)
        );
        // moon_count = floor(0.1·50) = 5 (within the cap).
        assert_eq!(pc.moon_count, 5);
        // obliquity = 89 · 150 / (150 + 200) = 89 · 3/7.
        assert_eq!(
            pc.axial_obliquity_deg,
            OBLIQUITY_MAX_DEG * (spin_l / (spin_l + orbital_l))
        );
    }

    #[test]
    fn planet_card_derivations_are_total_monotone_and_bounded() {
        // The derivation helpers are total/finite and respect their documented monotonicity + bounds.
        // day_length: monotone-decreasing, always positive.
        assert!(day_length_from_spin_energy(0.0) > day_length_from_spin_energy(10.0));
        assert!(day_length_from_spin_energy(1.0e9) > 0.0);
        assert_eq!(day_length_from_spin_energy(f64::NAN), DAY_LENGTH_BASELINE);
        // orbital_period: monotone-increasing, always positive.
        assert!(orbital_period_from_am(10.0) > orbital_period_from_am(0.0));
        assert!(orbital_period_from_am(1.0e9).is_finite());
        assert_eq!(
            orbital_period_from_am(f64::INFINITY),
            ORBITAL_PERIOD_BASELINE
        );
        // moon_count: 0 at/below zero, capped at MOON_CAP, monotone.
        assert_eq!(moon_count_from_companion(0.0), 0);
        assert_eq!(moon_count_from_companion(-5.0), 0);
        assert_eq!(moon_count_from_companion(1.0e9), MOON_CAP);
        assert!(moon_count_from_companion(60.0) >= moon_count_from_companion(40.0));
        // obliquity: in [0, OBLIQUITY_MAX], 0 for a zero partition, rises with the spin fraction.
        assert_eq!(obliquity_from_spin_orbital(0.0, 0.0), 0.0);
        let o = obliquity_from_spin_orbital(1.0, 1.0);
        assert!((0.0..=OBLIQUITY_MAX_DEG).contains(&o));
        assert!(obliquity_from_spin_orbital(3.0, 1.0) > obliquity_from_spin_orbital(1.0, 3.0));
        // all-spin partition → the max band; finite inputs stay bounded.
        assert!(obliquity_from_spin_orbital(1.0, 0.0) <= OBLIQUITY_MAX_DEG);
    }

    #[test]
    fn from_committed_mirrors_per_cell_map_fields() {
        // Field-presence (per-cell map): each per-cell SoA mirror copies its committed source AND is
        // sized to n_cells (the NF-3 type-level bound, realized against the committed count).
        let mut w = WorldState::with_dims(3, 0);
        w.surface_temp = vec![280.0, 290.0, 300.0];
        w.albedo = vec![0.1, 0.2, 0.3];
        w.continental_area = vec![0.4, 0.5, 0.6];
        w.gpp = vec![0.7, 0.8, 0.9];
        w.mortality = vec![1.0, 1.1, 1.2];

        let rs = RenderState::from_committed(&w);
        assert_eq!(rs.map.surface_temp, vec![280.0, 290.0, 300.0]);
        assert_eq!(rs.map.albedo, vec![0.1, 0.2, 0.3]);
        assert_eq!(rs.map.continental_area, vec![0.4, 0.5, 0.6]);
        assert_eq!(rs.map.gpp, vec![0.7, 0.8, 0.9]);
        // carrying_capacity surfaces the SAME committed gpp driver (REQUIREMENTS L2666).
        assert_eq!(rs.map.carrying_capacity, rs.map.gpp);
        assert_eq!(rs.map.mortality, vec![1.0, 1.1, 1.2]);
        // population/nutrient are read-only f64 copies of the committed reservoir balances (genesis 0).
        assert_eq!(rs.map.population, vec![0.0, 0.0, 0.0]);
        assert_eq!(rs.map.nutrient.len(), 3);
    }

    #[test]
    fn from_committed_mirrors_per_civ_and_relations() {
        // Field-presence (per-civ + standing relations): one CivRender per stable civ index, the
        // directional relations matrix n_civ*n_civ.
        let mut w = WorldState::with_dims(2, 2);
        w.civ_state[0].phase = CivPhase::Mature;
        w.civ_state[1].phase = CivPhase::Collapsing;

        let rs = RenderState::from_committed(&w);
        assert_eq!(rs.civs.len(), 2);
        assert_eq!(rs.civs[0].state.phase, CivPhase::Mature);
        assert_eq!(rs.civs[1].state.phase, CivPhase::Collapsing);
        assert_eq!(rs.standing_relations.len(), 2 * 2);
        assert_eq!(rs.knowledge.len(), 2 * 2);
    }

    #[test]
    fn from_committed_projects_cohesion_parent_wars_and_nomads() {
        let mut w = WorldState::with_dims(3, 3);
        w.civ_cohesion = vec![0.25, 0.5, 0.875];
        w.civ_parent[2] = 0;
        // Civ 0 at war with civ 2, recorded in one direction only; civ 1 at peace.
        w.civ_war_since[2 * 3] = 40;
        w.civ_levers.nomad_cap_fraction = 0.5;
        w.mind_type = vec![crate::MindType::Solitary; 3];
        w.influence[3] = 4; // cell 1 claimed by civ 0
        w.civ_home_cell = vec![2, 2, 2];
        w.civ_state[0].phase = CivPhase::Mature;
        for cell in 0..3 {
            assert!(w.seed_lineage_population(cell, crate::FOCAL_SLOT, 7.0));
        }

        let rs = RenderState::from_committed(&w);
        assert_eq!(rs.civs[0].cohesion, 0.25);
        assert_eq!(rs.civs[2].cohesion, 0.875);
        assert_eq!(rs.civs[0].parent, None);
        assert_eq!(rs.civs[2].parent, Some(0));
        assert_eq!(rs.civs[0].at_war_with, vec![2]);
        assert_eq!(rs.civs[1].at_war_with, Vec::<u16>::new());
        assert_eq!(rs.civs[2].at_war_with, vec![0]);
        // Cell 0 unclaimed → nomads; cell 1 influenced; cell 2 a live civ's home.
        assert_eq!(rs.map.nomads, vec![7.0, 0.0, 0.0]);

        w.civ_levers.nomad_cap_fraction = 0.0;
        assert_eq!(RenderState::from_committed(&w).map.nomads, vec![0.0; 3]);
    }

    #[test]
    fn from_committed_projects_realized_capability_claimed_cells_and_tool_count() {
        // BLOCKER-1 / BLOCKER-2 / MAJOR-1: the per-civ capability set is the bitwise-OR UNION of the
        // committed `tech_capability` over the cells the civ CLAIMS (claimed = `influence > 0`);
        // claimed_cell_count counts those cells; tool_count is the popcount of the union.
        let n_cells = 4usize;
        let n_civ = 2usize;
        let mut w = WorldState::with_dims(n_cells, n_civ);
        let civ = 0usize;
        let cc = |cell: usize| cell * n_civ + civ;
        // Civ 0 claims cells 1 and 3 (influence > 0); cells 0 and 2 are unclaimed (influence 0).
        w.influence[cc(1)] = 3; // claimed
        w.influence[cc(3)] = 1; // claimed
                                // Seed distinct capability bits on the claimed cells; the UNION must OR them together.
        w.tech_capability[cc(1)] = TechCapabilitySet { bits: [0b0001] };
        w.tech_capability[cc(3)] = TechCapabilitySet { bits: [0b0100] };
        // An UNCLAIMED cell's capability bit must NOT enter the union (influence == 0 there).
        w.tech_capability[cc(0)] = TechCapabilitySet { bits: [0b1000] };

        let rs = RenderState::from_committed(&w);
        // Union over the two claimed cells = 0b0001 | 0b0100 = 0b0101; the unclaimed 0b1000 is excluded.
        assert_eq!(rs.civs[civ].capability[0], 0b0101);
        // Claimed-cell count = the two cells with influence > 0.
        assert_eq!(rs.civs[civ].claimed_cell_count, 2);
        // Tool count = popcount of the union (two bits set).
        assert_eq!(rs.civs[civ].tool_count, 2);
        // Civ 1 claims nothing → empty capability, zero counts (the dormant projection).
        assert_eq!(rs.civs[1].capability[0], 0);
        assert_eq!(rs.civs[1].claimed_cell_count, 0);
        assert_eq!(rs.civs[1].tool_count, 0);
    }

    #[test]
    fn from_committed_derives_per_civ_population_over_claimed_cells() {
        // CIV-RENDER-SCALARS (D-062): per-civ population = Σ lineage_population() over the civ's CLAIMED
        // cells (claimed = influence > 0) — DERIVED in `project_civ`, no new kernel field. A civ claiming
        // two cells with known cohort populations sums them; a non-claiming civ gets 0; an UNCLAIMED cell's
        // population does NOT leak into the sum.
        let n_cells = 4usize;
        let n_civ = 2usize;
        let mut w = WorldState::with_dims(n_cells, n_civ);
        let civ = 0usize;
        let cc = |cell: usize| cell * n_civ + civ;
        // Civ 0 claims cells 1 and 3 (influence > 0); cells 0 and 2 are unclaimed.
        w.influence[cc(1)] = 3;
        w.influence[cc(3)] = 1;
        // Seed known cohort populations: cell 1 = 30 + 5 over two slots, cell 3 = 40 (one slot). The UNCLAIMED
        // cell 0 carries a large population that must NOT enter the civ-0 sum.
        w.seed_lineage_population(1, 0, 30.0);
        w.seed_lineage_population(1, 1, 5.0);
        w.seed_lineage_population(3, 0, 40.0);
        w.seed_lineage_population(0, 0, 1000.0); // unclaimed → excluded

        let rs = RenderState::from_committed(&w);
        // Σ over claimed cells 1 and 3 = (30 + 5) + 40 = 75 (the unclaimed cell 0's 1000 is excluded).
        assert_eq!(rs.civs[civ].population, 75.0);
        // A non-claiming civ (civ 1 claims nothing) gets 0.
        assert_eq!(rs.civs[1].population, 0.0);
    }

    #[test]
    fn from_committed_keeps_knowledge_myth_tags_distinct() {
        // MAJOR-3: mythologize / corrupt / unease are THREE SEPARATE committed MythTags — the
        // projection must surface them as DISTINCT ranks, NOT sum them into one count.
        let n_cells = 2usize;
        let n_civ = 1usize;
        let mut w = WorldState::with_dims(n_cells, n_civ);
        let idx = 0usize; // (cell 0, civ 0)
        w.inheritance[idx] = InheritanceDescriptor {
            mythologize: MythTag::High, // rank 3
            corrupt: MythTag::Low,      // rank 1
            unease: MythTag::Medium,    // rank 2
            ..InheritanceDescriptor::EMPTY
        };

        let rs = RenderState::from_committed(&w);
        // Each tag projects to its OWN rank — the old summing bug would have produced 6 in one field.
        assert_eq!(rs.knowledge[idx].mythologized, 3);
        assert_eq!(rs.knowledge[idx].corrupted, 1);
        assert_eq!(rs.knowledge[idx].unease, 2);
        // A descriptor with no tags projects all-zero (genesis EMPTY).
        assert_eq!(rs.knowledge[1].mythologized, 0);
        assert_eq!(rs.knowledge[1].corrupted, 0);
        assert_eq!(rs.knowledge[1].unease, 0);
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn from_committed_projects_knowledge_graph_topology() {
        // PROJ-KNOWLEDGE-GRAPH (DEAD-CODE §E, D-108): the previously-DEAD arena topology — edge-kind
        // counts, derived channels, max dependency depth, confirmed-derived (depth>=1) node count, and
        // the fixed-width per-node band/sign/confirmation identity sample — now reaches the projection.
        use crate::{
            ChannelState, CollapseTag, ConfirmationState, ContentKey, DerivedChannel, Edge,
            EdgeKind, KnowledgeArena, Node, NodeId, QualBand, QualSign,
        };
        use std::sync::Arc;
        let mut w = WorldState::with_dims(1, 1);
        let idx = 0usize;
        let mut arena = KnowledgeArena::<
            { crate::H },
            { crate::MAX_EDGES },
            { crate::MAX_DERIVED_CHANNELS },
        >::empty();
        let mk = |band: QualBand, sign: QualSign, conf: ConfirmationState, breadth: CollapseTag| {
            Node::Live {
                content_key: ContentKey::default(),
                band,
                sign,
                confirmation: conf,
                institutional_breadth: breadth,
                infrastructure_dependence: CollapseTag::Unknown,
            }
        };
        // 3 live nodes: node0 confirmed/strong/positive (root), node1 confirmed/weak/negative,
        // node2 proposed. A DependsOn chain 2 -> 1 -> 0 gives node2 depth 2 (longest chain).
        arena.nodes.set(
            0,
            mk(
                QualBand::Strong,
                QualSign::Positive,
                ConfirmationState::Confirmed,
                CollapseTag::High,
            ),
        );
        arena.nodes.set(
            1,
            mk(
                QualBand::Weak,
                QualSign::Negative,
                ConfirmationState::Confirmed,
                CollapseTag::Low,
            ),
        );
        arena.nodes.set(
            2,
            mk(
                QualBand::Moderate,
                QualSign::Unknown,
                ConfirmationState::Proposed,
                CollapseTag::Unknown,
            ),
        );
        // Edges: node1 DependsOn node0; node2 DependsOn node1 (the depth chain). Plus a Refines and a
        // Contradicts edge (counted by kind, not on the chain).
        arena.edges.set(
            0,
            Edge::Live {
                from: NodeId(1),
                to: NodeId(0),
                kind: EdgeKind::DependsOn,
            },
        );
        arena.edges.set(
            1,
            Edge::Live {
                from: NodeId(2),
                to: NodeId(1),
                kind: EdgeKind::DependsOn,
            },
        );
        arena.edges.set(
            2,
            Edge::Live {
                from: NodeId(2),
                to: NodeId(0),
                kind: EdgeKind::Refines,
            },
        );
        arena.edges.set(
            3,
            Edge::Live {
                from: NodeId(0),
                to: NodeId(1),
                kind: EdgeKind::Contradicts,
            },
        );
        // Two derived channels published by confirmed nodes.
        arena.derived.set(
            0,
            DerivedChannel::Live {
                source: NodeId(0),
                state: ChannelState::Active,
            },
        );
        arena.derived.set(
            1,
            DerivedChannel::Live {
                source: NodeId(1),
                state: ChannelState::Deprecated,
            },
        );
        w.knowledge[idx] = Arc::new(arena);

        let rs = RenderState::from_committed(&w);
        let k = &rs.knowledge[idx];
        // Existing confirmation counts unchanged.
        assert_eq!(k.confirmed, 2);
        assert_eq!(k.proposed, 1);
        assert_eq!(k.overturned, 0);
        // Edge-kind counts.
        assert_eq!(k.depends_on_edges, 2);
        assert_eq!(k.refines_edges, 1);
        assert_eq!(k.contradicts_edges, 1);
        // Derived channels.
        assert_eq!(k.derived_channels, 2);
        // Depth: node2 sits atop a 2-edge DependsOn chain -> max_depth 2.
        assert_eq!(k.max_depth, 2);
        // derived_node_count = confirmed nodes with depth >= 1. node1 (depth 1, confirmed) counts;
        // node0 (depth 0) does not; node2 (depth 2) is only Proposed, so excluded.
        assert_eq!(k.derived_node_count, 1);
        // Fixed-width per-node identity sample in ascending slot order: node0, node1, node2.
        assert_eq!(k.top_nodes.len(), KNOWLEDGE_TOPOLOGY_SAMPLE);
        assert_eq!(k.top_nodes[0].occupied, 1);
        assert_eq!(k.top_nodes[0].band, qual_band_rank(QualBand::Strong)); // 4
        assert_eq!(k.top_nodes[0].sign, qual_sign_rank(QualSign::Positive)); // 1
        assert_eq!(
            k.top_nodes[0].confirmation,
            confirmation_rank(ConfirmationState::Confirmed)
        ); // 1
        assert_eq!(k.top_nodes[1].band, qual_band_rank(QualBand::Weak)); // 2
        assert_eq!(k.top_nodes[1].sign, qual_sign_rank(QualSign::Negative)); // 2
        assert_eq!(
            k.top_nodes[2].confirmation,
            confirmation_rank(ConfirmationState::Proposed)
        ); // 0
           // The 4th sample slot is unoccupied (only 3 live nodes) -> EMPTY.
        assert_eq!(k.top_nodes[3], KnowledgeNodeIdentity::EMPTY);
    }

    #[test]
    fn from_committed_splits_biosphere_trophic_biomass() {
        // MINOR: producer_biomass = Σ biomass over PRODUCER slots (trophic == 0); heterotroph_biomass
        // = Σ over HETEROTROPH / higher-consumer slots (trophic >= 1). biomass ≡ population balance.
        let mut w = WorldState::with_dims(1, 0);
        let cell = 0usize;
        // Slot 0: producer (trophic 0), population 10. Slot 1: herbivore (trophic 1), population 4.
        // Slot 2: higher consumer (trophic 2), population 3.
        if let Some(slot) = w.biosphere[cell].get_mut(0) {
            slot.trophic = 0;
        }
        if let Some(slot) = w.biosphere[cell].get_mut(1) {
            slot.trophic = 1;
        }
        if let Some(slot) = w.biosphere[cell].get_mut(2) {
            slot.trophic = 2;
        }
        assert!(w.seed_lineage_population(cell, 0, 10.0));
        assert!(w.seed_lineage_population(cell, 1, 4.0));
        assert!(w.seed_lineage_population(cell, 2, 3.0));

        let rs = RenderState::from_committed(&w);
        // Producer biomass = slot-0 population only.
        assert_eq!(rs.biosphere[cell].producer_biomass, 10.0);
        // Heterotroph biomass = slot-1 + slot-2 populations (trophic >= 1).
        assert_eq!(rs.biosphere[cell].heterotroph_biomass, 7.0);
        // biomass ≡ the committed population balance (the kernel has no separate biomass stock).
        assert_eq!(rs.biosphere[cell].slots[0].biomass, 10.0);
        assert_eq!(
            rs.biosphere[cell].slots[0].biomass,
            rs.biosphere[cell].slots[0].population
        );
    }

    #[test]
    fn nf3_every_payload_array_is_bounded() {
        // NF-3: every payload array is fixed-K / fixed-cap / len==n_cells (or n_civ) at the type
        // level — bounded growth, no unbounded counter.
        let n_cells = 5usize;
        let n_civ = 3usize;
        let w = WorldState::with_dims(n_cells, n_civ);
        let rs = RenderState::from_committed(&w);

        // Per-cell SoA vectors are len == n_cells.
        assert_eq!(rs.map.surface_temp.len(), n_cells);
        assert_eq!(rs.map.albedo.len(), n_cells);
        assert_eq!(rs.map.pressure.len(), n_cells);
        assert_eq!(rs.map.population.len(), n_cells);
        assert_eq!(rs.map.influence_peak.len(), n_cells);
        assert_eq!(rs.map.influence_owner.len(), n_cells);
        assert_eq!(rs.map.mortality.len(), n_cells);
        assert_eq!(rs.biosphere.len(), n_cells);
        // Each cell's biosphere is the fixed-K lineage-slot array (the array bound IS K).
        assert_eq!(rs.biosphere[0].slots.len(), K);
        // Each lineage slot's trait distribution is the fixed N_BINS basis.
        assert_eq!(rs.biosphere[0].slots[0].traits.len(), N_BINS);
        // Per-civ vector bounded by CIV_CEILING (realized at n_civ here).
        assert_eq!(rs.civs.len(), n_civ);
        assert!(rs.civs.len() <= CIV_CEILING);
        // Per-civ capability is the fixed-width [u64; basis.div_ceil(64)] bitset (the array bound IS
        // the versioned basis, NF-3); the counts are bounded u32 (claimed ≤ n_cells, tools ≤ basis).
        assert_eq!(
            rs.civs[0].capability.len(),
            TECH_CAPABILITY_BASIS.div_ceil(64)
        );
        for civ in &rs.civs {
            assert!(civ.claimed_cell_count as usize <= n_cells);
            assert!(civ.tool_count as usize <= TECH_CAPABILITY_BASIS);
        }
        // The figures cast is the FixedCap of FIGURE_CAP (the ONE per-entity surface, NF-3).
        assert_eq!(rs.figures.capacity(), FIGURE_CAP);
    }

    #[test]
    fn from_committed_clones_the_bounded_figures_cast() {
        // The figures cast is the ONE per-entity surface (NF-3) — a faithful clone of the committed
        // FixedCap (capacity preserved; an Empty cast stays Empty).
        let w = WorldState::with_dims(2, 1);
        let rs = RenderState::from_committed(&w);
        assert_eq!(rs.figures.capacity(), FIGURE_CAP);
        assert_eq!(rs.figures.get(0), Some(&FigureSlot::Empty));
        assert_eq!(rs.figures, w.figures);
    }

    #[test]
    fn projection_is_deterministic() {
        // NF-1: the projection is a pure function of committed state — two projections of the same
        // committed world are byte-identical (the determinism `==` the emit policy relies on). Seed
        // the new aggregation sources (influence / tech_capability / inheritance / trophic) so the
        // `==` exercises the new capability-union / claimed-count / myth-split / trophic-split paths.
        let mut w = WorldState::with_dims(4, 2);
        w.influence[1] = 2; // (cell 0, civ 1) = 0 * 2 + 1
        w.tech_capability[1] = TechCapabilitySet { bits: [0b1010] };
        w.inheritance[0] = InheritanceDescriptor {
            mythologize: MythTag::Medium,
            corrupt: MythTag::High,
            unease: MythTag::Low,
            ..InheritanceDescriptor::EMPTY
        };
        if let Some(slot) = w.biosphere[0].get_mut(1) {
            slot.trophic = 1;
        }
        assert!(w.seed_lineage_population(0, 0, 5.0));
        assert!(w.seed_lineage_population(0, 1, 2.0));
        assert_eq!(
            RenderState::from_committed(&w),
            RenderState::from_committed(&w)
        );
    }
}
