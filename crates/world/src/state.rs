//! [`WorldState`] — the per-cell structure-of-arrays + bounded-entity arenas (ARCHITECTURE §3.2,
//! §6, SPEC §3.2, LEARNINGS L05).
//!
//! # Shape (FROZEN) vs field set (PROVISIONAL)
//!
//! The structure-of-arrays SHAPE and the bounded-arena discipline are FROZEN: one array per scalar
//! field keyed by stable cell index (length `== n_cells`), reservoir cells held as
//! [`ages_conserve::Stock`] (never bare `f64`), and the bounded entities as fixed-capacity arenas
//! whose ceilings are **array bounds, not counters** (§6). The concrete per-engine scalar field set
//! is PROVISIONAL — it grows per engine in P1+ (single-owner edits to this crate). For P0 only the
//! minimum to drive the placeholder engine + the conserved reservoir arrays is present.
//!
//! # Bounded growth, enforced at the type level (§6, NF-3)
//!
//! Every discrete-entity container is a [`super::arena::FixedCap`] (a boxed array of compile-time
//! length `N`) — there is **no `push`/`insert`/`extend` that reallocates**, no `Vec`-backed growth,
//! and no runtime length counter. The only way to exceed a cap is an out-of-bounds index (a no-op
//! `None`), never a silent grow. A `Vec`-backed regression therefore does not compile (proven by the
//! `compile_fail` doctest on [`super::arena::FixedCap`]).
//!
//! The arena caps are wired as const-generic parameters from [`ages_constants::GrowthCaps`]. Because
//! const generics cannot read a runtime table, the chosen const generics are checked against the
//! header's table at construction by [`WorldState::caps_match`] — the type pins the *shape*, the
//! runtime check pins the *values* against the fingerprinted table.

use ages_conserve::{transfer, ConserveError, Invariant, SpeciesId, Stock, TransferReceipt};

use crate::arena::{CellArena, FixedCap, KnowledgeArena, RecordRef, TraitVec};
use crate::header::Header;

// --- P0 arena cap const-generics (match `ConstantsTable::provisional().caps`, LEARNINGS L09). ---
// These const generics are the type-level ceilings; `WorldState::caps_match` asserts they equal the
// header table's caps at construction. They are PROVISIONAL values (D-006), FROZEN as the mechanism.

/// `H` — live-hypothesis node cap of the knowledge arena.
pub const H: usize = 256;
/// `MAX_EDGES` — knowledge-graph edge cap.
pub const MAX_EDGES: usize = 4096;
/// `MAX_DERIVED_CHANNELS` — derived-channel slot cap.
pub const MAX_DERIVED_CHANNELS: usize = 128;
/// `K` — fixed lineage-slot count per cell.
pub const K: usize = 64;

/// `GENESIS_PRIMORDIAL_SLOT` — the lineage slot the genesis primordial charge is endowed into
/// (M7E-GENESIS, M7-PLAN §3.1, R0). This is the **reproduction reservoir** role (`SEED_SLOT`, index
/// `1`) the Life engine recruits births FROM (`SEED_SLOT → LIVE_SLOT`, `life.rs`). It MUST match
/// `ages_engines::life`'s private `SEED_SLOT = 1` (the genesis charge is the "before" abiogenesis
/// draws from). It is deliberately NOT `LIVE_SLOT` (index 0): the uninstantiated reproduction
/// capacity is sterile standing-cohort-free Population, so a genesis world carrying only this charge
/// must classify Dead (the LIVE_SLOT-only-biomass discipline — see `from_header`'s classification
/// trap note).
pub const GENESIS_PRIMORDIAL_SLOT: usize = 1;
/// `FOCAL_SLOT` — the lineage slot a focal DAUGHTER lineage branches into (M7E-COMPLEXITY, R3, the
/// focal-lineage slot-split, REQUIREMENTS L1665-1668). A free slot in the fixed-K [`K`]=64 arena
/// chosen between the reproduction reservoir ([`GENESIS_PRIMORDIAL_SLOT`]/`SEED_SLOT` = 1) and the
/// terminal death sink (`DEATH_SLOT` = `K - 1` = 63), so it never collides with a named role and never
/// exceeds K (slots `2..=62` are free at P1-STRUCTURE; index `2` is the first). It MUST match
/// `ages_engines::life`'s private `FOCAL_SLOT = 2` (Life is the SOLE Population mover, D-020). The
/// daughter carries its own population reservoir (a within-Population paired
/// [`WorldState::transfer_population`] from the parent `LIVE_SLOT`, conserved — no creation).
pub const FOCAL_SLOT: usize = 2;
/// `FIGURE_CAP` — hard cap on the notable-figures cast.
pub const FIGURE_CAP: usize = 512;
/// `N_BINS` — fixed trait-frequency bin count over the versioned basis.
pub const N_BINS: usize = 32;

// --- P3 social-layer arena cap const-generics (M5/P3, M5-PLAN §3, D-039 — match
//     `ConstantsTable::provisional().caps`). Same mechanism as the P0/P2 caps above: the const
//     generics are the type-level ceilings (ARRAY BOUNDS, not counters — NF-3); `caps_match` asserts
//     they equal the header table's caps at construction. PROVISIONAL values (D-006), FROZEN as the
//     mechanism. ---

/// `BELIEF_DESCRIPTOR_WIDTH` — fixed width of the per-(cell, civ) belief worldview descriptor vector.
pub const BELIEF_DESCRIPTOR_WIDTH: usize = 16;
/// `CIV_CEILING` — global hard cap on the number of civilizations (per-civ arena array bound + the
/// stable-civ-index ceiling).
///
/// M75-CIV-CEILING (D-100): raised 64 → 128 to support the "100+ civs" target with headroom. All
/// per-civ state is heap `Vec` sized by REALIZED `n_civ` (NOT by `CIV_CEILING`), so this is purely
/// an upper-bound guard — no allocation/stack cost at the default low emergence rate. Must stay in
/// lock-step with `ConstantsTable::caps.civ_ceiling` (the `caps_match` check at NF-3).
pub const CIV_CEILING: usize = 128;
/// `TECH_CAPABILITY_BASIS` — fixed width of the per-(cell, civ) realized tech-capability set over the
/// versioned capability basis (a bitset / fixed-width vector bound).
///
/// M7.6 (D-116 — tech-tree DEPTH): RAISED 32 → 64 so the DEEP-Periodic capability bits realize. The
/// `capability_bit` map is `(form_id*3 + band)*2 + channel`; with `RelationType::Periodic = form_id 5`,
/// Periodic@band1 = bits 32/33 and Periodic@band2 = 34/35 — ALL ≥ 32, so at the old basis they were
/// clipped to `None` and the deep Periodic knowledge realized NO tool. 64 admits them. The serialized
/// bitset width is `[u64; TECH_CAPABILITY_BASIS.div_ceil(64)]` = `[u64; 1]` at BOTH 32 and 64, so this
/// is NOT a record/feed layout change (NF-6). OD-7: a profile only ever PRODUCES a bit ≥ 32 if it
/// confirms a DEEP (depth > 0) Periodic node — which requires the `civ_rich` phase-lock + deep-publish
/// levers; the neutral provisional profile never deepens, so its realized capability set never contains
/// a bit ≥ 32 ⇒ raising the ceiling leaves provisional byte-identical (verified by the census OD-7
/// goldens). The widest reachable bit is Periodic@band2 = 35, so 36..63 are unused headroom.
pub const TECH_CAPABILITY_BASIS: usize = 64;
/// `MYTH_INHERITANCE_WIDTH` — fixed width of the per-(cell, civ) inheritance / myth descriptor vector.
pub const MYTH_INHERITANCE_WIDTH: usize = 16;

// --- P3-DEEPEN (M5-DEEPEN Wave 0) social-layer caps (M5-DEEPEN-PLAN §3, D-044/D-045). Same
//     mechanism as the P0/P2/P3 caps above: type-level ceilings / fixed widths that `caps_match`
//     asserts equal the header table's caps at construction (the type pins the shape, the runtime
//     check pins the values). All NON-conserved (no `Stock`, no new `Invariant` — D-044). PROVISIONAL
//     values (D-006), FROZEN as the mechanism. ---

/// `INFLUENCE_LEVEL_MAX` — inclusive ceiling on the per-(cell, civ) NON-conserved influence-intensity
/// level (F-M5-3, D-044). The influence FIELD is a bounded `u8` in `0..=INFLUENCE_LEVEL_MAX`; the Civ
/// engine advances it by a total-preserving gradient redistribution — it is NOT a [`Stock`] / conserved
/// reservoir and NOT a registered [`Invariant`] (D-044 — `conserved_arm_magnitudes()` is byte-identical).
pub const INFLUENCE_LEVEL_MAX: u8 = 8;
/// `CIV_ELITE_MAX` — the saturation ceiling of the per-civ [`WorldState::civ_elite`] accumulation level
/// (the cliodynamic structural-demographic driver). A small bounded `u8` band (anti-omniscience — a
/// coarse level, never a continuous quantity). NON-conserved.
pub const CIV_ELITE_MAX: u8 = 8;
/// `N_PRESSURES` — fixed width of the per-civ collapse-scalar **ranked dominant-pressure vector**
/// (`[PressureKind; N_PRESSURES]`, an ORDERED array — F-M5-5). The array bound IS the rank depth (an
/// array bound, never a counter — NF-3). Equals `GrowthCaps::n_pressures`.
pub const N_PRESSURES: usize = 4;
/// `STANDING_RELATIONS_MAX` — inclusive ceiling on the per-civ-PAIR standing-relations leaky-accumulator
/// level (F-M5-7). The standing matrix is a fixed-capacity `n_civ * n_civ` bounded `u8` accumulator
/// (genesis-NEUTRAL = the mid-band value); a step-size-independent leaky accumulator the Civ engine
/// advances (§C accumulator discipline). NON-conserved.
pub const STANDING_RELATIONS_MAX: u8 = 16;
/// `STANDING_RELATIONS_NEUTRAL` — the genesis-NEUTRAL standing-relations level (the mid-band, neither
/// allied nor hostile). Genesis-defaulting the per-pair matrix to this keeps it neutral at t=0; it is a
/// pure function of [`STANDING_RELATIONS_MAX`] (the band midpoint).
pub const STANDING_RELATIONS_NEUTRAL: u8 = STANDING_RELATIONS_MAX / 2;
/// `DOGMATISM_ACCUMULATOR_MAX` — inclusive ceiling on the belief-descriptor's NON-conserved dogmatism
/// **leaky-accumulator** scalar (F-M5-7). The dogmatism dynamic state pairs the coarse band (the
/// existing [`BeliefDescriptor::dogmatism`] enum — the LEVEL) with this bounded `u8` accumulator (the
/// dynamic state) the Belief engine advances as a step-size-independent leaky accumulator.
pub const DOGMATISM_ACCUMULATOR_MAX: u8 = 16;

/// One per-cell fixed-`K` lineage slot (ARCHITECTURE §3.2 / §6).
///
/// FROZEN shape: a fixed-bin trait vector + a trophic level. These are purely NON-conserved
/// descriptors, so the slot is freely engine-mutable (`Copy`/`Clone`, public
/// [`CellArena::get_mut`]/[`CellArena::set`]). PROVISIONAL: the trait basis and trophic encoding
/// are versioned placeholders (the Life engine fills them in P1).
///
/// D-011 (schema amendment authorized by the engine-host task): the slot's conserved `population`
/// reservoir ([`Stock`], the sole death sink — SPEC §) was PULLED OUT of this struct into
/// [`WorldState`]'s own encapsulated `lineage_population` array. A `pub population: Stock` field on
/// a `Copy` slot reachable via `CellArena::get_mut`/`set` would let an engine holding
/// `&mut WorldState` fabricate (`slot.population = Stock::genesis(999.0)`) or duplicate
/// (`target.population = source.population`) conserved quantity off-book, bypassing
/// [`ages_conserve::transfer`]. With `population` gone from the slot, those routes no longer name a
/// field; quantity moves ONLY via [`WorldState::transfer_population`] (paired `transfer`). The slot
/// itself, holding no conserved quantity, may stay `Copy`/`Clone` and freely mutable.
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct LineageSlot {
    /// Fixed-bin trait-frequency vector over the versioned basis (length `N_BINS`).
    pub traits: TraitVec<N_BINS>,
    /// Trophic level (PROVISIONAL placeholder encoding).
    pub trophic: u8,
    /// Per-slot **pathogen load** — the "predator" state of the endogenous host-pathogen oscillator
    /// the Life engine integrates (D-020, AC-P1-04). NON-conserved demographic state (a `f64` order
    /// parameter, NOT a conserved reservoir — quantity moves only via `transfer_population`). The
    /// pathogen grows when the host population is abundant and decays otherwise; its load drives the
    /// per-step mortality up, so a boom (high population) breeds a pathogen wave that forces a bust,
    /// after which the pathogen starves and the population recovers — a NON-MONOTONIC trajectory on a
    /// catastrophe-free world. Genesis default `0.0`; the Life engine writes it (Wave 3). PROVISIONAL.
    pub pathogen: f64,
    /// Per-slot **maturation backlog** — the lagged-recruitment state of the oscillator (the
    /// maturation-LAG half of the host-pathogen / maturation-lag coupling, AC-P1-04). Reproduction in
    /// a step does not recruit to the standing cohort instantly; it accumulates here and matures in
    /// with a one-firing delay, so the feedback is DELAYED (a delayed-feedback oscillator overshoots
    /// and rings rather than monotonically saturating). NON-conserved demographic state. Genesis
    /// default `0.0`; the Life engine writes it (Wave 3). PROVISIONAL.
    pub maturation_backlog: f64,
}

/// A slot in the hard-capped notable-figures cast (ARCHITECTURE §3.2 / §6).
///
/// The ceiling is the [`FixedCap`] array bound `FIGURE_CAP`, NOT a counter — a full cast cannot
/// admit another figure (promotion is blocked → a `PromotionDeferred` event). `Empty` is an
/// unoccupied slot (occupancy is the slot's own state, never a length field). FROZEN variants;
/// PROVISIONAL payloads (`FigureState` grows with the Civilizations engine in P3).
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum FigureSlot {
    /// An unoccupied cast slot.
    #[default]
    Empty,
    /// A currently-live notable figure. PROVISIONAL payload (a content-key placeholder).
    Live(FigureState),
    /// A retired figure, referenced into the record by a small-integer record ref (never a pointer).
    Retired(RecordRef),
}

/// A live notable figure's state (M5/P3, Civilizations figures cast — DECISIONS D-039). FROZEN as a
/// hard-capped `Copy` POD over integer ids + small closed-enum descriptors (the figures cast is a
/// [`FixedCap`] of `FIGURE_CAP`, never a grow route — §6 / NF-3). NON-conserved: it holds NO `Stock` /
/// conserved quantity (a figure is a qualitative cast member, never a reservoir — the anti-omniscience
/// discipline of the science model objects, §F). PROVISIONAL payload (D-006): the per-field meaning is
/// frozen at P5; the Civilizations engine writes it on promotion (`PromotionDeferred` on a full cast).
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct FigureState {
    /// Owning civilization index (stable per-civ index, `< CIV_CEILING`). PROVISIONAL.
    pub civ: u16,
    /// A content-key placeholder — the figure's identity in the record's content order. PROVISIONAL.
    pub content_key: u32,
    /// The macro-tick the figure was promoted at (a stable render-time coordinate). PROVISIONAL.
    pub promoted_at: u64,
    /// The figure's qualitative cultural role (a coarse closed-enum descriptor, NOT a quantity).
    /// PROVISIONAL bucketing (frozen at P5).
    pub role: FigureRole,
    /// The figure's qualitative prominence band (a coarse closed-enum bucket, NEVER a numeric score —
    /// anti-omniscience). PROVISIONAL bucketing (frozen at P5).
    pub prominence: FigureProminence,
}

/// The qualitative **cultural role** of a notable figure (M5/P3, Civilizations — D-039). A small
/// closed enum (founder / ruler / sage / prophet / rebel), NOT a continuous attribute. Genesis /
/// default [`FigureRole::None`].
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum FigureRole {
    /// No assigned role (default / placeholder).
    #[default]
    None,
    /// A founder of an institution / civilization.
    Founder,
    /// A ruler / political leader.
    Ruler,
    /// A sage / scholar (a knowledge figure).
    Sage,
    /// A prophet / religious figure (a belief figure).
    Prophet,
    /// A rebel / disruptor.
    Rebel,
}

/// The qualitative **prominence band** of a notable figure (M5/P3, Civilizations — D-039). A coarse
/// closed enum, NEVER a numeric score (anti-omniscience). Genesis / default
/// [`FigureProminence::None`].
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum FigureProminence {
    /// No prominence assigned yet (default / placeholder).
    #[default]
    None,
    /// Local prominence (one cell / institution).
    Local,
    /// Regional prominence (across a civilization).
    Regional,
    /// Epochal prominence (remembered across ages — feeds the inheritance/myth descriptors).
    Epochal,
}

/// The committed planetary tectonic mode (Interior engine, P1; AC-P1-03 fork). A render-determining
/// committed scalar a keyframe carries (D-016). FROZEN variant set; the Interior engine writes it in
/// Wave 1 (P0 / genesis default = [`TectonicMode::Stagnant`], the quiescent baseline).
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TectonicMode {
    /// Plate-mobile (active) tectonics.
    Mobile,
    /// Stagnant-lid (the quiescent genesis baseline).
    #[default]
    Stagnant,
    /// Episodic / intermittent overturn.
    Episodic,
}

/// The committed planetary dynamo state (Interior engine, P1). A render-determining committed scalar
/// (the magnetic-dynamo on/off order parameter — a dynamo shields the surface; its loss is a
/// habitability transition the Interior emits a [`crate::Diagnostic`] on). FROZEN variant set; the
/// Interior engine writes it in Wave 1 (P0 / genesis default = [`DynamoState::Off`], the cold-start
/// baseline — a genesis-zero interior has no convecting dynamo until heat builds).
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum DynamoState {
    /// No active core dynamo (the genesis cold-start baseline / a dead, frozen-out core).
    #[default]
    Off,
    /// An active, convecting core dynamo (a protective magnetic field).
    On,
}

/// The committed WORLD ERA — the planet's PEAK developmental stage on the "civilizations over ages" arc.
/// A monotonic RATCHET (it only ever climbs; a mass extinction does NOT un-write the age a world reached),
/// derived each firing from the committed biosphere / mind / civ / tech state and advanced by the Life
/// engine. The ordering of the variants IS the escalation order (derived `Ord` on the discriminant). The
/// genesis / lifeless default is [`WorldEra::Lifeless`] (discriminant 0) ⇒ a world with no life stays
/// there ⇒ BYTE-IDENTICAL at the neutral anchor (OD-7). Each escalation emits a one-shot era beat.
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub enum WorldEra {
    /// No life — a sterile world (the genesis baseline).
    #[default]
    Lifeless = 0,
    /// Life has arisen but stays simple (microbial): abiogenesis fired, complexity low.
    Microbial = 1,
    /// Complex life — the R2 complexity order parameter has crossed into multicellular-grade life.
    Complex = 2,
    /// Cognition — minds have emerged on the world (the first non-`None` `mind_type`).
    Cognitive = 3,
    /// Civilization — at least one civilization exists.
    Civilized = 4,
    /// Industry — a civilization has realized at least one technological capability.
    Industrial = 5,
}

/// The committed climate mode (Climate engine, P1; AC-P1-03 runaway/snowball). A render-determining
/// committed scalar a keyframe carries (D-016). FROZEN variant set; the Climate engine writes it in
/// Wave 2 (P0 / genesis default = [`ClimateMode::Temperate`], the baseline).
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ClimateMode {
    /// A temperate, clement climate (the genesis baseline).
    #[default]
    Temperate,
    /// A runaway-greenhouse climate (boiled).
    Runaway,
    /// A snowball / globally-glaciated climate (frozen).
    Snowball,
    /// A tidally-locked climate (one face permanently lit).
    TideLocked,
}

// =====================================================================================================
// Engine-6 (science / mind) per-cell descriptor field registry (M4/P2, DECISIONS D-031).
//
// These are the per-cell descriptors the science/mind engine (engine 6 — register ID assigned in P2)
// WRITES: the realized sense-modality set, the body-plan / size / metabolic-tempo descriptors, a
// manipulator-capability scalar, and the group-level mind-type. They are WorldState-INTERNAL SoA
// fields (NOT emitted to the record/keyframe feed at P2), genesis-defaulted so the accepted
// P0/P1 byte-identity tests stay byte-identical (the D-016 genesis-default discipline). They hold
// non-conserved qualitative descriptors only — no `Stock`, no conserved quantity (anti-omniscience
// is the arena's concern; these are the realized-organism descriptors the science search reads).
// =====================================================================================================

/// A fixed-width **realized sense-modality set** — a bitset over the (versioned, pre-enumerated) sense
/// basis recording which sensory modalities a cell's dominant lineage has realized (D-031). A FIXED
/// small set (a `u16` bitmask, ≤ 16 modalities over the versioned basis), NOT a growing collection —
/// bounded growth by the type width (§6 / NF-3). Genesis default empty (`0`). The Science engine
/// writes it (Wave-1/2 of P2). PROVISIONAL: the per-bit modality meaning is fixed by the versioned
/// grammar basis, not here.
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct SenseModalitySet(pub u16);

impl SenseModalitySet {
    /// The empty realized-modality set (genesis default — no modality realized yet).
    pub const EMPTY: Self = Self(0);

    /// True iff modality `bit` (`0..16`) is realized. Out-of-range returns `false` (total, NF-7).
    #[must_use]
    pub const fn has(self, bit: u8) -> bool {
        if bit >= 16 {
            return false;
        }
        (self.0 >> bit) & 1 == 1
    }
}

/// A coarse **body-size class** descriptor — a small closed enum (D-031), NOT a continuous mass.
/// Qualitative buckets over the body-size axis the realized organism occupies; the science/mind
/// reachability logic reads it. Genesis default [`BodySizeClass::None`] (no realized organism).
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum BodySizeClass {
    /// No realized macro-organism (the genesis baseline / microbial-only).
    #[default]
    None,
    /// Microscopic body size.
    Micro,
    /// Small body size.
    Small,
    /// Medium body size.
    Medium,
    /// Large body size.
    Large,
}

/// A coarse **body-plan** descriptor — a small closed enum (D-031). The qualitative structural plan of
/// the realized organism (radial / bilateral / modular / …); a content-key-adjacent kind, never a
/// measured value. Genesis default [`BodyPlan::None`].
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum BodyPlan {
    /// No realized body plan (genesis baseline).
    #[default]
    None,
    /// A radially-symmetric plan.
    Radial,
    /// A bilaterally-symmetric plan.
    Bilateral,
    /// A modular / colonial plan.
    Modular,
}

/// A coarse **metabolic-tempo** descriptor — a small closed enum (D-031). The qualitative pace of the
/// realized organism's metabolism (slow / moderate / fast); gates the science-search step pacing.
/// Genesis default [`MetabolicTempo::None`].
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum MetabolicTempo {
    /// No realized metabolism (genesis baseline).
    #[default]
    None,
    /// A slow (ectothermic / low-throughput) tempo.
    Slow,
    /// A moderate tempo.
    Moderate,
    /// A fast (endothermic / high-throughput) tempo.
    Fast,
}

/// The group-level **mind type** of a cell's dominant lineage — a small closed enum (D-031). The
/// SPEC's solitary / hive / diffuse mind-type attribute (plus `None` = no mind), gating which kinds of
/// science the group can pursue. A per-cell qualitative attribute, genesis default [`MindType::None`].
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum MindType {
    /// No group mind (the genesis baseline / pre-cognitive).
    #[default]
    None,
    /// A solitary mind (individual cognition).
    Solitary,
    /// A hive / superorganism mind (collective cognition through many bodies).
    Hive,
    /// A diffuse / distributed mind (cognition with no discrete locus).
    Diffuse,
}

// =====================================================================================================
// P3 social-layer per-(cell, civ) / per-civ descriptor field registry (M5/P3, M5-PLAN §3, D-039).
//
// These are the WorldState-INTERNAL SoA descriptors the Belief / Civilizations / Technology /
// Knowledge engines WRITE and READ (M5-PLAN §2 contract table). Like the engine-6 science/mind
// descriptors, they are NOT emitted to the record/keyframe feed at P2 (the P2 record schema is
// untouched — NF-6), and they are genesis-defaulted in `with_dims` so the accepted P0/P1/P2
// byte-identity tests stay byte-identical (D-016 genesis-default discipline). They hold NON-conserved
// qualitative / bounded descriptors ONLY — NO `Stock`, NO conserved quantity (a P3 engine's conserved
// moves go through the EXISTING registered arms via the paired `transfer_*` routes; the arm-ownership
// map is FROZEN in the WorldState doc below). All are FIXED-WIDTH (array bounds, never counters —
// NF-3), bounded by the versioned `GrowthCaps` widths above.
//
// ARENA KEYING (D-039 / OQ-P3-C, FROZEN): civ institutions/cohesion/complexity/influence = PER-CIV
// (one entry per stable civ index, length `n_civ`); belief-worldview + tech-capability +
// inheritance/myth = PER-(cell, civ) (length `n_cells * n_civ`, indexed `cell * n_civ + civ`, like
// `knowledge`). `social_mortality` is the AC-P3-01 named-term carrier: a PER-CELL `f64` term array
// (NON-conserved — it is a TERM Civilizations writes and Life reads into its SINGLE `mortality` field,
// NOT a private death ledger; the actual death move is the EXISTING paired `transfer_population`).
// =====================================================================================================

/// A fixed-width **belief worldview descriptor** for one `(cell, civ)` (M5/P3, Belief engine — D-039).
///
/// FROZEN shape: a fixed `[u8; BELIEF_DESCRIPTOR_WIDTH]` of coarse qualitative worldview-component
/// LEVELS (NOT continuous coefficients) over the versioned belief basis, plus closed-enum dogmatism /
/// cultural-distance descriptors and a religion id. NON-conserved (a `Copy` POD over bytes + small
/// enums + an integer id — no `Stock`, no quantity). Genesis default all-zero / `None`. The Belief
/// engine writes it; Knowledge re-reads the worldview vector at succession (myth re-entry, AC-P3-05).
/// PROVISIONAL: the per-component meaning is the versioned grammar basis, not here.
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BeliefDescriptor {
    /// Coarse qualitative worldview-component levels over the versioned basis (fixed width). Each byte
    /// is a small LEVEL bucket, never a continuous coefficient (bounded by the type — §6).
    pub worldview: [u8; BELIEF_DESCRIPTOR_WIDTH],
    /// The civilization's qualitative dogmatism band (closed enum, NEVER a number).
    pub dogmatism: BeliefIntensity,
    /// The civilization's qualitative cultural-distance band from the prevailing worldview (closed
    /// enum). Drives belief→behavior disposition + cultural friction.
    pub cultural_distance: BeliefIntensity,
    /// A small-integer **religion id** (a content-key-adjacent kind over the versioned religion basis,
    /// `0` = none / secular). An integer id, NEVER a measured value.
    pub religion: u16,
}

impl BeliefDescriptor {
    /// The genesis-default belief descriptor — empty worldview, no dogmatism / cultural distance, no
    /// religion (the quiescent baseline; the Belief engine writes it once `n_civ >= 1`).
    pub const EMPTY: Self = Self {
        worldview: [0; BELIEF_DESCRIPTOR_WIDTH],
        dogmatism: BeliefIntensity::None,
        cultural_distance: BeliefIntensity::None,
        religion: 0,
    };
}

/// A coarse qualitative **intensity band** for a belief descriptor (M5/P3, Belief — D-039). A small
/// closed enum (none / low / moderate / high), NEVER a continuous coefficient (anti-omniscience).
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum BeliefIntensity {
    /// No intensity (the genesis baseline / secular).
    #[default]
    None,
    /// A low qualitative intensity.
    Low,
    /// A moderate qualitative intensity.
    Moderate,
    /// A high qualitative intensity.
    High,
}

/// A per-civ **civilization-state descriptor** keyed by stable civ index (M5/P3, Civilizations — D-039).
///
/// FROZEN shape: closed-enum institutions / cohesion / complexity bands + a coarse influence LEVEL + a
/// lifecycle phase. PER-CIV (length `n_civ`, NOT per-cell). NON-conserved (a `Copy` POD over small
/// enums + a byte level — no `Stock`, no quantity): the conserved influence/trade/social-mortality
/// MOVES go through the EXISTING registered arms (the arm-ownership map is FROZEN on `WorldState`),
/// never through this descriptor. Genesis default [`CivState::EMPTY`] (a dormant, un-seeded civ slot).
/// The Civilizations engine writes it; collapse/succession set the `phase`.
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CivState {
    /// The civilization's qualitative institutional-development band (closed enum).
    pub institutions: CivBand,
    /// The civilization's qualitative social-cohesion band (closed enum). Falls toward collapse.
    pub cohesion: CivBand,
    /// The civilization's qualitative complexity band (closed enum).
    pub complexity: CivBand,
    /// A coarse qualitative **influence level** (a small bucket over `0..=255`, NEVER the conserved
    /// influence flux itself — that is a paired `transfer_arm` move). PROVISIONAL.
    pub influence_level: u8,
    /// The civilization's lifecycle phase (dormant / rising / mature / collapsing / succeeded) — the
    /// collapse/succession state machine Civilizations drives (AC-P3-02 resolution reads it).
    pub phase: CivPhase,
    /// The civilization's qualitative **surplus-reserve** band (M6/P4, CIV-RENDER-SCALARS — D-062).
    /// A coarse closed enum (exhausted / deficit / stable / surplus), NEVER a continuous quantity
    /// (D-006 anti-omniscience). The Civilizations engine writes it each firing from the home-cell
    /// resource STATUS (`resource_status` / `SURPLUS_THRESHOLD`). REQUIREMENTS L2728 names it as
    /// keyframe-CARRIED committed leaky-accumulator render-state.
    ///
    /// CAVEAT (PROVISIONAL D-006, flagged for the auditor): the band reads the HOME-fold cell's
    /// (`civ % n_cells`) resource status — a per-civ PROXY, not a claimed-cell AGGREGATE — and is an
    /// INSTANTANEOUS status read, NOT the leaky-accumulator "reserve" L2728 literally implies (no
    /// charge/drain dynamics). Acceptable as a PROVISIONAL band; a true leaky reserve is a follow-up.
    /// NON-conserved (a band, not a `Stock`).
    pub surplus_reserve: SurplusReserveBand,
    /// The civilization's qualitative **life-expectancy** band (M6/P4, CIV-RENDER-SCALARS — D-062).
    /// A coarse closed enum (low / medium / high), NEVER a continuous quantity (D-006). The
    /// Civilizations engine writes it each firing, aggregated from a committed per-cell PER-CAPITA death
    /// RATE (deaths / standing population) over the civ's CLAIMED cells (`influence[cell * n_civ + civ] >
    /// 0`): a LOW per-capita rate → a HIGH life-expectancy band, a HIGH rate → a LOW band. The RATE (not
    /// the absolute death magnitude) decouples longevity from population SIZE. NON-conserved (a band, not
    /// a `Stock`).
    pub life_expectancy: LifeExpectancyBand,
    /// The civilization's **founding tick** (M6/P4, CIV-RENDER-SCALARS — D-062). The committed
    /// macro-tick this civ SLOT was FOUNDED at (its OWN Dormant→Rising activation). [`FOUNDING_TICK_UNFOUNDED`]
    /// (`u32::MAX`) is the documented sentinel for "not yet founded" (a Dormant civ slot). Each slot founds
    /// exactly ONCE: set at its own activation and carried forward verbatim (`Succeeded` is a terminal phase
    /// never re-entered). A REQUIREMENTS-style succession (L2266 "Babylon rose where Sumer had been";
    /// L2334-2335 "a succession is a surplus-gated RE-founding") is a NEW civilization with its OWN founding
    /// year — realized as a DIFFERENT slot's own Dormant→Rising (which stamps its OWN tick), NOT the same
    /// slot keeping an inherited tick. If a `Succeeded` slot ever re-rises in place, it MUST re-found (a
    /// fresh tick). NON-conserved (a `u32` tick, bounded by type, not a `Stock`).
    pub founding_tick: u32,
}

impl CivState {
    /// The genesis-default civ state — a dormant, un-seeded civ slot (all bands `None`, dormant
    /// phase, no influence, neutral surplus/life-expectancy bands, the unfounded founding-tick
    /// sentinel). The Civilizations engine seeds a rising civ once it activates a slot.
    pub const EMPTY: Self = Self {
        institutions: CivBand::None,
        cohesion: CivBand::None,
        complexity: CivBand::None,
        influence_level: 0,
        phase: CivPhase::Dormant,
        // A dormant un-seeded civ has no resource base and no people: the neutral genesis bands
        // (Stable surplus, Medium life-expectancy) + the unfounded founding-tick sentinel.
        surplus_reserve: SurplusReserveBand::Stable,
        life_expectancy: LifeExpectancyBand::Medium,
        founding_tick: FOUNDING_TICK_UNFOUNDED,
    };
}

/// The documented sentinel founding-tick for a NOT-YET-FOUNDED (Dormant) civ slot (M6/P4,
/// CIV-RENDER-SCALARS — D-062). A founded civ's [`CivState::founding_tick`] is a real macro-tick
/// `< u32::MAX`; this sentinel distinguishes a Dormant civ from one founded at the (unreachable) max
/// tick. A founding at an overflowing macro-tick is clamped to `u32::MAX - 1`, so the sentinel is
/// never a false positive.
pub const FOUNDING_TICK_UNFOUNDED: u32 = u32::MAX;

/// The sentinel [`WorldState::civ_predecessor`] entry for a civ FOUNDED FRESH — with no dynastic
/// predecessor (P3-CIV DEEPEN). A civ that rose from a fallen one carries that predecessor's stable
/// index (`< CIV_CEILING`, hence `< u16::MAX`); this sentinel (`u16::MAX`) is the unambiguous "no
/// predecessor". `CIV_CEILING` (128) ≪ `u16::MAX`, so the sentinel is never a false positive.
pub const NO_CIV_PREDECESSOR: u16 = u16::MAX;

/// The sentinel for every civ-detail "since" stamp ([`CivClock`], [`WorldState::civ_war_since`],
/// [`WorldState::nomad_sustain_since`], [`WorldState::last_breakaway_tick`]): the condition is NOT
/// active (no streak running, at peace, never happened). A real stamp is a macro tick `< u32::MAX`.
pub const SINCE_INACTIVE: u32 = u32::MAX;

/// The sentinel [`WorldState::civ_parent`] entry for a civ that did NOT break away from a parent.
pub const NO_CIV_PARENT: u16 = u16::MAX;

/// Per-civ collapse-reason streak clock (V1 civ-detail port, D-136). Each field is the macro tick the
/// named condition became continuously true, or [`SINCE_INACTIVE`] while it is not. A streak's length
/// is `tick - since`, compared against the matching `collapse_*_years` lever converted to ticks.
/// NON-conserved.
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CivClock {
    /// Food-crisis streak start.
    pub food_crisis: u32,
    /// Tick of the civ's last knowledge discovery (the knowledge-plateau reason reads the gap from here).
    pub last_discovery: u32,
    /// Tick of the civ's last technology refinement (the knowledge-plateau reason reads the gap from here).
    pub last_refinement: u32,
    /// Tiny-territory streak start.
    pub small_territory: u32,
    /// Depopulation streak start.
    pub depopulation: u32,
    /// Civil-war (cohesion below the civil-war floor) streak start.
    pub civil_war: u32,
    /// Breakaway-band streak start (cohesion inside the breakaway band).
    pub breakaway_window: u32,
    /// Dogmatic-schism streak start (dogmatism above the schism trigger).
    pub dogmatic_window: u32,
}

impl CivClock {
    /// Every clock inactive — the genesis default for a new civ slot.
    pub const INACTIVE: Self = Self {
        food_crisis: SINCE_INACTIVE,
        last_discovery: SINCE_INACTIVE,
        last_refinement: SINCE_INACTIVE,
        small_territory: SINCE_INACTIVE,
        depopulation: SINCE_INACTIVE,
        civil_war: SINCE_INACTIVE,
        breakaway_window: SINCE_INACTIVE,
        dogmatic_window: SINCE_INACTIVE,
    };
}

/// Committed mirror of the V1 civ-detail levers (D-136) from
/// [`ages_constants::EmergenceLevers`]. The Civilizations and Life engines carry no
/// `&ConstantsTable`, so `from_header` copies the levers here. [`Self::NEUTRAL`] (every lever 0) is the
/// `with_dims` default — the OD-7 anchor under which every civ-detail mechanism is inert.
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CivDetailLevers {
    /// Mirror of [`ages_constants::EmergenceLevers::cohesion_drift_rate`].
    pub cohesion_drift_rate: f64,
    /// Mirror of [`ages_constants::EmergenceLevers::cohesion_size_penalty_cells`].
    pub cohesion_size_penalty_cells: f64,
    /// Mirror of [`ages_constants::EmergenceLevers::war_period_years`].
    pub war_period_years: f64,
    /// Mirror of [`ages_constants::EmergenceLevers::war_declare_threshold`].
    pub war_declare_threshold: f64,
    /// Mirror of [`ages_constants::EmergenceLevers::war_end_threshold`].
    pub war_end_threshold: f64,
    /// Mirror of [`ages_constants::EmergenceLevers::war_loss_max`].
    pub war_loss_max: f64,
    /// Mirror of [`ages_constants::EmergenceLevers::war_cell_flip_floor_frac`].
    pub war_cell_flip_floor_frac: f64,
    /// Mirror of [`ages_constants::EmergenceLevers::alliance_warm_gap`].
    pub alliance_warm_gap: f64,
    /// Mirror of [`ages_constants::EmergenceLevers::alliance_cool_gap`].
    pub alliance_cool_gap: f64,
    /// Mirror of [`ages_constants::EmergenceLevers::breakaway_cooldown_years`].
    pub breakaway_cooldown_years: f64,
    /// Mirror of [`ages_constants::EmergenceLevers::breakaway_window_years`].
    pub breakaway_window_years: f64,
    /// Mirror of [`ages_constants::EmergenceLevers::breakaway_share`].
    pub breakaway_share: f64,
    /// Mirror of [`ages_constants::EmergenceLevers::breakaway_dogmatic_share`].
    pub breakaway_dogmatic_share: f64,
    /// Mirror of [`ages_constants::EmergenceLevers::collapse_food_crisis_years`].
    pub collapse_food_crisis_years: f64,
    /// Mirror of [`ages_constants::EmergenceLevers::collapse_plateau_years`].
    pub collapse_plateau_years: f64,
    /// Mirror of [`ages_constants::EmergenceLevers::collapse_cultural_lock_years`].
    pub collapse_cultural_lock_years: f64,
    /// Mirror of [`ages_constants::EmergenceLevers::collapse_civil_war_years`].
    pub collapse_civil_war_years: f64,
    /// Mirror of [`ages_constants::EmergenceLevers::collapse_small_territory_years`].
    pub collapse_small_territory_years: f64,
    /// Mirror of [`ages_constants::EmergenceLevers::collapse_depopulation_years`].
    pub collapse_depopulation_years: f64,
    /// Mirror of [`ages_constants::EmergenceLevers::civ_years_per_tick`].
    pub civ_years_per_tick: f64,
    /// Mirror of [`ages_constants::EmergenceLevers::nomad_cap_fraction`].
    pub nomad_cap_fraction: f64,
    /// Mirror of [`ages_constants::EmergenceLevers::nomad_dispersal_km`].
    pub nomad_dispersal_km: f64,
    /// Mirror of [`ages_constants::EmergenceLevers::nomad_found_cap_frac`].
    pub nomad_found_cap_frac: f64,
    /// Mirror of [`ages_constants::EmergenceLevers::nomad_found_neighbour_frac`].
    pub nomad_found_neighbour_frac: f64,
    /// Mirror of [`ages_constants::EmergenceLevers::nomad_found_min_hops`].
    pub nomad_found_min_hops: u32,
    /// Mirror of [`ages_constants::EmergenceLevers::nomad_found_sustain_years`].
    pub nomad_found_sustain_years: f64,
    /// Mirror of [`ages_constants::EmergenceLevers::nomad_absorb_loss`].
    pub nomad_absorb_loss: f64,
}

impl CivDetailLevers {
    /// Every lever 0 — the inert `with_dims` default (D-075 OD-7).
    pub const NEUTRAL: Self = Self {
        cohesion_drift_rate: 0.0,
        cohesion_size_penalty_cells: 0.0,
        war_period_years: 0.0,
        war_declare_threshold: 0.0,
        war_end_threshold: 0.0,
        war_loss_max: 0.0,
        war_cell_flip_floor_frac: 0.0,
        alliance_warm_gap: 0.0,
        alliance_cool_gap: 0.0,
        breakaway_cooldown_years: 0.0,
        breakaway_window_years: 0.0,
        breakaway_share: 0.0,
        breakaway_dogmatic_share: 0.0,
        collapse_food_crisis_years: 0.0,
        collapse_plateau_years: 0.0,
        collapse_cultural_lock_years: 0.0,
        collapse_civil_war_years: 0.0,
        collapse_small_territory_years: 0.0,
        collapse_depopulation_years: 0.0,
        civ_years_per_tick: 0.0,
        nomad_cap_fraction: 0.0,
        nomad_dispersal_km: 0.0,
        nomad_found_cap_frac: 0.0,
        nomad_found_neighbour_frac: 0.0,
        nomad_found_min_hops: 0,
        nomad_found_sustain_years: 0.0,
        nomad_absorb_loss: 0.0,
    };

    /// Copy the civ-detail levers out of the constants table.
    #[must_use]
    pub const fn from_emergence(e: &ages_constants::EmergenceLevers) -> Self {
        Self {
            cohesion_drift_rate: e.cohesion_drift_rate,
            cohesion_size_penalty_cells: e.cohesion_size_penalty_cells,
            war_period_years: e.war_period_years,
            war_declare_threshold: e.war_declare_threshold,
            war_end_threshold: e.war_end_threshold,
            war_loss_max: e.war_loss_max,
            war_cell_flip_floor_frac: e.war_cell_flip_floor_frac,
            alliance_warm_gap: e.alliance_warm_gap,
            alliance_cool_gap: e.alliance_cool_gap,
            breakaway_cooldown_years: e.breakaway_cooldown_years,
            breakaway_window_years: e.breakaway_window_years,
            breakaway_share: e.breakaway_share,
            breakaway_dogmatic_share: e.breakaway_dogmatic_share,
            collapse_food_crisis_years: e.collapse_food_crisis_years,
            collapse_plateau_years: e.collapse_plateau_years,
            collapse_cultural_lock_years: e.collapse_cultural_lock_years,
            collapse_civil_war_years: e.collapse_civil_war_years,
            collapse_small_territory_years: e.collapse_small_territory_years,
            collapse_depopulation_years: e.collapse_depopulation_years,
            civ_years_per_tick: e.civ_years_per_tick,
            nomad_cap_fraction: e.nomad_cap_fraction,
            nomad_dispersal_km: e.nomad_dispersal_km,
            nomad_found_cap_frac: e.nomad_found_cap_frac,
            nomad_found_neighbour_frac: e.nomad_found_neighbour_frac,
            nomad_found_min_hops: e.nomad_found_min_hops,
            nomad_found_sustain_years: e.nomad_found_sustain_years,
            nomad_absorb_loss: e.nomad_absorb_loss,
        }
    }
}

/// A coarse qualitative **surplus-reserve band** (M6/P4, Civilizations — D-062). A small closed enum
/// over the home-cell resource status (exhausted / deficit / stable / surplus), NEVER a continuous
/// quantity (D-006 anti-omniscience). Ordered low→high. The genesis-neutral default is [`Self::Stable`].
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum SurplusReserveBand {
    /// The home cell is at/below the exhaustion floor — no reserve (a collapse driver).
    Exhausted,
    /// The home cell is resource-stressed (below the deficit threshold) — a depleted reserve.
    Deficit,
    /// The home cell is stable (between deficit and surplus) — the neutral baseline (genesis default).
    #[default]
    Stable,
    /// The home cell is at/above the surplus threshold — an abundant reserve.
    Surplus,
}

/// A coarse qualitative **life-expectancy band** (M6/P4, Civilizations — D-062). A small closed enum
/// (low / medium / high), NEVER a continuous quantity (D-006 anti-omniscience). Aggregated from the
/// committed per-cell `mortality` over the civ's claimed cells: low mortality → a HIGH band. Ordered
/// low→high. The genesis-neutral default is [`Self::Medium`].
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum LifeExpectancyBand {
    /// High mortality over the claimed cells — a LOW life-expectancy band.
    Low,
    /// Moderate mortality — a MEDIUM life-expectancy band (the neutral baseline; genesis default).
    #[default]
    Medium,
    /// Low mortality over the claimed cells — a HIGH life-expectancy band.
    High,
}

/// A coarse qualitative **civilization band** (M5/P3, Civilizations — D-039). A small closed enum
/// (none / nascent / developed / advanced), NEVER a continuous quantity (anti-omniscience).
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum CivBand {
    /// No development along this axis (the genesis / dormant baseline).
    #[default]
    None,
    /// A nascent level.
    Nascent,
    /// A developed level.
    Developed,
    /// An advanced level.
    Advanced,
}

/// The **lifecycle phase** of a civilization (M5/P3, Civilizations — D-039). A small closed enum the
/// collapse/succession state machine drives; the multi-civ resolution (AC-P3-02) reads it in canonical
/// civ-index order, never registration order.
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum CivPhase {
    /// A dormant / un-seeded civ slot (the genesis baseline).
    #[default]
    Dormant,
    /// A rising civilization (institutions / cohesion growing).
    Rising,
    /// A mature civilization.
    Mature,
    /// A collapsing civilization (cohesion failing; social mortality rising — AC-P3-01).
    Collapsing,
    /// A collapsed civilization whose state was inherited by a successor (AC-P3-05).
    Succeeded,
}

/// A fixed-width **realized tech-capability set** for one `(cell, civ)` (M5/P3, Technology — D-039).
///
/// FROZEN shape: a bitset over the versioned capability basis (`[u64; TECH_CAPABILITY_BASIS.div_ceil(64)]`
/// — a small fixed `u64` array bound by the type width — capability appears ONLY where
/// `subgraph × manipulator × resources` coincide, AC-P3-03). NON-conserved (a `Copy` POD over a fixed
/// bitset — no `Stock`; the experiment / back-action conserved MOVES go through the EXISTING resource
/// arms via paired `transfer_arm`, per the FROZEN arm-ownership map). Genesis default
/// [`TechCapabilitySet::EMPTY`] (no realized capability). The Technology engine writes it.
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TechCapabilitySet {
    /// Realized-capability bits over the versioned basis (a fixed-width bitset — the array bound IS
    /// the basis, NF-3). `TECH_CAPABILITY_BASIS` bits packed into fixed `u64` words.
    pub bits: [u64; TECH_CAPABILITY_BASIS.div_ceil(64)],
}

impl TechCapabilitySet {
    /// The empty realized-capability set (genesis default — no capability realized yet).
    pub const EMPTY: Self = Self {
        bits: [0; TECH_CAPABILITY_BASIS.div_ceil(64)],
    };

    /// True iff ANY capability is realized (any bit set) — i.e. the civ has entered the industrial/
    /// technological era. Total (NF-7).
    #[must_use]
    pub fn any(&self) -> bool {
        self.bits.iter().any(|&w| w != 0)
    }

    /// True iff capability `bit` (`0..TECH_CAPABILITY_BASIS`) is realized. Out-of-range returns `false`
    /// (total, NF-7).
    #[must_use]
    pub const fn has(&self, bit: usize) -> bool {
        if bit >= TECH_CAPABILITY_BASIS {
            return false;
        }
        (self.bits[bit / 64] >> (bit % 64)) & 1 == 1
    }
}

/// A fixed-width **inheritance / myth descriptor** for one `(cell, civ)` (M5/P3, Knowledge — D-039).
///
/// FROZEN shape: a fixed `[u8; MYTH_INHERITANCE_WIDTH]` of coarse qualitative inheritance-partition
/// LEVELS over the versioned myth basis, two decoupled-threshold closed-enum tags (mythologize =
/// breadth × severity; corrupt = infrastructure-dependence — AC-P3-05), and a cross-age "unease" band.
/// NON-conserved (a `Copy` POD over bytes + small enums — no `Stock`). Genesis default
/// [`InheritanceDescriptor::EMPTY`]. The Knowledge engine writes it at collapse; Belief re-reads the
/// myth term at the next succession (the myth→worldview re-entry handshake, AC-P3-05).
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct InheritanceDescriptor {
    /// Coarse qualitative inheritance-partition levels over the versioned myth basis (fixed width).
    /// A deterministic function of collapse-time state (AC-P3-05); each byte a small LEVEL bucket.
    pub partition: [u8; MYTH_INHERITANCE_WIDTH],
    /// The **mythologize** threshold tag (breadth × severity decoupled threshold — AC-P3-05). A coarse
    /// closed-enum bucket, NEVER a continuous score.
    pub mythologize: MythTag,
    /// The **corrupt** threshold tag (infrastructure-dependence decoupled threshold — AC-P3-05). A
    /// coarse closed-enum bucket, decoupled from `mythologize`.
    pub corrupt: MythTag,
    /// The cross-age **unease** band re-entering the successor worldview (AC-P3-05). A coarse closed
    /// enum, NEVER a quantity.
    pub unease: MythTag,
}

impl InheritanceDescriptor {
    /// The genesis-default inheritance descriptor — empty partition, no myth / corrupt / unease (no
    /// collapse has deposited inheritance yet). The Knowledge engine writes it at collapse.
    pub const EMPTY: Self = Self {
        partition: [0; MYTH_INHERITANCE_WIDTH],
        mythologize: MythTag::None,
        corrupt: MythTag::None,
        unease: MythTag::None,
    };
}

/// A coarse qualitative **myth / inheritance tag** (M5/P3, Knowledge — D-039). A small closed enum
/// (none / low / medium / high), NEVER a continuous threshold score (anti-omniscience). Serves the
/// mythologize / corrupt / unease decoupled thresholds (AC-P3-05).
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum MythTag {
    /// No tag assigned yet (the genesis baseline / no inheritance deposited).
    #[default]
    None,
    /// A low qualitative level along this dimension.
    Low,
    /// A medium qualitative level.
    Medium,
    /// A high qualitative level.
    High,
}

// =====================================================================================================
// P3-DEEPEN (M5-DEEPEN Wave 0) social-layer descriptors (M5-DEEPEN-PLAN §3, D-044/D-045). NON-conserved
// qualitative / bounded descriptors ONLY (no `Stock`, no conserved quantity, no new `Invariant` — the
// influence field is a NON-conserved transported field per D-044). All Copy PODs over closed enums /
// bytes / fixed-width arrays (NF-3 — array bounds, never counters). Genesis-defaulted so n_civ=0 keeps
// the existing P0/P1/P2 byte-identity (D-016). The owning/reading engine per field is in the
// M5-DEEPEN-PLAN §2 contract table (recorded on the WorldState arm-ownership-map doc below).
// =====================================================================================================

/// A coarse qualitative **collapse-severity band** (M5-DEEPEN, Civilizations → Knowledge; F-M5-5,
/// D-044). A small closed enum, NEVER a continuous score (anti-omniscience). Genesis / default
/// [`CollapseSeverity::None`] (no collapse has occurred).
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum CollapseSeverity {
    /// No collapse recorded (the genesis baseline / a living civ).
    #[default]
    None,
    /// A mild collapse (partial loss of cohesion / complexity).
    Mild,
    /// A moderate collapse.
    Moderate,
    /// A severe collapse (near-total societal loss).
    Severe,
}

/// A coarse qualitative **survivor-fraction band** of a collapse (M5-DEEPEN, Civilizations → Knowledge;
/// F-M5-5). What fraction of the population / institutions survived the collapse, as a closed enum band
/// (NEVER a continuous fraction — anti-omniscience). Genesis / default [`SurvivorFraction::None`].
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum SurvivorFraction {
    /// No collapse / not applicable (the genesis baseline).
    #[default]
    None,
    /// Few survivors (a small surviving remnant).
    Few,
    /// Some survivors (a partial remnant).
    Some,
    /// Most survived (a shallow collapse).
    Most,
}

/// A coarse qualitative **final-population band** at collapse time (M5-DEEPEN, Civilizations →
/// Knowledge; F-M5-5). The absolute standing-population band the civ ended at, as a closed enum
/// (NEVER a count — anti-omniscience). Genesis / default [`FinalPopulation::None`].
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum FinalPopulation {
    /// No collapse recorded (the genesis baseline).
    #[default]
    None,
    /// A negligible final population (effectively extinct).
    Negligible,
    /// A low final population.
    Low,
    /// A moderate final population.
    Moderate,
    /// A high final population (the civ persisted at scale through the collapse).
    High,
}

/// A ranked **dominant-pressure kind** that drove a collapse (M5-DEEPEN, Civilizations → Knowledge;
/// F-M5-5). A small closed enum over the enumerated collapse-pressure axes, ranked into the
/// [`CollapseScalar::pressures`] ordered vector (`pressures[0]` = the dominant pressure). `None` is the
/// padding / no-pressure slot. NEVER a continuous magnitude (anti-omniscience). Genesis / default
/// [`PressureKind::None`].
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum PressureKind {
    /// No pressure (the padding / unranked slot — the genesis baseline).
    #[default]
    None,
    /// Environmental / climate pressure (habitability degradation, resource-base loss).
    Environmental,
    /// Resource-depletion pressure (a depleted reservoir the civ depended on).
    ResourceDepletion,
    /// Internal social pressure (cohesion failure, dogmatic rigidity, factional fracture).
    SocialFracture,
    /// External pressure (conquest / displacement by another civ — the standing-relations axis).
    External,
    /// Disease / demographic pressure (a mortality wave the civ could not absorb).
    Disease,
}

/// A per-civ **collapse-scalar descriptor** keyed by stable civ index (M5-DEEPEN, Civilizations →
/// Knowledge; F-M5-5, D-044). PER-CIV (length `n_civ`, NOT per-cell).
///
/// FROZEN shape: a collapse-severity band, a survivor-fraction band, a final-population band, and a
/// RANKED dominant-pressure vector (`[PressureKind; N_PRESSURES]`, an ORDERED array — `pressures[0]` is
/// the dominant pressure). NON-conserved (a `Copy` POD over small closed enums + a fixed-width enum
/// array — no `Stock`, no quantity). A deterministic function of collapse-time state (D-044). Genesis
/// default [`CollapseScalar::EMPTY`] (no collapse recorded). **Civilizations WRITES it at collapse;
/// Knowledge's inheritance partition READS it** (the F-M5-5 writer/reader split — Knowledge re-keys the
/// collapse severity / survivor / pressures into its inheritance partition + myth tags, AC-P3-05).
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CollapseScalar {
    /// The qualitative collapse-severity band (closed enum, NEVER a number).
    pub severity: CollapseSeverity,
    /// The qualitative survivor-fraction band (closed enum).
    pub survivor_fraction: SurvivorFraction,
    /// The qualitative final-population band at collapse (closed enum).
    pub final_population: FinalPopulation,
    /// The RANKED dominant-pressure vector (`pressures[0]` = the dominant pressure; trailing slots are
    /// [`PressureKind::None`] padding). A fixed-width ORDERED array (the array bound IS the rank depth —
    /// NF-3, never a counter). Read by Knowledge to weight the inheritance partition.
    pub pressures: [PressureKind; N_PRESSURES],
}

impl CollapseScalar {
    /// The genesis-default collapse scalar — no collapse recorded (all bands `None`, an all-`None`
    /// pressure vector). The Civilizations engine writes it when a civ collapses (AC-P3-05).
    pub const EMPTY: Self = Self {
        severity: CollapseSeverity::None,
        survivor_fraction: SurvivorFraction::None,
        final_population: FinalPopulation::None,
        pressures: [PressureKind::None; N_PRESSURES],
    };
}

/// A coarse qualitative **driver band** for the per-(cell, civ) demographic DRIVER fields (M5-DEEPEN;
/// F-M5-1 / F-M5-6). A small closed enum (none / low / moderate / high), NEVER a continuous coefficient
/// (the non-conserved-driver discipline mirrors `social_mortality`'s carrier role — the realized
/// conserved move stays Life's single `transfer_population`). Genesis / default [`DriverBand::None`].
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum DriverBand {
    /// No driver contribution (the genesis baseline / neutral).
    #[default]
    None,
    /// A low qualitative contribution.
    Low,
    /// A moderate qualitative contribution.
    Moderate,
    /// A high qualitative contribution.
    High,
}

/// A per-(cell, civ) **knowledge → survival DRIVER** descriptor (M5-DEEPEN, Technology → Life; F-M5-6,
/// D-045). PER-(cell, civ), indexed `cell * n_civ + civ`.
///
/// FROZEN shape: three bounded NON-conserved bands — a carrying-capacity LIFT, a disease-term
/// REDUCTION, and a hazard BLUNTING — the three named terms F-M5-6 / D-045 feed into Life's EXISTING
/// carrying-capacity ceiling + named mortality terms (Population stays the single sink — D-045). NON-
/// conserved (a `Copy` POD over closed-enum bands — no `Stock`). Genesis default [`SurvivalLift::EMPTY`]
/// (no lift). **Technology WRITES it (capability-derived); Life READS it** (the F-M5-6 writer/reader
/// split). It is a DRIVER, not a conserved move — Life reshapes its capacity/mortality terms within band.
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SurvivalLift {
    /// The carrying-capacity LIFT band (capability raises the cell's carrying capacity for this civ).
    pub carrying_capacity_lift: DriverBand,
    /// The disease-term REDUCTION band (capability blunts the disease mortality term).
    pub disease_reduction: DriverBand,
    /// The hazard BLUNTING band (capability blunts environmental hazard mortality).
    pub hazard_blunt: DriverBand,
}

impl SurvivalLift {
    /// The genesis-default survival lift — no lift along any axis (the quiescent baseline; Technology
    /// writes it once a civ realizes capability). Knowledge → survival contributes nothing at genesis.
    pub const EMPTY: Self = Self {
        carrying_capacity_lift: DriverBand::None,
        disease_reduction: DriverBand::None,
        hazard_blunt: DriverBand::None,
    };
}

/// The structure-of-arrays world state keyed by stable indices, with bounded entities as arenas
/// (ARCHITECTURE §3.2, NF-3). FROZEN shape; PROVISIONAL field set.
///
/// # P3 conserved-arm OWNERSHIP MAP (FROZEN single-writer-per-PROCESS contract — D-040 / D-011 / D-018, M5-PLAN §2/§3)
///
/// P3-SCHEMA adds NO new conserved arm array: every P3 conserved MOVE rides an EXISTING registered arm
/// through the paired `transfer_*` routes (so the whole-state Stock audit stays clean — no new `pub`
/// `&mut`-to-quantity). The arm-ownership map is **SINGLE-WRITER-PER-PROCESS** (D-040), NOT per leg: each
/// engine is the sole accountant of its OWN physical process; a conserved reservoir LEG MAY be shared
/// across engines as DISTINCT independently-paired fluxes (what must never happen is a single physical
/// flux counted twice). The map is:
/// - **Civilizations** OWNS the influence-flux, cross-civ trade-flux, social-mortality, and
///   displacement PROCESSES: trade rides `Reservoirs::transfer_arm` on existing resource arms;
///   social deaths enter Life's SINGLE `mortality` field as NAMED TERMS via the per-cell
///   `social_mortality` carrier (NO private death ledger — AC-P3-01), and the actual conserved death
///   move is the EXISTING `WorldState::transfer_population` (Life integrates it).
///   **M5-DEEPEN / D-044 — the per-(cell, civ) INFLUENCE FIELD is NON-conserved.** The influence
///   PROCESS is owned by **Civilizations**, but influence is a NON-conserved, area-normalized
///   transported FIELD (the `influence` `SoA` below, a bounded `u8` intensity), NOT a conserved
///   reservoir: the Civ engine advances it by a TOTAL-PRESERVING gradient redistribution (a
///   conservation-STYLE discipline over the field, like the belief / inheritance / knowledge fields),
///   NOT a registered `Invariant` and NOT a `Reservoirs::transfer_arm` move. So influence rides NO
///   conserved arm, adds NO new `Invariant` variant, and `conserved_arm_magnitudes()` stays
///   BYTE-IDENTICAL (still the 9 P0/P1 arms). Confirmed by the whole-state Stock / `pub &mut`-to-
///   quantity audit (§C): every M5-DEEPEN field added below is a NON-conserved POD `SoA`, NOT a `Stock`.
/// - **Technology** OWNS the anthropogenic experiment (small conserved perturbation) + back-action
///   (draw-down / emissions / land-use) PROCESS on the named resource arms (Carbon / Redox / Volatile /
///   Phosphorus) via `transfer_arm`. Its Carbon biomass ↔ atm-CO2, Redox reduced-gas → atm-O2, and
///   Volatile atmosphere ↔ escape LEGS are SHARED with Geology-surface (photosynthesis / respiration)
///   and Climate (thermal escape) as distinct paired fluxes — Tech is the sole accountant of its draw-
///   down PROCESS, not the unique writer of those legs; the host's per-invariant `assert_closure` closes
///   regardless.
/// - **Belief** and **Knowledge** move NO conserved quantity (they mutate only the NON-conserved
///   belief / inheritance `SoA` + `next.knowledge`).
///
/// The `social_mortality` field below is the AC-P3-01 named-term CHANNEL (a per-cell `f64` term, NOT a
/// reservoir): Civilizations WRITES it (the social-death magnitude per cell), Life READS it and folds
/// it into its one `mortality` field + the conserved `transfer_population` death move. There is NO
/// separate / private civ death ledger anywhere in `WorldState`.
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, PartialEq, Debug)]
pub struct WorldState {
    /// Number of cells `== Header.grid.n_cells`. Every per-cell array has this length.
    pub n_cells: usize,
    /// Number of civilizations (stable per-civ index). 0 until the Civilizations engine seeds them.
    pub n_civ: usize,

    // --- Committed render-determining mode / activity fields (D-016). GENESIS-defaulted in
    //     `with_dims` so the accepted P0 schedule/classify tests stay byte-identical (AC-P0-03);
    //     no P0 engine populates them (Climate/Life/Interior do, Waves 1-3). The classifier reads
    //     `activity` / `catastrophe_open`; a keyframe carries the modes as committed render-state. ---
    /// Committed dynamical-activity scalar in `[0, 1]` (the biospheric-active axis — boom-bust
    /// demography / fast transients drive it up). Genesis default `0.0`. Read by `committed_aggregates`.
    pub activity: f64,
    /// Committed geology-impact catastrophe TTL (D-092): the brief, instantaneous-impact catastrophe
    /// window for a LIP / bolide fire (`geology_deep`, Slow tier). A `u8` countdown in macro-ticks
    /// (genesis `0`); the Slow tier decrements it `saturating_sub(1)` each firing BEFORE the LIP gate
    /// re-arms it to `1` (so a fresh impact overrides the decrement; a non-firing tick decays toward 0).
    /// The DERIVED [`WorldState::catastrophe_open`] reads `ttl > 0` as one of its three disjuncts.
    ///
    /// REPLACES the former stored `catastrophe_open: bool` (D-091/D-092 / REVIEW ITEM 2): that field
    /// was a ONE-WAY STUCK FLAG — three engines set it `true` but no path EVER set it `false`, so the
    /// first tip LATCHED the world catastrophe-active forever, misclassifying sustained biospheres as
    /// Dead. The catastrophe axis is now DERIVED-not-stored (see the accessor), so it CANNOT latch.
    pub catastrophe_impact_ttl: u8,
    /// Committed tectonic mode (Interior engine, AC-P1-03 fork). Genesis default
    /// [`TectonicMode::Stagnant`]. Render-determining (keyframe-carried).
    pub tectonic_mode: TectonicMode,
    /// Committed climate mode (Climate engine, AC-P1-03 runaway/snowball). Genesis default
    /// [`ClimateMode::Temperate`]. Render-determining (keyframe-carried).
    pub climate_mode: ClimateMode,
    /// Committed WORLD ERA — the planet's PEAK developmental stage (a monotonic ratchet up the
    /// life→mind→civ→industry arc). Genesis default [`WorldEra::Lifeless`]; the Life engine advances it
    /// and emits an era beat on each escalation. A NON-conserved order parameter (holds no conserved
    /// quantity). At the neutral anchor it stays `Lifeless` ⇒ byte-identical (OD-7).
    pub world_era: WorldEra,
    /// Committed planetary dynamo state (Interior engine, P1). Genesis default [`DynamoState::Off`]
    /// (a genesis-zero, cold-start interior has no convecting dynamo). Render-determining. A NON-conserved
    /// scalar order parameter (freely engine-writable — it holds no conserved quantity).
    pub dynamo_state: DynamoState,

    // --- Per-cell SoA: one array per scalar field, len == n_cells, stable cell index. ---
    // PROVISIONAL field set (grows per engine in P1+, single-owner). P0 carries the minimum.
    /// Per-cell insolation (Star engine, P1). Plain `f64` scalar field.
    pub insolation: Vec<f64>,
    /// Per-cell stellar XUV / extreme-UV spectral flux (Star engine, P1; `AC-P1-01` owned `SoA` field).
    /// Plain `f64` scalar field. Genesis default `0.0`; the Star engine writes it (Wave 1).
    pub spectrum_xuv: Vec<f64>,
    /// Per-cell orbital phase in `[0, 1)` (Star engine, P1; `AC-P1-01` owned `SoA` field). The fractional
    /// orbital pacemaker phase the Star engine advances deterministically. Plain `f64` scalar field.
    /// Genesis default `0.0`; the Star engine writes it (Wave 1).
    pub orbital_phase: Vec<f64>,
    /// Per-cell surface temperature (Climate engine, P1). Plain `f64` scalar field.
    pub surface_temp: Vec<f64>,
    /// Per-cell planetary albedo in `[0, 1]` (Climate engine, P1; ARCHITECTURE §4.2 owned `SoA`
    /// field). The committed reflectivity (ice/cloud raise it; a dark/hot surface lowers it). A
    /// NON-conserved diagnostic scalar. Genesis default `0.0`; the Climate engine writes it (Wave 2).
    pub albedo: Vec<f64>,
    /// Per-cell atmospheric pressure (Climate engine, P1; ARCHITECTURE §4.2 owned `SoA` field). A
    /// bounded qualitative pressure scalar (rises with retained volatiles + greenhouse load). A
    /// NON-conserved diagnostic scalar. Genesis default `0.0`; the Climate engine writes it (Wave 2).
    pub pressure: Vec<f64>,
    /// Per-cell sea level (Climate engine, P1; ARCHITECTURE §4.2 owned `SoA` field). A bounded
    /// qualitative scalar (high when liquid volatiles are abundant + temperate; falls toward 0 when
    /// frozen/boiled-off). A NON-conserved diagnostic scalar. Genesis default `0.0`; written Wave 2.
    pub sea_level: Vec<f64>,
    /// **Hydrosphere water budget** (global, NON-conserved scalar) — the world's liquid surface water,
    /// sourced in `from_header` from `genesis_resource_charge` so the resource-charged (life-bearing)
    /// profiles carry a real, non-zero hydrosphere instead of the pinned-zero atmospheric-water arm. It
    /// is a REPRESENTED world quantity (the map renders oceans/coastlines from it) but feeds NO conserved
    /// flux — so it cannot perturb conservation. Stage 2 couples it to climate ONLY through BOUNDED,
    /// NON-conserved diagnostic terms (a per-solvent vapour greenhouse, a carbonate–silicate thermostat,
    /// and a hydrological-cycle glaciation boost), every one gated to EXACTLY 0 at `hydrosphere == 0`, so
    /// it still cannot runaway-warm or break byte-identity at the dry anchor. It does NOT gate life
    /// universally (biology is diverse) — but Life DOES restrict ABIOGENESIS to the world's liquid solvent
    /// (only solvent-compatible life emerges), a per-world trait, not a universal water wall.
    /// **Genesis default `0.0`** (a dry world) in `with_dims`/at the neutral lever ⇒ BYTE-IDENTICAL (OD-7).
    pub hydrosphere: f64,
    /// Per-cell two-component radiation dose (Climate engine, P1; ARCHITECTURE §4.2 owned `SoA`
    /// field). The committed surface radiation exposure — a bounded sum of a stellar-XUV component
    /// (atmosphere-shielded) and a cosmic/secondary component (dynamo-shielded). A NON-conserved
    /// diagnostic scalar. Genesis default `0.0`; the Climate engine writes it (Wave 2).
    pub radiation_dose: Vec<f64>,
    /// Per-cell **glacio-isostatic ice-load accumulator** (Climate engine, M7.6 DEPTH-CLIMATE, D-113).
    /// A bounded `[0, 1]` LEAKY-INTEGRAL of the cell's frozen ice load over time — it ACCUMULATES while
    /// the cell is cold (ice builds up, depressing the crust under the load) and DRAINS while the cell is
    /// warm (the load melts away and the crust rebounds). The committed `sea_level` is offset by this
    /// load (a depressed, ice-burdened crust sits LOWER ⇒ a lower relative sea level; on deglaciation the
    /// load drains and the crust slowly REBOUNDS), so `sea_level` RESPONDS to glacial history over deep
    /// time instead of being an instantaneous diagnostic hump. A WorldState-INTERNAL, NON-conserved
    /// committed order parameter (like [`abiogenesis_hazard`](Self::abiogenesis_hazard)): it is NOT a
    /// reservoir arm (`conserved_arm_magnitudes()` count is unchanged by this field, NF-2) and touches NO volatile /
    /// solvent budget — so the (deferred) conserved sea-level↔solvent transfer is NOT implemented here.
    /// **Genesis default `0.0`** in `with_dims`/`from_header` (an empty integral — no ice load at t=0).
    /// The accumulator advances each firing by a closed-form leaky-integrator step GATED behind the
    /// `tide_lock_strength`/`climate_feedback_gain`-independent `sea_level`-coupling being active only when
    /// the load is non-zero; at the genesis-zero load + a temperate world the leaky step keeps it 0 ⇒ the
    /// `sea_level` offset is EXACTLY 0 ⇒ `sea_level` is BYTE-IDENTICAL to pre-D-113 (OD-7). Rational-only
    /// (no transcendental — NF-1). NON-conserved diagnostic accumulator. Genesis default `0.0`.
    pub ice_load: Vec<f64>,
    /// Per-cell interior heat flux (Interior engine, P1; ARCHITECTURE §4.2 owned `SoA` field). The
    /// committed surface heat flow (radiogenic + primordial + tidal − loss, qualitative / bounded /
    /// rational-only — NO transcendental, for FP-determinism). A NON-conserved diagnostic scalar
    /// (Climate reads it as a forcing). Plain `f64` field; genesis default `0.0`; the Interior engine
    /// writes it (Wave 1).
    pub heat_flux: Vec<f64>,
    /// Per-cell planetary-dynamo field strength (Interior engine, M7.6 DEPTH-INTERIOR). A bounded
    /// qualitative scalar in `[0, 1]` — the LOCAL magnetic-field intensity, the global core dynamo
    /// vigor modulated by a per-cell latitude-geometry factor (a dipole field is strongest at the
    /// poles, weakest at the equator). This is the per-cell refinement of the global `dynamo_state`
    /// On/Off order parameter: it lets downstream engines read a SPATIALLY-VARYING radiation shield /
    /// magnetoreception signal rather than a single global flag. A NON-conserved diagnostic scalar
    /// (freely engine-writable — it holds no conserved quantity, mirrors `dynamo_state`). INTERNAL —
    /// consumed by downstream engines, NOT record-projected (DEPTH-INTERIOR file discipline). Genesis
    /// default `0.0`; the Interior engine writes it (Wave 1). Rational-only (no transcendental — NF-1).
    pub dynamo_field: Vec<f64>,
    /// Per-cell deep volatile inventory (Geology-deep engine, P1; ARCHITECTURE §4.2 owned `SoA`
    /// field). A bounded qualitative scalar tracking the committed deep (mantle) volatile content
    /// the slow tier maintains as it commits the cross-tier deferred exchange. A NON-conserved
    /// DIAGNOSTIC scalar (the conserved quantity lives in the `deep_volatile_arms` arm array; this is
    /// a render/diagnostic projection, freely engine-writable). Genesis default `0.0`; the
    /// Geology-deep engine writes it (Wave 2). Rational-only (no transcendental — NF-1).
    pub deep_volatile_inventory: Vec<f64>,
    /// Per-cell deep mineral inventory (Geology-deep engine, P1; ARCHITECTURE §4.2 owned `SoA`
    /// field). A bounded qualitative scalar tracking the committed deep mineral content (carbonate +
    /// other crystallized deep stocks the slow tier shapes from the committed Carbon/Nitrogen mantle
    /// arms). A NON-conserved DIAGNOSTIC scalar. Genesis default `0.0`; written Wave 2. Rational-only.
    pub mineral_inventory: Vec<f64>,
    /// Per-cell exposed-silicate area (Geology-SURFACE engine, P1; ARCHITECTURE §4.2 owned `SoA`
    /// field). A bounded qualitative scalar in `[0, 1]` — the fraction of continental area with fresh
    /// silicate exposed to weathering (rises with tectonic uplift / continental area; the weathering
    /// drawdown of atm-CO2 scales with it). A NON-conserved diagnostic scalar. Genesis default `0.0`;
    /// the Geology-surface engine writes it (Wave 2). Rational-only (no transcendental — NF-1).
    pub exposed_silicate_area: Vec<f64>,
    /// Per-cell continental area (Geology-SURFACE engine, P1; ARCHITECTURE §4.2 owned `SoA` field). A
    /// bounded qualitative scalar in `[0, 1]` — the emergent continental fraction (a sea-level /
    /// tectonic function). A NON-conserved diagnostic scalar. Genesis default `0.0`; written Wave 2.
    pub continental_area: Vec<f64>,
    /// Per-cell OROGRAPHY — surface ELEVATION in `[0, 1]` (Geology-surface engine). A leaky integrator:
    /// tectonic UPLIFT raises it on continental crust at active (mobile/episodic) margins, weighted by a
    /// tick-invariant per-cell susceptibility (so mountain belts form in stable places), and water
    /// EROSION wears it down over deep time — so RANGES rise and erode like real geology rather than
    /// being a render-only fiction. A NON-conserved diagnostic scalar (touches no reservoir arm — NF-2).
    /// Genesis default `0.0` (the OD-7 byte-identity anchor: a young world is flat; mountains build over
    /// geological time). The map renders relief from THIS field.
    pub orography: Vec<f64>,
    /// Per-cell sediment load (Geology-SURFACE engine, P1; ARCHITECTURE §4.2 owned `SoA` field). A
    /// bounded qualitative scalar in `[0, 1]` — accumulated weathering/erosion product. A NON-conserved
    /// diagnostic scalar (the conserved buried quantity lives in the buried-organic / buried-nutrient
    /// arms; this is a render/diagnostic projection). Genesis default `0.0`; written Wave 2. Rational-only.
    pub sediment: Vec<f64>,
    /// Per-cell surface mineral stocks (Geology-SURFACE engine, P1; ARCHITECTURE §4.2 owned `SoA`
    /// field). A bounded qualitative scalar in `[0, 1]` — the committed surface oxidized/precipitated
    /// mineral content (a projection of the committed Redox oxidized-mineral arm + sediment). A
    /// NON-conserved diagnostic scalar. Genesis default `0.0`; written Wave 2. Rational-only.
    pub mineral_stocks: Vec<f64>,
    /// Per-cell **gross primary productivity** driver (Life engine, P1; ARCHITECTURE §4.2 / D-020
    /// owned `SoA` field). A bounded qualitative scalar in `[0, 1]` — the committed photosynthetic /
    /// chemosynthetic productivity Life derives from `surface_temp` + `radiation_dose` + Phosphorus
    /// nutrient availability; it sets the cohort's carrying capacity (the reproduction source). A
    /// NON-conserved DRIVER scalar (Geology-surface MAY read it as the biological forcing for its own
    /// Carbon/Redox/Phosphorus moves — the one-sub-step operator-split coupling lag, D-020; Life does
    /// NOT move those fluxes). Genesis default `0.0`; the Life engine writes it (Wave 3). Rational-only
    /// (no transcendental — NF-1).
    pub gpp: Vec<f64>,
    /// Per-cell **mortality** field (Life engine, P1; ARCHITECTURE §4.2 / D-020 owned `SoA` field —
    /// THE ONE mortality field, the sole death owner, SPEC §3.5 / AC-P3-01). A bounded qualitative
    /// scalar `>= 0` — the committed integrated death magnitude the Life engine realized this step
    /// across the cell's lineage slots (baseline senescence + the endogenous pathogen-driven wave).
    /// A NON-conserved DIAGNOSTIC scalar (the actual conserved death move is a paired
    /// `transfer_population` into a death-sink slot; this records the realized magnitude for render /
    /// the admissibility-relevant mortality `Flux`, AC-P1-02b). Genesis default `0.0`; the Life engine
    /// writes it (Wave 3). Rational-only (no transcendental — NF-1).
    pub mortality: Vec<f64>,

    // --- M7E-ABIOGENESIS (R1) — the soft-hazard abiogenesis ACCUMULATOR + its lever mirror.
    //     A WorldState-INTERNAL, NON-conserved committed order parameter (D-044): NOT a conserved arm
    //     (`conserved_arm_magnitudes()` count unchanged by this field), NOT emitted to the render/keyframe feed
    //     (NF-6). It is the leaky integral the Life engine advances by the closed-form `accumulate`
    //     (source = abiogenesis_rate × habitability-margin, drain = abiogenesis_drain) — sub-linear with
    //     a finite ceiling so a marginal world never drifts to certainty (REQUIREMENTS L1381-1385). When
    //     the accumulated hazard crosses its band against the LIFE_ABIOGENESIS draw on a sterile-but-
    //     seeded, habitability-viable cell, Life instantiates the first cohort via a paired
    //     `SEED_SLOT → LIVE_SLOT` `transfer_population`. Genesis-ZERO in BOTH `with_dims` and
    //     `from_header` (the integral starts empty — no life at t=0). ---
    /// Per-cell **abiogenesis hazard accumulator** (Life engine, M7/R1; D-044 internal non-conserved
    /// order parameter — NOT a conserved arm, NOT emitted to the feed). The leaky integral of the
    /// abiogenesis soft hazard over realized alive-time (closed-form `accumulate`); the Life engine
    /// reads + writes it. Genesis default `0.0` (no accumulated hazard at t=0). Rational-only except the
    /// `accumulate` integrator (NF-1).
    pub abiogenesis_hazard: Vec<f64>,
    /// Committed mirror of [`ages_constants::EmergenceLevers::abiogenesis_rate`] — the abiogenesis
    /// soft-hazard SOURCE rate `r̄` (per unit alive-time, scaled by the habitability margin). Written by
    /// [`WorldState::from_header`] from the constants table; **genesis-default `0.0` in `with_dims`** so
    /// every `with_dims` test world has an INERT hazard (source 0 ⇒ accumulator stays 0 ⇒ no
    /// instantiation ⇒ byte-identical pre-M7 Life — the D-075 OD-7 neutrality). The engine reads no
    /// `&ConstantsTable` (frozen `advance` signature, §G); the lever reaches Life through this committed
    /// genesis-mirror field instead. NON-conserved scalar.
    pub abiogenesis_rate: f64,
    /// Committed mirror of [`ages_constants::EmergenceLevers::abiogenesis_drain`] — the hazard-
    /// accumulator DRAIN rate `λ` (the leaky-accumulator erosion giving the sub-linear finite ceiling).
    /// `from_header`-written, genesis-default `0.0` in `with_dims` (inert at neutral). NON-conserved.
    pub abiogenesis_drain: f64,
    /// Committed mirror of [`ages_constants::EmergenceLevers::abiogenesis_band_center`] — the center of
    /// the habitability-margin band the abiogenesis hazard smooths around (the smooth-band, no-cliff
    /// property). `from_header`-written, genesis-default `0.0` in `with_dims`. NON-conserved.
    pub abiogenesis_band_center: f64,
    /// Committed mirror of [`ages_constants::EmergenceLevers::abiogenesis_band_halfwidth`] — the
    /// half-width of the habitability-margin band. `from_header`-written, genesis-default `0.0` in
    /// `with_dims`. NON-conserved.
    pub abiogenesis_band_halfwidth: f64,

    // --- M7E-COMPLEXITY (R2/R3) — the complexity transition + focal-lineage slot-split substrate.
    //     ALL the per-cell fields below are WorldState-INTERNAL, NON-conserved committed ORDER
    //     PARAMETERS (D-044/D-075 OD-1: complexity is a trait of the standing biosphere, NOT a new
    //     population reservoir slot — the conservation ledger / `conserved_arm_magnitudes()` is
    //     UNCHANGED, NOT emitted to the render/keyframe feed, NF-6/OD-3). Genesis-ZERO in BOTH
    //     `with_dims` and `from_header`. The Life engine advances them by the closed-form `accumulate`;
    //     the lever mirrors carry the calibration levers in (the frozen `advance` signature has no
    //     `&ConstantsTable`, §G). Additive behind the lever (D-075 OD-7): at the neutral levers
    //     (`complexity_rate == 0` AND `focal_split_rate == 0` — every `with_dims` test world) every
    //     source is 0, so all three accumulators stay 0, no transition / no split fires, and Life is
    //     byte-identical to pre-M7. ---
    /// Per-cell **complexity ORDER PARAMETER** `∈ [0, 1]` (Life engine, M7/R2; D-044/D-075 OD-1 — a
    /// NON-conserved committed trait of the standing biosphere, NOT a population slot). Rises when the
    /// complexity soft hazard crosses its band on a LIVE cell; the R3 focal-split + downstream R4 mind
    /// hazard read it. Genesis default `0.0` (a simple/microbial biosphere at onset).
    pub complexity: Vec<f64>,
    /// Per-cell **sustained-surplus leaky accumulator** (Life engine, M7/R2). Fills on a per-cell
    /// energy/GPP surplus above maintenance and DRAINS on a lapse — a boom-bust dip DENTS but does not
    /// erase progress (REQUIREMENTS L1661-1665, "not a resettable clock"). Integrated by the closed-form
    /// `accumulate` (sub-step invariant, AC-MR-00). Genesis default `0.0`. NON-conserved.
    pub complexity_surplus: Vec<f64>,
    /// Per-cell **complexity hazard accumulator** (Life engine, M7/R2; D-044 internal non-conserved
    /// order parameter — like [`WorldState::abiogenesis_hazard`]). The leaky integral of the complexity
    /// soft hazard (source `r̄ = complexity_rate · f(sustained_surplus) · gate`, drain `complexity_drain`)
    /// — sub-linear with a finite ceiling. Genesis default `0.0`. NON-conserved.
    pub complexity_hazard: Vec<f64>,
    /// Per-cell **focal-lineage marker** (Life engine, M7/R3; NON-conserved committed flag, OD-3
    /// census-derivable). Set `true` the first time a complex cohort branches off a daughter lineage
    /// into [`crate::FOCAL_SLOT`] via a paired `transfer_population`. Genesis default `false`.
    pub focal_lineage: Vec<bool>,
    /// Per-cell **focal-split hazard accumulator** (Life engine, M7/R3; D-044 internal non-conserved
    /// order parameter — SYMMETRIC with [`WorldState::complexity_hazard`]). The leaky integral of the
    /// focal-split soft hazard (source `r̄ = focal_split_rate · <isolation gate>`, DRAIN `λ =
    /// complexity_drain` — there is no distinct `focal_drain` lever, so the focal hazard reuses the
    /// shared complexity drain, NOT a constants-schema add; that axis is M7E-SCHEMA's). Integrated by
    /// the closed-form `accumulate` so R3 is SUB-STEP-REFINEMENT INVARIANT (AC-MR-00) — symmetric with
    /// R2, NOT a memoryless per-sub-step Bernoulli (whose realized incidence would scale with `n_sub`).
    /// Genesis default `0.0`; NON-conserved. At the neutral lever (`focal_split_rate == 0`) the source
    /// is 0 ⇒ the accumulator stays 0 ⇒ the split is inert (D-075 OD-7).
    pub focal_hazard: Vec<f64>,
    /// Committed mirror of [`ages_constants::EmergenceLevers::complexity_rate`] — the R2 complexity
    /// soft-hazard SOURCE rate `r̄` (per unit alive-time, gated on sustained surplus + the oxidant
    /// co-gate). `from_header`-written from the constants table; **genesis-default `0.0` in `with_dims`**
    /// so every `with_dims` world has an INERT hazard (D-075 OD-7). NON-conserved scalar.
    pub complexity_rate: f64,
    /// Committed mirror of [`ages_constants::EmergenceLevers::complexity_drain`] — the DRAIN rate `λ`
    /// shared by the sustained-surplus accumulator and the complexity hazard accumulator (a dip dents
    /// but does not erase, L1661-1665). `from_header`-written, genesis-default `0.0`. NON-conserved.
    pub complexity_drain: f64,
    /// Committed mirror of [`ages_constants::EmergenceLevers::oxidant_gate_level`] — the accumulated-
    /// free-oxidant LEVEL the OXIDATIVE complexity route is co-gated on (read READ-ONLY from the Redox
    /// arm; a pre-oxygenation world can hold high GPP without crossing the oxidative route — the
    /// anaerobic OR-path is the parallel route, REQUIREMENTS L1656/L1686-1691). `from_header`-written,
    /// genesis-default `0.0`. NON-conserved.
    pub oxidant_gate_level: f64,
    /// Committed mirror of [`ages_constants::EmergenceLevers::focal_split_rate`] — the R3 focal-lineage
    /// slot-split hazard rate. `from_header`-written, genesis-default `0.0` in `with_dims` (so the split
    /// is inert at the neutral lever — D-075 OD-7). NON-conserved scalar.
    pub focal_split_rate: f64,
    /// Committed mirror of [`ages_constants::EmergenceLevers::isolation_criterion`] — the R3 isolation /
    /// divergence threshold (on the complexity order parameter) past which an isolated cluster splits
    /// off a focal daughter lineage (REQUIREMENTS L1665-1668). `from_header`-written, genesis-default
    /// `0.0`. NON-conserved.
    pub isolation_criterion: f64,

    // --- M7/R4 mind-emergence (M7E-MIND) per-type soft-hazard ACCUMULATORS + lever mirrors. SYMMETRIC
    //     with the R2/R3 complexity/focal hazards above: a leaky-accumulator soft hazard integrated by
    //     the closed-form `accumulate` (sub-step invariant, AC-MR-00), gated on a COMPLEX FOCAL cohort
    //     (`complexity[cell] >= isolation_criterion && focal_lineage[cell]`). EACH of the three mind
    //     types {Solitary, Hive, Diffuse} has its OWN accumulator + its OWN lever + its OWN per-cell
    //     draw so no type is structurally easier (L1719-1721). NON-conserved (D-044/D-075 OD-1 — a trait
    //     of the standing biosphere, NOT a population slot; the conservation ledger /
    //     `conserved_arm_magnitudes()` is UNCHANGED, NF-2/NF-6). Genesis-ZERO in BOTH `with_dims` and
    //     `from_header`. Additive behind the levers (D-075 OD-7): at the neutral levers
    //     (`mind_rate_* == 0` — every `with_dims` test world) every source is 0 ⇒ all three accumulators
    //     stay 0 ⇒ no None->X transition fires. (R4 is now the SOLE mind-onset route; the former
    //     instantaneous incumbent route and its `TAG_MIND_EMERGENCE` draw were removed — coordinate 0 is
    //     retired/reserved, see senses_minds.rs — so at neutral levers no mind emerges at all.) ---
    /// Per-cell **SOLITARY-mind soft-hazard accumulator** (Senses/Minds engine, M7/R4; D-044 internal
    /// non-conserved order parameter — SYMMETRIC with [`WorldState::complexity_hazard`]). The leaky
    /// integral of the solitary emergence hazard (source `r̄ = mind_rate_solitary · gate · source_gain`,
    /// DRAIN `λ = complexity_drain` — there is no distinct `mind_drain` lever, so the mind hazards reuse
    /// the shared complexity drain, NOT a constants-schema add). Genesis default `0.0`; NON-conserved.
    /// At the neutral lever (`mind_rate_solitary == 0`) the source is 0 ⇒ the accumulator stays 0 ⇒ no
    /// solitary mind sets via the new route (D-075 OD-7).
    pub mind_hazard_solitary: Vec<f64>,
    /// Per-cell **HIVE-mind soft-hazard accumulator** (Senses/Minds engine, M7/R4; D-044 internal
    /// non-conserved order parameter, SYMMETRIC with [`WorldState::mind_hazard_solitary`]). Source
    /// `r̄ = mind_rate_hive · gate · source_gain`, DRAIN `λ = complexity_drain`. Genesis default `0.0`;
    /// NON-conserved. Inert at the neutral lever (D-075 OD-7).
    pub mind_hazard_hive: Vec<f64>,
    /// Per-cell **DIFFUSE-mind soft-hazard accumulator** (Senses/Minds engine, M7/R4; D-044 internal
    /// non-conserved order parameter, SYMMETRIC with [`WorldState::mind_hazard_solitary`]). Source
    /// `r̄ = mind_rate_diffuse · gate · source_gain`, DRAIN `λ = complexity_drain`. Genesis default `0.0`;
    /// NON-conserved. Inert at the neutral lever (D-075 OD-7).
    pub mind_hazard_diffuse: Vec<f64>,
    /// Committed mirror of [`ages_constants::EmergenceLevers::mind_rate_solitary`] — the R4 SOLITARY-mind
    /// soft-hazard SOURCE rate `r̄` (per unit alive-time, gated on a complex focal cohort). `from_header`-
    /// written from the constants table; **genesis-default `0.0` in `with_dims`** so every `with_dims`
    /// world has an INERT mind hazard (D-075 OD-7). NON-conserved scalar.
    pub mind_rate_solitary: f64,
    /// Committed mirror of [`ages_constants::EmergenceLevers::mind_rate_hive`] — the R4 HIVE-mind soft-
    /// hazard source rate. `from_header`-written, genesis-default `0.0` in `with_dims` (D-075 OD-7).
    /// NON-conserved scalar.
    pub mind_rate_hive: f64,
    /// Committed mirror of [`ages_constants::EmergenceLevers::mind_rate_diffuse`] — the R4 DIFFUSE-mind
    /// soft-hazard source rate. `from_header`-written, genesis-default `0.0` in `with_dims` (D-075 OD-7).
    /// NON-conserved scalar.
    pub mind_rate_diffuse: f64,

    // --- R5 (M7E-CIV-EMERGENCE): the FINAL emergence-ladder rung — civilization emergence. The
    //     Civilizations engine carries no `&ConstantsTable` (frozen `advance` signature, §G), so the
    //     three R5 levers are MIRRORED here and the per-cell surplus-accumulator is a committed
    //     WorldState field (the L95 lever-mirror channel, SYMMETRIC with R1-R4). A civilization arises
    //     from a SUSTAINED energy/biomass surplus-ABOVE-maintenance over a MIND-BEARING cohort
    //     (REQUIREMENTS L2223-2228 — civilizations arise from PLENTY, NOT scarcity), with focal-species
    //     DENSITY a SECONDARY NECESSARY co-factor (NOT the trigger — density-at-capacity is the
    //     famine/COLLAPSE condition; emergence reads the OPPOSITE cell state, L2231-2234). Additive
    //     behind the lever (D-075 OD-7): at the neutral lever (`civ_emergence_rate == 0` — every
    //     `with_dims` test world) the source is 0 ⇒ the accumulator stays genesis-zero ⇒ no civ emerges
    //     via the new route ⇒ byte-identical to pre-M7E-CIV-EMERGENCE. The `n_civ` growth that an
    //     emergence triggers flows through the SOLE grower `emerge_civilization` (non-conserved, D-040/
    //     D-044 — `conserved_arm_magnitudes()` byte-identical). ---
    /// Per-cell **civilization-emergence soft-hazard accumulator** (Civilizations engine, M7/R5; D-044
    /// internal non-conserved order parameter — SYMMETRIC with [`WorldState::complexity_hazard`] /
    /// [`WorldState::mind_hazard_solitary`]). The leaky integral of the civ-emergence hazard (source
    /// `r̄ = civ_emergence_rate · f(territory_surplus) · density_cofactor · mind_gate`, DRAIN
    /// `λ = civ_surplus_accumulator_drain` — the R5 lever owns its OWN drain, NOT the shared
    /// `complexity_drain`). Genesis default `0.0`; NON-conserved (NOT a `Stock`, NOT a conserved arm,
    /// NOT fed). At the neutral lever (`civ_emergence_rate == 0`) the source is 0 ⇒ the accumulator
    /// stays 0 ⇒ no civ emerges via the new route (D-075 OD-7).
    pub civ_emergence_hazard: Vec<f64>,
    /// Committed mirror of [`ages_constants::EmergenceLevers::civ_emergence_rate`] — the R5 civilization-
    /// emergence soft-hazard SOURCE rate `r̄` (per unit territory-alive-time, gated on a mind-bearing
    /// surplus cohort). `from_header`-written from the constants table; **genesis-default `0.0` in
    /// `with_dims`** so every `with_dims` world has an INERT civ-emergence hazard (D-075 OD-7).
    /// NON-conserved scalar.
    pub civ_emergence_rate: f64,
    /// Committed mirror of [`ages_constants::EmergenceLevers::civ_surplus_accumulator_drain`] — the R5
    /// surplus-accumulator DRAIN rate `λ` (the leaky erosion of the territory surplus). `from_header`-
    /// written, genesis-default `0.0` in `with_dims` (D-075 OD-7). NON-conserved scalar.
    pub civ_surplus_accumulator_drain: f64,
    /// Committed mirror of [`ages_constants::EmergenceLevers::civ_density_secondary_threshold`] — the R5
    /// focal-species density SECONDARY-necessary co-factor threshold (density is a multiplicative
    /// NECESSARY co-factor, NOT the trigger — density-at-capacity is the famine/COLLAPSE condition,
    /// L2231-2234). `from_header`-written, genesis-default `0.0` in `with_dims` (D-075 OD-7).
    /// NON-conserved scalar.
    pub civ_density_secondary_threshold: f64,
    /// Committed mirror of [`ages_constants::EmergenceLevers::civ_emergence_maintenance_floor`] — the R5
    /// civ-emergence GPP-scale MAINTENANCE FLOOR (M7-CIV-SURPLUS-GPP, D-094 GAP A). The Civilizations
    /// engine's EMERGENCE-keyed surplus proxy `civ_emergence_surplus_gain` reads `prev.gpp[cell]` (the
    /// POPULATED productivity signal, ~0.2 on a sustained biosphere — D-094 GAP A re-wired it off the
    /// always-empty `nutrient()`, D-093) and the surplus is `max(0, gpp − floor)`. `from_header`-written
    /// from the constants table; **genesis-default the CALIBRATED value `0.19` in `with_dims`** (NOT 0 —
    /// this is a THRESHOLD, not a hazard; its "neutral" IS the calibrated value, and the OD-7 inert
    /// anchor is the separate `civ_emergence_rate == 0` early-return that suppresses the whole hazard
    /// REGARDLESS of this floor, D-075). NON-conserved scalar.
    pub civ_emergence_maintenance_floor: f64,
    /// Committed mirror of [`ages_constants::EmergenceLevers::civ_emergence_surplus_scale`] — the R5
    /// civ-emergence surplus saturation SCALE (M7-CIV-SURPLUS-GPP, D-094 GAP A; the twin of
    /// `civ_emergence_maintenance_floor`). The surplus drive is the bounded rational saturation
    /// `s / (s + scale) ∈ [0, 1)` of `s = max(0, gpp − floor)` (NF-1, no transcendental). `from_header`-
    /// written; genesis-default the calibrated `0.05` in `with_dims` (NOT 0 — a SCALE, not a hazard; must
    /// stay strictly positive so the denominator is positive even at `s = 0`). NON-conserved scalar.
    pub civ_emergence_surplus_scale: f64,
    /// Committed mirror of [`ages_constants::EmergenceLevers::civ_collapse_resource_gpp_scale`] — the
    /// civ-COLLAPSE resource GPP-scale (M75-CIV-PERSISTENCE, D-101 — the A2 completion of the D-094 GAP-A
    /// re-wire). The Civilizations engine's civ-ADDRESSED `home_resource(prev, civ)` (the collapse/trade
    /// physics input to `resource_status`) is `nutrient()[home] + civ_collapse_resource_gpp_scale ·
    /// gpp[home]`. The always-empty `nutrient()` reservoir (genesis-zero, never rises) left
    /// `home_resource ≡ 0 ≤ EXHAUSTION_FLOOR` ⇒ `resource_status ≡ Exhausted` ⇒ every just-risen civ
    /// collapsed at founding+2. D-094 GAP A re-wired ONLY the EMERGENCE read to gpp; THIS lever completes
    /// the symmetric re-wire on the COLLAPSE side. `from_header`-written from the constants table;
    /// **genesis-default `0.0` in `with_dims`** (D-075 OD-7) — THIS is the OD-7 byte-identity ANCHOR: at
    /// 0.0 the gpp term vanishes ⇒ `home_resource` returns the `nutrient()` value verbatim ⇒ every
    /// `with_dims` world's collapse trajectory is BYTE-IDENTICAL to pre-M75-CIV-PERSISTENCE (and
    /// `from_header(neutral) == with_dims`). The `civ_rich` profile sets it to a value (~100) that lifts
    /// the populated gpp (~0.2) into the survivable band. NON-conserved scalar; no new draw.
    pub civ_collapse_resource_gpp_scale: f64,

    /// Committed mirror of [`ages_constants::EmergenceLevers::tech_resource_floor`] — the Technology
    /// RESOURCE-realization floor (M75-TECH-PREREQ, D-101 — the 3rd GAP-A leg). The Technology engine
    /// realizes a capability bit iff the manipulator clears the form's demand AND the bound arm's
    /// `source_balance(arm) >= tech_resource_floor`. The four `source_balance` arms (Carbon-biomass /
    /// Redox / Volatile / Phosphorus) sit at ~0-0.1 on the sparse biosphere, so the historical floor `1.0`
    /// `source_balance(arm) >= 1.0` FALSE for every node every tick ⇒ a persisting civ realized **0
    /// tools** despite 1000+ confirmed knowledge nodes (the resource leg of the three-way coincidence was
    /// UNFED). `from_header`-written from the constants table; **genesis-default `1.0` in `with_dims`**
    /// (D-075 OD-7) — THIS is the OD-7 byte-identity ANCHOR: at 1.0 the floor reproduces the historical
    /// hardcoded `RESOURCE_FLOOR` EXACTLY ⇒ every `with_dims` world's tool-realization trajectory is
    /// BYTE-IDENTICAL to pre-M75-TECH-PREREQ (and `from_header(neutral) == with_dims`). The `civ_rich`
    /// profile lowers it to the EARNED ~0.05 band so the populated arm band crosses. NON-conserved scalar;
    /// no new draw (a pure threshold change on a committed `source_balance` read).
    pub tech_resource_floor: f64,

    /// Committed mirror of [`ages_constants::EmergenceLevers::tech_emission_scale`] — the Technology
    /// ANTHROPOGENIC-EMISSION scale (TECH-CLIMATE). Technology's Carbon back-action (biomass → atm-CO2)
    /// is scaled by `1 + tech_emission_scale · breadth/(breadth+K)`, where `breadth` is the peak realized
    /// capability count across civs — so an industrialized world emits more CO2 and warms its climate.
    /// `from_header`-written from the constants table; **genesis-default `0.0` in `with_dims`** (D-075
    /// OD-7) — THIS is the OD-7 byte-identity ANCHOR: at `0.0` the multiplier is EXACTLY `1.0`, so the
    /// Carbon emission reproduces the historical fixed `BACK_ACTION_FRACTION · throughput` and every
    /// `with_dims` world is BYTE-IDENTICAL to pre-TECH-CLIMATE (and `from_header(neutral) == with_dims`).
    /// The `civ_rich` profile sets it > 0 so the every-world-civ runs get real anthropogenic forcing.
    /// NON-conserved scalar; no new draw (the multiplier is a pure rational fn of the committed bitset).
    pub tech_emission_scale: f64,

    /// Committed mirror of [`ages_constants::EmergenceLevers::tech_war_strength`] — the Technology
    /// WAR-STRENGTH gain (TECH-WAR). On a war encounter the seized influence step scales with the raider's
    /// tech advantage over its victim: `step = clamp(1 + floor(tech_war_strength · (raider_breadth −
    /// defender_breadth)), 0, MAX_CONQUEST_STEP)`. `from_header`-written from the constants table;
    /// **genesis-default `0.0` in `with_dims`** (D-075 OD-7) — at `0.0` the floor term vanishes ⇒ the
    /// conquest step is EXACTLY `1` and every war/conquest outcome is BYTE-IDENTICAL to pre-TECH-WAR. The
    /// `civ_rich` profile sets it > 0 so technology decides battles. NON-conserved (influence is a clamped
    /// field transfer, D-044); no new draw (a pure integer/floor fn of the committed capability bitsets).
    pub tech_war_strength: f64,

    /// Committed mirror of [`ages_constants::EmergenceLevers::tech_expansion_lift`] — the Technology
    /// EXPANSION lift (TECH-EXPAND). Lifts a civ's surplus influence-SEED step (`clamp(1 + floor(lift ·
    /// breadth), 1, MAX_SEED_STEP)`) and its cross-civ TRADE volume (`TRADE_FRACTION · (1 + lift ·
    /// breadth/(breadth+K))`) by its realized capability breadth. `from_header`-written from the constants
    /// table; **genesis-default `0.0` in `with_dims`** (D-075 OD-7) — at `0.0` the seed step is EXACTLY 1
    /// and the trade multiplier is EXACTLY 1.0 ⇒ territory + trade are BYTE-IDENTICAL to pre-TECH-EXPAND.
    /// The `civ_rich` profile sets it > 0 so technology drives expansion. Trade stays a conserved paired
    /// Phosphorus transfer (sub-stock by construction); influence is a clamped NON-conserved field (D-044);
    /// no new draw (pure integer/floor + rational fn of the committed capability bitsets).
    pub tech_expansion_lift: f64,

    /// Committed mirror of [`ages_constants::EmergenceLevers::civ_stochastic_seam_strength`] — the civ
    /// STOCHASTIC-SEAM STRENGTH `[0,1]` (M75-STOCHASTIC-SEAMS, D-101 — the OPTIONAL richness lever). The
    /// Civilizations engine RESERVED per-purpose draw tags (`CIV_TRADE_WAR`/`CIV_COLLAPSE`) but the
    /// trade-vs-war and collapse decisions are DETERMINISTIC in committed state at the neutral lever; this
    /// strength MODULATES those decisions with the pre-reserved SEED-ADDRESSED draws so a borderline civ
    /// sometimes trades/sometimes wars (and its collapse onset gains per-civ timing variety). `from_header`-
    /// written from the constants table; **genesis-default `0.0` in `with_dims`** (D-075 OD-7) — THIS is the
    /// OD-7 byte-identity ANCHOR: at 0.0 the engine issues NO seam draw ⇒ the decisions stay the
    /// deterministic cutoff AND the `DrawAddr` stream is unchanged ⇒ every `with_dims` world is BYTE-IDENTICAL
    /// to pre-M75-STOCHASTIC-SEAMS (and `from_header(neutral) == with_dims`). The `civ_rich` profile sets it
    /// to `0.5` to activate variety. NON-conserved scalar; the consumed tags are pre-reserved at draw-schema
    /// v2 (no new draw coordinate).
    pub civ_stochastic_seam_strength: f64,

    /// Committed mirror of [`ages_constants::EmergenceLevers::persistence_damping`] — the
    /// M7E-PERSISTENCE (D-082) Life-persistence DAMPING fraction `[0,1)` the Life engine multiplies into
    /// the `integrate_cohort` host-pathogen MORTALITY AMPLITUDE (`disease_term *= (1 - persistence_damping)`,
    /// life.rs ~949 — the SAME arithmetic shape as the F-M5-6 civ `survival_lift`/`disease_reduction`, but
    /// sourced from a GENESIS lever so it fires in the pre-civ window where no civ exists to lift). Damps
    /// ONLY the bust amplitude (NOT the pathogen/maturation dynamics) so the boom-bust RING is preserved
    /// (AC-P1-04, P5-BOOMBUST-DEPTH) while the survival FLOOR lifts, letting a RARE fraction of worlds
    /// (L1713) persist long enough for the census to reach Microbial-final / Intelligence (OD-6, L101).
    /// `from_header`-written from the constants table; **genesis-default `0.0` in `with_dims`** (D-075
    /// OD-7) so at the neutral 0.0 the engine factor is `* 1.0` ⇒ every `with_dims` world is BYTE-IDENTICAL
    /// to pre-M7E-PERSISTENCE (and `from_header(neutral) == with_dims`). NON-conserved scalar; no new draw.
    pub persistence_damping: f64,

    /// Committed mirror of [`ages_constants::EmergenceLevers::senescence_persistence`] — the
    /// M7E-SENESCENCE-LEVER (D-083 Fix A) Life-persistence DAMPING fraction `[0,1)` the Life engine
    /// multiplies into the `integrate_cohort` SENESCENCE mortality term
    /// (`senescence *= (1 - senescence_persistence)`, life.rs ~975-976). The STRUCTURAL TWIN of
    /// `persistence_damping`, but on the SECOND of the two mortality terms
    /// (`mortality_rate = senescence + disease_term`): `persistence_damping` damps ONLY `disease_term`,
    /// leaving the senescence floor to bust the cohort by ~tick 60 (D-083 GAP 1, L106 — a unit-proven
    /// disease lever is NOT a magnitude guarantee on the real chain). Senescence does NOT feed the
    /// pathogen oscillator, so this damps the bust AMPLITUDE ONLY — the ring stays un-flattenable at any
    /// value `<1` (SAFER than D-082; AC-P1-04/P5-BOOMBUST-DEPTH impose NO upper bound, L103).
    /// `from_header`-written from the constants table; **genesis-default `0.0` in `with_dims`** (D-075
    /// OD-7) so at the neutral 0.0 the engine factor is `* 1.0` ⇒ every `with_dims` world is
    /// BYTE-IDENTICAL to pre-M7E-SENESCENCE-LEVER (and `from_header(neutral) == with_dims`).
    /// NON-conserved scalar; no new draw.
    pub senescence_persistence: f64,

    /// Committed mirror of [`ages_constants::EmergenceLevers::seed_recycle_fraction`] — the
    /// M7E-SEED-RECYCLE (D-085) RECRUITMENT-side recycle fraction `[0,1)` the Life engine multiplies
    /// into the THIS-FIRING endogenous deaths to recycle dead biomass DEATH->SEED each
    /// `LifeEngine::advance` firing (`recycle = seed_recycle_fraction · deaths_this_firing`, moved via
    /// the existing paired `transfer_population`, life.rs ~807). This is NOT a damping factor (unlike
    /// `persistence_damping`/`senescence_persistence`, which slow the one-way LIVE->DEATH drain) — it is
    /// on the OTHER side of the ledger: it REPLENISHES the recruitable SEED reservoir, closing the loop
    /// the D-082/D-083 mortality levers could not (the alive-window == the SEED-exhaustion tick; SEED is
    /// a FINITE never-replenished reservoir so `births = matured.min(SEED=0) = 0` forever after the
    /// ~1-tick initial recruitment, ratcheting the cohort to extinction — D-085 root cause). The
    /// recycle is a paired within-Population DEATH->SEED transfer (debit==credit), so Population
    /// conserves (NF-2); the source is PER-FIRING deaths (NOT the cumulative DEATH stock — that
    /// over-replenishes + flattens the bust), so the boom-bust ring is preserved. `from_header`-written
    /// from the constants table; **genesis-default `0.0` in `with_dims`** (D-075 OD-7) so at the neutral
    /// 0.0 the recycle is 0 and the paired move no-ops on `amount <= 0` ⇒ every `with_dims` world is
    /// BYTE-IDENTICAL to pre-M7E-SEED-RECYCLE (and `from_header(neutral) == with_dims`). NON-conserved
    /// scalar (the lever itself); no new draw (NF-1 — the fraction multiplies a committed quantity).
    pub seed_recycle_fraction: f64,

    /// Committed mirror of [`ages_constants::EmergenceLevers::detritus_decomposition_fraction`] — the
    /// M7E-DETRITAL-LEAK (D-087) standing-DEATH-stock detrital leak fraction `[0,1)` the Life engine
    /// multiplies into the STANDING (cumulative) DEATH STOCK to remineralize sequestered dead biomass
    /// DEATH->SEED each `LifeEngine::advance` firing (`detritus = detritus_decomposition_fraction ·
    /// DEATH_stock`, moved via the existing paired `move_population`, life.rs). A STRUCTURAL TWIN of
    /// `seed_recycle_fraction` (D-085) on the OTHER source: seed-recycle returns a fraction of the
    /// THIS-FIRING death FLUX; this leak remineralizes a fraction of the SEQUESTERED death STOCK — the
    /// bulk of the population the per-firing recycle never touches (the D-086 tripwire proved per-firing
    /// alone moves max-alive only 54->64). ROOT CAUSE it fixes (D-087, the REAL 64-cell census
    /// diagnosis, NOT a unit probe): on every real world SEED drains 64->~0 within ~3-7 ticks of onset,
    /// then `births = matured.min(reservoir=0) = 0` FOREVER while the ENTIRE genesis Population charge
    /// ratchets PERMANENTLY into the standing DEATH sink (~63/cell); gpp/capacity/climate/mortality are
    /// all non-binding. This leak drains the standing stock back into the recruitable SEED reservoir, so
    /// the population LOOP closes (DEATH->SEED->LIVE->DEATH cycling around a supra-threshold attractor)
    /// and a RARE high-productivity world SUSTAINS a biosphere to the final keyframe. The leak is a
    /// paired within-Population DEATH->SEED transfer (debit==credit), so Population conserves (NF-2); the
    /// clamp `[0,1-EPS]` keeps `detritus < DEATH_stock` so the move never over-debits. It does NOT touch
    /// the pathogen/maturation oscillator (the bust still fires) — it only refills the reservoir the
    /// `births` draw from, so the cohort RE-BLOOMS from refilled SEED instead of going extinct.
    /// `from_header`-written from the constants table; **genesis-default `0.0` in `with_dims`** (D-075
    /// OD-7) so at the neutral 0.0 the leak is 0 and the paired move no-ops on `amount <= 0` ⇒ every
    /// `with_dims` world is BYTE-IDENTICAL to pre-M7E-DETRITAL-LEAK (and `from_header(neutral) ==
    /// with_dims`). NON-conserved scalar (the lever itself); no new draw (NF-1 — the fraction multiplies
    /// a committed quantity).
    pub detritus_decomposition_fraction: f64,

    /// Committed mirror of [`ages_constants::EmergenceLevers::luminosity_spread`] — the
    /// M7-WORLD-LUMINOSITY-SPREAD (D-096) PER-WORLD genesis baseline-luminosity spread `[0,1)` the Star
    /// engine reads to size the world-ensemble thermal-diversity factor. The Star engine draws a per-world
    /// unit value ONCE at a TICK-INVARIANT cell-0 coordinate and maps it to `world_lum = 1 +
    /// spread·(2·draw − 1)` ∈ `[1−spread, 1+spread]`, applied as `luminosity · world_lum` BEFORE the
    /// per-cell `INSOLATION_JITTER` (star.rs `write_owned_fields`). This is the MISSING per-world
    /// (seed-addressed) luminosity term: `main_sequence_luminosity(age)` is a PURE function of age and the
    /// ±5% per-cell jitter AVERAGES OUT over the grid, so the un-spread ensemble is uniformly temperate
    /// (Microbial 0.97, Frozen/Boiled 0 — D-095/D-096 AUDIT). A non-zero spread WIDENS the final-temp
    /// distribution so a cold tail ends Frozen / a hot tail Boiled / the viable middle Microbial — the
    /// classifier thermal split + the Life temp-viability cutoff carve the bands (no classifier/Life
    /// change, D-096). The Star engine carries no `&ConstantsTable` (frozen `advance` signature, §G); the
    /// lever reaches it through THIS committed genesis-mirror field, exactly like the Life engine's
    /// emergence-lever mirrors. `from_header`-written; **genesis-default `0.0` in `with_dims`** (the OD-7
    /// byte-identity ANCHOR) — at the neutral `0.0` the Star engine issues NO new `STAR_WORLD_LUMINOSITY`
    /// draw and uses `world_lum ≡ 1.0`, so `luminosity · 1.0` is BIT-IDENTICAL to pre-D-096 and every
    /// `with_dims` world is byte-identical (and `from_header(neutral) == with_dims`). NON-conserved scalar.
    pub luminosity_spread: f64,

    /// Committed mirror of [`ages_constants::EmergenceLevers::climate_feedback_gain`] — the
    /// M7-CLIMATE-BISTABILITY (D-097) bistable climate-feedback strength `[0,1)` the CLIMATE engine reads
    /// to scale two POSITIVE feedbacks that AMPLIFY temp DEVIATIONS from the temperate baseline past a
    /// threshold into PERMANENT extremes: an ICE-ALBEDO cold latch (below `CLIMATE_COLD_THRESHOLD` → more
    /// ice → colder → snowball → Frozen) + a RUNAWAY-GREENHOUSE hot latch (above `CLIMATE_HOT_THRESHOLD` →
    /// more forcing → hotter → runaway → Boiled). The AMPLIFIER that PAIRS with the D-096 luminosity-spread
    /// DRIVER: the spread widens the per-world temp distribution, this gain latches the spread-driven tails
    /// into the [`ClimateMode::Snowball`]/[`ClimateMode::Runaway`] extremes the bare attractor
    /// over-regulates away. ★ TRUE BISTABILITY: the feedback is EXACTLY 0 BETWEEN the thresholds, so the
    /// temperate majority (baseline ~1.4) stays a stable fixed point unaffected by the gain. The Climate
    /// engine carries no `&ConstantsTable` (frozen `advance` signature, §G); the lever reaches it through
    /// THIS committed genesis-mirror field, exactly like the Star engine's `luminosity_spread` mirror.
    ///
    /// `from_header`-written; **genesis-default `0.0` in `with_dims`** (the OD-7 byte-identity ANCHOR) — at
    /// the neutral `0.0` the ice-albedo + runaway feedbacks contribute EXACTLY 0 forcing (the gain
    /// multiplies them), so the climate computation is BIT-IDENTICAL to pre-D-097 + NO new draw is consumed
    /// (the feedback is a pure deterministic fn of the committed `world_luminosity_factor` — NF-1). ROBUSTLY
    /// OD-7-safe: at `luminosity_spread == 0` every world's `world_luminosity_factor` is EXACTLY 1.0 (strictly
    /// BETWEEN the cold/hot thresholds), so the feedback is dormant REGARDLESS of this gain. NON-conserved scalar.
    pub climate_feedback_gain: f64,

    /// Committed per-world realized luminosity factor `world_lum` (M7-WORLD-LUMINOSITY-SPREAD D-096; written
    /// by the Star engine each firing). TICK-INVARIANT (a stellar baseline, drawn once per seed) and EXACTLY
    /// `1.0` at the neutral `luminosity_spread == 0`; spread-displaced worlds carry `world_lum ∈ [1−spread,
    /// 1+spread]`. The Climate bistable feedback (D-097) TRIGGERS on THIS (the critic ROUND-1 re-target): a
    /// per-world, tick-invariant signal — NOT the noisy per-cell per-tick `insolation` (which dips below the
    /// cold threshold at genesis tick-0 / early young-star ticks for EVERY world, firing the feedback at
    /// baseline and breaking OD-7 except at gain 0). Reading `world_lum` makes the feedback dormant at baseline
    /// at ANY gain + selective to genuinely luminosity-displaced worlds. **Genesis-default `1.0`** in
    /// `with_dims`/`from_header` (the neutral baseline, before the Star engine writes it). NON-conserved scalar.
    pub world_luminosity_factor: f64,

    /// Committed PER-WORLD SEEDED solvent identity (M7-WORLD-SOLVENT): `Some(i)` = the world draws solvent
    /// `SOLVENTS[i]` from its SEED (the `solvent_menu_spread > 0` lever on), so its liquid solvent is
    /// INDEPENDENT of its realized temperature — a world seeded cold but running warm has no in-band cell ⇒
    /// no habitable window ⇒ lifeless. `None` = the neutral default (lever `0.0`), where the solvent is
    /// TEMPERATURE-derived exactly as pre-M7-WORLD-SOLVENT (`world_solvent_band`/`world_solvent_greenhouse`
    /// look up the band containing the mean temp). Written by `from_header` (the same TICK-INVARIANT cell-0
    /// `DrawAddr` the Climate engine's `world_solvent_index` uses, so the committed identity matches the
    /// kernel's canonical draw). **Genesis-default `None`** in `with_dims` (the OD-7 byte-identity ANCHOR) —
    /// at the neutral lever NO `CLIMATE_WORLD_SOLVENT` draw is issued and the temperature-derived reads are
    /// BIT-IDENTICAL to pre-M7-WORLD-SOLVENT, so every `with_dims` world is byte-identical (and
    /// `from_header(neutral) == with_dims`). NON-conserved discrete scalar.
    pub solvent_id: Option<u8>,

    /// Committed mirror of [`ages_constants::EmergenceLevers::chemosynthesis_strength`] — the
    /// CHEMOSYNTHESIS geothermal chemosynthesis strength the Life engine reads to power the LIGHT-INDEPENDENT
    /// GPP route. The Life engine's `productivity` gains a chemo term `strength · heat_flux/(1+heat_flux) ·
    /// nutrient` ADDED to the photosynthesis term, so a DARK, COLD cell with abundant interior `heat_flux`
    /// and nutrients produces GPP where photosynthesis (warmth · `radiation_penalty`) yields ~0. The Life
    /// engine carries no `&ConstantsTable` (frozen `advance` signature, §G); the lever reaches it through
    /// THIS committed genesis-mirror field, exactly like the Star engine's `luminosity_spread` mirror.
    /// `from_header`-written; **genesis-default `0.0` in `with_dims`** (the OD-7 byte-identity ANCHOR) — at
    /// the neutral `0.0` the chemo term is EXACTLY 0 (`0 · geothermal · nutrient`), so `productivity` is
    /// BIT-IDENTICAL to the photosynthesis-only map + NO new draw is consumed (the route reads committed
    /// `heat_flux`, NF-1), and every `with_dims` world is byte-identical (and `from_header(neutral) ==
    /// with_dims`). NON-conserved scalar.
    pub chemosynthesis_strength: f64,

    /// Committed MILANKOVITCH ORBITAL-OSCILLATOR state (M7.6, DEPTH-STAR-MILANKOVITCH, D-113 — the orbital
    /// pacemaker the constant-rate `orbital_phase` counter was missing). Three NON-CONSERVED orbital
    /// descriptors (like [`orbital_phase`](Self::orbital_phase), NOT reservoir arms — they do NOT participate
    /// in any conservation invariant, NF-2), each a phase in `[0, 1)` the Star engine advances at a DISTINCT
    /// slow period each macro-step (eccentricity slowest, obliquity ~an order faster, precession faster
    /// still — real Milankovitch periods differ by ~an order of magnitude). The Star engine derives a
    /// deterministic forcing from these via a RATIONAL triangle wave (NO transcendental, NF-1) and MODULATES
    /// per-cell `insolation` by `1 + milankovitch_amplitude · f(eccentricity, obliquity, latitude)`:
    /// `milankovitch_eccentricity` scales the GLOBAL forcing amplitude, `milankovitch_obliquity` scales the
    /// LATITUDINAL (polar-vs-equatorial) distribution. So insolation WALKS through deterministic glacial-
    /// interglacial epochs instead of a flat counter. **Genesis-default `0.0`** in `with_dims`/`from_header`
    /// (a neutral phase baseline); the Star engine advances them each firing. GATED at use behind the
    /// `milankovitch_amplitude > 0.0` lever — at the neutral `0.0` the oscillator contributes EXACTLY 0 to
    /// insolation, so `insolation` is BYTE-IDENTICAL to pre-D-113 (the advance of these descriptors is a pure
    /// deterministic side-state that never reaches insolation at amplitude 0). NON-conserved scalars.
    pub milankovitch_eccentricity: f64,
    /// See [`milankovitch_eccentricity`](Self::milankovitch_eccentricity) — the OBLIQUITY phase of the
    /// Milankovitch oscillator (advances ~an order of magnitude faster than eccentricity). Scales the
    /// LATITUDINAL distribution of the orbital insolation forcing (high obliquity → stronger polar/seasonal
    /// forcing). Genesis-default `0.0`. NON-conserved orbital descriptor (D-113, NF-2).
    pub milankovitch_obliquity: f64,
    /// See [`milankovitch_eccentricity`](Self::milankovitch_eccentricity) — the PRECESSION phase of the
    /// Milankovitch oscillator (the fastest of the three slow periods). Enters the forcing through its
    /// interaction with the eccentricity envelope (the precession of the equinoxes is modulated by the
    /// eccentricity), keeping the pacing rich. Genesis-default `0.0`. NON-conserved orbital descriptor
    /// (D-113, NF-2).
    pub milankovitch_precession: f64,

    /// Committed mirror of [`ages_constants::EmergenceLevers::milankovitch_amplitude`] — the M7.6
    /// (DEPTH-STAR-MILANKOVITCH, D-113) orbital-forcing amplitude `[0,1)` the STAR engine reads to scale
    /// the Milankovitch oscillator's contribution to per-cell `insolation`. The Star engine carries no
    /// `&ConstantsTable` (frozen `advance` signature, §G); the lever reaches it through THIS committed
    /// genesis-mirror field, exactly like the Star engine's `luminosity_spread` mirror. `from_header`-
    /// written; **genesis-default `0.0` in `with_dims`** (the OD-7 byte-identity ANCHOR) — at the neutral
    /// `0.0` the oscillator's forcing is multiplied by 0 and contributes EXACTLY 0 to insolation (gated
    /// behind `amplitude > 0.0`), so `insolation` is BIT-IDENTICAL to pre-D-113 and every `with_dims` world
    /// is byte-identical (and `from_header(neutral) == with_dims`). The provisional default is ALREADY 0.0,
    /// so the FULLY-neutral header needs no extra zeroing for this lever. NON-conserved scalar.
    pub milankovitch_amplitude: f64,

    /// Committed mirror of [`ages_constants::EmergenceLevers::tide_lock_strength`] — the M7.6
    /// (DEPTH-CLIMATE, D-113) TIDE-LOCK COLD-TRAP strength `[0,1)` the CLIMATE engine reads to scale a
    /// per-cell cold-trap gradient on a tidally despun world. A rotationally LOCKED world (committed spin
    /// energy braked toward 0, with a tidal companion) no longer circulates heat: the Climate engine
    /// subtracts a deterministic gradient from the per-cell equilibrium temperature (substellar cells
    /// stay warm, antistellar cells cold-trap toward the snowball floor), tipping the representative cell
    /// to [`ClimateMode::TideLocked`]. The Climate engine carries no `&ConstantsTable` (frozen `advance`
    /// signature); the lever reaches it through THIS committed genesis-mirror field, exactly like
    /// `climate_feedback_gain` / `milankovitch_amplitude`.
    ///
    /// `from_header`-written; **genesis-default `0.0` in `with_dims`** (the OD-7 byte-identity ANCHOR) —
    /// at the neutral `0.0` the cold-trap gradient is multiplied by 0 ⇒ contributes EXACTLY 0 to per-cell
    /// temperature (gated behind `tide_lock_strength > 0.0`), so `surface_temp`/`climate_mode`/the escape
    /// flux are BIT-IDENTICAL to pre-D-113 AND no new draw is consumed (a pure deterministic fn of the
    /// committed spin energy + the cell index — NF-1). NON-conserved scalar.
    pub tide_lock_strength: f64,

    /// Committed mirror of [`ages_constants::EmergenceLevers::orbital_insolation_strength`] — the #45
    /// L/d² ORBITAL-DISTANCE INSOLATION strength `[0,1]` the STAR engine reads to blend the inverse-square
    /// law into per-cell `insolation` (distance from the committed orbital-AM arm by Kepler, normalized to
    /// the genesis-mean orbital AM). The Star engine carries no `&ConstantsTable` (frozen `advance`
    /// signature); the lever reaches it through THIS committed genesis-mirror field, exactly like
    /// `luminosity_spread` / `milankovitch_amplitude` / `tide_lock_strength`. `from_header`-written;
    /// genesis-default `0.0` in `with_dims` (the OD-7 byte-identity ANCHOR) — at the neutral `0.0` the
    /// inverse-square factor is EXACTLY `1.0`, so `insolation` is bit-identical to pre-#45. NON-conserved
    /// (insolation is a diagnostic `SoA` field, NF-2 untouched).
    pub orbital_insolation_strength: f64,

    /// Committed mirror of [`ages_constants::EmergenceLevers::differentiation_rate`] — the M7.6
    /// (DEPTH-INTERIOR) FELSIC-DIFFERENTIATION RATE `[0,1)` the INTERIOR engine reads to size the
    /// per-macro-step paired `transfer_arm(Silicate, MANTLE_BUDGET → CONTINENTAL_CRUST, amount)`. Each
    /// macro step the Interior engine moves `differentiation_rate · mantle_budget` of silicate mass
    /// from the mantle budget into the continental-crust stock (a closed, paired flux), so the
    /// continental crust GROWS over deep time while the Silicate total stays constant (NF-2 — the
    /// felsic flux REDISTRIBUTES, it never creates). The Interior engine carries no `&ConstantsTable`
    /// (frozen `advance` signature); the lever reaches it through THIS committed genesis-mirror field,
    /// exactly like `milankovitch_amplitude` / `tide_lock_strength`.
    ///
    /// `from_header`-written; **genesis-default `0.0` in `with_dims`** (the OD-7 byte-identity ANCHOR) —
    /// at the neutral `0.0` the differentiation amount is `0 · mantle_budget = 0`, so the paired
    /// `transfer_arm` no-ops on `amount <= 0` ⇒ NO silicate moves, the crust stays its genesis value
    /// (0), `continental_area` is unchanged, and no new draw is consumed (the amount is a pure
    /// deterministic fn of the committed mantle budget + this lever — NF-1, no RNG). NON-conserved
    /// scalar (a rate lever; the conserved quantity lives in the `silicate_arms` array).
    pub differentiation_rate: f64,

    /// Committed mirror of [`ages_constants::EmergenceLevers::phase_primary_window_hi`] — the M7.6
    /// (D-114) PHASE-DISCRIMINATION PRIMARY-WINDOW HI edge the SCIENCE engine reads to scale the
    /// insolation relative-position in the cross-field phase-lock (`CrossFieldPhase.primary_window =
    /// (VISION_WINDOW.0, this)`). The science engine carries no usable `&ConstantsTable` (its frozen
    /// `advance` RECONSTRUCTS `ConstantsTable::provisional()` for profile-invariant caps, so a
    /// profile-VARYING lever can NOT be read from there — it MUST come through THIS committed mirror,
    /// exactly like `differentiation_rate` / `abiogenesis_rate`).
    ///
    /// `from_header`-written; **genesis-default `8.0` in `with_dims`** (the OD-7 byte-identity ANCHOR =
    /// the historical `VISION_WINDOW` hi) — at `8.0` the primary window is exactly the pre-D-114
    /// `(0.1, 8.0)`, so every relative position + phase-lock verdict is bit-identical. The `civ_rich`
    /// profile mirrors `2.0`. NON-conserved scalar (a gate-window edge; reads only observable fields).
    pub phase_primary_window_hi: f64,

    /// Committed mirror of [`ages_constants::EmergenceLevers::deep_chain_publish`] — the M7.6 (D-114)
    /// DEEP-CHAIN PUBLISH flag the SCIENCE search reads in `commit_best`: when `> 0.0`, a confirmed
    /// depth ≥ 1 `Periodic` co-periodic ALSO publishes a derived channel so the dependency chain extends
    /// to depth-2 (the `capability_bit` band-2 third of the tech tree). Reaches the search through THIS
    /// committed mirror (same reason as `phase_primary_window_hi` above — the frozen `advance`
    /// reconstructs provisional, which can not carry a profile-varying lever).
    ///
    /// `from_header`-written; **genesis-default `0.0` in `with_dims`** (the OD-7 byte-identity ANCHOR) —
    /// at `0.0` ONLY a depth-0 Periodic publishes (the pre-D-114 rule), so no extra derived channel is
    /// ever published ⇒ the search is bit-identical. The `civ_rich` profile mirrors `1.0`. NON-conserved
    /// scalar (a publish-rule flag; knowledge is never summed).
    pub deep_chain_publish: f64,

    // --- Engine-6 (science / mind) per-cell descriptor SoA fields (M4/P2, D-031). The science engine
    //     WRITES these realized-organism descriptors; the science search READS them. Genesis-defaulted
    //     in `with_dims` (empty / `None` / 0.0) so the accepted P0/P1 byte-identity tests stay
    //     byte-identical (D-016). WorldState-INTERNAL SoA (NOT emitted to the record/keyframe feed at
    //     P2). Non-conserved qualitative descriptors only — no `Stock`. ---
    /// Per-cell realized **sense-modality set** (Science engine, M4/P2; D-031). A fixed-width bitset
    /// over the versioned sense basis (bounded by the type width — §6). Genesis default
    /// [`SenseModalitySet::EMPTY`]; the Science engine writes it.
    pub sense_modalities: Vec<SenseModalitySet>,
    /// Per-cell **body-size class** of the dominant lineage (Science engine, M4/P2; D-031). A coarse
    /// closed-enum descriptor. Genesis default [`BodySizeClass::None`].
    pub body_size: Vec<BodySizeClass>,
    /// Per-cell **body plan** of the dominant lineage (Science engine, M4/P2; D-031). A coarse
    /// closed-enum descriptor. Genesis default [`BodyPlan::None`].
    pub body_plan: Vec<BodyPlan>,
    /// Per-cell **metabolic tempo** of the dominant lineage (Science engine, M4/P2; D-031). A coarse
    /// closed-enum descriptor. Genesis default [`MetabolicTempo::None`].
    pub metabolic_tempo: Vec<MetabolicTempo>,
    /// Per-cell **manipulator-capability** scalar in `[0, 1]` (Science engine, M4/P2; D-031). A
    /// bounded qualitative dexterity descriptor (may be `0.0` / absent when the lineage has no
    /// manipulators). A NON-conserved diagnostic scalar — NOT a reservoir. Genesis default `0.0`;
    /// the Science engine writes it. Rational-only (no transcendental — NF-1).
    pub manipulator_capability: Vec<f64>,
    /// Per-cell group-level **mind type** of the dominant lineage (Science engine, M4/P2; D-031). The
    /// solitary / hive / diffuse / none attribute (per cell). Genesis default [`MindType::None`].
    pub mind_type: Vec<MindType>,

    // --- P3 social-layer SoA descriptor fields (M5/P3, M5-PLAN §3, D-039). NON-conserved qualitative /
    //     bounded descriptors ONLY (no `Stock`). Genesis-defaulted in `with_dims` so accepted
    //     P0/P1/P2 byte-identity tests stay byte-identical (D-016). WorldState-internal (NOT emitted to
    //     the P2 record/keyframe feed — NF-6). Arena keying per the FROZEN D-039 / OQ-P3-C map below. ---
    /// Per-(cell, civ) **belief worldview descriptor** `SoA` (M5/P3, Belief engine; D-039). PER-(cell,
    /// civ), length `n_cells * n_civ`, indexed `cell * n_civ + civ` (stable, like [`WorldState::knowledge`]).
    /// Genesis default [`BeliefDescriptor::EMPTY`]; the Belief engine writes it once `n_civ >= 1`.
    pub belief: Vec<BeliefDescriptor>,
    /// Per-civ **civilization-state descriptor** `SoA` (M5/P3, Civilizations engine; D-039). PER-CIV,
    /// length `n_civ` (NOT per-cell — institutions/cohesion/complexity/influence are keyed by the
    /// stable civ index, the array bound being [`CIV_CEILING`]). Genesis default [`CivState::EMPTY`]
    /// (a dormant slot); the Civilizations engine seeds/writes it.
    pub civ_state: Vec<CivState>,
    /// Per-(cell, civ) **realized tech-capability set** `SoA` (M5/P3, Technology engine; D-039).
    /// PER-(cell, civ), length `n_cells * n_civ`, indexed `cell * n_civ + civ`. Genesis default
    /// [`TechCapabilitySet::EMPTY`]; the Technology engine writes it (capability ONLY where
    /// subgraph × manipulator × resources coincide — AC-P3-03).
    pub tech_capability: Vec<TechCapabilitySet>,
    /// Per-(cell, civ) **inheritance / myth descriptor** `SoA` (M5/P3, Knowledge engine; D-039).
    /// PER-(cell, civ), length `n_cells * n_civ`, indexed `cell * n_civ + civ`. Genesis default
    /// [`InheritanceDescriptor::EMPTY`]; the Knowledge engine writes it at collapse; Belief re-reads
    /// the myth term at the next succession (AC-P3-05).
    pub inheritance: Vec<InheritanceDescriptor>,
    /// Per-cell **social-mortality named-term carrier** (M5/P3, Civilizations → Life; AC-P3-01; D-039).
    /// The CHANNEL through which Civilizations' social deaths enter Life's SINGLE `mortality` field —
    /// a per-cell `f64` TERM (NOT a reservoir, NOT a private death ledger). Civilizations WRITES the
    /// social-death magnitude per cell; Life READS it and folds it into its one `mortality` field +
    /// the conserved [`WorldState::transfer_population`] death move (so Population still closes — there
    /// is NO off-book / private civ death ledger). A NON-conserved term scalar `>= 0`; genesis default
    /// `0.0`. Rational-only (no transcendental — NF-1).
    pub social_mortality: Vec<f64>,

    // --- P3-DEEPEN (M5-DEEPEN Wave 0) social-layer SoA fields (M5-DEEPEN-PLAN §3, D-044/D-045). All
    //     NON-conserved bounded / qualitative descriptors (no `Stock`, no new `Invariant` — the
    //     whole-state Stock audit stays clean; `conserved_arm_magnitudes()` is byte-identical). Genesis-
    //     defaulted in `with_dims` (n_civ=0 ⇒ every per-(cell,civ)/per-civ array EMPTY) so the accepted
    //     P0/P1/P2 byte-identity tests stay byte-identical (D-016). WorldState-internal (NOT emitted to
    //     the P2 record/keyframe feed — NF-6). Keying per the FROZEN P3 map (§K). ---
    /// Per-(cell, civ) **influence-intensity FIELD** (M5-DEEPEN, Civilizations; F-M5-3, D-044). PER-
    /// (cell, civ), length `n_cells * n_civ`, indexed `cell * n_civ + civ` (like [`WorldState::belief`]).
    /// A bounded `u8` intensity in `0..=`[`INFLUENCE_LEVEL_MAX`] — the per-cell area-normalized influence
    /// / control level of civ `civ`. **NON-conserved (D-044):** a transported FIELD the Civ engine
    /// advances by a TOTAL-PRESERVING gradient redistribution (a conservation-STYLE discipline over the
    /// field), NOT a [`Stock`] / conserved reservoir and NOT a registered [`Invariant`]. So it adds NO
    /// conserved arm — `conserved_arm_magnitudes()` is byte-identical. Genesis default `0` (no influence
    /// until the Civ engine seeds a civ). This PROMOTES the coarse per-civ [`CivState::influence_level`]
    /// scalar into a per-(cell, civ) spatial field (the coarse per-civ level is retained as a summary).
    pub influence: Vec<u8>,
    /// Per-civ **collapse-scalar descriptor** `SoA` (M5-DEEPEN, Civilizations → Knowledge; F-M5-5, D-044).
    /// PER-CIV, length `n_civ` (NOT per-cell — keyed by the stable civ index, bound [`CIV_CEILING`]).
    /// Genesis default [`CollapseScalar::EMPTY`] (no collapse recorded). **Civilizations WRITES it at
    /// collapse; Knowledge's inheritance partition READS it** (AC-P3-05). NON-conserved.
    pub collapse: Vec<CollapseScalar>,
    /// Per-(cell, civ) **belief-disposition birth-inflow DRIVER** field (M5-DEEPEN, Belief → Life;
    /// F-M5-1, D-044). PER-(cell, civ), length `n_cells * n_civ`, indexed `cell * n_civ + civ`. A bounded
    /// NON-conserved birth-inflow disposition BAND — Belief WRITES it (a NON-Lamarckian function of the
    /// belief worldview / religion / cultural distance), Life READS it and modulates births WITHIN band
    /// (the realized conserved birth move stays Life's single SEED→LIVE [`WorldState::transfer_population`]
    /// — mirrors the `social_mortality` carrier pattern but per-(cell, civ)). Genesis default
    /// [`DriverBand::None`] (neutral disposition). NON-conserved.
    pub belief_disposition: Vec<DriverBand>,
    /// Per-(cell, civ) **knowledge → survival DRIVER** field (M5-DEEPEN, Technology → Life; F-M5-6,
    /// D-045). PER-(cell, civ), length `n_cells * n_civ`, indexed `cell * n_civ + civ`. A bounded
    /// NON-conserved capability-derived carrying-capacity-lift / disease-reduction / hazard-blunt
    /// descriptor ([`SurvivalLift`]) — Technology WRITES it, Life READS it and reshapes its EXISTING
    /// carrying-capacity ceiling + named mortality terms (Population stays the single sink — D-045).
    /// Genesis default [`SurvivalLift::EMPTY`] (no lift). NON-conserved.
    pub survival_lift: Vec<SurvivalLift>,
    /// Per-(cell, civ) **dogmatism leaky-accumulator** dynamic state (M5-DEEPEN, Belief; F-M5-7). PER-
    /// (cell, civ), length `n_cells * n_civ`, indexed `cell * n_civ + civ` (co-keyed with
    /// [`WorldState::belief`]). The DYNAMIC half of the belief descriptor's dogmatism: the coarse
    /// `BeliefDescriptor::dogmatism` enum is the LEVEL; this bounded `u8` in
    /// `0..=`[`DOGMATISM_ACCUMULATOR_MAX`] is the leaky-ACCUMULATOR the Belief engine advances as a
    /// step-size-independent leaky accumulator (§C). It lives here (a sibling `SoA`, like
    /// `belief_disposition`) rather than inside the `Copy` POD `BeliefDescriptor` so the descriptor's
    /// frozen field set / positional literals are unchanged. Genesis default `0` (no accumulated
    /// dogmatism). NON-conserved.
    pub dogmatism_accumulator: Vec<u8>,
    /// Per-civ-PAIR **standing-relations leaky-accumulator** matrix (M5-DEEPEN, Civilizations; F-M5-7).
    /// A fixed-capacity `n_civ * n_civ` bounded `u8` matrix, indexed `civ_a * n_civ + civ_b` (the full
    /// matrix, NOT upper-triangular — relations are directional `a → b`), bounded by [`CIV_CEILING`] per
    /// axis. Each entry in `0..=`[`STANDING_RELATIONS_MAX`] is a step-size-independent leaky accumulator
    /// the Civ engine advances (§C) — higher = more allied, lower = more hostile. Genesis default
    /// [`STANDING_RELATIONS_NEUTRAL`] (the mid-band, neither allied nor hostile — genesis-NEUTRAL).
    /// NON-conserved.
    pub standing_relations: Vec<u8>,

    /// Per-civ **explicit home cell** (M7E-GENESIS, D-075 OD-4). PER-CIV, length `n_civ` (indexed by
    /// the stable civ index, bound [`CIV_CEILING`]). Records WHERE each civ was founded — the cell
    /// whose mind-bearing surplus cohort triggered its emergence. Genesis-empty (`n_civ == 0` ⇒ this
    /// `Vec` is empty), so accepted P0/P1/P2/P3 byte-identity tests stay byte-identical (D-016).
    ///
    /// # Why an EXPLICIT field, not `civ % n_cells` (OD-4)
    ///
    /// Pre-M7 a civ's home was the implicit fold `civ % n_cells` (civilizations.rs `home_cell`). With
    /// [`WorldState::emerge_civilization`] APPENDING a new civ at the highest index (OD-8, stable),
    /// the fold would tie a civ's home to its allocation order, not the cell it actually emerged on.
    /// An explicit per-civ home cell decouples the two (no index gaps / no [`CIV_CEILING`] waste) and
    /// is the single source of truth read back via [`WorldState::civ_home_cell`].
    ///
    /// **Encapsulation:** this is a NON-conserved `usize` index (no `Stock`, no new arm — D-040/D-044),
    /// so `pub` is acceptable; the only WRITE path that GROWS it is `emerge_civilization` (the sole
    /// `n_civ` mutator). [`WorldState::civ_home_cell`] is the read accessor `home_cell` (in
    /// civilizations.rs) MUST switch to (cross-file coordination — flagged by M7E-GENESIS).
    pub civ_home_cell: Vec<usize>,

    /// Per-civ **dynastic predecessor** (the "civs over ages" succession link, P3-CIV DEEPEN). PER-CIV,
    /// length `n_civ` (indexed by the stable civ index, bound [`CIV_CEILING`]), PARALLEL to
    /// [`Self::civ_home_cell`] — the same per-civ-vec discipline. Records WHICH already-FALLEN civ this
    /// civ rose from: when a new civ emerges on a cell where a Collapsing/Succeeded civ was homed
    /// ("Babylon rose where Sumer had been" — REQUIREMENTS L2266), its stable index is stored here so
    /// the dynasty is a recorded lineage, not just two unrelated civs sharing a cell. The sentinel
    /// [`NO_CIV_PREDECESSOR`] (`u16::MAX`) means "founded fresh — no predecessor" (the common case).
    ///
    /// Genesis-empty (`n_civ == 0` ⇒ this `Vec` is empty) and at every neutral-lever world NO civ
    /// emerges, so the link is never written ⇒ accepted P0/P1/P2/P3 byte-identity stays byte-identical
    /// (D-016 / D-075 OD-7). NON-conserved (a `u16` index, no `Stock`, no new arm — D-040/D-044), so
    /// `pub` is acceptable; the only WRITE path that GROWS it is [`WorldState::emerge_civilization`]
    /// (the sole `n_civ` mutator), which appends the sentinel — the dynastic LINK is then set by the
    /// Civilizations engine at the emergence site. Read back via [`WorldState::civ_predecessor`].
    pub civ_predecessor: Vec<u16>,

    /// Per-civ **elite-accumulation level** (the cliodynamic structural-demographic driver, P3-CIV
    /// DEEPEN). PER-CIV, length `n_civ` (indexed by the stable civ index, bound [`CIV_CEILING`]),
    /// PARALLEL to [`Self::civ_predecessor`]. A small leaky counter (`0..=`[`CIV_ELITE_MAX`]) the
    /// Civilizations engine RAISES while a civ runs a sustained surplus and DRAINS otherwise: prosperity
    /// breeds an extractive elite. Past a threshold the over-large elite ERODES social cohesion
    /// INDEPENDENT of resource status (elite overproduction → internal fracture — Turchin's mechanism),
    /// so a long-prosperous civ can fracture from inequality rather than only from scarcity. Genesis-0
    /// (`n_civ == 0` ⇒ empty `Vec`); at every neutral-lever world no civ exists, so it is never written
    /// ⇒ accepted byte-identity holds (D-016 / OD-7). NON-conserved (`u8` band, no `Stock`, no arm — so
    /// `pub` is acceptable); grown by [`WorldState::emerge_civilization`] (the sole `n_civ` mutator) which
    /// appends 0, then advanced by the Civilizations engine. Read back via [`WorldState::civ_elite`].
    pub civ_elite: Vec<u8>,

    /// Committed mirror of the V1 civ-detail levers (D-136). `from_header`-written; genesis
    /// [`CivDetailLevers::NEUTRAL`] in `with_dims` (OD-7). NON-conserved.
    pub civ_levers: CivDetailLevers,

    /// Per-civ authoritative **cohesion** in `[0, 1]` (V1 civ-detail port, D-136). PER-CIV, length
    /// `n_civ`; [`CivState::cohesion`] is the band derived from it. Genesis `0.0`; grown by
    /// [`WorldState::emerge_civilization`]. NON-conserved.
    pub civ_cohesion: Vec<f64>,

    /// Per-civ **breakaway parent** (D-136). PER-CIV, length `n_civ`: the stable index of the civ this
    /// one broke away from, or [`NO_CIV_PARENT`]. NON-conserved.
    pub civ_parent: Vec<u16>,

    /// Per-civ **collapse-reason streak clock** (D-136). PER-CIV, length `n_civ`; genesis
    /// [`CivClock::INACTIVE`]. NON-conserved.
    pub civ_clock: Vec<CivClock>,

    /// Per-civ-PAIR **war start tick** (D-136). `n_civ * n_civ`, indexed `a * n_civ + b` (the
    /// [`WorldState::standing_relations`] layout); [`SINCE_INACTIVE`] = at peace. NON-conserved.
    pub civ_war_since: Vec<u32>,

    /// Per-civ-PAIR **grudge** level (D-136). `n_civ * n_civ`, indexed `a * n_civ + b`; genesis `0`.
    /// NON-conserved.
    pub civ_grudge: Vec<u8>,

    /// Per-cell **nomad founding-condition stamp** (D-136). Length `n_cells`: the tick the cell's
    /// nomad founding conditions became continuously true, or [`SINCE_INACTIVE`]. NON-conserved.
    pub nomad_sustain_since: Vec<u32>,

    /// Macro tick of the most recent breakaway (the global cooldown anchor, D-136), or
    /// [`SINCE_INACTIVE`] if none has happened. NON-conserved.
    pub last_breakaway_tick: u32,

    /// Per-cell nutrient reservoir — a [`Stock`] (NEVER bare `f64`) so the only way to change it is
    /// a paired [`ages_conserve::transfer`]. This is the conserved-reservoir cell array the P0
    /// placeholder engine moves quantity through.
    ///
    /// D-011: this field is **PRIVATE to this module**. A `pub Vec<Stock>` plus `Stock: Copy` would
    /// let an engine holding `&mut WorldState` move quantity off-book by index-assign
    /// (`next.nutrient[i] = next.nutrient[j]`), bypassing [`ages_conserve::transfer`]. There is NO
    /// public write route: reads go through [`WorldState::nutrient`] (`&[Stock]`, unwritable —
    /// `Stock` has no `pub` mutator), and the ONLY mutation route is the `transfer`-mediated
    /// [`Reservoirs::transfer_cells`], reachable solely through the scoped
    /// [`WorldState::with_reservoirs`] accessor (the host's only path to hand an engine a reservoir
    /// handle). Genesis construction (`with_dims`) is the sole place this array is built, via the
    /// legitimate `Stock::genesis` ctor (D-010).
    nutrient: Vec<Stock>,

    /// The conserved **Energy** invariant arm array (Star engine, P1; D-015/D-018). A SMALL
    /// fixed-shape arm vector (NOT per-cell) — its arm indices are the named Energy reservoirs in
    /// [`ENERGY_ARM_COUNT`] (`ENERGY_ARM_ORBITAL` / `ENERGY_ARM_SPIN` / `ENERGY_ARM_INTERIOR_THERMAL`
    /// / `ENERGY_ARM_RADIOGENIC`). Star OWNS the orbital/spin arms and SEEDS the radiogenic arm at
    /// genesis; Interior is the sole MOVER of the radiogenic and the once-per-macro tidal
    /// orbital→interior-thermal transfer (D-018).
    ///
    /// D-011: this field is **PRIVATE to this module** (like `nutrient`) — there is NO public write
    /// route. Reads go through [`WorldState::energy_arms`] (`&[Stock]`, unwritable), and the ONLY
    /// mutation route is the `transfer`-mediated [`Reservoirs::transfer_arm`] /
    /// [`Reservoirs::accrue_deferred`]+[`Reservoirs::commit_deferred`], reachable solely inside
    /// [`WorldState::with_reservoirs`]. Genesis construction (`with_dims`) is the sole place this
    /// array is built, via the legitimate `Stock::genesis` ctor (D-010), seeded to zero.
    energy_arms: Vec<Stock>,

    /// The conserved **`AngularMomentum`** invariant arm array (Star engine, P1; D-015/D-018). A SMALL
    /// fixed-shape arm vector (NOT per-cell) — its arm indices are the named `AngularMomentum`
    /// reservoirs in [`ANGMOM_ARM_COUNT`] (`ANGMOM_ARM_SPIN` / `ANGMOM_ARM_ORBITAL` /
    /// `ANGMOM_ARM_COMPANION`). Star OWNS all `AngularMomentum` arms this wave (single-writer, D-018).
    ///
    /// D-011: this field is **PRIVATE to this module** — same encapsulation as `energy_arms` /
    /// `nutrient`. Genesis construction (`with_dims`) is the sole place it is built, seeded to zero.
    angular_momentum_arms: Vec<Stock>,

    /// The conserved **`Volatile`** invariant arm array (Climate engine, P1; D-015/D-018). A SMALL
    /// fixed-shape arm vector (NOT per-cell) for the primary volatile species
    /// ([`CLIMATE_VOLATILE_SPECIES`]) — its arm indices are the named reservoirs in
    /// [`VOLATILE_ARM_COUNT`] (`VOLATILE_ARM_ATMOSPHERE` / `VOLATILE_ARM_ESCAPE`, the TERMINAL escape
    /// sink). Climate is the SOLE MOVER of this arm (single-writer, D-018): it transfers atmospheric
    /// volatile into the terminal escape sink (atmospheric escape to space), paired so Volatile closes.
    ///
    /// D-011: this field is **PRIVATE to this module** — same encapsulation as `energy_arms`. There is
    /// NO public write route; reads go through [`WorldState::volatile_arms`] (`&[Stock]`, unwritable),
    /// and the ONLY mutation route is the paired-`transfer` [`Reservoirs::transfer_arm`], reachable
    /// solely inside [`WorldState::with_reservoirs`]. Genesis construction (`with_dims`) is the sole
    /// place it is built, via the legitimate `Stock::genesis` ctor (D-010), seeded to zero.
    volatile_arms: Vec<Stock>,

    /// The conserved **Carbon** invariant arm array (Geology-deep engine, P1; D-015/D-018,
    /// ARCHITECTURE §4.2). A SMALL fixed-shape arm vector (NOT per-cell) — its arm indices are the
    /// named reservoirs in [`CARBON_ARM_COUNT`] (`CARBON_ARM_CRUST` / `CARBON_ARM_MANTLE_CARBONATE`).
    /// The Geology-deep (slow) sub-component is the SOLE COMMITTER of the cross-tier deferred Carbon
    /// transfer the (intermediate) surface sub-component accrues (D-018 — the deep tier COMMITS, it
    /// does not independently move the surface's intra-tier arms).
    ///
    /// D-011: this field is **PRIVATE to this module** — same encapsulation as `energy_arms`. There
    /// is NO public write route; reads go through [`WorldState::carbon_arms`] (`&[Stock]`,
    /// unwritable), and the ONLY mutation route is the paired-`transfer` [`Reservoirs::transfer_arm`]
    /// / [`Reservoirs::commit_deferred`], reachable solely inside [`WorldState::with_reservoirs`].
    /// Genesis construction (`with_dims`) is the sole place it is built, seeded to the zero balance.
    carbon_arms: Vec<Stock>,

    /// The conserved **Nitrogen** invariant arm array (Geology-deep engine, P1; D-015/D-018,
    /// ARCHITECTURE §4.2). A SMALL fixed-shape arm vector (NOT per-cell) — its arm indices are the
    /// named reservoirs in [`NITROGEN_ARM_COUNT`] (`NITROGEN_ARM_CRUST` / `NITROGEN_ARM_MANTLE`). Same
    /// commit-only ownership + encapsulation contract as `carbon_arms`.
    nitrogen_arms: Vec<Stock>,

    /// The conserved **deep `Volatile`** invariant arm array (Geology-deep engine, P1; D-015/D-018,
    /// ARCHITECTURE §4.2) for the DEEP volatile species ([`DEEP_VOLATILE_SPECIES`] — `SpeciesId(1)`,
    /// DISTINCT from Climate's `SpeciesId(0)` so the registry does not collide). A SMALL fixed-shape
    /// arm vector (NOT per-cell) — its arm indices are the named reservoirs in
    /// [`DEEP_VOLATILE_ARM_COUNT`] (`DEEP_VOLATILE_ARM_SURFACE` / `DEEP_VOLATILE_ARM_MANTLE`). Same
    /// commit-only ownership + encapsulation contract as `carbon_arms`.
    deep_volatile_arms: Vec<Stock>,

    /// The conserved **Redox** invariant arm array (Geology-SURFACE engine, P1; D-015/D-018,
    /// ARCHITECTURE §4.2). A SMALL fixed-shape arm vector (NOT per-cell) holding the SIGNED
    /// electron-equivalent ledger — its arm indices are the named reservoirs in [`REDOX_ARM_COUNT`]
    /// (atm-O2(+), reduced-gas(−), reduced-crust(−), oxidized-mineral(0), buried-organic(−), and the
    /// TERMINAL [`REDOX_ARM_ESCAPE`] sink). The intermediate SURFACE sub-component is the SOLE MOVER of
    /// this arm (single-writer, D-018): each redox transition is a paired `transfer_arm` so the SIGNED
    /// sum closes per transition (AC-P1-01). Reduced-crust + reduced-gas are held as NON-NEGATIVE
    /// magnitudes of reducing-equivalents (the reducing sign is the convention, not the balance);
    /// production CONSUMES (debits) reduced-crust toward `0`, so a depleting reduced-crust below the
    /// floor routes its remaining non-negative balance to the escape sink at the step-floor (AC-P1-02c).
    ///
    /// D-011: this field is **PRIVATE to this module** — same encapsulation as `carbon_arms`. There is
    /// NO public write route; reads go through [`WorldState::redox_arms`] (`&[Stock]`, unwritable), and
    /// the ONLY mutation route is the paired-`transfer` [`Reservoirs::transfer_arm`], reachable solely
    /// inside [`WorldState::with_reservoirs`]. Genesis construction (`with_dims`) is the sole place it is
    /// built, via the legitimate `Stock::genesis` ctor (D-010), seeded to the zero (genesis) balance.
    redox_arms: Vec<Stock>,

    /// The conserved **Silicate** invariant arm array (Interior engine, M7.6 DEPTH-INTERIOR). A SMALL
    /// fixed-shape arm vector (NOT per-cell) — its arm indices are the named reservoirs in
    /// [`SILICATE_ARM_COUNT`] (`SILICATE_ARM_MANTLE_BUDGET` / `SILICATE_ARM_CONTINENTAL_CRUST`). The
    /// Interior engine is the SOLE MOVER of this arm (single-writer): each macro step it transfers a
    /// small `differentiation_rate`-gated amount of silicate mass mantle→crust (felsic
    /// differentiation), PAIRED so the Silicate total closes per transition (the total = the genesis
    /// sum, unchanged — differentiation REDISTRIBUTES the budget, it never creates crust).
    ///
    /// D-011: this field is **PRIVATE to this module** — same encapsulation as `energy_arms`. There is
    /// NO public write route; reads go through [`WorldState::silicate_arms`] (`&[Stock]`, unwritable),
    /// and the ONLY mutation route is the paired-`transfer` [`Reservoirs::transfer_arm`], reachable
    /// solely inside [`WorldState::with_reservoirs`]. Genesis construction (`with_dims`) seeds it to
    /// the zero (genesis) balance; `from_header` endows the mantle budget behind the `civ_rich` lever.
    silicate_arms: Vec<Stock>,

    /// Per-(cell, slot) lineage population reservoir — one fixed-`K` [`CellArena`] of [`Stock`]
    /// (NEVER bare `f64`) per cell, index-aligned with `biosphere` (cell `c`, slot `s` ↔
    /// `lineage_population[c][s]`). This is the conserved-reservoir cell array the lineage death
    /// sink moves quantity through (SPEC §: "sole sink for ALL death").
    ///
    /// D-011: this field is **PRIVATE to this module** — pulled OUT of [`LineageSlot`] precisely so
    /// it is no longer index-assignable through the `pub biosphere` arena. A `pub population` on a
    /// `Copy` slot would let an engine holding `&mut WorldState` fabricate
    /// (`slot.population = Stock::genesis(999.0)`) or duplicate (`a.population = b.population`)
    /// quantity off-book, bypassing [`ages_conserve::transfer`]. There is NO public write route:
    /// reads go through [`WorldState::lineage_population`] (`&[CellArena<Stock, K>]`, unwritable —
    /// [`CellArena::get`] yields `&Stock`, and `Stock` has no `pub` mutator), and the ONLY mutation
    /// route is the `transfer`-mediated [`WorldState::transfer_population`]. Genesis construction
    /// (`with_dims`) is the sole place this array is built, via the legitimate `Stock::genesis`
    /// ctor (D-010), seeded to zero.
    lineage_population: Vec<CellArena<Stock, K>>,

    // --- Bounded-entity arenas (fixed capacity, integer-index refs, never pointers — §6). ---
    /// Per-cell fixed-`K` lineage-slot arena (one [`CellArena`] per cell). Holds ONLY the
    /// non-conserved slot descriptors (`traits`, `trophic`); the conserved population reservoir
    /// lives in the encapsulated `lineage_population` array (D-011).
    pub biosphere: Vec<CellArena<LineageSlot, K>>,
    /// Per-(cell, civ) fixed-capacity knowledge arena. Indexed `cell * n_civ + civ` (stable).
    ///
    /// # M75-CLONE-COW (D-102): Arc-shared copy-on-write arenas
    ///
    /// Each arena is held behind an [`Arc`] so [`WorldState::clone`] (the host's per-tick
    /// read-old/write-new `next = committed.clone()`) is a CHEAP refcount bump per arena instead of a
    /// deep multi-MB heap copy of `n_cells * n_civ` `FixedCap` `Box<[T]>` fields (D-102: that clone was
    /// ~99.5% of the tick at `n_civ=128`). Mutation goes through [`std::sync::Arc::make_mut`], which
    /// lazily deep-clones ONLY the one arena being written, and ONLY while it is still shared with the
    /// prior clone — so an UNCHANGED arena is never copied. This is a PURE allocation-strategy change:
    /// `Arc<T>: PartialEq`/`Debug` delegate to `T`, so every determinism/conservation VALUE compare and
    /// every read/serialize path (which deref through `Arc`) is BYTE-IDENTICAL to before.
    pub knowledge: Vec<std::sync::Arc<KnowledgeArena<H, MAX_EDGES, MAX_DERIVED_CHANNELS>>>,
    /// The single global hard-capped notable-figures cast (ceiling = array bound `FIGURE_CAP`).
    pub figures: FixedCap<FigureSlot, FIGURE_CAP>,

    /// The PERSISTED deferred cross-tier commit ledger (D-019, AC-MR-0d). A deterministic `Vec` of
    /// pending paired-`(from → to)` accruals, one per `(inv, from, to)` triple, that SURVIVES across
    /// the macro-step's tier firings — accrued by the STAGING engine (e.g. Star, in its own
    /// [`WorldState::with_reservoirs`] scope) and COMMITTED by the CONSUMING engine (e.g. Interior, in
    /// a SEPARATE later scope) with the stored `f64` transferred VERBATIM (one binding, both legs →
    /// bit-identical, AC-MR-0d).
    ///
    /// # Why it lives on committed `WorldState` (D-019)
    ///
    /// Before D-019 the ledger was a SCOPE-LOCAL field of [`Reservoirs`], built fresh in every
    /// [`WorldState::with_reservoirs`] firing and DROPPED when that scope ended — so a staged amount
    /// did NOT survive between the staging engine's firing and the consuming engine's firing (the
    /// AC-MR-0d cross-rate seam was not end-to-end). Persisting it as a committed `WorldState` field
    /// fixes that: the host's read-old/write-new clone carries it forward (`next = committed.clone()`),
    /// and [`WorldState::with_reservoirs`] LENDS it to the handle for the firing and writes the
    /// (possibly-grown / possibly-drained) ledger back on reattach.
    ///
    /// # D-011 preserved
    ///
    /// This field is **PRIVATE to this module** with a PRIVATE entry type ([`DeferredEntry`]). There is
    /// NO `pub` mutator that forges quantity: the only write routes are
    /// [`Reservoirs::accrue_deferred`] (records an integrated `f64` — moves NO quantity) and
    /// [`Reservoirs::commit_deferred`] (the paired `transfer` — the sole quantity-moving route),
    /// reachable solely inside [`WorldState::with_reservoirs`]. Genesis-defaulted EMPTY in
    /// [`WorldState::with_dims`] so accepted byte-identity tests stay unchanged.
    ///
    /// # Determinism
    ///
    /// A `Vec` (NOT a `HashMap`) so iteration / commit order is canonical (insertion order, scanned
    /// linearly), preserving per-build bit-determinism.
    deferred: Vec<DeferredEntry>,
}

impl WorldState {
    /// Construct the initial [`WorldState`] from a [`Header`] (ARCHITECTURE §3.2).
    ///
    /// Per-cell arrays are sized to `header.grid.n_cells`; the knowledge arena is sized to
    /// `n_cells * n_civ`; the figures cast is the single global [`FixedCap`] of `FIGURE_CAP` empty
    /// slots. Reservoir cells are seeded to a zero [`Stock`] (the genesis balance; all later changes
    /// go through [`ages_conserve::transfer`]).
    ///
    /// # The genesis primordial `SEED_SLOT` charge (M7E-GENESIS, M7-PLAN §3.1, R0)
    ///
    /// This is the PRODUCTION genesis path (`ages run` / the census harness). It endows each cell's
    /// reproduction-reservoir slot ([`GENESIS_PRIMORDIAL_SLOT`] == `SEED_SLOT`) with the per-cell
    /// primordial charge read from [`ages_constants::EmergenceLevers::genesis_primordial_charge`] —
    /// the conserved Population genesis BASELINE that abiogenesis (M7E-ABIOGENESIS) later DRAWS from
    /// (`SEED_SLOT → LIVE_SLOT`, a within-Population paired move). This is a legitimate t=0 CONSTRUCTOR
    /// (D-010), NOT a mid-run mutation: it builds the genesis reservoir values exactly as the arm
    /// arrays' genesis-zero seed does. The charge is IDENTICAL per cell, pure, no RNG (NF-1). It
    /// changes the Population vector's genesis VALUES (expected) but adds NO conserved arm — the
    /// [`WorldState::conserved_arm_magnitudes`] KEY set is unchanged (D-040).
    ///
    /// **Additive behind the lever (D-075 OD-7):** with `genesis_primordial_charge == 0.0` the SEED
    /// charge is the genesis zero balance, so this is BYTE-IDENTICAL to a neutral
    /// [`WorldState::with_dims`]`(n_cells, 0)` world — the pre-M7 sterile genesis. The non-zero
    /// provisional lever value is the only thing that makes the production genesis non-vacuous.
    ///
    /// **CLASSIFICATION TRAP — CROSS-FILE BLOCKER (flagged by M7E-GENESIS):** the `SEED_SLOT` charge is
    /// the conservation-correct placement (the uninstantiated reproduction reservoir — M7-PLAN §3.1),
    /// but `ages_schedule::classify::committed_aggregates` currently sums EVERY lineage slot into
    /// `biomass` (incl. `SEED_SLOT`), so a genesis world holding ONLY this uninstantiated charge would
    /// FALSELY register as live biomass / a biospheric epoch. A genesis world holding only the
    /// `SEED_SLOT` charge (no `LIVE_SLOT` cohort) MUST classify STERILE/Dead. The fix is OUTSIDE this
    /// file (the biomass / epoch gate must count only the INSTANTIATED `LIVE_SLOT` population) and is
    /// flagged as a downstream blocker — see the M7E-GENESIS report.
    ///
    /// Total / no-panic (NF-7): the cell count is taken from the header's grid params. The const
    /// generics are checked against the header's caps by [`WorldState::caps_match`] — a mismatch is
    /// reported via that predicate, not a panic here.
    #[must_use]
    pub fn from_header(header: &Header) -> Self {
        let n_cells = header.grid.n_cells as usize;
        let n_civ = 0; // No civilizations at genesis; the Civilizations engine seeds them in P3.
        let mut world = Self::with_dims(n_cells, n_civ);
        // R0 (M7-PLAN §3.1): endow the primordial uninstantiated reproduction capacity into each
        // cell's SEED_SLOT, read from the lever. A t=0 constructor (D-010): the genesis Population
        // baseline. Identical per cell, deterministic (NF-1). Zero-charge ⇒ byte-identical to
        // `with_dims(n_cells, 0)` (D-075 OD-7).
        let charge = header.constants.emergence.genesis_primordial_charge;
        let primordial = Stock::genesis(charge);
        for cell in &mut world.lineage_population {
            // `set` is a total no-op when the slot is out of range (NF-7); GENESIS_PRIMORDIAL_SLOT is
            // always `< K`, so this writes the charge into every cell's reproduction reservoir.
            cell.set(GENESIS_PRIMORDIAL_SLOT, primordial);
        }
        // M7.6 (D-111): GENESIS GEOCHEMICAL ENDOWMENT. Worlds spawn resource-EMPTY (every reservoir arm
        // genesis-zero), so photosynthesis (geology_surface.rs:284, atm-CO2 → biomass) has NO carbon to
        // fix ⇒ `CARBON_ARM_BIOMASS` stays EXACTLY 0.0 ⇒ Technology's resource gate (technology.rs:1059
        // `source_balance_via_arms`) reads 0.0 on every confirmed node ⇒ tools never realize (D-111).
        // This lever endows the genesis reservoir arms with an initial inventory so the biosphere has
        // source material. A t=0 CONSTRUCTOR (D-010), NOT a mid-run mutation: it writes the genesis
        // reservoir VALUES exactly as the arm arrays' genesis-zero seed does, IDENTICAL per world, no
        // RNG (NF-1). CONSERVATION (NF-2): this is an INITIAL CONDITION, not a transfer — genesis DEFINES
        // the conserved total at `res_charge` per endowed reservoir (exactly like the primordial charge
        // above defines the initial Population total); all subsequent paired `transfer_arm` moves
        // preserve it ⇒ conservation-correct BY CONSTRUCTION, NO paired debit (there is no source to
        // debit at genesis). At the **neutral default `0.0`** the whole block is GUARDED OFF
        // (`res_charge > 0.0`) so NO arm is touched ⇒ the reservoirs stay genesis-zero ⇒ a neutral
        // `from_header` world is byte-identical to a neutral `with_dims` world (D-075 OD-7).
        let res_charge = header.constants.emergence.genesis_resource_charge;
        if res_charge > 0.0 {
            let endowment = Stock::genesis(res_charge);
            // M76-CIV (D-111 revision): endow the ORGANIC / non-greenhouse arms the Technology gate reads
            // DIRECTLY, and do NOT endow the climate-coupled atmosphere arms (atm-CO2 / volatile-atmosphere)
            // — endowing those drove a runaway greenhouse that crashed habitability + life (LifeOnset 1.0->
            // 0.25, lifespan ~140->1 at charge 100). Carbon BIOMASS is organic carbon (NOT a greenhouse
            // gas); it respires to atm-CO2 only SLOWLY (RESPIRATION_FRACTION/step), so a modest biomass
            // endowment gives the Technology resource gate (reads CARBON_ARM_BIOMASS, technology.rs:1059) a
            // source for the civ's EARLY life (tool_count is the PEAK over the trajectory, so even transient
            // biomass realizes tools) with minimal climate perturbation. Redox reduced-gas + Phosphorus
            // nutrient are likewise non-greenhouse arms the gate reads. Conservation: genesis defines each
            // reservoir's total at `res_charge`; no paired debit (initial condition, like the primordial charge).
            world.carbon_arms[CARBON_ARM_BIOMASS] = endowment;
            // Redox reduced-gas (REDOX_INVARIANT, REDUCED_GAS): the gate reads this arm directly.
            world.redox_arms[REDOX_ARM_REDUCED_GAS] = endowment;
            // Phosphorus nutrient — the gate reads the AVAILABLE nutrient cell (cell 0, technology.rs:1050).
            if let Some(cell0) = world.nutrient.first_mut() {
                *cell0 = endowment;
            }
            // M7.6 (DEPTH-INTERIOR): endow the MANTLE-silicate budget so felsic differentiation has
            // mass to redistribute into the continental crust over deep time. Genesis DEFINES the
            // conserved Silicate total at `res_charge` (the whole budget starts in the mantle; the
            // continental-crust stock starts at 0). A t=0 CONSTRUCTOR (D-010), NOT a transfer — no
            // paired debit (there is no source to debit at genesis; conservation-correct BY
            // CONSTRUCTION, exactly like the carbon/redox/nutrient endowments above). All subsequent
            // paired differentiation `transfer_arm` moves preserve this total (NF-2). At the neutral
            // default `0.0` this block is GUARDED OFF, so the Silicate arms stay genesis-zero ⇒
            // `from_header == with_dims` (OD-7). The crust stock stays 0 here (it grows only via the
            // rate-gated felsic flux), so `continental_area` is unaffected at genesis.
            world.silicate_arms[SILICATE_ARM_MANTLE_BUDGET] = endowment;
            // HYDROSPHERE: source a real liquid-water budget (no longer the pinned-zero atmospheric-water
            // arm) so the world HAS water — the map renders oceans/coastlines from it. NON-conserved
            // scalar, decoupled from every conserved arm and from the greenhouse (so no conservation
            // perturbation, no runaway); it does NOT gate life. At the neutral lever it stays 0 ⇒
            // `from_header == with_dims` (OD-7).
            world.hydrosphere = res_charge;
            // DEEP VOLATILES (mantle reservoir): endow the MANTLE deep-volatile arm so the interior holds a
            // primordial volatile budget that OUTGASSES to the surface over deep time (Geology-surface
            // accrues a mantle→surface share each firing; Geology-deep commits it — a paired, conserving
            // flux). The grown SURFACE arm then augments Climate's effective surface water (the world gets
            // wetter as it degasses). A t=0 CONSTRUCTOR (D-010) DEFINING the conserved deep-Volatile total
            // (the whole budget starts in the mantle; the surface arm starts 0) — no paired debit, exactly
            // like the carbon/silicate endowments above. At the neutral lever this block is GUARDED OFF ⇒
            // the arms stay genesis-zero ⇒ `from_header == with_dims` (OD-7).
            world.deep_volatile_arms[DEEP_VOLATILE_ARM_MANTLE] = endowment;
            // NITROGEN (mantle reservoir): endow the MANTLE nitrogen arm so the world carries a real
            // nitrogen budget that outgasses to the crust/atmosphere over deep time (a paired mantle→crust
            // flux), feeding the atmospheric bulk Climate reads and a life nutrient. A t=0 CONSTRUCTOR
            // (D-010) defining the conserved Nitrogen total in the mantle; the crust arm starts 0. Guarded
            // off at the neutral lever ⇒ genesis-zero ⇒ `from_header == with_dims` (OD-7).
            world.nitrogen_arms[NITROGEN_ARM_MANTLE] = endowment;
        }
        // M7.6+ (DEPTH-ROTATION — per-world spin endowment): worlds spawned with ZERO angular momentum,
        // so EVERY world read as despun and (with the tide-lock cold-trap enabled) tide-locked, and the
        // planet-card rotation scalars (obliquity / day-length / orbital period / moons) were stuck at
        // their Earth-default baselines for every world. Endow the genesis spin-Energy + angular-momentum
        // arms with a PER-WORLD value (a pure bit-mix of the seed — deterministic, NF-1, NO RNG draw), so
        // worlds carry a realistic spread of rotation: most spin fast enough to NOT despin (varied
        // temperate / snowball / runaway climates), and only a despun tail tide-locks. A t=0 genesis
        // INITIAL CONDITION (D-010): the conserved AngularMomentum / Energy totals are DEFINED here, no
        // paired debit — exactly like the geochemical endowment above; all subsequent paired tidal
        // `transfer_arm` moves preserve them (NF-2). GATED behind the tide-lock-cold-trap lever
        // (`tide_lock_strength > 0.0`, i.e. the rich-physics profile that enables tide-locking at all): at
        // the neutral lever the arms stay genesis-zero ⇒ a neutral `from_header` world is byte-identical
        // to a neutral `with_dims` world (OD-7).
        if header.constants.emergence.tide_lock_strength > 0.0 {
            let s = header.seed;
            let u_spin = unit_from_seed(s, ROTATION_SALT_SPIN);
            let u_orbital = unit_from_seed(s, ROTATION_SALT_ORBITAL);
            let u_companion = unit_from_seed(s, ROTATION_SALT_COMPANION);
            // Spin energy straddles climate's despin threshold (`TIDE_LOCK_SPIN_THRESHOLD = 0.25`): a world
            // whose `u_spin` puts it below the threshold tide-locks; the rest rotate freely. The orbital +
            // companion arms drive the planet-card obliquity / orbital-period / moon-count projections.
            world.energy_arms[ENERGY_ARM_SPIN] = Stock::genesis(ROTATION_SPIN_ENERGY_SPAN * u_spin);
            world.angular_momentum_arms[ANGMOM_ARM_SPIN] =
                Stock::genesis(ROTATION_SPIN_AM_SPAN * u_spin);
            world.angular_momentum_arms[ANGMOM_ARM_ORBITAL] =
                Stock::genesis(ROTATION_ORBITAL_AM_MIN + ROTATION_ORBITAL_AM_SPAN * u_orbital);
            world.angular_momentum_arms[ANGMOM_ARM_COMPANION] =
                Stock::genesis(ROTATION_COMPANION_AM_SPAN * u_companion);
        }
        // R1 (M7E-ABIOGENESIS): mirror the abiogenesis levers from the constants table into the
        // committed WorldState so the Life engine (which carries no `&ConstantsTable` — frozen
        // `advance` signature, §G) can read them. The hazard ACCUMULATOR stays genesis-zero (no life at
        // t=0); only the lever mirror is set here. A pure t=0 read, deterministic (NF-1). At the
        // neutral lever (`abiogenesis_rate == 0.0`) the hazard is inert, so a neutral `from_header`
        // world is byte-identical to a neutral `with_dims` world (D-075 OD-7 — see the genesis tests).
        let emergence = &header.constants.emergence;
        world.abiogenesis_rate = emergence.abiogenesis_rate;
        world.abiogenesis_drain = emergence.abiogenesis_drain;
        world.abiogenesis_band_center = emergence.abiogenesis_band_center;
        world.abiogenesis_band_halfwidth = emergence.abiogenesis_band_halfwidth;
        // R2/R3 (M7E-COMPLEXITY): mirror the complexity + focal-lineage levers from the constants table
        // into the committed WorldState (the Life engine carries no `&ConstantsTable`, §G). The three
        // accumulators (`complexity` / `complexity_surplus` / `complexity_hazard`) + the `focal_lineage`
        // marker stay genesis-zero/false (no complex biosphere at t=0); only the lever mirror is set
        // here. At the neutral levers (`complexity_rate == 0` AND `focal_split_rate == 0`) a neutral
        // `from_header` world is byte-identical to a neutral `with_dims` world (D-075 OD-7).
        world.complexity_rate = emergence.complexity_rate;
        world.complexity_drain = emergence.complexity_drain;
        world.oxidant_gate_level = emergence.oxidant_gate_level;
        world.focal_split_rate = emergence.focal_split_rate;
        world.isolation_criterion = emergence.isolation_criterion;
        // R4 (M7E-MIND): mirror the three per-type mind-emergence rate levers from the constants table
        // into the committed WorldState (the Senses/Minds engine carries no `&ConstantsTable`, §G). The
        // three accumulators (`mind_hazard_{solitary,hive,diffuse}`) stay genesis-zero (no cognition at
        // t=0); only the lever mirrors are set here. At the neutral levers (`mind_rate_* == 0`) a neutral
        // `from_header` world is byte-identical to a neutral `with_dims` world (D-075 OD-7).
        world.mind_rate_solitary = emergence.mind_rate_solitary;
        world.mind_rate_hive = emergence.mind_rate_hive;
        world.mind_rate_diffuse = emergence.mind_rate_diffuse;
        // R5 (M7E-CIV-EMERGENCE): mirror the three civilization-emergence levers from the constants
        // table into the committed WorldState (the Civilizations engine carries no `&ConstantsTable`,
        // §G). The per-cell `civ_emergence_hazard` accumulator stays genesis-zero (no civilizations at
        // t=0; `n_civ == 0`); only the lever mirrors are set here. At the neutral lever
        // (`civ_emergence_rate == 0`) a neutral `from_header` world is byte-identical to a neutral
        // `with_dims` world (D-075 OD-7).
        world.civ_emergence_rate = emergence.civ_emergence_rate;
        world.civ_surplus_accumulator_drain = emergence.civ_surplus_accumulator_drain;
        world.civ_density_secondary_threshold = emergence.civ_density_secondary_threshold;
        // M7-CIV-SURPLUS-GPP (D-094 GAP A): mirror the GPP-scale maintenance floor + surplus scale the
        // re-wired civ-emergence surplus proxy keys on (the engine reads `prev.gpp[cell]` against these).
        // These are THRESHOLD/SCALE shapers (NOT the OD-7 inert anchor — that is `civ_emergence_rate ==
        // 0`, which suppresses the whole hazard regardless), so a neutral `from_header` world keeps them
        // at the same calibrated values `with_dims` carries (`from_header == with_dims` at the neutral
        // rate still holds — the floor/scale are read only inside the rate>0 hazard).
        world.civ_emergence_maintenance_floor = emergence.civ_emergence_maintenance_floor;
        world.civ_emergence_surplus_scale = emergence.civ_emergence_surplus_scale;
        // M75-CIV-PERSISTENCE (D-101 — A2): mirror the civ-COLLAPSE resource GPP-scale lever from the
        // constants table into the committed WorldState (the Civilizations engine carries no
        // `&ConstantsTable`, §G). At the neutral lever (`civ_collapse_resource_gpp_scale == 0`) the gpp
        // term vanishes ⇒ `home_resource` returns the `nutrient()` value verbatim ⇒ a neutral
        // `from_header` world is byte-identical to a neutral `with_dims` world (D-075 OD-7).
        world.civ_collapse_resource_gpp_scale = emergence.civ_collapse_resource_gpp_scale;
        // M75-TECH-PREREQ (D-101 — the 3rd GAP-A leg): mirror the Technology RESOURCE-realization floor
        // lever from the constants table into the committed WorldState (the Technology engine carries no
        // `&ConstantsTable`, §G). At the neutral lever (`tech_resource_floor == 1.0`) the floor reproduces
        // the historical hardcoded `RESOURCE_FLOOR` ⇒ a neutral `from_header` world is byte-identical to a
        // neutral `with_dims` world (D-075 OD-7).
        world.tech_resource_floor = emergence.tech_resource_floor;
        // TECH-CLIMATE: mirror the Technology anthropogenic-emission scale lever into the committed
        // WorldState (the Technology engine carries no `&ConstantsTable`, §G). At the neutral lever
        // (`tech_emission_scale == 0.0`) the Carbon-emission multiplier is EXACTLY 1.0 ⇒ a neutral
        // `from_header` world is byte-identical to a neutral `with_dims` world (D-075 OD-7).
        world.tech_emission_scale = emergence.tech_emission_scale;
        // TECH-WAR: mirror the Technology war-strength gain lever into the committed WorldState (the
        // Civilizations engine carries no `&ConstantsTable`, §G). At the neutral lever
        // (`tech_war_strength == 0.0`) the conquest step is EXACTLY 1 ⇒ a neutral `from_header` world is
        // byte-identical to a neutral `with_dims` world (D-075 OD-7).
        world.tech_war_strength = emergence.tech_war_strength;
        // TECH-EXPAND: mirror the Technology expansion-lift lever into the committed WorldState. At the
        // neutral lever (`tech_expansion_lift == 0.0`) the influence-seed step is EXACTLY 1 and the trade
        // multiplier is EXACTLY 1.0 ⇒ a neutral `from_header` world is byte-identical to a neutral
        // `with_dims` world (D-075 OD-7).
        world.tech_expansion_lift = emergence.tech_expansion_lift;
        // M75-STOCHASTIC-SEAMS (D-101 — the OPTIONAL richness lever): mirror the civ stochastic-seam
        // strength lever from the constants table into the committed WorldState (the Civilizations engine
        // carries no `&ConstantsTable`, §G). At the neutral lever (`civ_stochastic_seam_strength == 0`) the
        // engine issues NO seam draw ⇒ the trade-vs-war + collapse decisions stay the deterministic cutoff
        // AND the `DrawAddr` stream is unchanged ⇒ a neutral `from_header` world is byte-identical to a
        // neutral `with_dims` world (D-075 OD-7).
        world.civ_stochastic_seam_strength = emergence.civ_stochastic_seam_strength;
        // V1 civ-detail port (D-136): mirror the civ-detail levers (the Civilizations/Life engines
        // carry no `&ConstantsTable`, §G). At the neutral levers this equals the `with_dims` default.
        world.civ_levers = CivDetailLevers::from_emergence(emergence);
        // M7E-PERSISTENCE (D-082): mirror the persistence-damping lever from the constants table into
        // the committed WorldState (the Life engine carries no `&ConstantsTable`, §G). At the neutral
        // lever (`persistence_damping == 0`) the Life engine's `disease_term *= (1 - 0)` is `* 1.0` ⇒ a
        // neutral `from_header` world is byte-identical to a neutral `with_dims` world (D-075 OD-7).
        world.persistence_damping = emergence.persistence_damping;
        // M7E-SENESCENCE-LEVER (D-083 Fix A): mirror the senescence-persistence lever (the SECOND
        // mortality-term twin of persistence_damping) from the constants table into the committed
        // WorldState (the Life engine carries no `&ConstantsTable`, §G). At the neutral lever
        // (`senescence_persistence == 0`) the Life engine's `senescence *= (1 - 0)` is `* 1.0` ⇒ a
        // neutral `from_header` world is byte-identical to a neutral `with_dims` world (D-075 OD-7).
        world.senescence_persistence = emergence.senescence_persistence;
        // M7E-SEED-RECYCLE (D-085): mirror the seed-recycle-fraction lever (the RECRUITMENT-side
        // inverse — it replenishes the SEED reservoir, not damps a mortality term) from the constants
        // table into the committed WorldState (the Life engine carries no `&ConstantsTable`, §G). At the
        // neutral lever (`seed_recycle_fraction == 0`) the Life engine's recycle amount is 0 and the
        // paired DEATH->SEED move no-ops on `amount <= 0` ⇒ a neutral `from_header` world is
        // byte-identical to a neutral `with_dims` world (D-075 OD-7).
        world.seed_recycle_fraction = emergence.seed_recycle_fraction;
        // M7E-DETRITAL-LEAK (D-087): mirror the detritus-decomposition-fraction lever (the
        // standing-DEATH-STOCK twin of seed_recycle — it remineralizes the sequestered cumulative DEATH
        // stock, the bulk the per-firing recycle never touches) from the constants table into the
        // committed WorldState (the Life engine carries no `&ConstantsTable`, §G). At the neutral lever
        // (`detritus_decomposition_fraction == 0`) the Life engine's leak amount is 0 and the paired
        // DEATH->SEED move no-ops on `amount <= 0` ⇒ a neutral `from_header` world is byte-identical to a
        // neutral `with_dims` world (D-075 OD-7).
        world.detritus_decomposition_fraction = emergence.detritus_decomposition_fraction;
        // M7-WORLD-LUMINOSITY-SPREAD (D-096): mirror the per-world luminosity-spread lever from the
        // constants table into the committed WorldState (the STAR engine carries no `&ConstantsTable`,
        // §G — exactly like the Life-engine emergence-lever mirrors above). At the neutral lever
        // (`luminosity_spread == 0.0`) the Star engine issues NO `STAR_WORLD_LUMINOSITY` draw and uses
        // `world_lum == 1.0` ⇒ a neutral `from_header` world is byte-identical to a neutral `with_dims`
        // world (D-075 OD-7). The provisional default is ALREADY 0.0, so the FULLY-neutral header needs no
        // extra zeroing for this lever (unlike the production-valued emergence rates).
        world.luminosity_spread = emergence.luminosity_spread;
        // CHEMOSYNTHESIS: mirror the geothermal chemosynthesis strength lever from the constants table into
        // the committed WorldState (the Life engine carries no `&ConstantsTable`, §G — exactly like the
        // `luminosity_spread` mirror above). A plain mirror, NO draw (the chemo route reads committed
        // `heat_flux`, NF-1). At the neutral lever (`chemosynthesis_strength == 0.0`) the chemo GPP term is 0
        // ⇒ a neutral `from_header` world is byte-identical to a neutral `with_dims` world (OD-7). The
        // provisional default is ALREADY 0.0, so the fully-neutral header needs no extra zeroing.
        world.chemosynthesis_strength = emergence.chemosynthesis_strength;
        // M7-WORLD-SOLVENT: SEED the per-world solvent IDENTITY. The Climate engine's canonical draw lives
        // in `ages_engines::climate::world_solvent_index`, but the world crate cannot depend on engines, so
        // the tiny TICK-INVARIANT cell-0 `DrawAddr` + `draw_unit` + floor-index computation is replicated
        // here VERBATIM (same engine_id 3 / purpose CLIMATE_WORLD_SOLVENT / N_SOLVENTS 8), so the committed
        // `solvent_id` matches the kernel's canonical draw byte-for-byte. At the neutral lever
        // (`solvent_menu_spread == 0.0`) NO draw is issued and `solvent_id` stays `None` (from `with_dims`)
        // ⇒ the solvent stays temperature-derived ⇒ a neutral `from_header` world is byte-identical to a
        // neutral `with_dims` world (OD-7). The provisional default is ALREADY 0.0, so the fully-neutral
        // header needs no extra handling.
        if emergence.solvent_menu_spread > 0.0 {
            // Engine 3 = Climate; purpose 3 = CLIMATE_WORLD_SOLVENT; 8 = SOLVENTS table length. These MUST
            // track `ages_engines::climate` (CLIMATE_ENGINE_ID / CLIMATE_WORLD_SOLVENT / N_SOLVENTS) — a
            // divergence would seed a solvent identity the kernel disagrees with.
            const CLIMATE_ENGINE_ID: u8 = 3;
            const CLIMATE_WORLD_SOLVENT: u16 = 3;
            const N_SOLVENTS: usize = 8;
            let addr = ages_numerics::DrawAddr {
                seed: header.seed,
                draw_schema_version: header.constants.draw_schema_version,
                macro_tick: 0,
                sub_step_coord: 0,
                engine_id: CLIMATE_ENGINE_ID,
                cell_index: 0,
                civ_index: 0,
                purpose_tag: CLIMATE_WORLD_SOLVENT,
            };
            #[allow(
                clippy::cast_precision_loss,
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss
            )]
            let idx = (ages_numerics::draw_unit(addr) * N_SOLVENTS as f64) as usize;
            // idx.min(N_SOLVENTS-1) <= 7 always fits u8; try_from keeps it cast-lint clean.
            world.solvent_id = Some(u8::try_from(idx.min(N_SOLVENTS - 1)).unwrap_or(0));
        }
        // M7-CLIMATE-BISTABILITY (D-097): mirror the bistable climate-feedback gain from the constants
        // table into the committed WorldState (the CLIMATE engine carries no `&ConstantsTable`, §G —
        // exactly like the Star `luminosity_spread` mirror above). At the neutral lever
        // (`climate_feedback_gain == 0.0`) the ice-albedo + runaway feedbacks contribute EXACTLY 0 forcing
        // and consume NO new draw ⇒ a neutral `from_header` world is byte-identical to a neutral
        // `with_dims` world (D-075 OD-7). The provisional default is ALREADY 0.0, so the fully-neutral
        // header needs no extra zeroing for this lever.
        world.climate_feedback_gain = emergence.climate_feedback_gain;
        // M7.6 (DEPTH-STAR-MILANKOVITCH, D-113 — the orbital pacemaker): mirror the Milankovitch orbital-
        // forcing amplitude lever from the constants table into the committed WorldState (the STAR engine
        // carries no `&ConstantsTable`, §G — exactly like the `luminosity_spread` mirror above). At the
        // neutral lever (`milankovitch_amplitude == 0.0`) the oscillator's forcing is multiplied by 0 and
        // contributes EXACTLY 0 to insolation ⇒ a neutral `from_header` world is byte-identical to a neutral
        // `with_dims` world (D-075 OD-7). The provisional default is ALREADY 0.0, so the fully-neutral
        // header needs no extra zeroing for this lever. The oscillator phase descriptors themselves
        // genesis-init to 0.0 (from `with_dims`) regardless of the amplitude — only their CONTRIBUTION to
        // insolation is gated — so they need no lever-dependent initialization here.
        world.milankovitch_amplitude = emergence.milankovitch_amplitude;
        // M7.6 (DEPTH-CLIMATE, D-113 — the tide-lock cold-trap): mirror the tide-lock cold-trap strength
        // lever from the constants table into the committed WorldState (the CLIMATE engine carries no
        // `&ConstantsTable`, §G — exactly like the `climate_feedback_gain` mirror above). At the neutral
        // lever (`tide_lock_strength == 0.0`) the Climate engine's cold-trap gradient is multiplied by 0
        // and contributes EXACTLY 0 to per-cell temperature, consuming NO new draw ⇒ a neutral
        // `from_header` world is byte-identical to a neutral `with_dims` world (D-075 OD-7). The
        // provisional default is ALREADY 0.0, so the fully-neutral header needs no extra zeroing for this
        // lever. The ice-load accumulator itself genesis-inits to 0.0 (from `with_dims`) regardless of the
        // lever — an empty integral at t=0 — so it needs no lever-dependent initialization here.
        world.tide_lock_strength = emergence.tide_lock_strength;
        // (#45) Mirror the L/d² orbital-insolation strength lever into the committed WorldState (the STAR
        // engine carries no `&ConstantsTable`, §G — exactly like the `luminosity_spread` mirror above). At
        // the neutral lever (`orbital_insolation_strength == 0.0`) the inverse-square factor is EXACTLY 1.0
        // and the Star engine reads NO new committed quantity into insolation, consuming NO draw ⇒ a
        // neutral `from_header` world is byte-identical (D-075 OD-7). The provisional default is ALREADY
        // 0.0, so the fully-neutral header needs no extra zeroing for this lever.
        world.orbital_insolation_strength = emergence.orbital_insolation_strength;
        // M7.6 (DEPTH-INTERIOR — felsic differentiation): mirror the felsic-differentiation rate lever
        // from the constants table into the committed WorldState (the INTERIOR engine carries no
        // `&ConstantsTable`, §G — exactly like the `tide_lock_strength` mirror above). At the neutral
        // lever (`differentiation_rate == 0.0`) the Interior engine's felsic amount is 0 ⇒ the paired
        // mantle→crust `transfer_arm` no-ops ⇒ NO silicate moves, the crust stays genesis-zero, and
        // `continental_area` is unchanged, consuming NO new draw ⇒ a neutral `from_header` world is
        // byte-identical to a neutral `with_dims` world (D-075 OD-7). The Silicate arms themselves are
        // genesis-seeded above (the mantle budget under the `res_charge` endowment, the crust at 0);
        // only their MOVEMENT is gated, so they need no lever-dependent initialization here.
        world.differentiation_rate = emergence.differentiation_rate;
        // M7.6 (D-114 — tech-tree DEPTH): mirror the two science depth levers from the constants table
        // into the committed WorldState. The SCIENCE engine's frozen `advance` reconstructs
        // `ConstantsTable::provisional()` for its profile-invariant caps, so a profile-VARYING lever can
        // NOT be read from there — it MUST come through this committed mirror (the engine reads
        // `prev.phase_primary_window_hi` / `prev.deep_chain_publish`). At the neutral provisional values
        // (8.0 / 0.0) a `from_header` world is byte-identical to a neutral `with_dims` world (OD-7):
        // window hi 8.0 = the historical `VISION_WINDOW` hi (every phase-lock verdict bit-identical) and
        // deep-publish 0.0 = the pre-D-114 depth-0-only publish rule (no extra channel published).
        world.phase_primary_window_hi = emergence.phase_primary_window_hi;
        world.deep_chain_publish = emergence.deep_chain_publish;
        world
    }

    /// The DERIVED open-catastrophe axis (D-092 — the SINGLE source of truth, replacing the former
    /// stored `catastrophe_open: bool`). A catastrophe is a "stiff tipping crossing IN PROGRESS"
    /// (classify.rs); deriving it from the CURRENT committed state each step (rather than storing a
    /// set-once flag) makes it EPISODIC — it auto-CLEARS the step the world recovers, instead of
    /// latching open forever (the D-091 stuck-flag bug / REVIEW ITEM 2). The world is currently
    /// catastrophic iff it is in an extreme CLIMATE mode (Runaway/Snowball), an Episodic TECTONIC
    /// regime, OR within the brief geology-impact TTL window. NF-1: a pure read of committed state —
    /// no RNG draw. OD-7: genesis (Temperate + Stagnant + ttl 0) ⇒ `false` (quiescent-preserving).
    #[must_use]
    pub fn catastrophe_open(&self) -> bool {
        matches!(
            self.climate_mode,
            ClimateMode::Runaway | ClimateMode::Snowball
        ) || self.tectonic_mode == TectonicMode::Episodic
            || self.catastrophe_impact_ttl > 0
    }

    /// Construct with explicit dimensions (used by `from_header` and by tests). Per-cell arrays are
    /// length `n_cells`; the knowledge arena is length `n_cells * n_civ` (0 when `n_civ == 0`).
    #[must_use]
    // A flat SoA constructor that enumerates EVERY per-cell field + lever mirror in one literal — the
    // line count tracks the field set (the M7 emergence-lever appends grow it by design). The §D-
    // sanctioned fix for a legitimately-large single-construction literal is a scoped allow (L96), NOT a
    // split that would scatter the genesis-default narrative across helpers.
    #[allow(clippy::too_many_lines)]
    pub fn with_dims(n_cells: usize, n_civ: usize) -> Self {
        let zero = seed_zero_stock();
        let lineage_proto = LineageSlot {
            traits: TraitVec::zeroed(),
            trophic: 0,
            // Life-owned NON-conserved demographic oscillator state (Wave 3), genesis-defaulted to
            // 0.0 so the accepted byte-identity tests stay unchanged; the Life engine writes them.
            pathogen: 0.0,
            maturation_backlog: 0.0,
        };
        let knowledge_len = n_cells.saturating_mul(n_civ);
        Self {
            n_cells,
            n_civ,
            // D-016 GENESIS defaults: quiescent / no catastrophe / baseline modes — chosen so the
            // accepted P0 classify/schedule tests stay BYTE-IDENTICAL (activity 0.0 + no catastrophe
            // is exactly what P0's `committed_aggregates` hardcoded; the modes are render-only and do
            // not feed `classify`). No P0 engine populates these (Waves 1-3 do).
            activity: 0.0,
            catastrophe_impact_ttl: 0,
            tectonic_mode: TectonicMode::Stagnant,
            climate_mode: ClimateMode::Temperate,
            world_era: WorldEra::Lifeless,
            // D-016 / Interior (Wave 1): the dynamo is OFF at genesis (a cold-start interior). The
            // Interior engine writes it; this baseline keeps accepted byte-identity tests unchanged.
            dynamo_state: DynamoState::Off,
            insolation: vec![0.0; n_cells],
            spectrum_xuv: vec![0.0; n_cells],
            orbital_phase: vec![0.0; n_cells],
            surface_temp: vec![0.0; n_cells],
            // Climate-owned NON-conserved SoA fields (Wave 2), genesis-defaulted to 0.0 so the
            // accepted byte-identity tests stay unchanged; the Climate engine writes them.
            albedo: vec![0.0; n_cells],
            pressure: vec![0.0; n_cells],
            sea_level: vec![0.0; n_cells],
            // Hydrosphere: a dry world at genesis (byte-identity neutral); `from_header` gives the
            // resource-charged profiles a real water budget.
            hydrosphere: 0.0,
            radiation_dose: vec![0.0; n_cells],
            // Climate-owned glacio-isostatic ice-load accumulator (M7.6 DEPTH-CLIMATE, D-113),
            // genesis-defaulted to 0.0 (an empty integral — no ice load at t=0) so the `sea_level`
            // glacio-isostatic offset is EXACTLY 0 ⇒ `sea_level` stays byte-identical to pre-D-113
            // (OD-7). NON-conserved diagnostic accumulator; the Climate engine advances it (Wave 2).
            ice_load: vec![0.0; n_cells],
            heat_flux: vec![0.0; n_cells],
            // Interior-owned per-cell dynamo field (M7.6 DEPTH-INTERIOR), genesis-defaulted to 0.0 (a
            // cold-start interior has no convecting dynamo => zero local field) so the accepted
            // byte-identity tests stay unchanged; the Interior engine writes it (Wave 1).
            dynamo_field: vec![0.0; n_cells],
            // Geology-deep-owned NON-conserved diagnostic SoA fields (Wave 2), genesis-defaulted to
            // 0.0 so the accepted byte-identity tests stay unchanged; the Geology-deep engine writes
            // them from the committed Carbon/Nitrogen/deep-Volatile mantle arms.
            deep_volatile_inventory: vec![0.0; n_cells],
            mineral_inventory: vec![0.0; n_cells],
            // Geology-surface-owned NON-conserved diagnostic SoA fields (Wave 2), genesis-defaulted to
            // 0.0 so the accepted byte-identity tests stay unchanged; the Geology-surface engine writes
            // them from the committed surface_temp / climate_mode / area + the committed surface arms.
            exposed_silicate_area: vec![0.0; n_cells],
            continental_area: vec![0.0; n_cells],
            orography: vec![0.0; n_cells],
            sediment: vec![0.0; n_cells],
            mineral_stocks: vec![0.0; n_cells],
            // Life-owned NON-conserved driver/diagnostic SoA fields (Wave 3), genesis-defaulted to
            // 0.0 so the accepted byte-identity tests stay unchanged; the Life engine writes them
            // from the committed surface_temp / radiation_dose / Phosphorus + the cohort oscillator.
            gpp: vec![0.0; n_cells],
            mortality: vec![0.0; n_cells],
            // M7E-ABIOGENESIS (R1): the leaky hazard accumulator starts EMPTY (no accumulated hazard
            // at t=0), and the lever mirror is NEUTRAL (rate 0 ⇒ the hazard is INERT in every
            // `with_dims` test world ⇒ byte-identical pre-M7 Life — D-075 OD-7). `from_header`
            // overwrites the lever mirror from the constants table for the production path.
            abiogenesis_hazard: vec![0.0; n_cells],
            abiogenesis_rate: 0.0,
            abiogenesis_drain: 0.0,
            abiogenesis_band_center: 0.0,
            abiogenesis_band_halfwidth: 0.0,
            // M7E-COMPLEXITY (R2/R3): the complexity order parameter, the sustained-surplus + complexity
            // hazard accumulators, and the focal-lineage marker all start EMPTY (no complex biosphere at
            // t=0), and the lever mirrors are NEUTRAL (complexity_rate == 0 AND focal_split_rate == 0 ⇒
            // every source is 0 ⇒ all accumulators stay 0 ⇒ no transition / no split ⇒ byte-identical
            // pre-M7 Life in every `with_dims` world — D-075 OD-7). `from_header` overwrites the lever
            // mirrors from the constants table for the production path.
            complexity: vec![0.0; n_cells],
            complexity_surplus: vec![0.0; n_cells],
            complexity_hazard: vec![0.0; n_cells],
            focal_lineage: vec![false; n_cells],
            // M7E-COMPLEXITY (R3): the focal-split hazard accumulator starts EMPTY (no complex daughter
            // lineage at t=0). Genesis-zero in BOTH `with_dims` and `from_header` (no lever mirror —
            // the focal hazard reuses the `focal_split_rate` source + `complexity_drain` drain that are
            // already mirrored), so a neutral world stays byte-identical and `from_header == with_dims`.
            focal_hazard: vec![0.0; n_cells],
            complexity_rate: 0.0,
            complexity_drain: 0.0,
            oxidant_gate_level: 0.0,
            focal_split_rate: 0.0,
            isolation_criterion: 0.0,
            // M7/R4 (M7E-MIND): the three per-type mind-emergence hazard accumulators start EMPTY (no
            // cognition at t=0) and the three rate-lever mirrors default to the NEUTRAL `0.0` — SYMMETRIC
            // with the R2/R3 complexity block above. `from_header` overwrites the lever mirrors from the
            // constants table for the production path; the accumulators stay genesis-zero in BOTH paths.
            // At the neutral levers (`mind_rate_* == 0`) every source is 0 ⇒ all three accumulators stay
            // 0 ⇒ no None->X transition fires via the new route, so a `with_dims` world is byte-identical
            // to pre-M7E-MIND (D-075 OD-7) and `from_header == with_dims` at the neutral point.
            mind_hazard_solitary: vec![0.0; n_cells],
            mind_hazard_hive: vec![0.0; n_cells],
            mind_hazard_diffuse: vec![0.0; n_cells],
            mind_rate_solitary: 0.0,
            mind_rate_hive: 0.0,
            mind_rate_diffuse: 0.0,
            // R5 (M7E-CIV-EMERGENCE): the per-cell civ-emergence soft-hazard accumulator stays
            // genesis-zero (no civilization at t=0) and the three rate/drain/density-threshold lever
            // mirrors default to the NEUTRAL `0.0` — SYMMETRIC with the R2/R3 complexity + R4 mind
            // blocks above. `from_header` overwrites the lever mirrors from the constants table for the
            // production path; the accumulator stays genesis-zero in BOTH paths. At the neutral lever
            // (`civ_emergence_rate == 0`) the source is 0 ⇒ the accumulator stays 0 ⇒ no civ emerges via
            // the new route, so a `with_dims` world is byte-identical to pre-M7E-CIV-EMERGENCE (D-075
            // OD-7) and `from_header == with_dims` at the neutral point.
            civ_emergence_hazard: vec![0.0; n_cells],
            civ_emergence_rate: 0.0,
            civ_surplus_accumulator_drain: 0.0,
            civ_density_secondary_threshold: 0.0,
            // M7-CIV-SURPLUS-GPP (D-094 GAP A): the GPP-scale maintenance floor + surplus scale the
            // re-wired civ-emergence surplus proxy keys on — calibrated (0.19/0.05) NOT 0 (a THRESHOLD +
            // SCALE whose neutral IS the value; OD-7 is anchored by `civ_emergence_rate == 0`, D-094).
            civ_emergence_maintenance_floor: 0.19,
            civ_emergence_surplus_scale: 0.05,
            // M75-CIV-PERSISTENCE (D-101 — A2): the civ-COLLAPSE resource GPP-scale mirror defaults to the
            // NEUTRAL `0.0` — THIS is the OD-7 byte-identity ANCHOR. At 0.0 the gpp term vanishes ⇒ the
            // engine's `home_resource` returns the `nutrient()` value verbatim, so every `with_dims`
            // world's collapse trajectory is BYTE-IDENTICAL to pre-M75-CIV-PERSISTENCE. `from_header`
            // overwrites it from the constants table for production; at the neutral lever
            // `from_header == with_dims`. NON-conserved scalar, no new draw.
            civ_collapse_resource_gpp_scale: 0.0,
            // M75-TECH-PREREQ (D-101 — the 3rd GAP-A leg): the Technology RESOURCE-realization floor
            // mirror defaults to the NEUTRAL `1.0` — THIS is the OD-7 byte-identity ANCHOR (the floor is a
            // THRESHOLD whose neutral IS the historical hardcoded `RESOURCE_FLOOR` value, NOT 0). At 1.0
            // the sparse `source_balance` arms (~0-0.1) never clear the floor, so every `with_dims`
            // world's tool-realization trajectory is BYTE-IDENTICAL to pre-M75-TECH-PREREQ (0 tools).
            // `from_header` overwrites it from the constants table for production; at the neutral lever
            // `from_header == with_dims`. NON-conserved scalar, no new draw.
            tech_resource_floor: 1.0,
            // TECH-CLIMATE: the anthropogenic-emission scale mirror defaults to the NEUTRAL `0.0` — THIS is
            // the OD-7 byte-identity ANCHOR (the multiplier `1 + 0·ramp` is EXACTLY 1.0, so the Carbon
            // emission is the historical fixed `BACK_ACTION_FRACTION · throughput`). `from_header`
            // overwrites it from the constants table; at the neutral lever `from_header == with_dims`.
            tech_emission_scale: 0.0,
            // TECH-WAR: the war-strength gain mirror defaults to the NEUTRAL `0.0` — at 0.0 the conquest
            // step is EXACTLY 1 (`1 + floor(0·Δ)`), so every war/conquest outcome is byte-identical to
            // pre-TECH-WAR. `from_header` overwrites it from the constants table; at the neutral lever
            // `from_header == with_dims`.
            tech_war_strength: 0.0,
            // TECH-EXPAND: the expansion-lift mirror defaults to the NEUTRAL `0.0` — at 0.0 the surplus
            // influence-seed step is EXACTLY 1 and the trade multiplier is EXACTLY 1.0, so territory + trade
            // are byte-identical to pre-TECH-EXPAND. `from_header` overwrites it; at neutral `from_header ==
            // with_dims`.
            tech_expansion_lift: 0.0,
            // M75-STOCHASTIC-SEAMS (D-101 — the OPTIONAL richness lever): the civ stochastic-seam strength
            // mirror defaults to the NEUTRAL `0.0` — THIS is the OD-7 byte-identity ANCHOR. At 0.0 the
            // Civilizations engine issues NO seam draw, so the trade-vs-war + collapse decisions stay the
            // deterministic cutoff AND the `DrawAddr` stream is unchanged ⇒ every `with_dims` world is
            // BYTE-IDENTICAL to pre-M75-STOCHASTIC-SEAMS. `from_header` overwrites it from the constants
            // table for production; at the neutral lever `from_header == with_dims`. NON-conserved scalar.
            civ_stochastic_seam_strength: 0.0,
            // M7E-PERSISTENCE (D-082): the persistence-damping mirror defaults to the NEUTRAL `0.0` —
            // THIS is the OD-7 byte-identity ANCHOR. At 0.0 the Life engine's `disease_term *= (1 - 0)`
            // is `* 1.0`, so every `with_dims` world's Life mortality is BYTE-IDENTICAL to
            // pre-M7E-PERSISTENCE. `from_header` overwrites it from the constants table for production;
            // at the neutral lever `from_header == with_dims`. NON-conserved scalar, no new draw.
            persistence_damping: 0.0,
            // M7E-SENESCENCE-LEVER (D-083 Fix A): the senescence-persistence mirror (the SECOND
            // mortality-term twin) defaults to the NEUTRAL `0.0` — THIS is the OD-7 byte-identity
            // ANCHOR. At 0.0 the Life engine's `senescence *= (1 - 0)` is `* 1.0`, so every `with_dims`
            // world's Life mortality is BYTE-IDENTICAL to pre-M7E-SENESCENCE-LEVER. `from_header`
            // overwrites it from the constants table for production; at the neutral lever
            // `from_header == with_dims`. NON-conserved scalar, no new draw.
            senescence_persistence: 0.0,
            // M7E-SEED-RECYCLE (D-085): the seed-recycle-fraction mirror (the RECRUITMENT-side lever)
            // defaults to the NEUTRAL `0.0` — THIS is the OD-7 byte-identity ANCHOR. At 0.0 the Life
            // engine's recycle amount is `0 · deaths = 0`, so the paired DEATH->SEED move no-ops on
            // `amount <= 0` and every `with_dims` world is BYTE-IDENTICAL to pre-M7E-SEED-RECYCLE.
            // `from_header` overwrites it from the constants table for production; at the neutral lever
            // `from_header == with_dims`. NON-conserved scalar, no new draw.
            seed_recycle_fraction: 0.0,
            // M7E-DETRITAL-LEAK (D-087): the detritus-decomposition-fraction mirror (the
            // standing-DEATH-STOCK twin) defaults to the NEUTRAL `0.0` — THIS is the OD-7 byte-identity
            // ANCHOR. At 0.0 the Life engine's leak amount is `0 · DEATH_stock = 0`, so the paired
            // DEATH->SEED move no-ops on `amount <= 0` and every `with_dims` world is BYTE-IDENTICAL to
            // pre-M7E-DETRITAL-LEAK. `from_header` overwrites it from the constants table for production;
            // at the neutral lever `from_header == with_dims`. NON-conserved scalar, no new draw.
            detritus_decomposition_fraction: 0.0,
            // M7-WORLD-LUMINOSITY-SPREAD (D-096): the per-world luminosity-spread mirror defaults to the
            // NEUTRAL `0.0` — THIS is the OD-7 byte-identity ANCHOR. At 0.0 the Star engine issues NO new
            // `STAR_WORLD_LUMINOSITY` draw and uses `world_lum == 1.0`, so `luminosity · 1.0` is
            // BIT-IDENTICAL to pre-D-096 and every `with_dims` world is byte-identical. `from_header`
            // overwrites it from the constants table for production; at the neutral lever (provisional
            // 0.0) `from_header == with_dims`. NON-conserved scalar.
            luminosity_spread: 0.0,
            // M7-CLIMATE-BISTABILITY (D-097): genesis-default 0.0 (the OD-7 byte-identity anchor) — at the
            // neutral gain the ice-albedo + runaway feedbacks contribute EXACTLY 0 forcing (the gain
            // multiplies them), so the climate computation is BIT-IDENTICAL to pre-D-097 + NO new draw is
            // consumed (a pure fn of the committed surface_temp). `from_header` overwrites it from the
            // constants table for production; at the neutral lever (provisional 0.0) `from_header ==
            // with_dims`. NON-conserved scalar.
            climate_feedback_gain: 0.0,
            // M7-CLIMATE-BISTABILITY (D-097 critic-fix): the per-world `world_lum` factor (Star-written),
            // genesis-default 1.0 = the neutral baseline (strictly between the cold/hot thresholds ⇒ the
            // bistable feedback is dormant ⇒ OD-7 byte-identity, even before the Star engine writes it).
            world_luminosity_factor: 1.0,
            // M7-WORLD-SOLVENT: genesis-default `None` — the OD-7 byte-identity anchor (temperature-derived
            // solvent, NO seeded-identity draw). `from_header` seeds `Some(index)` only when the lever is on.
            solvent_id: None,
            // CHEMOSYNTHESIS: the geothermal chemosynthesis strength mirror defaults to the NEUTRAL `0.0` —
            // THIS is the OD-7 byte-identity ANCHOR. At 0.0 the chemo GPP term is EXACTLY 0
            // (`0 · geothermal · nutrient`), so `productivity` is BIT-IDENTICAL to the photosynthesis-only
            // map and every `with_dims` world is byte-identical. `from_header` overwrites it from the
            // constants table for production; at the neutral lever (provisional 0.0) `from_header ==
            // with_dims`. NON-conserved scalar.
            chemosynthesis_strength: 0.0,
            // M7.6 (DEPTH-STAR-MILANKOVITCH, D-113 — the orbital pacemaker): the three Milankovitch
            // oscillator phases (Star-written each firing), genesis-default 0.0 = the neutral phase
            // baseline. NON-conserved orbital descriptors (like `orbital_phase`), so they do NOT
            // participate in any conservation invariant (NF-2). At the neutral `milankovitch_amplitude ==
            // 0.0` the Star engine still advances these (a pure deterministic side-state) but their forcing
            // is multiplied by the amplitude ⇒ contributes EXACTLY 0 to insolation ⇒ insolation is
            // BYTE-IDENTICAL to pre-D-113 (OD-7). `from_header` mirrors these same neutral 0.0 genesis
            // values (no lever-dependent initialization — the oscillator state itself is amplitude-agnostic;
            // only its CONTRIBUTION to insolation is gated).
            milankovitch_eccentricity: 0.0,
            milankovitch_obliquity: 0.0,
            milankovitch_precession: 0.0,
            // M7.6 (DEPTH-STAR-MILANKOVITCH, D-113): the orbital-forcing amplitude mirror defaults to the
            // NEUTRAL `0.0` — THIS is the OD-7 byte-identity ANCHOR. At 0.0 the Star engine's Milankovitch
            // forcing is multiplied by 0 and contributes EXACTLY 0 to insolation (gated behind `amplitude >
            // 0.0`), so `insolation` is BIT-IDENTICAL to pre-D-113 and every `with_dims` world is byte-
            // identical. `from_header` overwrites it from the constants table for production; at the neutral
            // lever (provisional 0.0) `from_header == with_dims`. NON-conserved scalar.
            milankovitch_amplitude: 0.0,
            // M7.6 (DEPTH-CLIMATE, D-113 — the tide-lock cold-trap): the cold-trap strength mirror
            // defaults to the NEUTRAL `0.0` — THIS is the OD-7 byte-identity ANCHOR. At 0.0 the Climate
            // engine's cold-trap gradient is multiplied by 0 and contributes EXACTLY 0 to per-cell
            // temperature (gated behind `tide_lock_strength > 0.0`), so `surface_temp`/`climate_mode`/the
            // escape flux are BIT-IDENTICAL to pre-D-113 and every `with_dims` world is byte-identical.
            // `from_header` overwrites it from the constants table for production; at the neutral lever
            // (provisional 0.0) `from_header == with_dims`. NON-conserved scalar.
            tide_lock_strength: 0.0,
            // (#45) the L/d² orbital-insolation strength mirror defaults to the NEUTRAL `0.0` — the OD-7
            // byte-identity ANCHOR. At 0.0 the Star engine's inverse-square factor is EXACTLY 1.0, so
            // `insolation` is bit-identical to pre-#45 and NO new draw is consumed.
            orbital_insolation_strength: 0.0,
            // M7.6 (DEPTH-INTERIOR — felsic differentiation): the differentiation-rate mirror defaults
            // to the NEUTRAL `0.0` — THIS is the OD-7 byte-identity ANCHOR. At 0.0 the Interior engine's
            // felsic amount is `0 · mantle_budget = 0`, so the paired mantle→crust `transfer_arm`
            // no-ops on `amount <= 0` ⇒ NO silicate moves, the crust stays its genesis value (0),
            // `continental_area` is unchanged, and NO new draw is consumed ⇒ every `with_dims` world is
            // BYTE-IDENTICAL to pre-DEPTH-INTERIOR. `from_header` overwrites it from the constants table
            // for production; at the neutral lever `from_header == with_dims`. NON-conserved scalar.
            differentiation_rate: 0.0,
            // M7.6 (D-114) science depth lever mirrors — genesis-default to the PROVISIONAL NEUTRAL
            // (window hi 8.0 = the historical `VISION_WINDOW` hi; deep-publish 0.0 = depth-0-only) so a
            // `with_dims` world's science behaviour is BYTE-IDENTICAL to pre-D-114. `from_header`
            // overwrites both from the constants table for production; at the neutral lever values
            // `from_header == with_dims`. NON-conserved scalars (gate-window edge / publish-rule flag).
            phase_primary_window_hi: 8.0,
            deep_chain_publish: 0.0,
            // Engine-6 (science / mind) per-cell descriptor SoA (M4/P2, D-031), genesis-defaulted to
            // empty / `None` / 0.0 so the accepted P0/P1 byte-identity tests stay byte-identical; the
            // Science engine writes them. WorldState-internal (not emitted to the feed at P2).
            sense_modalities: vec![SenseModalitySet::EMPTY; n_cells],
            body_size: vec![BodySizeClass::None; n_cells],
            body_plan: vec![BodyPlan::None; n_cells],
            metabolic_tempo: vec![MetabolicTempo::None; n_cells],
            manipulator_capability: vec![0.0; n_cells],
            mind_type: vec![MindType::None; n_cells],
            // P3 social-layer SoA (M5/P3, D-039), genesis-defaulted so accepted P0/P1/P2 byte-identity
            // tests stay byte-identical (D-016); WorldState-internal (not emitted to the feed — NF-6).
            // Keying (FROZEN, D-039/OQ-P3-C): belief / tech-capability / inheritance are PER-(cell,civ)
            // sized `n_cells*n_civ` (== knowledge_len, indexed `cell*n_civ + civ`); civ_state is
            // PER-CIV sized `n_civ`; social_mortality is the PER-CELL AC-P3-01 named-term carrier.
            belief: vec![BeliefDescriptor::EMPTY; knowledge_len],
            civ_state: vec![CivState::EMPTY; n_civ],
            tech_capability: vec![TechCapabilitySet::EMPTY; knowledge_len],
            inheritance: vec![InheritanceDescriptor::EMPTY; knowledge_len],
            social_mortality: vec![0.0; n_cells],
            // P3-DEEPEN social-layer SoA (M5-DEEPEN, D-044/D-045), genesis-defaulted so accepted
            // P0/P1/P2 byte-identity tests stay byte-identical (D-016); WorldState-internal (NOT
            // emitted to the feed — NF-6). Keying (FROZEN, §K): influence / belief_disposition /
            // survival_lift / dogmatism_accumulator are PER-(cell,civ) sized `n_cells*n_civ`
            // (== knowledge_len, indexed `cell*n_civ + civ`); collapse is PER-CIV sized `n_civ`;
            // standing_relations is the per-civ-PAIR matrix sized `n_civ*n_civ`. n_civ=0 ⇒ every
            // one of these is EMPTY (the per-CELL fields above remain the only non-empty social SoA),
            // so P0/P1/P2 worlds carry no P3-deepen state. The influence field is genesis-ZERO and the
            // standing matrix genesis-NEUTRAL; both are NON-conserved (no `Stock`, no new arm — D-044).
            influence: vec![0u8; knowledge_len],
            collapse: vec![CollapseScalar::EMPTY; n_civ],
            belief_disposition: vec![DriverBand::None; knowledge_len],
            survival_lift: vec![SurvivalLift::EMPTY; knowledge_len],
            dogmatism_accumulator: vec![0u8; knowledge_len],
            standing_relations: vec![STANDING_RELATIONS_NEUTRAL; n_civ.saturating_mul(n_civ)],
            // M7E-GENESIS / D-075 OD-4: the explicit per-civ home-cell array — the SINGLE source of
            // truth `home_cell` (in `civilizations.rs`) reads (replacing the implicit `civ % n_cells`
            // fold). Genesis-empty for a no-civ world (`n_civ == 0` ⇒ length 0); grown only by
            // `emerge_civilization` (which pushes the real emerged home). M7E-CIV-EMERGENCE OD-4 SEAM
            // TRAP: any initial civ (built via `with_dims(n_cells, n_civ>0)` in tests/fixtures) MUST be
            // genesis-initialized to AGREE with the old `civ % n_cells` fold — a naive `0usize` would
            // send EVERY pre-existing civ's home to cell 0 the moment `home_cell` switched to read this
            // field (a catastrophic behavior change + byte-identity break). The `0` fallback (instead of
            // `civ % n_cells`) is used ONLY on a degenerate `n_cells == 0` world (where `home_cell`
            // returns `None` anyway — the value is never observed). NON-conserved.
            civ_home_cell: (0..n_civ)
                .map(|civ| if n_cells == 0 { 0 } else { civ % n_cells })
                .collect(),
            // P3-CIV DEEPEN: the per-civ dynastic-predecessor link, PARALLEL to `civ_home_cell`. Any
            // initial civ (built via `with_dims(n_cells, n_civ>0)`) is FOUNDED FRESH — it has no
            // recorded predecessor — so the genesis link is the `NO_CIV_PREDECESSOR` sentinel for every
            // pre-existing civ; `emerge_civilization` appends the same sentinel, and the engine sets the
            // real link only where a successor genuinely rises from a fallen civ. NON-conserved.
            civ_predecessor: vec![NO_CIV_PREDECESSOR; n_civ],
            // P3-CIV DEEPEN: the per-civ elite-accumulation level (cliodynamic structural-demographic
            // driver), parallel to `civ_predecessor`. Genesis-0 for every initial civ.
            civ_elite: vec![0u8; n_civ],
            civ_levers: CivDetailLevers::NEUTRAL,
            civ_cohesion: vec![0.0; n_civ],
            civ_parent: vec![NO_CIV_PARENT; n_civ],
            civ_clock: vec![CivClock::INACTIVE; n_civ],
            civ_war_since: vec![SINCE_INACTIVE; n_civ.saturating_mul(n_civ)],
            civ_grudge: vec![0u8; n_civ.saturating_mul(n_civ)],
            nomad_sustain_since: vec![SINCE_INACTIVE; n_cells],
            last_breakaway_tick: SINCE_INACTIVE,
            nutrient: vec![zero; n_cells],
            // Star-owned conserved arm arrays (D-015/D-018): small fixed-shape vectors, every arm
            // seeded to the genesis zero balance (all later change goes through `transfer_arm` /
            // the deferred accumulator). NOT sized to n_cells — these are global named reservoirs.
            energy_arms: vec![zero; ENERGY_ARM_COUNT],
            angular_momentum_arms: vec![zero; ANGMOM_ARM_COUNT],
            // Climate-owned conserved Volatile arm array (D-015/D-018): a small fixed-shape vector
            // (atmosphere + terminal escape sink), every arm seeded to the genesis zero balance (all
            // later change goes through `transfer_arm`). NOT sized to n_cells — a global named reservoir.
            volatile_arms: vec![zero; VOLATILE_ARM_COUNT],
            // Geology-deep-owned conserved arm arrays (D-015/D-018, ARCHITECTURE §4.2): small
            // fixed-shape vectors (Carbon crust/mantle-carbonate, Nitrogen crust/mantle, deep
            // Volatile surface/mantle), every arm seeded to the genesis zero balance (all later
            // change goes through `transfer_arm` / the deferred accumulator). NOT sized to n_cells —
            // these are global named reservoirs. The deep Volatile species is SpeciesId(1) (distinct
            // from Climate's SpeciesId(0)); genesis-empty so accepted byte-identity tests stay unchanged.
            carbon_arms: vec![zero; CARBON_ARM_COUNT],
            nitrogen_arms: vec![zero; NITROGEN_ARM_COUNT],
            deep_volatile_arms: vec![zero; DEEP_VOLATILE_ARM_COUNT],
            // Geology-surface-owned conserved Redox arm array (D-015/D-018, ARCHITECTURE §4.2): the
            // signed electron-equivalent ledger (atm-O2 / reduced-gas / reduced-crust / oxidized-mineral
            // / buried-organic + the TERMINAL escape sink), every arm seeded to the genesis zero balance
            // (all later change goes through `transfer_arm`). NOT sized to n_cells — a global named
            // reservoir. Genesis-empty so accepted byte-identity tests stay unchanged.
            redox_arms: vec![zero; REDOX_ARM_COUNT],
            // Interior-owned conserved Silicate arm array (M7.6 DEPTH-INTERIOR): the mantle-silicate
            // budget + the continental-crust stock, every arm seeded to the genesis zero balance (all
            // later change goes through the paired `transfer_arm` felsic-differentiation flux). NOT
            // sized to n_cells — a global named reservoir. Genesis-empty so accepted byte-identity
            // tests stay unchanged (the civ_rich `from_header` endowment seeds the mantle budget; at
            // the neutral lever the arm stays genesis-zero ⇒ `from_header == with_dims`, OD-7).
            silicate_arms: vec![zero; SILICATE_ARM_COUNT],
            // Per-(cell, slot) population reservoir: one fixed-K arena per cell, every slot seeded
            // to the genesis zero balance (all later change goes through `transfer_population`).
            lineage_population: vec![CellArena::filled(zero); n_cells],
            biosphere: vec![CellArena::filled(lineage_proto); n_cells],
            // M75-CLONE-COW (D-102): one independent `Arc`-boxed empty arena per (cell, civ). NOT
            // `vec![Arc::new(..); n]` — that would alias ONE allocation across every slot
            // (`clippy::rc_clone_in_vec_init`); per-slot `Arc::new` gives each cell its own arena, so a
            // later `Arc::make_mut` write isolates exactly that cell (the genesis cost is one-time).
            knowledge: (0..knowledge_len)
                .map(|_| std::sync::Arc::new(KnowledgeArena::empty()))
                .collect(),
            figures: FixedCap::filled(FigureSlot::Empty),
            // D-019: the persisted deferred cross-tier commit ledger starts EMPTY at genesis, so the
            // accepted P0/P1 byte-identity tests stay unchanged (no genesis-staged amount).
            deferred: Vec::new(),
        }
    }

    /// True iff the const-generic arena capacities chosen for this [`WorldState`] type equal the
    /// header table's [`ages_constants::GrowthCaps`] (the type pins the *shape*; this pins the
    /// *values* against the fingerprinted table — ARCHITECTURE §6). A `false` here means the build's
    /// const generics drifted from the constants table and the run's identity would be misrecorded.
    #[must_use]
    pub fn caps_match(header: &Header) -> bool {
        let caps = header.constants.caps;
        caps.h_live_hypotheses as usize == H
            && caps.max_edges as usize == MAX_EDGES
            && caps.max_derived_channels as usize == MAX_DERIVED_CHANNELS
            && caps.k_lineage_slots as usize == K
            && caps.figure_cap as usize == FIGURE_CAP
            && caps.n_bins as usize == N_BINS
            // P3 social-layer arena caps (M5/P3, D-039): the const generics above must equal the
            // fingerprinted table's P3 caps (the type pins the shape, this pins the values).
            && caps.belief_descriptor_width as usize == BELIEF_DESCRIPTOR_WIDTH
            && caps.civ_ceiling as usize == CIV_CEILING
            && caps.tech_capability_basis as usize == TECH_CAPABILITY_BASIS
            && caps.myth_inheritance_width as usize == MYTH_INHERITANCE_WIDTH
            // P3-DEEPEN social-layer caps (M5-DEEPEN, D-044/D-045): the module ceilings / widths above
            // must equal the fingerprinted table's P3-deepen caps (the type pins the shape / bound, this
            // pins the values). `N_PRESSURES` is the compile-time array width of `CollapseScalar`;
            // the influence / standing / dogmatism ceilings bound their respective `u8` fields.
            && caps.influence_level_max == u32::from(INFLUENCE_LEVEL_MAX)
            && caps.n_pressures as usize == N_PRESSURES
            && caps.standing_relations_max == u32::from(STANDING_RELATIONS_MAX)
            && caps.dogmatism_accumulator_max == u32::from(DOGMATISM_ACCUMULATOR_MAX)
    }

    /// The committed conserved-arm magnitudes, keyed by [`Invariant`], for the host's per-invariant
    /// closure check (D-015). Returns one `(invariant, magnitudes)` entry per conserved reservoir the
    /// world carries, in a deterministic order. The host captures this BEFORE (from `prev`) and AFTER
    /// (from the committed `next`) the transition and runs `assert_closure` per invariant.
    ///
    /// P0 carries two conserved reservoirs: the nutrient array ([`Invariant::Phosphorus`]) and the
    /// per-(cell, slot) lineage population ([`Invariant::Population`], flattened). Wave-1+ engines that
    /// add Energy/Carbon/Nitrogen/Redox/Volatile arrays extend this method (single-owner) so the
    /// host's per-invariant check generalizes automatically.
    ///
    /// Read-only: it only reads the encapsulated arrays through their read accessors.
    #[must_use]
    pub fn conserved_arm_magnitudes(&self) -> Vec<(Invariant, Vec<f64>)> {
        let phosphorus: Vec<f64> = self.nutrient.iter().map(Stock::value).collect();
        let energy: Vec<f64> = self.energy_arms.iter().map(Stock::value).collect();
        let angular_momentum: Vec<f64> = self
            .angular_momentum_arms
            .iter()
            .map(Stock::value)
            .collect();
        let volatile: Vec<f64> = self.volatile_arms.iter().map(Stock::value).collect();
        let carbon: Vec<f64> = self.carbon_arms.iter().map(Stock::value).collect();
        let nitrogen: Vec<f64> = self.nitrogen_arms.iter().map(Stock::value).collect();
        let deep_volatile: Vec<f64> = self.deep_volatile_arms.iter().map(Stock::value).collect();
        let redox: Vec<f64> = self.redox_arms.iter().map(Stock::value).collect();
        let silicate: Vec<f64> = self.silicate_arms.iter().map(Stock::value).collect();
        let population: Vec<f64> = self
            .lineage_population
            .iter()
            .flat_map(|cell| cell.iter().map(Stock::value))
            .collect();
        vec![
            (NUTRIENT_INVARIANT, phosphorus),
            (Invariant::Energy, energy),
            (Invariant::AngularMomentum, angular_momentum),
            (CLIMATE_VOLATILE_INVARIANT, volatile),
            // Geology-deep-owned conserved invariants (D-015/D-018, ARCHITECTURE §4.2). The deep
            // Volatile species (SpeciesId(1)) is a DISTINCT `Invariant::Volatile` value from Climate's
            // SpeciesId(0), so it is its OWN entry with its OWN per-transition closure check.
            (Invariant::Carbon, carbon),
            (Invariant::Nitrogen, nitrogen),
            (DEEP_VOLATILE_INVARIANT, deep_volatile),
            // Geology-surface-owned conserved Redox invariant (D-015/D-018, ARCHITECTURE §4.2). The
            // SIGNED electron-equivalent ledger — its arms include negative (reducing) cells, so the
            // host's `assert_closure` Σ|arms| tolerance (L15) bounds the near-cancelling sum correctly.
            (Invariant::Redox, redox),
            // Interior-owned conserved Silicate invariant (M7.6 DEPTH-INTERIOR): the mantle-silicate
            // budget + continental-crust stock. The felsic-differentiation flux (mantle→crust) is a
            // paired `transfer_arm`, so the Silicate total = its genesis sum (conserved per transition).
            (SILICATE_INVARIANT, silicate),
            (Invariant::Population, population),
        ]
    }

    /// Read-only committed value of one named arm (`arm` index) of a global conserved invariant
    /// (`inv`), or `0.0` if `inv` carries no global arm array here or `arm` is out of range (total, no
    /// panic — NF-7). A convenience over the per-invariant accessors for tests/diagnostics; covers the
    /// global named-reservoir invariants (Energy / `AngularMomentum` / the two Volatile species /
    /// Carbon / Nitrogen). Phosphorus / Population are per-cell and are read via their own accessors.
    #[must_use]
    pub fn conserved_arm_value(&self, inv: Invariant, arm: usize) -> f64 {
        let arms: &[Stock] = match inv {
            Invariant::Energy => &self.energy_arms,
            Invariant::AngularMomentum => &self.angular_momentum_arms,
            CLIMATE_VOLATILE_INVARIANT => &self.volatile_arms,
            DEEP_VOLATILE_INVARIANT => &self.deep_volatile_arms,
            Invariant::Carbon => &self.carbon_arms,
            Invariant::Nitrogen => &self.nitrogen_arms,
            Invariant::Redox => &self.redox_arms,
            Invariant::Silicate => &self.silicate_arms,
            _ => &[],
        };
        arms.get(arm).map_or(0.0, Stock::value)
    }

    /// Read-only view of the per-cell nutrient reservoir array (D-011).
    ///
    /// This is the ONLY public READ route to the conserved-reservoir cells. A `&[Stock]` cannot be
    /// written through (slices grant no element mutation without `&mut`, and [`Stock`] exposes no
    /// `pub` mutator — AC-P0-06), so handing out a shared slice cannot become an off-book write. The
    /// only WRITE route is [`Reservoirs::transfer_cells`] (paired `transfer`), reachable solely inside
    /// [`WorldState::with_reservoirs`].
    ///
    /// NOTE: while inside [`WorldState::with_reservoirs`] the cells are detached into the
    /// [`Reservoirs`] handle, so a `&mut WorldState` observed there reports an EMPTY nutrient slice.
    /// An engine must therefore read committed nutrient via `prev.nutrient()` or `arms.nutrient()`,
    /// NEVER via `next.nutrient()` mid-advance (see [`WorldState::with_reservoirs`]).
    #[must_use]
    pub fn nutrient(&self) -> &[Stock] {
        &self.nutrient
    }

    /// Read-only view of the [`Invariant::Energy`] arm array (D-011/D-015). The ONLY public READ
    /// route to the Energy reservoirs; a `&[Stock]` cannot be written through (`Stock` has no `pub`
    /// mutator — AC-P0-06). The only WRITE route is the paired-`transfer` [`Reservoirs::transfer_arm`]
    /// (and the deferred accumulator), reachable solely inside [`WorldState::with_reservoirs`].
    ///
    /// NOTE: while inside [`WorldState::with_reservoirs`] the arms are detached into the [`Reservoirs`]
    /// handle, so a `&mut WorldState` observed there reports an EMPTY slice. Read committed Energy via
    /// `prev.energy_arms()` or `arms.arms(Invariant::Energy)`, NEVER via `next.energy_arms()` mid-advance.
    #[must_use]
    pub fn energy_arms(&self) -> &[Stock] {
        &self.energy_arms
    }

    /// Read-only view of the [`Invariant::AngularMomentum`] arm array (D-011/D-015). Same
    /// encapsulation contract as [`WorldState::energy_arms`].
    #[must_use]
    pub fn angular_momentum_arms(&self) -> &[Stock] {
        &self.angular_momentum_arms
    }

    /// Read-only view of the [`Invariant::Volatile`] arm array (D-011/D-015) for the primary volatile
    /// species ([`CLIMATE_VOLATILE_SPECIES`]). Same encapsulation contract as
    /// [`WorldState::energy_arms`]: a `&[Stock]` cannot be written through (`Stock` has no `pub`
    /// mutator — AC-P0-06); the only WRITE route is the paired-`transfer` [`Reservoirs::transfer_arm`],
    /// reachable solely inside [`WorldState::with_reservoirs`]. Read committed Volatile via
    /// `prev.volatile_arms()` or `arms.arms(Invariant::Volatile(CLIMATE_VOLATILE_SPECIES))`, NEVER via
    /// `next.volatile_arms()` mid-advance (it is detached/empty inside `with_reservoirs`).
    #[must_use]
    pub fn volatile_arms(&self) -> &[Stock] {
        &self.volatile_arms
    }

    /// Read-only view of the [`Invariant::Carbon`] arm array (D-011/D-015) — the Geology-deep-owned
    /// crust/mantle-carbonate reservoirs. Same encapsulation contract as [`WorldState::energy_arms`]:
    /// a `&[Stock]` cannot be written through (`Stock` has no `pub` mutator — AC-P0-06); the only
    /// WRITE route is the paired-`transfer` [`Reservoirs::transfer_arm`] / [`Reservoirs::commit_deferred`],
    /// reachable solely inside [`WorldState::with_reservoirs`]. Read committed Carbon via
    /// `prev.carbon_arms()` or `arms.arms(Invariant::Carbon)`, NEVER via `next.carbon_arms()`
    /// mid-advance (it is detached/empty inside `with_reservoirs`).
    #[must_use]
    pub fn carbon_arms(&self) -> &[Stock] {
        &self.carbon_arms
    }

    /// Read-only view of the [`Invariant::Nitrogen`] arm array (D-011/D-015) — the Geology-deep-owned
    /// crustal/mantle nitrogen reservoirs. Same encapsulation contract as [`WorldState::carbon_arms`].
    #[must_use]
    pub fn nitrogen_arms(&self) -> &[Stock] {
        &self.nitrogen_arms
    }

    /// Read-only view of the DEEP [`Invariant::Volatile`] arm array (D-011/D-015) for the deep
    /// volatile species ([`DEEP_VOLATILE_SPECIES`] = `SpeciesId(1)`, DISTINCT from Climate's
    /// `SpeciesId(0)`) — the Geology-deep-owned surface/mantle volatile reservoirs. Same encapsulation
    /// contract as [`WorldState::carbon_arms`]. Read committed deep Volatile via
    /// `prev.deep_volatile_arms()` or `arms.arms(DEEP_VOLATILE_INVARIANT)`.
    #[must_use]
    pub fn deep_volatile_arms(&self) -> &[Stock] {
        &self.deep_volatile_arms
    }

    /// Read-only view of the [`Invariant::Redox`] arm array (D-011/D-015) — the Geology-surface-owned
    /// SIGNED electron-equivalent ledger (atm-O2 / reduced-gas / reduced-crust / oxidized-mineral /
    /// buried-organic + the TERMINAL escape sink). Same encapsulation contract as
    /// [`WorldState::carbon_arms`]: a `&[Stock]` cannot be written through (`Stock` has no `pub`
    /// mutator — AC-P0-06); the only WRITE route is the paired-`transfer` [`Reservoirs::transfer_arm`],
    /// reachable solely inside [`WorldState::with_reservoirs`]. Read committed Redox via
    /// `prev.redox_arms()` or `arms.arms(Invariant::Redox)`, NEVER via `next.redox_arms()` mid-advance.
    #[must_use]
    pub fn redox_arms(&self) -> &[Stock] {
        &self.redox_arms
    }

    /// Read-only view of the [`Invariant::Silicate`] arm array (M7.6 DEPTH-INTERIOR) — the
    /// Interior-owned mantle-silicate budget + continental-crust stock. Same encapsulation contract as
    /// [`WorldState::energy_arms`]: a `&[Stock]` cannot be written through (`Stock` has no `pub`
    /// mutator — AC-P0-06); the only WRITE route is the paired-`transfer` [`Reservoirs::transfer_arm`],
    /// reachable solely inside [`WorldState::with_reservoirs`]. Read committed Silicate via
    /// `prev.silicate_arms()` or `arms.arms(Invariant::Silicate)`, NEVER via `next.silicate_arms()`
    /// mid-advance (it is detached/empty inside `with_reservoirs`). The `continental_area` diagnostic
    /// reads through the [`SILICATE_ARM_CONTINENTAL_CRUST`] stock (Geology-surface).
    #[must_use]
    pub fn silicate_arms(&self) -> &[Stock] {
        &self.silicate_arms
    }

    /// The committed CONTINENTAL-CRUST silicate stock (it GROWS as felsic differentiation credits it from
    /// the mantle budget, D-113). Genesis-zero; `continental_area` (Geology-surface) reads through it.
    #[must_use]
    pub fn continental_crust_stock(&self) -> f64 {
        self.silicate_arms
            .get(SILICATE_ARM_CONTINENTAL_CRUST)
            .map_or(0.0, ages_conserve::Stock::value)
    }

    /// Run `f` with a transfer-mediated [`Reservoirs`] handle over this world's conserved nutrient
    /// cells, detached from `self` for the duration so `f` receives a non-aliasing
    /// `(&mut WorldState, &mut Reservoirs)` pair (D-011, ARCHITECTURE §3.7 `Reservoirs`).
    ///
    /// The engine-host's frozen `advance` signature hands an engine BOTH `next: &mut WorldState` (for
    /// the non-conserved scalar fields / arenas) AND a `&mut Reservoirs` handle. Rust forbids two
    /// `&mut` aliases to the same `WorldState`, so this accessor INTERNALLY detaches the conserved
    /// nutrient array (via [`std::mem::take`] — allocation-free `Default`) into a [`Reservoirs`],
    /// invokes `f(self, &mut reservoirs)`, then re-attaches the SAME cells back into `self` on EVERY
    /// return path of `f` before returning `f`'s result.
    ///
    /// This is the host's ONLY path to give an engine a [`Reservoirs`]: the handle has a PRIVATE
    /// constructor and is built solely here, so an engine can neither fabricate one nor inject a
    /// foreign/forged token. The round-trip is same-length by construction, so the
    /// `nutrient().len() == n_cells` structure-of-arrays invariant is preserved (M1).
    ///
    /// # The mid-advance read rule (Mi2 — BINDING on engines)
    ///
    /// While `f` runs, `self`'s own `nutrient()` is EMPTY (the cells live in the `Reservoirs`). An
    /// engine therefore:
    /// - reads committed nutrient via `prev.nutrient()` or via `arms.nutrient()`,
    /// - moves quantity ONLY via `arms.transfer_cells(..)` (the single paired-`transfer` route),
    /// - and must NOT read `next.nutrient()` mid-advance (it would observe an empty slice, not the
    ///   committed reservoir).
    ///
    /// Total / no-panic (NF-7): no panic path; the take/reattach is allocation-free and `f`'s result
    /// is returned unchanged.
    pub fn with_reservoirs<R>(
        &mut self,
        f: impl FnOnce(&mut WorldState, &mut Reservoirs) -> R,
    ) -> R {
        // Detach the conserved cells so `self` and the handle do not alias the same array, and
        // register them under their invariant (P0: nutrient → Phosphorus). D-015 generalizes this to
        // a per-invariant registry; Wave-1+ engines register more arms through the SAME mechanism, all
        // built SOLELY here (private ctor — D-011 / AC-P0-06 preserved).
        let mut reservoirs = Reservoirs {
            arms: vec![
                ArmEntry {
                    inv: NUTRIENT_INVARIANT,
                    cells: std::mem::take(&mut self.nutrient),
                },
                // Wave-1 (Star) arms registered the SAME private + transfer-only way (D-015/D-018):
                // detach the Energy + AngularMomentum arm vectors into the registry for the duration
                // and re-attach the SAME cells below. Built SOLELY here (private ctor — D-011 / AC-P0-06
                // preserved); the only mutation route remains the paired `transfer_arm` / deferred.
                ArmEntry {
                    inv: Invariant::Energy,
                    cells: std::mem::take(&mut self.energy_arms),
                },
                ArmEntry {
                    inv: Invariant::AngularMomentum,
                    cells: std::mem::take(&mut self.angular_momentum_arms),
                },
                // Wave-2 (Climate) arm registered the SAME private + transfer-only way (D-015/D-018):
                // the Climate-owned Volatile escape arm. Built SOLELY here (private ctor — D-011 /
                // AC-P0-06 preserved); the only mutation route is the paired `transfer_arm`.
                ArmEntry {
                    inv: CLIMATE_VOLATILE_INVARIANT,
                    cells: std::mem::take(&mut self.volatile_arms),
                },
                // Wave-2 (Geology-deep) arms registered the SAME private + transfer-only way
                // (D-015/D-018, ARCHITECTURE §4.2): the Carbon (crust ↔ mantle-carbonate), Nitrogen
                // (crustal ↔ mantle), and DEEP Volatile (surface ↔ mantle) cross-tier arms. The deep
                // (slow) sub-component is the SOLE COMMITTER of the deferred cross-rate the surface
                // (intermediate) sub-component accrues — it COMMITS via `commit_deferred`, it does NOT
                // independently move the surface's intra-tier arms (D-018). The deep Volatile species
                // ([`DEEP_VOLATILE_SPECIES`] = SpeciesId(1)) is DISTINCT from Climate's SpeciesId(0),
                // so the registry (keyed by `Invariant`) does NOT collide with Climate's escape arm.
                ArmEntry {
                    inv: Invariant::Carbon,
                    cells: std::mem::take(&mut self.carbon_arms),
                },
                ArmEntry {
                    inv: Invariant::Nitrogen,
                    cells: std::mem::take(&mut self.nitrogen_arms),
                },
                ArmEntry {
                    inv: DEEP_VOLATILE_INVARIANT,
                    cells: std::mem::take(&mut self.deep_volatile_arms),
                },
                // Wave-2 (Geology-SURFACE) arm registered the SAME private + transfer-only way
                // (D-015/D-018, ARCHITECTURE §4.2): the SIGNED Redox electron-equivalent ledger
                // (atm-O2 / reduced-gas / reduced-crust / oxidized-mineral / buried-organic + the
                // TERMINAL escape sink). The intermediate SURFACE sub-component is the SOLE MOVER of
                // this arm (single-writer, D-018). The surface Carbon cells (ATM_CO2/BURIED_ORGANIC/
                // BIOMASS) live in the SHARED Carbon arm above (already detached) — deep owns the
                // CRUST/MANTLE cells, surface owns the three new cells (disjoint single-writer sets).
                ArmEntry {
                    inv: Invariant::Redox,
                    cells: std::mem::take(&mut self.redox_arms),
                },
                // M7.6 (Interior) Silicate arm registered the SAME private + transfer-only way: the
                // mantle-silicate budget + continental-crust stock. The Interior engine is the SOLE
                // MOVER (single-writer): the felsic-differentiation flux is a paired `transfer_arm`
                // (mantle-budget → continental-crust), so the Silicate total closes by construction.
                ArmEntry {
                    inv: SILICATE_INVARIANT,
                    cells: std::mem::take(&mut self.silicate_arms),
                },
            ],
            // D-019: LEND the world's PERSISTED deferred ledger to the handle for this firing (detach
            // it the SAME allocation-free `mem::take` way as the arm arrays). The handle accrues into /
            // reads / commits / drains it; the (possibly-updated) ledger is written back below, so a
            // staged amount SURVIVES to a later separate firing within the macro step. NOT rebuilt
            // empty per firing (that was the D-019 bug).
            deferred: std::mem::take(&mut self.deferred),
            n_cells: self.n_cells,
        };
        let out = f(self, &mut reservoirs);
        // Re-attach the SAME cells before returning, on every return path of `f` (no panic path).
        self.reattach_reservoirs(reservoirs);
        out
    }

    /// Re-attach the detached arm cells + the deferred ledger from a [`Reservoirs`] handle back into
    /// `self`, on every return path of `with_reservoirs`'s `f` (no panic path). The round-trip is
    /// same-length by construction (each arm is `mem::take`-detached and matched back by invariant),
    /// preserving the `SoA` invariant (M1). Split out of [`WorldState::with_reservoirs`] purely to keep
    /// each function within the line-length lint; the encapsulation is unchanged (private, only reached
    /// from `with_reservoirs`).
    fn reattach_reservoirs(&mut self, reservoirs: Reservoirs) {
        // Find each entry by invariant (the registry order is fixed but we key by invariant).
        let mut nutrient_cells = Vec::new();
        let mut energy_cells = Vec::new();
        let mut angmom_cells = Vec::new();
        let mut volatile_cells = Vec::new();
        let mut carbon_cells = Vec::new();
        let mut nitrogen_cells = Vec::new();
        let mut deep_volatile_cells = Vec::new();
        let mut redox_cells = Vec::new();
        let mut silicate_cells = Vec::new();
        for arm in reservoirs.arms {
            match arm.inv {
                NUTRIENT_INVARIANT => nutrient_cells = arm.cells,
                Invariant::Energy => energy_cells = arm.cells,
                Invariant::AngularMomentum => angmom_cells = arm.cells,
                CLIMATE_VOLATILE_INVARIANT => volatile_cells = arm.cells,
                Invariant::Carbon => carbon_cells = arm.cells,
                Invariant::Nitrogen => nitrogen_cells = arm.cells,
                DEEP_VOLATILE_INVARIANT => deep_volatile_cells = arm.cells,
                Invariant::Redox => redox_cells = arm.cells,
                SILICATE_INVARIANT => silicate_cells = arm.cells,
                _ => {}
            }
        }
        debug_assert_eq!(
            nutrient_cells.len(),
            self.n_cells,
            "with_reservoirs round-trip must preserve nutrient().len() == n_cells"
        );
        debug_assert_eq!(energy_cells.len(), ENERGY_ARM_COUNT, "Energy arm count");
        debug_assert_eq!(
            angmom_cells.len(),
            ANGMOM_ARM_COUNT,
            "AngularMomentum arm count"
        );
        debug_assert_eq!(
            volatile_cells.len(),
            VOLATILE_ARM_COUNT,
            "Volatile arm count"
        );
        debug_assert_eq!(carbon_cells.len(), CARBON_ARM_COUNT, "Carbon arm count");
        debug_assert_eq!(
            nitrogen_cells.len(),
            NITROGEN_ARM_COUNT,
            "Nitrogen arm count"
        );
        debug_assert_eq!(
            deep_volatile_cells.len(),
            DEEP_VOLATILE_ARM_COUNT,
            "deep Volatile arm count"
        );
        debug_assert_eq!(redox_cells.len(), REDOX_ARM_COUNT, "Redox arm count");
        debug_assert_eq!(
            silicate_cells.len(),
            SILICATE_ARM_COUNT,
            "Silicate arm count"
        );
        self.nutrient = nutrient_cells;
        self.energy_arms = energy_cells;
        self.angular_momentum_arms = angmom_cells;
        self.volatile_arms = volatile_cells;
        self.carbon_arms = carbon_cells;
        self.nitrogen_arms = nitrogen_cells;
        self.deep_volatile_arms = deep_volatile_cells;
        self.redox_arms = redox_cells;
        self.silicate_arms = silicate_cells;
        // D-019: write the (possibly-grown by accrue / possibly-drained by commit) deferred ledger
        // back into the committed world so it PERSISTS to the next tier firing. On the host's
        // read-old/write-new path `next = committed.clone()` then carries it forward to the consuming
        // engine's separate `with_reservoirs` scope.
        self.deferred = reservoirs.deferred;
    }

    /// Read-only view of the per-(cell, slot) lineage population reservoir array (D-011).
    ///
    /// This is the ONLY public READ route to the conserved population cells. Each element is a
    /// fixed-`K` [`CellArena<Stock, K>`] for one cell, index-aligned with [`WorldState::biosphere`]
    /// (`lineage_population()[c]` slot `s` ↔ `biosphere[c]` slot `s`). A `&[CellArena<Stock, K>]`
    /// cannot be written through ([`CellArena::get`] yields `&Stock`, and [`Stock`] exposes no `pub`
    /// mutator — AC-P0-06), so handing out a shared slice cannot become an off-book write. The only
    /// WRITE route is [`WorldState::transfer_population`] (paired `transfer`).
    #[must_use]
    pub fn lineage_population(&self) -> &[CellArena<Stock, K>] {
        &self.lineage_population
    }

    /// Move `amount` of conserved population from `(from_cell, from_slot)` to `(to_cell, to_slot)`,
    /// routed through the single paired [`ages_conserve::transfer`] primitive (D-011).
    ///
    /// This is the ONLY route that mutates a lineage population cell. Population moves are per
    /// `(cell, slot)` and MAY be cross-cell. It obtains two **disjoint** `&mut Stock` (handling the
    /// same-cell and cross-cell cases via [`slice::split_at_mut`], with no `unsafe`) and hands them
    /// to `transfer` with a single `amount` binding, so the debit and credit are the identical bit
    /// pattern (a closed paired flux). There is no index-assign route, so an engine cannot duplicate
    /// or fabricate population off-book.
    ///
    /// Total / no-panic (NF-7): out-of-range cell/slot indices and the degenerate
    /// `from == to` are returned as values, never a panic or a silent self-transfer.
    ///
    /// # Errors
    ///
    /// - [`PopTransferError::SelfTransfer`] when `from == to` (same cell AND same slot — an unpaired
    ///   no-op masquerading as a move).
    /// - [`PopTransferError::CellOutOfRange`] when `from_cell` or `to_cell` is `>= n_cells`.
    /// - [`PopTransferError::SlotOutOfRange`] when `from_slot`/`to_slot` is `>= K` for its cell.
    /// - [`PopTransferError::Conserve`] wrapping any error [`ages_conserve::transfer`] returns
    ///   (e.g. a non-finite/negative `amount`).
    pub fn transfer_population(
        &mut self,
        from: (usize, usize),
        to: (usize, usize),
        amount: f64,
    ) -> Result<TransferReceipt, PopTransferError> {
        let (from_cell, from_slot) = from;
        let (to_cell, to_slot) = to;
        let n_cells = self.lineage_population.len();
        if from_cell >= n_cells || to_cell >= n_cells {
            return Err(PopTransferError::CellOutOfRange {
                from_cell,
                to_cell,
                n_cells,
            });
        }
        if from == to {
            return Err(PopTransferError::SelfTransfer {
                cell: from_cell,
                slot: from_slot,
            });
        }
        if from_cell == to_cell {
            // Same cell: both slots live in one arena — reuse the shared split-and-transfer helper.
            let slice = self.lineage_population[from_cell].as_mut_slice();
            return transfer_in_slice(slice, from_slot, to_slot, amount)
                .map_err(pop_err_from_cell(from_cell, to_cell));
        }
        // Cross-cell: the two arenas are distinct elements of the outer Vec — split it so the two
        // `&mut CellArena` do not alias, then obtain one `&mut Stock` from each.
        let (lo_cell, hi_cell, lo_slot, hi_slot) = if from_cell < to_cell {
            (from_cell, to_cell, from_slot, to_slot)
        } else {
            (to_cell, from_cell, to_slot, from_slot)
        };
        let (left, right) = self.lineage_population.split_at_mut(hi_cell);
        let lo_arena = left[lo_cell].as_mut_slice();
        let hi_arena = right[0].as_mut_slice();
        // Bounds-check both slots (returning a value, never panicking on index).
        let lo = lo_arena
            .get_mut(lo_slot)
            .ok_or(PopTransferError::SlotOutOfRange {
                cell: lo_cell,
                slot: lo_slot,
                cap: K,
            })?;
        let hi = hi_arena
            .get_mut(hi_slot)
            .ok_or(PopTransferError::SlotOutOfRange {
                cell: hi_cell,
                slot: hi_slot,
                cap: K,
            })?;
        // Orient debit (from) / credit (to) regardless of which side of the split each landed on.
        let (debit, credit) = if from_cell < to_cell {
            (lo, hi)
        } else {
            (hi, lo)
        };
        transfer(debit, credit, amount).map_err(PopTransferError::Conserve)
    }

    /// Read-only view of the per-civ explicit home-cell array (M7E-GENESIS, D-075 OD-4).
    ///
    /// Length `n_civ`, indexed by the stable civ index: `civ_home_cell()[civ]` is the cell civ `civ`
    /// was founded on. This is the read accessor `home_cell` (in `civilizations.rs`) MUST switch to
    /// (replacing the implicit `civ % n_cells` fold) — see the M7E-GENESIS cross-file coordination
    /// flag. Total (NF-7): an out-of-range `civ` (or a pre-emergence `n_civ == 0` world) yields
    /// `None`, never a panic.
    #[must_use]
    pub fn civ_home_cell(&self, civ: usize) -> Option<usize> {
        self.civ_home_cell.get(civ).copied()
    }

    /// Read-only view of the per-civ dynastic-predecessor link (P3-CIV DEEPEN).
    ///
    /// Length `n_civ`, indexed by the stable civ index: `civ_predecessor()[civ]` is the stable index of
    /// the FALLEN civ this civ rose from, or [`NO_CIV_PREDECESSOR`] (`u16::MAX`) if it was founded
    /// fresh. Total (NF-7): an out-of-range `civ` (or a pre-emergence `n_civ == 0` world) yields `None`,
    /// never a panic. A returned `Some(NO_CIV_PREDECESSOR)` is a real civ with no predecessor.
    #[must_use]
    pub fn civ_predecessor(&self, civ: usize) -> Option<u16> {
        self.civ_predecessor.get(civ).copied()
    }

    /// Read-only view of the per-civ elite-accumulation level (P3-CIV DEEPEN). Length `n_civ`, indexed by
    /// the stable civ index. Total (NF-7): an out-of-range `civ` (or a pre-emergence world) yields `None`.
    #[must_use]
    pub fn civ_elite(&self, civ: usize) -> Option<u8> {
        self.civ_elite.get(civ).copied()
    }

    /// Allocate (EMERGE) a new civilization homed at `home_cell`, returning its new stable index, or
    /// `None` if the [`CIV_CEILING`] cap is already reached (M7E-GENESIS, M7-PLAN §3.5, R5).
    ///
    /// This is the **SOLE** `n_civ` mutator in [`WorldState`] (§C encapsulation analogue): no engine
    /// may do `next.n_civ += 1` — growing the civ count desyncs the per-(cell, civ) / per-civ /
    /// per-pair `SoA` arrays sized at genesis. `emerge_civilization` is the single owner that grows the
    /// count AND coherently resizes EVERY one of those arrays in one atomic step. The Civilizations
    /// engine calls it (R5, M7E-CIV-EMERGENCE); the existing Dormant→Rising activation machine then
    /// rises the new civ when its home cohort persists.
    ///
    /// # What it does (OD-8 — append-only, deterministic, order-preserving)
    ///
    /// - **Ceiling guard (NF-7):** returns `None` (no panic) if `n_civ >= CIV_CEILING`.
    /// - **Append at the highest index:** the new civ takes index `old_n_civ` (`new_n_civ - 1`).
    ///   Existing civ indices NEVER reorder — a downstream `cell * n_civ + civ` draw on an existing
    ///   civ keeps the same address relative to the (now larger) stride after the deterministic re-pack
    ///   below re-positions each existing `(cell, civ)` entry to its new linear slot.
    /// - **Coherent `SoA` resize, preserving every entry:** each per-(cell, civ) array (stride
    ///   `n_civ`) is re-packed `(cell, civ) -> value` into the new stride `new_n_civ`, the new civ's
    ///   column getting the genesis default; each per-civ array pushes the new civ's genesis default;
    ///   the per-pair `standing_relations` matrix is re-packed into the new `new_n_civ * new_n_civ`
    ///   shape with the new row/column genesis-NEUTRAL.
    /// - **Genesis defaults for the new civ:** [`CivState::EMPTY`] (which carries [`CivPhase::Dormant`]
    ///   plus [`FOUNDING_TICK_UNFOUNDED`]) and the EMPTY/None/0/NEUTRAL defaults of every other array —
    ///   exactly what `with_dims` would have produced for that civ at genesis (a Dormant, un-founded
    ///   slot the activation machine rises later).
    /// - **Records the explicit home cell** (OD-4) at the new index.
    ///
    /// # Conservation / determinism
    ///
    /// Moves NO conserved quantity: `n_civ` is a count and every resized array is NON-conserved (no
    /// `Stock`, no new arm — D-040/D-044). [`WorldState::conserved_arm_magnitudes`] stays
    /// byte-identical across this call (the Population vector is untouched). The re-pack is a pure,
    /// deterministic, order-preserving function of `(n_cells, old_n_civ, home_cell)` (NF-1) — no RNG,
    /// no `HashMap`, canonical index order — so re-running yields the byte-identical grown world.
    ///
    /// `home_cell` is recorded VERBATIM (it is the caller's committed decision); it is NOT validated
    /// against `n_cells` here (an out-of-range home is the caller's contract, mirroring how the old
    /// `civ % n_cells` fold trusted its inputs — the read accessor and `home_cell` consumer guard
    /// their own bounds, NF-7).
    pub fn emerge_civilization(&mut self, home_cell: usize) -> Option<usize> {
        let old_n_civ = self.n_civ;
        // (i) Ceiling guard (NF-7) — refuse past the cap, no panic.
        if old_n_civ >= CIV_CEILING {
            return None;
        }
        let new_n_civ = old_n_civ + 1;
        let new_index = old_n_civ; // (ii) APPEND at the highest index (OD-8 — stable, never reorder).
        let n_cells = self.n_cells;

        // (iii) Coherent SoA resize. Each per-(cell, civ) array (old stride `old_n_civ`) is re-packed
        // into the new stride `new_n_civ` with the new civ's column = the genesis default (the
        // `repack_per_cell_civ` free fn — written ONCE per shape, generic over element + default).
        self.belief = repack_per_cell_civ(
            &self.belief,
            n_cells,
            old_n_civ,
            new_n_civ,
            &BeliefDescriptor::EMPTY,
        );
        self.tech_capability = repack_per_cell_civ(
            &self.tech_capability,
            n_cells,
            old_n_civ,
            new_n_civ,
            &TechCapabilitySet::EMPTY,
        );
        self.inheritance = repack_per_cell_civ(
            &self.inheritance,
            n_cells,
            old_n_civ,
            new_n_civ,
            &InheritanceDescriptor::EMPTY,
        );
        self.influence = repack_per_cell_civ(&self.influence, n_cells, old_n_civ, new_n_civ, &0u8);
        self.belief_disposition = repack_per_cell_civ(
            &self.belief_disposition,
            n_cells,
            old_n_civ,
            new_n_civ,
            &DriverBand::None,
        );
        self.survival_lift = repack_per_cell_civ(
            &self.survival_lift,
            n_cells,
            old_n_civ,
            new_n_civ,
            &SurvivalLift::EMPTY,
        );
        self.dogmatism_accumulator = repack_per_cell_civ(
            &self.dogmatism_accumulator,
            n_cells,
            old_n_civ,
            new_n_civ,
            &0u8,
        );
        self.knowledge = repack_per_cell_civ(
            &self.knowledge,
            n_cells,
            old_n_civ,
            new_n_civ,
            &std::sync::Arc::new(KnowledgeArena::empty()),
        );

        // Per-pair arrays: `old_n_civ * old_n_civ` matrices grown to `new_n_civ * new_n_civ`,
        // preserving `(a, b) -> value`, the new row/column at the genesis default.
        self.standing_relations = repack_per_pair(
            &self.standing_relations,
            old_n_civ,
            new_n_civ,
            &STANDING_RELATIONS_NEUTRAL,
        );
        self.civ_war_since =
            repack_per_pair(&self.civ_war_since, old_n_civ, new_n_civ, &SINCE_INACTIVE);
        self.civ_grudge = repack_per_pair(&self.civ_grudge, old_n_civ, new_n_civ, &0u8);

        // Per-civ arrays: append the new civ's genesis default at the highest index (existing entries
        // keep their stable position — a plain push is the order-preserving re-pack for a 1-D array).
        self.civ_state.push(CivState::EMPTY);
        self.collapse.push(CollapseScalar::EMPTY);

        // (iv) Record the explicit home cell (OD-4) at the new index.
        self.civ_home_cell.push(home_cell);

        // (iv.b) Append the dynastic-predecessor link as "founded fresh" (the sentinel) — the
        // Civilizations engine sets the REAL link at the emergence site if this civ rose from a fallen
        // one (it owns the succession policy; `emerge_civilization` stays policy-free, NF-7).
        self.civ_predecessor.push(NO_CIV_PREDECESSOR);
        // (iv.c) Append the genesis-0 elite-accumulation level; the Civilizations engine advances it.
        self.civ_elite.push(0u8);
        self.civ_cohesion.push(0.0);
        self.civ_parent.push(NO_CIV_PARENT);
        self.civ_clock.push(CivClock::INACTIVE);

        // (v) Grow the count LAST, after every array is length-coherent with `new_n_civ`. This is the
        // SOLE `n_civ` write in WorldState.
        self.n_civ = new_n_civ;

        Some(new_index)
    }

    /// GENESIS-seed the lineage population cell `(cell, slot)` to `value` — the world-init baseline that
    /// becomes the conservation BASELINE (the "before" of the first per-transition closure check). This
    /// is a LEGITIMATE genesis constructor (D-010), NOT a mid-run off-book mutation: it builds the t=0
    /// reservoir values (like [`ages_conserve::Stock::genesis`] does for the arm arrays), so the
    /// biosphere is non-empty at genesis (abiogenesis seeds the reproduction reservoir / initial cohort).
    /// It OVERWRITES the slot's genesis stock (it does NOT pair a transfer — there is no "before" to
    /// conserve against at genesis). Returns `false` (a total no-op) for an out-of-range `cell`/`slot`
    /// (NF-7); the only mid-RUN write route remains the paired [`WorldState::transfer_population`].
    ///
    /// Intended for world-init / abiogenesis genesis seeding and tests; it is the per-(cell, slot)
    /// analogue of the arm arrays' genesis-zero seed in [`WorldState::with_dims`].
    ///
    /// **Absent from the shipped (default-feature) public API (D-010/D-011).** It is compiled ONLY
    /// under `--cfg test` (this crate's own unit tests) or the non-default `testonly` Cargo feature (a
    /// downstream DEV-dependency, e.g. P1-LIFE's `#[cfg(test)]` biosphere setup, plus the `trybuild`
    /// compile-fail harness). A downstream crate building `ages-world` with default features cannot
    /// name or call it, so there is no off-book route to OVERWRITE a conserved Population `Stock`
    /// mid-run — `transfer_population` remains the only production mutator (AC-P0-06 / D-011). This is
    /// a genesis CONSTRUCTOR (legitimate, D-010), not a mid-run mutation; production seeds population
    /// via genesis defaults and moves it ONLY via the paired [`WorldState::transfer_population`].
    #[cfg(any(test, feature = "testonly"))]
    #[doc(hidden)]
    pub fn seed_lineage_population(&mut self, cell: usize, slot: usize, value: f64) -> bool {
        match self.lineage_population.get_mut(cell) {
            Some(arena) => arena.set(slot, Stock::genesis(value)),
            None => false,
        }
    }
}

/// Map a [`CellTransferError`] (the per-slice helper's error) into the population-level
/// [`PopTransferError`] for a same-cell transfer, tagging which cell/slots were involved.
fn pop_err_from_cell(
    from_cell: usize,
    to_cell: usize,
) -> impl Fn(CellTransferError) -> PopTransferError {
    move |e| match e {
        // The population path passes a concrete slice to `transfer_in_slice`, which never produces a
        // registry-level `UnregisteredInvariant` (that arises only in `Reservoirs::transfer_arm`). It
        // is mapped here for exhaustiveness/totality (NF-7) — structurally unreachable on this path —
        // to the closest population category (a slot category bug), never a panic.
        CellTransferError::UnregisteredInvariant { .. } => PopTransferError::SlotOutOfRange {
            cell: from_cell,
            slot: 0,
            cap: K,
        },
        CellTransferError::SelfTransfer { index } => PopTransferError::SelfTransfer {
            cell: from_cell,
            slot: index,
        },
        CellTransferError::IndexOutOfRange { from, to, len } => {
            // `from`/`to` here are SLOT indices within the single (same) cell.
            let (cell, slot) = if from >= len {
                (from_cell, from)
            } else {
                (to_cell, to)
            };
            PopTransferError::SlotOutOfRange {
                cell,
                slot,
                cap: len,
            }
        }
        CellTransferError::Conserve(c) => PopTransferError::Conserve(c),
    }
}

/// Deterministic, order-preserving re-pack of a per-(cell, civ) `SoA` array when `n_civ` grows by one
/// (M7E-GENESIS, OD-8). Reads the old array (linear stride `old_n_civ`, indexed `cell * old_n_civ +
/// civ`) and returns a new array of the new shape `n_cells * new_n_civ` with every existing
/// `(cell, civ)` value re-positioned to `cell * new_n_civ + civ` and the new civ's column (the highest
/// index) left at the genesis `default`. Pure (no RNG, canonical index order), total (out-of-range
/// reads/writes are no-ops, NF-7) — so re-running yields the byte-identical grown array.
fn repack_per_cell_civ<T: Clone>(
    old: &[T],
    n_cells: usize,
    old_n_civ: usize,
    new_n_civ: usize,
    default: &T,
) -> Vec<T> {
    let mut out = vec![default.clone(); n_cells.saturating_mul(new_n_civ)];
    for cell in 0..n_cells {
        for civ in 0..old_n_civ {
            // Preserve (cell, civ) -> value: read old linear slot, write the new linear slot.
            if let Some(v) = old.get(cell * old_n_civ + civ) {
                if let Some(dst) = out.get_mut(cell * new_n_civ + civ) {
                    *dst = v.clone();
                }
            }
        }
        // The new civ's column keeps `default` from the fill above.
    }
    out
}

/// Deterministic, order-preserving re-pack of a per-civ-PAIR matrix (indexed `a * n_civ + b`) when
/// `n_civ` grows: every existing `(a, b)` value moves to `a * new_n_civ + b`, the new rows/columns
/// stay at `default`. Pure and total (out-of-range reads/writes are no-ops, NF-7).
fn repack_per_pair<T: Clone>(old: &[T], old_n_civ: usize, new_n_civ: usize, default: &T) -> Vec<T> {
    let mut out = vec![default.clone(); new_n_civ.saturating_mul(new_n_civ)];
    for a in 0..old_n_civ {
        for b in 0..old_n_civ {
            if let Some(v) = old.get(a * old_n_civ + b) {
                if let Some(dst) = out.get_mut(a * new_n_civ + b) {
                    *dst = v.clone();
                }
            }
        }
    }
    out
}

/// The conserved invariant the P0 `nutrient` cell array contributes to (the "Per-cell available +
/// buried-nutrient stocks" reservoir maps onto [`Invariant::Phosphorus`]). The registry keys the
/// detached nutrient array under this invariant — no new variant is invented (D-018).
pub const NUTRIENT_INVARIANT: Invariant = Invariant::Phosphorus;

// --- Star-owned conserved-arm layout (D-015/D-018). The Energy + AngularMomentum invariants are
//     carried as SMALL fixed-shape arm vectors (a few named reservoirs each, NOT per-cell). The arm
//     indices below are STABLE positions in those vectors; the Star engine moves quantity between
//     them via the paired `transfer_arm`, and stages the Star→Interior tidal forcing via the
//     deferred accumulator (Interior commits it, D-018). ---

/// Number of named arms in the [`Invariant::Energy`] arm array.
pub const ENERGY_ARM_COUNT: usize = 5;
/// Energy arm index: the stellar/orbital mechanical-energy reservoir (Star-owned).
pub const ENERGY_ARM_ORBITAL: usize = 0;
/// Energy arm index: the spin (rotational) energy reservoir (Star-owned).
pub const ENERGY_ARM_SPIN: usize = 1;
/// Energy arm index: the interior-thermal reservoir the once-per-macro tidal transfer credits.
/// Star STAGES the forcing into this destination (via the deferred accumulator); **Interior**
/// executes the commit (D-018) — Star never moves quantity into it directly.
pub const ENERGY_ARM_INTERIOR_THERMAL: usize = 2;
/// Energy arm index: the radiogenic-inventory reservoir. Star SEEDS it at genesis; **Interior** is
/// the sole MOVER of radiogenic energy thereafter (D-018) — Star never debits/credits it post-genesis.
pub const ENERGY_ARM_RADIOGENIC: usize = 3;
/// Energy arm index: the TERMINAL radiative-escape sink (interior heat radiated to space — #45).
/// **Interior** is the sole MOVER (a paired `INTERIOR_THERMAL → ESCAPE` transfer), mirroring the
/// terminal [`VOLATILE_ARM_ESCAPE`] / [`REDOX_ARM_ESCAPE`] sinks. Closing the one-way interior heating:
/// before #45 `interior_thermal` only ever grew (tidal commit + radiogenic decay, no outflow); the
/// escape arm represents heat that has radiated out of the modeled system, so the Energy TOTAL still
/// closes (the heat is ACCOUNTED in the terminal arm, never deleted — NF-2). Genesis-zero.
pub const ENERGY_ARM_ESCAPE: usize = 4;

/// Number of named arms in the [`Invariant::AngularMomentum`] arm array.
pub const ANGMOM_ARM_COUNT: usize = 3;
/// `AngularMomentum` arm index: spin angular momentum (Star-owned).
pub const ANGMOM_ARM_SPIN: usize = 0;
/// `AngularMomentum` arm index: orbital angular momentum (Star-owned).
pub const ANGMOM_ARM_ORBITAL: usize = 1;
/// `AngularMomentum` arm index: per-companion source/sink angular momentum (Star-owned).
pub const ANGMOM_ARM_COMPANION: usize = 2;

// --- DEPTH-ROTATION: per-world genesis rotation endowment (used by `from_header`, gated on
//     `tide_lock_strength > 0`). Salts decorrelate the three per-world unit draws; the spans size the
//     genesis spin-energy / angular-momentum / companion budgets the planet-card + tide-lock read. ---
/// Salt for the per-world spin unit value (decorrelates it from the orbital / companion values).
const ROTATION_SALT_SPIN: u64 = 0x524F_545F_5350_4E31;
/// Salt for the per-world orbital-angular-momentum unit value.
const ROTATION_SALT_ORBITAL: u64 = 0x524F_545F_4F52_4231;
/// Salt for the per-world companion-angular-momentum (moon-count) unit value.
const ROTATION_SALT_COMPANION: u64 = 0x524F_545F_434D_5031;
/// Genesis spin-ENERGY span: `spin_energy ∈ [0, SPAN)`. Sized so the despun tail below climate's
/// `TIDE_LOCK_SPIN_THRESHOLD = 0.25` is ~`0.25/SPAN` of worlds (the rest rotate freely).
const ROTATION_SPIN_ENERGY_SPAN: f64 = 1.6;
/// Genesis spin-ANGULAR-MOMENTUM span (the planet-card obliquity numerator).
const ROTATION_SPIN_AM_SPAN: f64 = 1.0;
/// Genesis orbital-angular-momentum floor (keeps the obliquity denominator + orbital period finite).
const ROTATION_ORBITAL_AM_MIN: f64 = 0.5;
/// Genesis orbital-angular-momentum span.
const ROTATION_ORBITAL_AM_SPAN: f64 = 2.0;
/// Genesis companion-angular-momentum span (drives the planet-card moon count, `floor(0.1·L)`).
const ROTATION_COMPANION_AM_SPAN: f64 = 30.0;

/// A per-world unit value in `[0, 1)` — a pure, deterministic `SplitMix64` bit-mix of the seed + a salt
/// (NF-1: no RNG draw coordinate consumed, so no draw-schema move). Used to endow the genesis rotation
/// arms per world in [`WorldState::from_header`].
#[must_use]
fn unit_from_seed(seed: u64, salt: u64) -> f64 {
    let mut z = seed.wrapping_add(salt).wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    // Top 53 bits → a double in [0, 1); both operands are exactly representable, so the quotient is
    // a deterministic, platform-stable f64 (NF-1).
    #[allow(clippy::cast_precision_loss)]
    let num = (z >> 11) as f64;
    num / 9_007_199_254_740_992.0_f64 // 2^53
}

// --- Climate-owned conserved Volatile-arm layout (D-015/D-018). Climate is the SOLE MOVER of the
//     per-species Volatile escape arm: it transfers atmospheric volatile into the TERMINAL escape
//     sink (atmospheric escape to space), paired so Volatile closes per transition (AC-P1-01). ---

/// The primary volatile species index the Climate engine owns this wave (e.g. the principal
/// atmospheric volatile / solvent). A single named species suffices to exercise the per-species
/// Volatile escape arm pre-calibration (D-006); more species are a later (single-owner) extension.
pub const CLIMATE_VOLATILE_SPECIES: SpeciesId = SpeciesId(0);

/// The conserved [`Invariant`] the Climate Volatile escape arm contributes to — the primary volatile
/// species (no new variant is invented — D-018; `Invariant::Volatile(SpeciesId)` already exists).
pub const CLIMATE_VOLATILE_INVARIANT: Invariant = Invariant::Volatile(CLIMATE_VOLATILE_SPECIES);

/// Number of named arms in the Climate-owned [`Invariant::Volatile`] arm array.
pub const VOLATILE_ARM_COUNT: usize = 2;
/// Volatile arm index: the atmospheric volatile reservoir (Climate-owned). The escape flux debits it.
pub const VOLATILE_ARM_ATMOSPHERE: usize = 0;
/// Volatile arm index: the TERMINAL escape sink (atmospheric escape to space — [`ArmKind::Terminal`]).
/// Climate credits this destination with the escape flux (a paired move out of the atmosphere arm),
/// so the Volatile invariant closes (the terminal sink still participates in the global sum — D-018).
pub const VOLATILE_ARM_ESCAPE: usize = 1;

// --- Geology-DEEP-owned conserved-arm layout (D-015/D-018, ARCHITECTURE §4.2 "Engine 4 Geology —
//     deep (Slow)"). The Geology deep (slow) sub-component (Engine 4) is the SOLE COMMITTER of the
//     cross-tier deferred transfers the (intermediate) Geology surface sub-component ACCRUES over the
//     macro-step's fine sub-steps: Carbon (crust ↔ mantle-carbonate), Nitrogen (crustal ↔ mantle),
//     and a DEEP Volatile (surface ↔ mantle) exchange. Each is a SMALL fixed-shape arm vector (a few
//     named reservoirs, NOT per-cell). The arm indices below are STABLE positions in those vectors;
//     quantity moves between them ONLY via the paired `transfer_arm` / the deferred accumulator. No
//     new `Invariant` variant is invented (D-018 — Carbon / Nitrogen / Volatile(SpeciesId) already
//     exist in the frozen enum). ---

/// Number of named arms in the [`Invariant::Carbon`] arm array (Geology dual-tier: deep OWNS+commits
/// the `CRUST`/`MANTLE_CARBONATE` cells, the intermediate SURFACE sub-component OWNS+moves the
/// `ATM_CO2`/`BURIED_ORGANIC`/`BIOMASS` surface cells — DISJOINT single-writer cell sets per D-018).
/// Bumped from 2 → 5 by `P1-GEOLOGY-SURFACE`: deep's two cells + the three surface cells.
pub const CARBON_ARM_COUNT: usize = 5;
/// Carbon arm index: the crustal-carbon reservoir (DEEP-owned side of the crust↔mantle exchange — the
/// deep slow tier commits the cross-tier deferred Carbon transfer against this cell).
pub const CARBON_ARM_CRUST: usize = 0;
/// Carbon arm index: the mantle-carbonate reservoir (deep carbon, subducted/outgassed across the
/// crust↔mantle boundary by the deferred cross-rate the slow tier COMMITS — AC-MR-0d). DEEP-owned.
pub const CARBON_ARM_MANTLE_CARBONATE: usize = 1;
/// Carbon arm index: the atmospheric CO2 reservoir (SURFACE-owned). The surface Carbon loop moves
/// quantity atm-CO2 ↔ buried-organic ↔ biomass (photosynthetic drawdown / burial / outgassing).
pub const CARBON_ARM_ATM_CO2: usize = 2;
/// Carbon arm index: the buried-organic-carbon reservoir (SURFACE-owned). Organic carbon sequestered
/// out of the active surface loop (sedimentary burial). The Redox buried-organic arm shadows it (−).
pub const CARBON_ARM_BURIED_ORGANIC: usize = 3;
/// Carbon arm index: the standing-biomass reservoir (SURFACE-owned). Carbon held in living biomass —
/// fixed FROM atm-CO2, returned to atm-CO2 (respiration) or routed to buried-organic (burial).
pub const CARBON_ARM_BIOMASS: usize = 4;

/// Number of named arms in the [`Invariant::Nitrogen`] arm array (Geology-deep-owned).
pub const NITROGEN_ARM_COUNT: usize = 2;
/// Nitrogen arm index: the crustal-nitrogen reservoir (surface side of the deep exchange).
pub const NITROGEN_ARM_CRUST: usize = 0;
/// Nitrogen arm index: the mantle-nitrogen reservoir (deep side, exchanged across the boundary by the
/// deferred cross-rate the slow tier COMMITS — AC-MR-0d).
pub const NITROGEN_ARM_MANTLE: usize = 1;

/// The DEEP volatile species index the Geology-deep sub-component owns — DISTINCT from Climate's
/// [`CLIMATE_VOLATILE_SPECIES`] (`SpeciesId(0)`) so the per-invariant registry (keyed by [`Invariant`])
/// does NOT collide: Climate's atmospheric/escape arm is `Volatile(SpeciesId(0))`, the deep
/// surface↔mantle volatile exchange is `Volatile(SpeciesId(1))`. Two distinct registry entries, two
/// distinct invariants, two distinct closure checks — no shared arm, no second writer (D-018).
pub const DEEP_VOLATILE_SPECIES: SpeciesId = SpeciesId(1);

/// The conserved [`Invariant`] the Geology-deep volatile arm contributes to — the DEEP volatile
/// species (no new variant is invented — D-018; `Invariant::Volatile(SpeciesId)` already exists).
/// Distinct from [`CLIMATE_VOLATILE_INVARIANT`] (`Volatile(SpeciesId(0))`).
pub const DEEP_VOLATILE_INVARIANT: Invariant = Invariant::Volatile(DEEP_VOLATILE_SPECIES);

/// Number of named arms in the Geology-deep [`Invariant::Volatile`] arm array.
pub const DEEP_VOLATILE_ARM_COUNT: usize = 2;
/// Deep-volatile arm index: the SURFACE volatile reservoir (the side the surface tier accrues FROM —
/// e.g. surface/ocean volatile available for subduction into the mantle).
pub const DEEP_VOLATILE_ARM_SURFACE: usize = 0;
/// Deep-volatile arm index: the MANTLE volatile reservoir (the deep side, exchanged across the
/// boundary by the deferred cross-rate the slow tier COMMITS bit-identically — AC-MR-0d).
pub const DEEP_VOLATILE_ARM_MANTLE: usize = 1;

// --- Geology-SURFACE-owned conserved-arm layout (D-015/D-018, ARCHITECTURE §4.2 "Engine 4 Geology —
//     surface (Intermediate)", SPEC §3.3). The intermediate SURFACE sub-component (`P1-GEOLOGY-SURFACE`,
//     a DISTINCT Engine ID from deep — OQ-P1-B / D-018) registers + moves the signed Redox loop. The
//     Carbon surface cells are appended to the SHARED Carbon arm above (deep owns CRUST/MANTLE, surface
//     owns ATM_CO2/BURIED_ORGANIC/BIOMASS — disjoint single-writer cell sets). Phosphorus available ↔
//     buried-nutrient moves WITHIN the existing per-cell `nutrient` array (registered Phosphorus —
//     NEVER terminal). No new `Invariant` variant is invented (D-018 — Carbon / Redox / Phosphorus
//     already exist in the frozen enum). ---

/// The conserved [`Invariant`] the Geology-surface signed redox loop contributes to (electron-
/// equivalents, SIGNED). No new variant is invented (D-018 — `Invariant::Redox` already exists).
pub const REDOX_INVARIANT: Invariant = Invariant::Redox;

/// Number of named arms in the [`Invariant::Redox`] arm array (Geology-surface-owned). The signed
/// electron-equivalent ledger: oxidizing (+), neutral (0), reducing (−) cells + a TERMINAL escape sink.
pub const REDOX_ARM_COUNT: usize = 6;
/// Redox arm index: atmospheric O2 — the OXIDIZING (+) reservoir. Sign convention: a POSITIVE balance
/// is oxidizing-equivalents. Biogenic O2 production credits this; oxidation of reduced species debits it.
pub const REDOX_ARM_ATM_O2: usize = 0;
/// Redox arm index: reduced gas (e.g. CH4 / H2) — a REDUCING (−) reservoir (held as a non-negative
/// magnitude of reducing-equivalents; the SIGN is carried by the convention, see `geology_surface`).
pub const REDOX_ARM_REDUCED_GAS: usize = 1;
/// Redox arm index: reduced crust — a REDUCING reservoir (ferrous/sulfide crustal equivalents), held
/// (like [`REDOX_ARM_REDUCED_GAS`]) as a NON-NEGATIVE MAGNITUDE of reducing-equivalents; the reducing
/// SIGN is carried by the convention, NOT by a negative balance. SIGN CONVENTION (frozen, identical in
/// `geology_surface`): reduced-crust is a non-negative STOCK of reducing crustal material that the
/// surface tier CONSUMES (oxidizes) by DEBITING it toward `0` — i.e. production DEPLETES it. Because the
/// stored balance stays `>= 0` and is drawn DOWN toward `0`, the "below `ε_depletion · R_max`" regime is
/// genuinely REACHABLE by the engine's own production moves (it is not an artefact of seeding it
/// negative). The AC-P1-02c depletion-terminal source: a reduced-crust drawn below the floor routes its
/// remaining (non-negative) balance to [`REDOX_ARM_ESCAPE`], landing at exactly `0`.
pub const REDOX_ARM_REDUCED_CRUST: usize = 2;
/// Redox arm index: oxidized mineral — the NEUTRAL (0) reservoir (the oxidized counterpart store). The
/// AC-P1-02c routing deliberately does NOT send depleted reduced-crust here (it goes to escape instead),
/// so the signed sum is preserved (oxidized-mineral is neutral, escape carries the reducing sign out).
pub const REDOX_ARM_OXIDIZED_MINERAL: usize = 3;
/// Redox arm index: buried organic — a REDUCING (−) reservoir shadowing [`CARBON_ARM_BURIED_ORGANIC`]
/// (buried organic carbon is reducing-equivalent stored out of the active loop).
pub const REDOX_ARM_BURIED_ORGANIC: usize = 4;
/// Redox arm index: the TERMINAL redox-escape sink ([`ages_conserve::ArmKind::Terminal`]) — the
/// declared destination of a depleted reduced-crust at the step-floor (AC-P1-02c). It participates in
/// the global SIGNED sum, so routing a reducing reservoir here PRESERVES the signed sum (vs sending it
/// to the neutral oxidized-mineral arm, which would NOT).
pub const REDOX_ARM_ESCAPE: usize = 5;

// --- Interior-owned conserved Silicate-arm layout (M7.6 DEPTH-INTERIOR). The Interior engine is the
//     SOLE MOVER of the felsic-differentiation flux: each macro step it transfers a small
//     `differentiation_rate`-gated amount of silicate mass from the MANTLE-silicate budget into the
//     CONTINENTAL-CRUST stock, PAIRED so the Silicate invariant closes per transition (the total =
//     the genesis sum, unchanged — differentiation REDISTRIBUTES, it never creates). No collision: a
//     NEW `Invariant::Silicate` variant (added to the frozen enum, conserve/reservoir.rs). ---

/// The conserved [`Invariant`] the Interior felsic-differentiation flux contributes to (M7.6
/// DEPTH-INTERIOR). A NEW frozen-enum variant — distinct from every existing invariant, so it gets
/// its OWN registry entry + its OWN per-transition closure check.
pub const SILICATE_INVARIANT: Invariant = Invariant::Silicate;

/// Number of named arms in the [`Invariant::Silicate`] arm array (Interior-owned).
pub const SILICATE_ARM_COUNT: usize = 2;
/// Silicate arm index: the MANTLE-silicate budget reservoir (the differentiation SOURCE). Felsic
/// differentiation DEBITS this toward the crust. Genesis-seeded with a non-zero budget (under the
/// `civ_rich` endowment lever) so there is mass to differentiate; provisional/Default genesis-zero.
pub const SILICATE_ARM_MANTLE_BUDGET: usize = 0;
/// Silicate arm index: the CONTINENTAL-CRUST stock reservoir (the differentiation DESTINATION). It
/// GROWS as felsic differentiation credits it from the mantle budget; `continental_area` reads
/// through it (a NON-conserved diagnostic derived from this conserved stock).
pub const SILICATE_ARM_CONTINENTAL_CRUST: usize = 1;

/// One registered conserved arm array inside a [`Reservoirs`] handle: the invariant it contributes to
/// and its detached per-cell [`Stock`] cells. PRIVATE — only reachable via the paired-`transfer`
/// [`Reservoirs::transfer_arm`] (D-011).
struct ArmEntry {
    inv: Invariant,
    cells: Vec<Stock>,
}

/// One deferred cross-tier accumulator (AC-MR-0d, ARCHITECTURE §4.1-B): the fine tier ACCRUES an
/// integrated `f64` amount for a paired `(from → to)` move within `inv`; the slow tier COMMITS it as
/// a paired transfer using this EXACT stored `f64` binding VERBATIM (never re-derived from arm
/// states). PRIVATE — built and grown only through [`Reservoirs::accrue_deferred`].
///
/// Derives `Clone`/`PartialEq`/`Debug` so it can live on the (Clone/PartialEq/Debug) [`WorldState`]
/// as the PERSISTED ledger (D-019): the host's read-old/write-new `next = committed.clone()` carries
/// it forward across tier firings, and `WorldState`'s structural equality covers it.
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, PartialEq, Debug)]
struct DeferredEntry {
    inv: Invariant,
    from: usize,
    to: usize,
    /// The accumulated integrated amount — stored verbatim and committed bit-identically.
    amount: f64,
}

/// The transfer-mediated handle over a [`WorldState`]'s conserved reservoir arm arrays, lent to an
/// engine for the duration of an `advance` (D-011 / D-015, ARCHITECTURE §3.7 / §4.1-B `Reservoirs`).
///
/// `Reservoirs` is fundamentally a transfer-mediated VIEW over `WorldState`'s conserved arrays. It is
/// a **per-invariant registry** (D-015): a private list of [`ArmEntry`]s, one per conserved invariant
/// present (P0 registers only the nutrient / [`Invariant::Phosphorus`] array; Wave-1+ engines will
/// register Energy/Carbon/Nitrogen/Redox/Volatile arms through the SAME mechanism). Both the registry
/// fields and the constructor are PRIVATE to this module, and a handle is built SOLELY inside
/// [`WorldState::with_reservoirs`]. A downstream crate (e.g. an engine) can therefore neither name the
/// inner cells, construct a `Reservoirs`, nor inject a foreign/forged token. The ONLY mutation routes
/// it exposes are the paired-`transfer`-mediated [`Reservoirs::transfer_arm`] (and its Phosphorus
/// specialization [`Reservoirs::transfer_cells`]) and the deferred [`Reservoirs::commit_deferred`];
/// reads go through [`Reservoirs::arms`] / [`Reservoirs::nutrient`] (`&[Stock]`, unwritable). There is
/// no index-assign / off-book write route, so the only way quantity moves is a closed paired flux
/// through [`ages_conserve::transfer`] (D-011 / AC-P0-06 preserved — the registry is a typed view, NOT
/// a new off-book route).
///
/// It is deliberately NOT `Clone`/`Copy`: the host lends exactly one handle per `advance` and takes it
/// back, so no engine can squirrel away a second copy to mutate after the closure check.
pub struct Reservoirs {
    /// The registered conserved arm arrays, one per live invariant. PRIVATE — the only reachable
    /// write is the paired [`Reservoirs::transfer_arm`]; there is no public constructor or index-
    /// assign route. Kept in a deterministic insertion order (P0: nutrient/Phosphorus only).
    arms: Vec<ArmEntry>,
    /// Pending cross-tier deferred accumulators (AC-MR-0d / D-019). PRIVATE — grown via
    /// [`Reservoirs::accrue_deferred`], drained by [`Reservoirs::commit_deferred`]. This is LENT from
    /// the committed [`WorldState::deferred`] ledger for the duration of the firing (detached via
    /// `mem::take` and written back on reattach by [`WorldState::with_reservoirs`]), so an accrual
    /// PERSISTS across tier firings within one macro step (the D-019 fix — it is NO LONGER rebuilt
    /// empty per firing).
    deferred: Vec<DeferredEntry>,
    /// The committed cell count (`== WorldState::n_cells` of the lending world).
    n_cells: usize,
}

impl Reservoirs {
    /// Index of the registered [`ArmEntry`] for `inv`, if present (linear scan over the small
    /// per-invariant registry — deterministic, no `HashMap` iteration order).
    fn arm_index(&self, inv: Invariant) -> Option<usize> {
        self.arms.iter().position(|a| a.inv == inv)
    }

    /// Move `amount` of conserved quantity from arm cell `from` to arm cell `to` WITHIN one
    /// invariant's registered array, routed through the single paired [`ages_conserve::transfer`]
    /// primitive (D-011 / D-015). This is the generalized [`Reservoirs::transfer_cells`].
    ///
    /// It obtains two **disjoint** `&mut Stock` via [`slice::split_at_mut`] and hands them to
    /// `transfer`, so the debit and credit are the identical bit pattern (a closed paired flux). There
    /// is no index-assign route, so an engine cannot duplicate or fabricate quantity off-book.
    ///
    /// Total / no-panic (NF-7): an unregistered invariant, out-of-range `from`/`to`, and the
    /// degenerate `from == to` are returned as values, never a panic.
    ///
    /// # Errors
    ///
    /// - [`CellTransferError::UnregisteredInvariant`] when `inv` has no registered arm array.
    /// - [`CellTransferError::SelfTransfer`] when `from == to`.
    /// - [`CellTransferError::IndexOutOfRange`] when `from` or `to` is `>=` the arm length.
    /// - [`CellTransferError::Conserve`] wrapping any error [`ages_conserve::transfer`] returns.
    pub fn transfer_arm(
        &mut self,
        inv: Invariant,
        from: usize,
        to: usize,
        amount: f64,
    ) -> Result<TransferReceipt, CellTransferError> {
        let idx = self
            .arm_index(inv)
            .ok_or(CellTransferError::UnregisteredInvariant { inv })?;
        transfer_in_slice(&mut self.arms[idx].cells, from, to, amount)
    }

    /// Read-only view of one invariant's registered arm array (no write route — D-011). Returns an
    /// empty slice for an unregistered invariant (total, no panic).
    #[must_use]
    pub fn arms(&self, inv: Invariant) -> &[Stock] {
        match self.arm_index(inv) {
            Some(idx) => &self.arms[idx].cells,
            None => &[],
        }
    }

    /// The registered invariants, in deterministic registry order (the host iterates these to run the
    /// per-invariant closure check — D-015).
    #[must_use]
    pub fn invariants(&self) -> Vec<Invariant> {
        self.arms.iter().map(|a| a.inv).collect()
    }

    /// ACCRUE an integrated `f64` `amount` for a deferred cross-tier paired `(from → to)` move within
    /// `inv` (AC-MR-0d, ARCHITECTURE §4.1-B). The fine tier calls this over the macro-step's sub-steps;
    /// repeated accruals for the same `(inv, from, to)` add to ONE stored accumulator. The slow tier
    /// later commits the EXACT stored `f64` VERBATIM via [`Reservoirs::commit_deferred`] — it is NEVER
    /// re-derived from arm states (re-derivation would break bit-identity through `canonical_sum`
    /// ordering). Total / no-panic: a non-finite `amount` is ignored (the commit refuses non-finite).
    pub fn accrue_deferred(&mut self, inv: Invariant, from: usize, to: usize, amount: f64) {
        // Match the documented contract: a non-finite amount is IGNORED here (a no-op), so a NaN/∞
        // cannot poison the accumulator and fail a LATER legitimate commit. (A non-finite move is also
        // refused at commit time by `transfer`, but filtering at accrual keeps the stored scalar clean.)
        if !amount.is_finite() {
            return;
        }
        if let Some(e) = self
            .deferred
            .iter_mut()
            .find(|e| e.inv == inv && e.from == from && e.to == to)
        {
            e.amount += amount;
        } else {
            self.deferred.push(DeferredEntry {
                inv,
                from,
                to,
                amount,
            });
        }
    }

    /// The pending deferred accrual for a `(inv, from, to)` triple, if any (read-only — lets the slow
    /// tier inspect the EXACT stored amount it will commit; AC-MR-0d bit-identity check).
    #[must_use]
    pub fn deferred_amount(&self, inv: Invariant, from: usize, to: usize) -> Option<f64> {
        self.deferred
            .iter()
            .find(|e| e.inv == inv && e.from == from && e.to == to)
            .map(|e| e.amount)
    }

    /// COMMIT every pending deferred accrual for `inv` as a paired [`ages_conserve::transfer`] using
    /// the EXACT stored `f64` binding VERBATIM (AC-MR-0d, ARCHITECTURE §4.1-B). The committed deferred
    /// entries for `inv` are drained. The stored amount feeds BOTH legs of `transfer`, so the
    /// slow-tier debit equals the fine-tier accumulator's stored amount BIT-IDENTICALLY.
    ///
    /// Total / no-panic (NF-7): an unregistered invariant or out-of-range arm index is returned as a
    /// value. Atomic-per-entry: each SUCCESSFULLY committed entry is a closed paired flux. On the FIRST
    /// error the offending entry is DROPPED (its staged amount discarded — a non-committable amount,
    /// e.g. non-finite/negative, is not retried, so it cannot poison later commits), and the remaining
    /// not-yet-applied entries for `inv` are left PENDING (the loop stops at the first error). The
    /// erroring case is unreachable from the current staging path (Star stages a finite non-negative
    /// tidal amount; non-finite is already filtered at `accrue_deferred`).
    ///
    /// # Errors
    ///
    /// Returns the first [`CellTransferError`] a committed entry produces (see [`transfer_arm`]).
    pub fn commit_deferred(&mut self, inv: Invariant) -> Result<(), CellTransferError> {
        // Drain the matching entries in deterministic order; apply each VERBATIM.
        let mut i = 0;
        while i < self.deferred.len() {
            if self.deferred[i].inv == inv {
                let e = self.deferred.remove(i);
                // The STORED `e.amount` feeds the paired transfer VERBATIM (one binding, both legs).
                self.transfer_arm(e.inv, e.from, e.to, e.amount)?;
            } else {
                i += 1;
            }
        }
        Ok(())
    }

    /// Move `amount` of conserved quantity from nutrient cell `from` to nutrient cell `to`, routed
    /// through the single paired [`ages_conserve::transfer`] primitive (D-011). The Phosphorus
    /// specialization of [`Reservoirs::transfer_arm`] — the P0 nutrient write route.
    ///
    /// # Errors
    ///
    /// As [`Reservoirs::transfer_arm`] for [`NUTRIENT_INVARIANT`] (Phosphorus).
    pub fn transfer_cells(
        &mut self,
        from: usize,
        to: usize,
        amount: f64,
    ) -> Result<TransferReceipt, CellTransferError> {
        self.transfer_arm(NUTRIENT_INVARIANT, from, to, amount)
    }

    /// Read-only view of the per-cell nutrient reservoir (no write route — D-011). The Phosphorus
    /// specialization of [`Reservoirs::arms`].
    #[must_use]
    pub fn nutrient(&self) -> &[Stock] {
        self.arms(NUTRIENT_INVARIANT)
    }

    /// The committed cell count (`== WorldState::n_cells`).
    #[must_use]
    pub fn n_cells(&self) -> usize {
        self.n_cells
    }
}

/// Move `amount` between two distinct, in-range cells of a `Stock` slice via the single paired
/// [`ages_conserve::transfer`] primitive (D-011). Used by [`Reservoirs::transfer_cells`] so there is
/// ONE split-and-transfer implementation.
///
/// Total / no-panic (NF-7): out-of-range and `from == to` are returned as values.
fn transfer_in_slice(
    cells: &mut [Stock],
    from: usize,
    to: usize,
    amount: f64,
) -> Result<TransferReceipt, CellTransferError> {
    let len = cells.len();
    if from >= len || to >= len {
        return Err(CellTransferError::IndexOutOfRange { from, to, len });
    }
    if from == to {
        return Err(CellTransferError::SelfTransfer { index: from });
    }
    // split_at_mut to obtain two disjoint &mut Stock without unsafe and without panicking: the bounds
    // were checked above, and from != to, so exactly one of the two arms lies on each side of the
    // split.
    let (lo, hi) = if from < to {
        let (left, right) = cells.split_at_mut(to);
        (&mut left[from], &mut right[0])
    } else {
        let (left, right) = cells.split_at_mut(from);
        (&mut right[0], &mut left[to])
    };
    transfer(lo, hi, amount).map_err(CellTransferError::Conserve)
}

/// A returnable error from [`Reservoirs::transfer_cells`] (failures-as-values, NF-7 — never a panic).
///
/// D-011: the cell-level transfer adds two totality guards (self-transfer, out-of-range) on top of
/// whatever [`ages_conserve::transfer`] itself can refuse (a non-finite/negative amount).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CellTransferError {
    /// The requested [`Invariant`] has no registered arm array in this [`Reservoirs`] handle (D-015).
    /// A move/commit against an invariant the world does not carry is a category bug, surfaced as a
    /// value (NF-7), never a silent no-op that could hide a mis-keyed transfer.
    UnregisteredInvariant {
        /// The invariant with no registered arm array.
        inv: Invariant,
    },
    /// `from == to`: a cell cannot transfer to itself (an unpaired no-op, refused as a category bug).
    SelfTransfer {
        /// The offending cell index.
        index: usize,
    },
    /// `from` or `to` was out of range for the per-cell array of length `len`.
    IndexOutOfRange {
        /// The requested source cell.
        from: usize,
        /// The requested destination cell.
        to: usize,
        /// The array length (`== n_cells`).
        len: usize,
    },
    /// The underlying paired [`ages_conserve::transfer`] refused the move (e.g. non-finite amount).
    Conserve(ConserveError),
}

/// A returnable error from [`WorldState::transfer_population`] (failures-as-values, NF-7 — never a
/// panic).
///
/// D-011: the per-(cell, slot) population transfer adds totality guards (self-transfer, cell- and
/// slot-out-of-range) on top of whatever [`ages_conserve::transfer`] itself can refuse (a
/// non-finite/negative amount).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PopTransferError {
    /// `from == to` (same cell AND same slot): a slot cannot transfer to itself (an unpaired no-op,
    /// refused as a category bug).
    SelfTransfer {
        /// The offending cell index.
        cell: usize,
        /// The offending slot index.
        slot: usize,
    },
    /// `from_cell` or `to_cell` was out of range for the per-cell population array of length
    /// `n_cells`.
    CellOutOfRange {
        /// The requested source cell.
        from_cell: usize,
        /// The requested destination cell.
        to_cell: usize,
        /// The cell count (`== n_cells`).
        n_cells: usize,
    },
    /// A slot index was out of range for its cell's fixed-`K` population arena.
    SlotOutOfRange {
        /// The cell whose slot was out of range.
        cell: usize,
        /// The offending slot index.
        slot: usize,
        /// The per-cell slot cap (`== K`).
        cap: usize,
    },
    /// The underlying paired [`ages_conserve::transfer`] refused the move (e.g. non-finite amount).
    Conserve(ConserveError),
}

/// Seed a zero-valued [`Stock`] for the genesis state — the world-init conservation baseline.
///
/// D-010 (decided production path): the genesis reservoir endowment at *t = 0* is constructed via
/// `ages-conserve`'s PRODUCTION [`ages_conserve::Stock::genesis`] ctor. A reservoir array must EXIST
/// before the first [`ages_conserve::transfer`] can debit/credit it, and AC-P0-06 forbids off-book
/// **mutation** mid-run, NOT construction at world-init — so this is the decided, legitimate path
/// (no `testonly` feature; no production crate enables it). The returned `Stock` still has no `pub`
/// write route, so the mutation invariant is intact; this is the single place world constructs a
/// genesis `Stock`, and all later changes go through [`ages_conserve::transfer`].
#[must_use]
fn seed_zero_stock() -> Stock {
    Stock::genesis(0.0)
}

#[cfg(test)]
#[allow(clippy::float_cmp, clippy::expect_used)]
mod tests {
    use super::*;
    use ages_constants::ConstantsTable;
    use ages_grid::Grid;

    fn header_for(n_cells: u32) -> Header {
        let mut c = ConstantsTable::provisional();
        c.n_cells_default = n_cells;
        Header::new(1, c, 1.0)
    }

    #[test]
    fn from_header_sizes_per_cell_arrays_to_n_cells() {
        // WorldState construction from a Header: every per-cell SoA array is length n_cells.
        let header = header_for(42);
        let ws = WorldState::from_header(&header);
        assert_eq!(ws.n_cells, 42);
        assert_eq!(ws.insolation.len(), 42);
        assert_eq!(ws.surface_temp.len(), 42);
        assert_eq!(ws.nutrient().len(), 42);
        assert_eq!(ws.biosphere.len(), 42);
        // No civilizations at genesis ⇒ the per-(cell,civ) arena is empty.
        assert_eq!(ws.n_civ, 0);
        assert_eq!(ws.knowledge.len(), 0);
    }

    #[test]
    fn from_header_agrees_with_a_grid_built_from_the_same_header() {
        // The cell count the header records is the same the Grid clamps to, so the SoA arrays line
        // up with the grid's stable cell index (ARCHITECTURE §3.2 / §3.5).
        let header = header_for(128);
        let grid = Grid::new(header.grid.n_cells as usize, header.grid.planet_radius);
        let ws = WorldState::from_header(&header);
        assert_eq!(ws.n_cells, grid.n_cells());
    }

    #[test]
    fn arenas_are_sized_to_the_caps() {
        // Bounded-entity arenas are sized to the type-level caps (= the constants table caps).
        let header = header_for(4);
        let ws = WorldState::from_header(&header);
        assert_eq!(ws.figures.capacity(), FIGURE_CAP);
        // Each per-cell lineage arena is fixed-K.
        for cell in &ws.biosphere {
            assert_eq!(cell.capacity(), K);
        }
        // A knowledge arena (built directly, since n_civ==0 at genesis) is fixed H/E/D.
        let ka = KnowledgeArena::<H, MAX_EDGES, MAX_DERIVED_CHANNELS>::empty();
        assert_eq!(ka.nodes.capacity(), H);
        assert_eq!(ka.edges.capacity(), MAX_EDGES);
        assert_eq!(ka.derived.capacity(), MAX_DERIVED_CHANNELS);
    }

    #[test]
    fn knowledge_arena_sized_to_cell_times_civ() {
        let ws = WorldState::with_dims(5, 3);
        assert_eq!(ws.knowledge.len(), 15);
        assert_eq!(ws.biosphere.len(), 5);
        assert_eq!(ws.nutrient().len(), 5);
    }

    #[test]
    fn engine6_science_descriptor_fields_genesis_default() {
        // M4/P2 (D-031): the engine-6 per-cell science/mind descriptor SoA fields are sized to
        // n_cells and genesis-defaulted to empty / `None` / 0.0 (the D-016 discipline) so the
        // accepted byte-identity tests stay unchanged; the Science engine writes them later.
        let ws = WorldState::with_dims(5, 0);
        assert_eq!(ws.sense_modalities.len(), 5);
        assert_eq!(ws.body_size.len(), 5);
        assert_eq!(ws.body_plan.len(), 5);
        assert_eq!(ws.metabolic_tempo.len(), 5);
        assert_eq!(ws.manipulator_capability.len(), 5);
        assert_eq!(ws.mind_type.len(), 5);
        assert!(ws
            .sense_modalities
            .iter()
            .all(|&s| s == SenseModalitySet::EMPTY));
        assert!(ws.body_size.iter().all(|&b| b == BodySizeClass::None));
        assert!(ws.body_plan.iter().all(|&b| b == BodyPlan::None));
        assert!(ws
            .metabolic_tempo
            .iter()
            .all(|&t| t == MetabolicTempo::None));
        assert!(ws.manipulator_capability.iter().all(|&m| m == 0.0));
        assert!(ws.mind_type.iter().all(|&m| m == MindType::None));
    }

    #[test]
    fn p3_social_layer_soa_fields_genesis_default_and_key_correctly() {
        // M5/P3 (D-039): the P3 social-layer SoA fields are genesis-defaulted (EMPTY / 0.0 — the
        // D-016 discipline) so accepted byte-identity tests stay unchanged, and keyed per the FROZEN
        // D-039/OQ-P3-C map: belief / tech_capability / inheritance are PER-(cell,civ) (n_cells*n_civ),
        // civ_state is PER-CIV (n_civ), social_mortality is the PER-CELL named-term carrier (n_cells).
        let ws = WorldState::with_dims(5, 3);
        assert_eq!(ws.belief.len(), 15);
        assert_eq!(ws.tech_capability.len(), 15);
        assert_eq!(ws.inheritance.len(), 15);
        assert_eq!(ws.civ_state.len(), 3);
        assert_eq!(ws.social_mortality.len(), 5);
        assert!(ws.belief.iter().all(|&b| b == BeliefDescriptor::EMPTY));
        assert!(ws
            .tech_capability
            .iter()
            .all(|&t| t == TechCapabilitySet::EMPTY));
        assert!(ws
            .inheritance
            .iter()
            .all(|&m| m == InheritanceDescriptor::EMPTY));
        assert!(ws.civ_state.iter().all(|&c| c == CivState::EMPTY));
        assert!(ws.social_mortality.iter().all(|&s| s == 0.0));
        // No civilizations at genesis ⇒ the per-(cell,civ) + per-civ P3 arrays are empty (only the
        // per-CELL social-mortality carrier is non-empty), so P0/P1/P2 worlds carry no P3 state.
        let g = WorldState::with_dims(4, 0);
        assert_eq!(g.belief.len(), 0);
        assert_eq!(g.tech_capability.len(), 0);
        assert_eq!(g.inheritance.len(), 0);
        assert_eq!(g.civ_state.len(), 0);
        assert_eq!(g.social_mortality.len(), 4);
    }

    #[test]
    fn tech_capability_set_bits_are_bounded_by_the_basis() {
        // NF-3: the realized-capability set is a fixed-width bitset (the array bound IS the basis); an
        // out-of-range bit query is a total `false`, never an OOB index.
        let mut set = TechCapabilitySet::EMPTY;
        assert!(!set.has(0));
        // Realize bit 5 by hand (the engine writes these; here we exercise the bounds).
        set.bits[0] |= 1 << 5;
        assert!(set.has(5));
        assert!(!set.has(6));
        // Out-of-range (>= TECH_CAPABILITY_BASIS) is a total `false`, never a panic (NF-7).
        assert!(!set.has(TECH_CAPABILITY_BASIS));
        assert!(!set.has(usize::MAX));
    }

    #[test]
    fn figure_state_payload_grew_and_stays_a_copy_pod() {
        // M5/P3 (D-039): the Civilizations figures-cast payload grew (role / prominence / promoted_at)
        // and stays a `Copy` POD over ids + small enums (no `Stock` — NON-conserved, hard-capped).
        let f = FigureState {
            civ: 2,
            content_key: 7,
            promoted_at: 99,
            role: FigureRole::Founder,
            prominence: FigureProminence::Epochal,
        };
        let copy = f; // Copy, not move.
        assert_eq!(copy, f);
        assert_eq!(FigureState::default().role, FigureRole::None);
        assert_eq!(FigureState::default().prominence, FigureProminence::None);
        // A retired figure still references the record by an integer ref, never a pointer.
        let slot = FigureSlot::Live(f);
        assert_eq!(slot, FigureSlot::Live(copy));
    }

    #[test]
    fn caps_match_detects_p3_cap_drift() {
        // M5/P3 (D-039): if a P3 social-layer cap drifts from the const generics, caps_match reports
        // false (not a panic) — the type pins the shape, the runtime check pins the values.
        let mut c = ConstantsTable::provisional();
        c.caps.civ_ceiling += 1;
        let header = Header::new(1, c, 1.0);
        assert!(!WorldState::caps_match(&header));
    }

    #[test]
    fn caps_match_the_provisional_table() {
        // The const generics chosen here equal the fingerprinted table's caps (ARCHITECTURE §6).
        let header = header_for(8);
        assert!(WorldState::caps_match(&header));
    }

    #[test]
    fn caps_match_detects_drift() {
        // If the table's caps drift from the const generics, caps_match reports false (not a panic).
        let mut c = ConstantsTable::provisional();
        c.caps.figure_cap += 1;
        let header = Header::new(1, c, 1.0);
        assert!(!WorldState::caps_match(&header));
    }

    #[test]
    fn reservoir_cells_are_stocks_seeded_to_zero() {
        // The conserved-reservoir cell array holds Stock (never bare f64), seeded to the genesis
        // zero balance — all later change must go through transfer (AC-P0-06 sibling).
        let ws = WorldState::with_dims(3, 0);
        for s in ws.nutrient() {
            assert_eq!(s.value(), 0.0);
        }
    }

    #[test]
    fn population_cells_are_stocks_seeded_to_zero() {
        // D-011: the per-(cell, slot) population reservoir is its OWN encapsulated array (pulled out
        // of LineageSlot), one fixed-K arena per cell, every slot seeded to the genesis zero balance.
        let ws = WorldState::with_dims(3, 0);
        assert_eq!(ws.lineage_population().len(), 3);
        for cell in ws.lineage_population() {
            assert_eq!(cell.capacity(), K);
            for stock in cell {
                assert_eq!(stock.value(), 0.0);
            }
        }
    }

    #[test]
    fn transfer_population_moves_and_conserves_cross_cell() {
        // D-011: the ONLY write route moves quantity per (cell, slot), possibly cross-cell, via a
        // single paired `transfer` (debit == credit). Seed a non-zero source via genesis, then move.
        let mut ws = WorldState::with_dims(2, 0);
        // Seed slot (0,3) to 10.0 by moving from a fresh genesis donor through the only write route,
        // then verify a cross-cell move conserves the global total.
        ws.lineage_population[0].set(3, Stock::genesis(10.0));
        let before: f64 = ws
            .lineage_population()
            .iter()
            .flat_map(|c| c.iter())
            .map(Stock::value)
            .sum();
        let r = ws.transfer_population((0, 3), (1, 7), 4.0);
        assert!(r.is_ok(), "in-range paired move must succeed: {r:?}");
        assert_eq!(ws.lineage_population()[0][3].value(), 6.0);
        assert_eq!(ws.lineage_population()[1][7].value(), 4.0);
        let after: f64 = ws
            .lineage_population()
            .iter()
            .flat_map(|c| c.iter())
            .map(Stock::value)
            .sum();
        assert_eq!(before, after, "paired transfer conserves the global total");
    }

    #[test]
    fn transfer_population_moves_and_conserves_same_cell() {
        // Same-cell move: both slots live in one arena, routed through the shared slice helper.
        let mut ws = WorldState::with_dims(1, 0);
        ws.lineage_population[0].set(0, Stock::genesis(5.0));
        assert!(ws.transfer_population((0, 0), (0, 2), 2.0).is_ok());
        assert_eq!(ws.lineage_population()[0][0].value(), 3.0);
        assert_eq!(ws.lineage_population()[0][2].value(), 2.0);
    }

    #[test]
    fn transfer_population_rejects_self_transfer_and_out_of_range() {
        // NF-7: the degenerate `from == to` and out-of-range cell/slot are returned as values.
        let mut ws = WorldState::with_dims(2, 0);
        assert_eq!(
            ws.transfer_population((0, 1), (0, 1), 1.0),
            Err(PopTransferError::SelfTransfer { cell: 0, slot: 1 })
        );
        assert_eq!(
            ws.transfer_population((0, 0), (2, 0), 1.0),
            Err(PopTransferError::CellOutOfRange {
                from_cell: 0,
                to_cell: 2,
                n_cells: 2,
            })
        );
        // Slot out of range, same-cell path (routed through the per-slice helper's mapping).
        assert_eq!(
            ws.transfer_population((0, 0), (0, K), 1.0),
            Err(PopTransferError::SlotOutOfRange {
                cell: 0,
                slot: K,
                cap: K,
            })
        );
        // Slot out of range, cross-cell path (the explicit `get_mut` bounds check).
        assert_eq!(
            ws.transfer_population((0, K), (1, 0), 1.0),
            Err(PopTransferError::SlotOutOfRange {
                cell: 0,
                slot: K,
                cap: K,
            })
        );
    }

    #[test]
    fn transfer_population_rejects_non_finite_amount() {
        // A non-finite/negative amount is refused by the underlying `transfer`, surfaced as Conserve.
        let mut ws = WorldState::with_dims(2, 0);
        let r = ws.transfer_population((0, 0), (1, 0), f64::NAN);
        assert!(matches!(r, Err(PopTransferError::Conserve(_))));
    }

    #[test]
    fn with_reservoirs_preserves_len_invariant_round_trip() {
        // M1: the with_reservoirs round-trip is same-length by construction — nutrient().len() ==
        // n_cells holds before, during (via the handle), and after, even across a transfer.
        let mut ws = WorldState::with_dims(4, 0);
        assert_eq!(ws.nutrient().len(), ws.n_cells);
        ws.with_reservoirs(|next, arms| {
            // While inside, `next`'s own nutrient slice is detached (empty) and the handle owns the
            // n_cells-length array (Mi2: read committed nutrient via `arms`, never `next`).
            assert!(next.nutrient().is_empty());
            assert_eq!(arms.nutrient().len(), arms.n_cells());
            assert_eq!(arms.n_cells(), 4);
            // A paired transfer does not change the cell count.
            assert!(arms.transfer_cells(0, 1, 1.0).is_ok());
            assert_eq!(arms.nutrient().len(), 4);
        });
        // After: the SAME cells are reattached, invariant restored.
        assert_eq!(ws.nutrient().len(), ws.n_cells);
        assert_eq!(ws.nutrient().len(), 4);
    }

    #[test]
    fn with_reservoirs_returns_closure_result_and_reattaches_on_err_path() {
        // M1/B1: f's result is returned unchanged and the cells are reattached on every return path
        // of f (including an Err-returning closure — there is no panic path).
        let mut ws = WorldState::with_dims(2, 0);
        let r: Result<(), &str> = ws.with_reservoirs(|_next, _arms| Err("boom"));
        assert_eq!(r, Err("boom"));
        // Reattached regardless of f's outcome.
        assert_eq!(ws.nutrient().len(), 2);
    }

    #[test]
    fn figures_cast_is_fixed_capacity_no_grow_route() {
        // BOUNDED-GROWTH structural test: the figures cast cannot grow past FIGURE_CAP. There is no
        // push/insert/extend; the only "grow" route is an out-of-range index, which is a no-op
        // (returns false / None), NEVER an append (ARCHITECTURE §6, NF-3).
        let mut ws = WorldState::with_dims(1, 0);
        let cap = ws.figures.capacity();
        // A set AT the cap fails (index == cap is out of range) and does NOT grow the arena.
        let grew = ws.figures.set(cap, FigureSlot::Empty);
        assert!(!grew);
        assert_eq!(
            ws.figures.capacity(),
            cap,
            "the cap is invariant; no grow route"
        );
        assert!(ws.figures.get(cap).is_none());
        // A set within range replaces in place (occupancy is slot state, not a length counter).
        assert!(ws.figures.set(0, FigureSlot::Retired(RecordRef(9))));
        assert_eq!(ws.figures[0], FigureSlot::Retired(RecordRef(9)));
    }

    #[test]
    fn lineage_slots_are_fixed_k_no_grow_route() {
        let ws = WorldState::with_dims(2, 0);
        let cell0 = &ws.biosphere[0];
        assert_eq!(cell0.capacity(), K);
        // Out-of-range read past the cap is None, never an extend.
        assert!(cell0.get(K).is_none());
    }

    // --- D-015: the per-invariant Reservoirs registry + deferred cross-tier commit. ---

    #[test]
    fn registry_registers_the_nutrient_phosphorus_arm() {
        // D-015: P0's nutrient array is registered under Phosphorus; the generalized `transfer_arm`
        // and the Phosphorus specialization `transfer_cells` move the SAME array.
        let mut ws = WorldState::with_dims(4, 0);
        ws.with_reservoirs(|_next, arms| {
            // The registry now carries the nutrient/Phosphorus arm plus the Star-owned Energy +
            // AngularMomentum arms, the Climate-owned Volatile arm, and the Geology-deep-owned Carbon /
            // Nitrogen / deep-Volatile arms (D-015/D-018), in deterministic registration order.
            assert_eq!(
                arms.invariants(),
                vec![
                    NUTRIENT_INVARIANT,
                    Invariant::Energy,
                    Invariant::AngularMomentum,
                    CLIMATE_VOLATILE_INVARIANT,
                    Invariant::Carbon,
                    Invariant::Nitrogen,
                    DEEP_VOLATILE_INVARIANT,
                    Invariant::Redox,
                    SILICATE_INVARIANT,
                ]
            );
            assert_eq!(arms.arms(NUTRIENT_INVARIANT).len(), 4);
            // The Phosphorus specialization and the generalized route agree (same array).
            assert_eq!(arms.arms(NUTRIENT_INVARIANT).len(), arms.nutrient().len());
            // A generalized paired move within Phosphorus conserves the pair.
            let before: f64 = arms.arms(NUTRIENT_INVARIANT).iter().map(Stock::value).sum();
            arms.transfer_arm(NUTRIENT_INVARIANT, 0, 1, 2.5)
                .expect("paired arm move conserves");
            let after: f64 = arms.arms(NUTRIENT_INVARIANT).iter().map(Stock::value).sum();
            assert_eq!(before, after);
            assert_eq!(arms.arms(NUTRIENT_INVARIANT)[1].value(), 2.5);
        });
    }

    #[test]
    fn transfer_arm_rejects_unregistered_invariant() {
        // NF-7: a move against an invariant with no registered arm array is a returned value (an
        // engine cannot silently mis-key a transfer to a non-present arm).
        let mut ws = WorldState::with_dims(2, 0);
        ws.with_reservoirs(|_next, arms| {
            // A Volatile species the world does NOT carry is unregistered (Phosphorus/Energy/
            // AngularMomentum/the two registered Volatile species/Carbon/Nitrogen/Redox ARE registered;
            // an out-of-range species id is not).
            let unregistered = Invariant::Volatile(SpeciesId(99));
            assert!(matches!(
                arms.transfer_arm(unregistered, 0, 1, 1.0),
                Err(CellTransferError::UnregisteredInvariant { inv })
                    if inv == unregistered
            ));
            // An unregistered invariant reads as an empty arm slice (total, no panic).
            assert!(arms.arms(unregistered).is_empty());
        });
    }

    #[test]
    fn registry_registers_the_climate_volatile_escape_arm() {
        // D-015/D-018: the Climate-owned Volatile arm (atmosphere + TERMINAL escape sink) is registered
        // and paired-transfer-only. A paired atmosphere→escape move conserves the Volatile sum
        // bit-identically (AC-P1-01), and the terminal sink participates in the global sum.
        let mut ws = WorldState::with_dims(3, 0);
        // Seed the atmosphere arm by debiting the escape sink (positivity is upstream).
        ws.with_reservoirs(|_next, arms| {
            arms.transfer_arm(
                CLIMATE_VOLATILE_INVARIANT,
                VOLATILE_ARM_ESCAPE,
                VOLATILE_ARM_ATMOSPHERE,
                10.0,
            )
            .expect("seed atmosphere");
        });
        assert_eq!(ws.volatile_arms().len(), VOLATILE_ARM_COUNT);
        assert_eq!(
            ws.volatile_arms()[VOLATILE_ARM_ATMOSPHERE].value(),
            10.0,
            "atmosphere seeded"
        );
        ws.with_reservoirs(|_next, arms| {
            let before: f64 = arms
                .arms(CLIMATE_VOLATILE_INVARIANT)
                .iter()
                .map(Stock::value)
                .sum();
            // The escape flux: atmosphere → terminal escape sink (paired).
            arms.transfer_arm(
                CLIMATE_VOLATILE_INVARIANT,
                VOLATILE_ARM_ATMOSPHERE,
                VOLATILE_ARM_ESCAPE,
                4.0,
            )
            .expect("paired escape move conserves");
            let after: f64 = arms
                .arms(CLIMATE_VOLATILE_INVARIANT)
                .iter()
                .map(Stock::value)
                .sum();
            assert_eq!(before.to_bits(), after.to_bits(), "Volatile sum conserved");
            // The atmosphere arm was debited the escape amount (10 - 4 = 6); the terminal escape sink
            // was credited the SAME amount (it started at -10 from the seeding debit, so -10 + 4 = -6).
            assert_eq!(
                arms.arms(CLIMATE_VOLATILE_INVARIANT)[VOLATILE_ARM_ATMOSPHERE].value(),
                6.0,
                "atmosphere debited the escape amount"
            );
            assert_eq!(
                arms.arms(CLIMATE_VOLATILE_INVARIANT)[VOLATILE_ARM_ESCAPE].value(),
                -6.0,
                "terminal escape sink credited the escape amount (paired)"
            );
        });
    }

    #[test]
    fn deferred_commit_transfers_the_stored_scalar_bit_identically() {
        // AC-MR-0d: the fine tier ACCRUES an integrated f64; the slow tier COMMITS it VERBATIM as a
        // paired transfer (one binding, both legs) — the committed debit equals the stored amount
        // BIT-IDENTICALLY, never re-derived from arm states.
        let mut ws = WorldState::with_dims(3, 0);
        ws.with_reservoirs(|_next, arms| {
            // Accrue over two "sub-steps" — the stored accumulator is the fine tier's own f64 sum.
            arms.accrue_deferred(NUTRIENT_INVARIANT, 0, 2, 0.1);
            arms.accrue_deferred(NUTRIENT_INVARIANT, 0, 2, 0.2);
            let stored = arms
                .deferred_amount(NUTRIENT_INVARIANT, 0, 2)
                .expect("a stored deferred accumulator");
            // The accumulator is the fine tier's f64 sum (0.1 + 0.2), stored verbatim.
            assert_eq!(stored.to_bits(), (0.1_f64 + 0.2_f64).to_bits());

            let before: f64 = arms.arms(NUTRIENT_INVARIANT).iter().map(Stock::value).sum();
            arms.commit_deferred(NUTRIENT_INVARIANT)
                .expect("deferred commit is a paired transfer");
            // The committed credit equals the STORED scalar bit-identically (verbatim, not re-summed).
            assert_eq!(
                arms.arms(NUTRIENT_INVARIANT)[2].value().to_bits(),
                stored.to_bits(),
                "the committed amount is the stored f64 VERBATIM (AC-MR-0d bit-identity)"
            );
            assert_eq!(
                arms.arms(NUTRIENT_INVARIANT)[0].value().to_bits(),
                (-stored).to_bits()
            );
            // Paired => global sum unchanged; the deferred entry was drained.
            let after: f64 = arms.arms(NUTRIENT_INVARIANT).iter().map(Stock::value).sum();
            assert_eq!(before, after);
            assert!(arms.deferred_amount(NUTRIENT_INVARIANT, 0, 2).is_none());
        });
    }

    #[test]
    fn d019_deferred_ledger_persists_across_separate_with_reservoirs_scopes() {
        // D-019 (the substrate fix): a deferred accrual made in ONE `with_reservoirs` scope SURVIVES
        // into a SEPARATE later scope on the SAME committed `WorldState` (the ledger lives on
        // `WorldState`, not scope-local in `Reservoirs`). This is the world-layer proof that Star's
        // staged forcing reaches Interior; the end-to-end `step_with` proof lives in `interior.rs`.
        let mut ws = WorldState::with_dims(3, 0);

        // FIRING 1 (the "staging" scope): accrue a deferred Energy orbital→interior-thermal amount,
        // then the scope ENDS (the handle is dropped). Pre-D-019 this dropped the accrual.
        ws.with_reservoirs(|_next, arms| {
            arms.accrue_deferred(
                Invariant::Energy,
                ENERGY_ARM_ORBITAL,
                ENERGY_ARM_INTERIOR_THERMAL,
                0.1 + 0.2,
            );
        });

        // FIRING 2 (a SEPARATE "consuming" scope): the staged amount is STILL pending (it persisted on
        // the committed world), is exactly the stored f64, and commits VERBATIM as a paired transfer.
        ws.with_reservoirs(|_next, arms| {
            let stored = arms
                .deferred_amount(
                    Invariant::Energy,
                    ENERGY_ARM_ORBITAL,
                    ENERGY_ARM_INTERIOR_THERMAL,
                )
                .expect("the staged amount survived to the separate consuming scope (D-019)");
            assert_eq!(
                stored.to_bits(),
                (0.1_f64 + 0.2_f64).to_bits(),
                "the persisted amount is the stored f64 VERBATIM"
            );
            let before: f64 = arms.arms(Invariant::Energy).iter().map(Stock::value).sum();
            arms.commit_deferred(Invariant::Energy)
                .expect("commit is a paired transfer");
            // Bit-identical credit into interior-thermal; debit out of orbital; global sum unchanged.
            assert_eq!(
                arms.arms(Invariant::Energy)[ENERGY_ARM_INTERIOR_THERMAL]
                    .value()
                    .to_bits(),
                stored.to_bits(),
                "committed credit == stored f64 bit-identically (AC-MR-0d)"
            );
            let after: f64 = arms.arms(Invariant::Energy).iter().map(Stock::value).sum();
            assert_eq!(before, after, "paired => Energy sum conserved");
            // Drained: a THIRD scope sees nothing pending (commit-once semantics).
            assert!(arms
                .deferred_amount(
                    Invariant::Energy,
                    ENERGY_ARM_ORBITAL,
                    ENERGY_ARM_INTERIOR_THERMAL,
                )
                .is_none());
        });

        // The committed world's ledger is now empty (the entry was drained), and Energy still sums to
        // the genesis zero (the move was paired).
        ws.with_reservoirs(|_next, arms| {
            assert!(arms
                .deferred_amount(
                    Invariant::Energy,
                    ENERGY_ARM_ORBITAL,
                    ENERGY_ARM_INTERIOR_THERMAL,
                )
                .is_none());
        });
    }

    #[test]
    fn commit_deferred_on_unregistered_invariant_with_pending_is_a_value() {
        // NF-7: accruing against an unregistered invariant then committing surfaces the registry
        // error as a value (never a panic), and leaves the registered arms untouched.
        let mut ws = WorldState::with_dims(2, 0);
        ws.with_reservoirs(|_next, arms| {
            // A Volatile species the world does NOT carry is unregistered, so accrue+commit against it
            // surfaces the registry error as a value (never a panic).
            let unregistered = Invariant::Volatile(SpeciesId(99));
            arms.accrue_deferred(unregistered, 0, 1, 5.0);
            assert!(matches!(
                arms.commit_deferred(unregistered),
                Err(CellTransferError::UnregisteredInvariant { inv })
                    if inv == unregistered
            ));
        });
    }

    #[test]
    fn d016_committed_mode_activity_fields_genesis_default() {
        // D-016 (Mi2): the new committed fields are genesis-defaulted to the quiescent baseline so
        // the accepted P0 classify/schedule tests stay byte-identical (activity 0.0, no catastrophe,
        // baseline modes). No P0 engine populates them.
        let ws = WorldState::with_dims(4, 0);
        assert_eq!(ws.activity, 0.0);
        // D-092: catastrophe_open is now DERIVED-not-stored; genesis (Temperate + Stagnant + ttl 0)
        // ⇒ the accessor reads false (the OD-7 quiescent baseline), and the impact TTL is 0.
        assert_eq!(ws.catastrophe_impact_ttl, 0);
        assert!(!ws.catastrophe_open());
        assert_eq!(ws.tectonic_mode, TectonicMode::Stagnant);
        assert_eq!(ws.climate_mode, ClimateMode::Temperate);
        // The enum defaults agree with the genesis defaults (single source of the baseline).
        assert_eq!(TectonicMode::default(), TectonicMode::Stagnant);
        assert_eq!(ClimateMode::default(), ClimateMode::Temperate);
    }

    #[test]
    fn conserved_arm_magnitudes_keys_all_registered_invariants() {
        // D-015: the host reads per-invariant magnitudes for its closure check. The world now carries
        // the nutrient (Phosphorus), Star-owned Energy + AngularMomentum, the Climate-owned Volatile,
        // the Geology-deep-owned Carbon / Nitrogen / deep-Volatile arms, and lineage Population. Each
        // Volatile species is a DISTINCT entry (Climate SpeciesId(0), deep SpeciesId(1)).
        let ws = WorldState::with_dims(3, 0);
        let mags = ws.conserved_arm_magnitudes();
        let invs: Vec<Invariant> = mags.iter().map(|(i, _)| *i).collect();
        assert_eq!(
            invs,
            vec![
                Invariant::Phosphorus,
                Invariant::Energy,
                Invariant::AngularMomentum,
                CLIMATE_VOLATILE_INVARIANT,
                Invariant::Carbon,
                Invariant::Nitrogen,
                DEEP_VOLATILE_INVARIANT,
                Invariant::Redox,
                SILICATE_INVARIANT,
                Invariant::Population
            ]
        );
        // Phosphorus has one magnitude per cell; Energy/AngularMomentum/Volatile/Carbon/Nitrogen/
        // deep-Volatile/Redox/Silicate are small fixed-shape arm vectors; Population one per (cell, slot).
        assert_eq!(mags[0].1.len(), 3);
        assert_eq!(mags[1].1.len(), ENERGY_ARM_COUNT);
        assert_eq!(mags[2].1.len(), ANGMOM_ARM_COUNT);
        assert_eq!(mags[3].1.len(), VOLATILE_ARM_COUNT);
        assert_eq!(mags[4].1.len(), CARBON_ARM_COUNT);
        assert_eq!(mags[5].1.len(), NITROGEN_ARM_COUNT);
        assert_eq!(mags[6].1.len(), DEEP_VOLATILE_ARM_COUNT);
        assert_eq!(mags[7].1.len(), REDOX_ARM_COUNT);
        assert_eq!(mags[8].1.len(), SILICATE_ARM_COUNT);
        assert_eq!(mags[9].1.len(), 3 * K);
    }

    // --- M5-DEEPEN Wave 0 (P3D-SCHEMA, D-044/D-045): the deepened P3 social substrate. ---

    #[test]
    fn p3_deepen_soa_fields_genesis_default_and_key_correctly() {
        // D-044/D-045: the P3-deepen SoA fields are genesis-defaulted (the D-016 discipline) so accepted
        // byte-identity tests stay unchanged, and keyed per the FROZEN §K map: influence /
        // belief_disposition / survival_lift / dogmatism_accumulator are PER-(cell,civ) (n_cells*n_civ);
        // collapse is PER-CIV (n_civ); standing_relations is the per-civ-PAIR matrix (n_civ*n_civ).
        let ws = WorldState::with_dims(5, 3);
        assert_eq!(ws.influence.len(), 15);
        assert_eq!(ws.belief_disposition.len(), 15);
        assert_eq!(ws.survival_lift.len(), 15);
        assert_eq!(ws.dogmatism_accumulator.len(), 15);
        assert_eq!(ws.collapse.len(), 3);
        assert_eq!(ws.standing_relations.len(), 9);
        // Influence is genesis-ZERO; the standing matrix is genesis-NEUTRAL (the mid-band).
        assert!(ws.influence.iter().all(|&i| i == 0));
        assert!(ws.dogmatism_accumulator.iter().all(|&d| d == 0));
        assert!(ws.belief_disposition.iter().all(|&b| b == DriverBand::None));
        assert!(ws.survival_lift.iter().all(|&s| s == SurvivalLift::EMPTY));
        assert!(ws.collapse.iter().all(|&c| c == CollapseScalar::EMPTY));
        assert!(ws
            .standing_relations
            .iter()
            .all(|&s| s == STANDING_RELATIONS_NEUTRAL));
    }

    #[test]
    fn p3_deepen_soa_fields_empty_at_genesis_n_civ_zero() {
        // n_civ=0 ⇒ every per-(cell,civ)/per-civ/per-pair P3-deepen array is EMPTY, so a P0/P1/P2 world
        // carries no P3-deepen state and stays byte-identical (D-016). (The per-CELL `social_mortality`
        // carrier remains the only non-empty social SoA — unchanged by this wave.)
        let g = WorldState::with_dims(4, 0);
        assert_eq!(g.influence.len(), 0);
        assert_eq!(g.belief_disposition.len(), 0);
        assert_eq!(g.survival_lift.len(), 0);
        assert_eq!(g.dogmatism_accumulator.len(), 0);
        assert_eq!(g.collapse.len(), 0);
        assert_eq!(g.standing_relations.len(), 0);
    }

    #[test]
    fn p3_deepen_arena_bounds_hold() {
        // NF-3: each new SoA's capacity ceiling holds; int-indexed; the influence / standing /
        // dogmatism fields are bounded `u8` (≤ their caps); the collapse pressure vector is the fixed
        // `[PressureKind; N_PRESSURES]` ordered array (an array bound, never a counter).
        // N_PRESSURES is the compile-time array width AND equals the table cap.
        assert_eq!(CollapseScalar::EMPTY.pressures.len(), N_PRESSURES);
        assert_eq!(
            N_PRESSURES,
            ConstantsTable::provisional().caps.n_pressures as usize
        );
        // The module ceilings equal the fingerprinted table caps (the type pins the shape / bound).
        let caps = ConstantsTable::provisional().caps;
        assert_eq!(caps.influence_level_max, u32::from(INFLUENCE_LEVEL_MAX));
        assert_eq!(
            caps.standing_relations_max,
            u32::from(STANDING_RELATIONS_MAX)
        );
        assert_eq!(
            caps.dogmatism_accumulator_max,
            u32::from(DOGMATISM_ACCUMULATOR_MAX)
        );
        // Genesis-neutral standing is the mid-band (a pure function of the ceiling).
        assert_eq!(STANDING_RELATIONS_NEUTRAL, STANDING_RELATIONS_MAX / 2);
        // The per-(cell,civ) influence index `cell*n_civ + civ` addresses the right slot (int-keyed).
        let mut ws = WorldState::with_dims(3, 2); // n_cells=3, n_civ=2 ⇒ len 6
        assert_eq!(ws.influence.len(), 6);
        // cell 2, civ 1 ⇒ index 2*2 + 1 == 5.
        ws.influence[2 * ws.n_civ + 1] = INFLUENCE_LEVEL_MAX;
        assert_eq!(ws.influence[5], INFLUENCE_LEVEL_MAX);
        // standing_relations: civ_a=1 → civ_b=0 ⇒ index 1*2 + 0 == 2 (directional, full matrix).
        let (civ_a, civ_b) = (1usize, 0usize);
        ws.standing_relations[civ_a * ws.n_civ + civ_b] = STANDING_RELATIONS_MAX;
        assert_eq!(ws.standing_relations[2], STANDING_RELATIONS_MAX);
    }

    #[test]
    fn p3_deepen_collapse_scalar_is_a_ranked_pressure_vector() {
        // F-M5-5: the collapse scalar carries severity / survivor-fraction / final-pop bands + a RANKED
        // dominant-pressure vector (pressures[0] = dominant). A Copy POD over closed enums + an ordered
        // enum array — no `Stock`, no number (anti-omniscience).
        let c = CollapseScalar {
            severity: CollapseSeverity::Severe,
            survivor_fraction: SurvivorFraction::Few,
            final_population: FinalPopulation::Negligible,
            pressures: [
                PressureKind::Environmental,
                PressureKind::SocialFracture,
                PressureKind::None,
                PressureKind::None,
            ],
        };
        let copy = c; // Copy, not move.
        assert_eq!(copy, c);
        assert_eq!(
            c.pressures[0],
            PressureKind::Environmental,
            "dominant first"
        );
        // The genesis-empty / `None` baseline.
        assert_eq!(CollapseScalar::EMPTY.severity, CollapseSeverity::None);
        assert_eq!(CollapseSeverity::default(), CollapseSeverity::None);
        assert_eq!(PressureKind::default(), PressureKind::None);
        assert_eq!(SurvivorFraction::default(), SurvivorFraction::None);
        assert_eq!(FinalPopulation::default(), FinalPopulation::None);
        assert_eq!(DriverBand::default(), DriverBand::None);
    }

    #[test]
    fn p3_deepen_adds_no_conserved_arm_magnitudes_byte_identical() {
        // D-044 (the load-bearing audit): adding the P3-deepen NON-conserved fields must NOT add any
        // conserved arm. `conserved_arm_magnitudes()` is BYTE-IDENTICAL to before — still the SAME
        // P0/P1+ invariants (Phosphorus, Energy, AngularMomentum, Volatile(0), Carbon, Nitrogen,
        // Volatile(1), Redox, Silicate, Population), in the SAME order, with the SAME magnitudes — even
        // with a multi-civ world that carries non-empty P3-deepen state. (The Silicate arm is the M7.6
        // DEPTH-INTERIOR addition — a P1-TIER engine arm, NOT a P3-deepen field; the P3-deepen invariant
        // is that the SOCIAL fields add nothing, which still holds.)
        let ws = WorldState::with_dims(3, 4);
        let mags = ws.conserved_arm_magnitudes();
        let invs: Vec<Invariant> = mags.iter().map(|(i, _)| *i).collect();
        assert_eq!(
            invs,
            vec![
                Invariant::Phosphorus,
                Invariant::Energy,
                Invariant::AngularMomentum,
                CLIMATE_VOLATILE_INVARIANT,
                Invariant::Carbon,
                Invariant::Nitrogen,
                DEEP_VOLATILE_INVARIANT,
                Invariant::Redox,
                SILICATE_INVARIANT,
                Invariant::Population,
            ],
            "the FROZEN arm map is unchanged by P3-deepen (no new conserved arm — D-044)"
        );
        assert_eq!(
            mags.len(),
            10,
            "exactly 10 conserved arms — P3-deepen adds none"
        );
        // The magnitudes are byte-identical to a world WITHOUT any civ (the P3-deepen fields are
        // NON-conserved, so they contribute nothing to the conserved sum regardless of n_civ).
        let baseline = WorldState::with_dims(3, 0).conserved_arm_magnitudes();
        for ((i_a, m_a), (i_b, m_b)) in mags.iter().zip(baseline.iter()) {
            assert_eq!(i_a, i_b, "invariant order identical");
            let bits_a: Vec<u64> = m_a.iter().map(|v| v.to_bits()).collect();
            let bits_b: Vec<u64> = m_b.iter().map(|v| v.to_bits()).collect();
            assert_eq!(
                bits_a, bits_b,
                "magnitudes byte-identical (n_civ-independent)"
            );
        }
    }

    #[test]
    fn caps_match_detects_p3_deepen_cap_drift() {
        // D-044/D-045: if a P3-deepen cap drifts from the module ceilings, caps_match reports false
        // (not a panic) — the type pins the shape / bound, the runtime check pins the values.
        for mutate in [
            |c: &mut ConstantsTable| c.caps.influence_level_max += 1,
            |c: &mut ConstantsTable| c.caps.n_pressures += 1,
            |c: &mut ConstantsTable| c.caps.standing_relations_max += 1,
            |c: &mut ConstantsTable| c.caps.dogmatism_accumulator_max += 1,
        ] {
            let mut c = ConstantsTable::provisional();
            mutate(&mut c);
            let header = Header::new(1, c, 1.0);
            assert!(
                !WorldState::caps_match(&header),
                "a drifted P3-deepen cap must fail caps_match"
            );
        }
    }

    // --- M7E-GENESIS (W-E0): the genesis primordial SEED_SLOT charge + the n_civ-growth method. ---

    /// Sum the whole committed Population reservoir over every (cell, slot) — the conserved baseline.
    fn population_sum(ws: &WorldState) -> f64 {
        ws.lineage_population()
            .iter()
            .flat_map(|cell| cell.iter().map(Stock::value))
            .sum()
    }

    /// Build a header at `n_cells` with the given genesis primordial charge.
    fn header_with_charge(n_cells: u32, charge: f64) -> Header {
        let mut c = ConstantsTable::provisional();
        c.n_cells_default = n_cells;
        c.emergence.genesis_primordial_charge = charge;
        Header::new(1, c, 1.0)
    }

    #[test]
    fn genesis_endows_the_primordial_seed_slot_charge_only() {
        // (a) M7-PLAN §3.1 / R0: from_header endows EACH cell's SEED_SLOT with the lever charge, and
        // NO other slot. The provisional charge is non-zero, so the production genesis is non-vacuous.
        let charge = 1.0e-3;
        let n_cells: u32 = 6;
        let header = header_with_charge(n_cells, charge);
        let ws = WorldState::from_header(&header);

        for cell in ws.lineage_population() {
            for slot in 0..K {
                let v = cell.get(slot).map_or(0.0, Stock::value);
                if slot == GENESIS_PRIMORDIAL_SLOT {
                    assert_eq!(
                        v.to_bits(),
                        charge.to_bits(),
                        "SEED_SLOT carries the charge"
                    );
                } else {
                    assert_eq!(v, 0.0, "non-SEED slots stay genesis-zero (sterile)");
                }
            }
        }
        // The whole Population baseline is exactly n_cells * charge (no spurious extra quantity).
        let expected = charge * f64::from(n_cells);
        assert_eq!(population_sum(&ws).to_bits(), expected.to_bits());
        // LIVE_SLOT (index 0) is ZERO — a genesis world holds NO instantiated standing cohort, so the
        // LIVE-only biomass discipline keeps it Dead (the classify.rs cross-file blocker note).
        for cell in ws.lineage_population() {
            assert_eq!(
                cell.get(0).map_or(1.0, Stock::value),
                0.0,
                "LIVE_SLOT sterile"
            );
        }
    }

    /// A FULLY-neutral header (D-075 OD-7): both `genesis_primordial_charge == 0.0` AND the abiogenesis
    /// soft-hazard rate `== 0.0`, so the production `from_header` genesis is byte-identical to the
    /// pre-M7 neutral `with_dims` (empty SEED reservoir + an inert hazard lever mirror). M7E-ABIOGENESIS
    /// added the abiogenesis lever mirror to the committed state; the neutral point zeroes the rate too.
    fn neutral_header(n_cells: u32) -> Header {
        let mut c = ConstantsTable::provisional();
        c.n_cells_default = n_cells;
        c.emergence.genesis_primordial_charge = 0.0;
        c.emergence.abiogenesis_rate = 0.0;
        c.emergence.abiogenesis_drain = 0.0;
        c.emergence.abiogenesis_band_center = 0.0;
        c.emergence.abiogenesis_band_halfwidth = 0.0;
        // M7E-COMPLEXITY (R2/R3): the complexity + focal-lineage levers default NON-zero in
        // `provisional()`; zero them too so the neutral header is the TRUE neutral operating point
        // (every emergence lever mirror == 0 ⇒ from_header == pre-M7 with_dims, D-075 OD-7).
        c.emergence.complexity_rate = 0.0;
        c.emergence.complexity_drain = 0.0;
        c.emergence.oxidant_gate_level = 0.0;
        c.emergence.focal_split_rate = 0.0;
        c.emergence.isolation_criterion = 0.0;
        // M7E-MIND (R4): the three per-type mind-emergence rate levers also default NON-zero in
        // `provisional()` (1e-6); zero them too so the neutral header stays the TRUE neutral operating
        // point (every emergence lever mirror == 0 ⇒ from_header == pre-M7 with_dims, D-075 OD-7). This
        // is the L96 "extend the neutral helper every time a rung adds lever mirrors" discipline — a
        // missed lever here would leave a non-zero mirror and break the from_header == with_dims oracle.
        c.emergence.mind_rate_solitary = 0.0;
        c.emergence.mind_rate_hive = 0.0;
        c.emergence.mind_rate_diffuse = 0.0;
        // M7E-CIV-EMERGENCE (R5): the three civilization-emergence levers also default NON-zero in
        // `provisional()` (rate 1e-6, drain 1e-2, density-threshold 0.4); zero them too so the neutral
        // header stays the TRUE neutral operating point (every emergence lever mirror == 0 ⇒ from_header
        // == pre-M7 with_dims, D-075 OD-7). Same L96 discipline — a missed lever here would leave a
        // non-zero mirror and break the from_header == with_dims oracle.
        c.emergence.civ_emergence_rate = 0.0;
        c.emergence.civ_surplus_accumulator_drain = 0.0;
        c.emergence.civ_density_secondary_threshold = 0.0;
        // V1 civ-detail port (D-136): every civ-detail lever is ON in `provisional()`; zero them so
        // the `from_header(neutral) == with_dims` oracle still holds (the L96 trap).
        c.emergence.cohesion_drift_rate = 0.0;
        c.emergence.cohesion_size_penalty_cells = 0.0;
        c.emergence.war_period_years = 0.0;
        c.emergence.war_declare_threshold = 0.0;
        c.emergence.war_end_threshold = 0.0;
        c.emergence.war_loss_max = 0.0;
        c.emergence.war_cell_flip_floor_frac = 0.0;
        c.emergence.alliance_warm_gap = 0.0;
        c.emergence.alliance_cool_gap = 0.0;
        c.emergence.breakaway_cooldown_years = 0.0;
        c.emergence.breakaway_window_years = 0.0;
        c.emergence.breakaway_share = 0.0;
        c.emergence.breakaway_dogmatic_share = 0.0;
        c.emergence.collapse_food_crisis_years = 0.0;
        c.emergence.collapse_plateau_years = 0.0;
        c.emergence.collapse_cultural_lock_years = 0.0;
        c.emergence.collapse_civil_war_years = 0.0;
        c.emergence.collapse_small_territory_years = 0.0;
        c.emergence.collapse_depopulation_years = 0.0;
        c.emergence.civ_years_per_tick = 0.0;
        c.emergence.nomad_cap_fraction = 0.0;
        c.emergence.nomad_dispersal_km = 0.0;
        c.emergence.nomad_found_cap_frac = 0.0;
        c.emergence.nomad_found_neighbour_frac = 0.0;
        c.emergence.nomad_found_min_hops = 0;
        c.emergence.nomad_found_sustain_years = 0.0;
        c.emergence.nomad_absorb_loss = 0.0;
        // M7E-PERSISTENCE (D-082): `persistence_damping` ALSO defaults NON-zero in `provisional()`
        // (0.05); zero it here too so the neutral header stays the TRUE neutral operating point (every
        // emergence lever mirror == 0 ⇒ from_header == pre-M7 with_dims, D-075 OD-7). THE L96 TRAP — a
        // missed zeroing here leaves the 0.05 mirror in `from_header`, and the `from_header(neutral) ==
        // with_dims` byte-identity oracle (which compares against the with_dims neutral 0.0) BREAKS.
        c.emergence.persistence_damping = 0.0;
        // M7E-SENESCENCE-LEVER (D-083 Fix A): `senescence_persistence` (the SECOND mortality-term twin)
        // ALSO defaults NON-zero in `provisional()` (0.9); zero it here too so the neutral header stays
        // the TRUE neutral operating point (every emergence lever mirror == 0 ⇒ from_header == pre-M7
        // with_dims, D-075 OD-7). THE L96 TRAP — a missed zeroing here leaves the 0.9 mirror in
        // `from_header`, and the `from_header(neutral) == with_dims` byte-identity oracle (which compares
        // against the with_dims neutral 0.0) BREAKS.
        c.emergence.senescence_persistence = 0.0;
        // M7E-SEED-RECYCLE (D-085): `seed_recycle_fraction` (the RECRUITMENT-side lever) ALSO defaults
        // NON-zero in `provisional()` (0.2); zero it here too so the neutral header stays the TRUE
        // neutral operating point (every emergence lever mirror == 0 ⇒ from_header == pre-M7 with_dims,
        // D-075 OD-7). THE L96 TRAP — a missed zeroing here leaves the 0.2 mirror in `from_header`, the
        // recycle move fires (amount > 0), and the `from_header(neutral) == with_dims` byte-identity
        // oracle (which compares against the with_dims neutral 0.0) BREAKS.
        c.emergence.seed_recycle_fraction = 0.0;
        // M7E-DETRITAL-LEAK (D-087): `detritus_decomposition_fraction` (the standing-DEATH-STOCK lever)
        // ALSO defaults NON-zero in `provisional()` (0.03); zero it here too so the neutral header stays
        // the TRUE neutral operating point (every emergence lever mirror == 0 ⇒ from_header == pre-M7
        // with_dims, D-075 OD-7). THE L96 TRAP — a missed zeroing here leaves the 0.03 mirror in
        // `from_header`, the detrital leak move fires (amount > 0), and the `from_header(neutral) ==
        // with_dims` byte-identity oracle BREAKS.
        c.emergence.detritus_decomposition_fraction = 0.0;
        // M7-WORLD-LUMINOSITY-SPREAD (D-096) + M7-CLIMATE-BISTABILITY (D-097): `luminosity_spread` AND
        // `climate_feedback_gain` ALSO default NON-zero in `provisional()` AFTER M7-CONSTANTS-FREEZE
        // (0.40 + 0.95 — the calibrated thermal-diversity drivers); zero them here too so the neutral
        // header stays the TRUE neutral operating point (with_dims genesis-defaults BOTH to 0.0). THE L96
        // TRAP — a missed zeroing leaves the calibrated value in the `from_header` mirror, the Star
        // per-world spread + the bistable climate feedback fire, and the `from_header(neutral) ==
        // with_dims` byte-identity oracle BREAKS. (Pre-freeze these WERE provisional 0.0 so this was a
        // no-op; the calibration made them non-zero, so the explicit zeroing is now required.)
        c.emergence.luminosity_spread = 0.0;
        c.emergence.climate_feedback_gain = 0.0;
        // PROFILE-PARITY: the four planet-PHYSICS depth levers now ALSO default NON-zero in
        // `provisional()` (enabled to match `civ_rich` — see the PARITY notes in `constants/lib.rs`):
        // `genesis_resource_charge` seeds the geochemical arms, `tide_lock_strength` gates the per-world
        // rotation seeding (DEPTH-ROTATION), and `milankovitch_amplitude` / `differentiation_rate` set
        // committed mirrors — all of which make `from_header` DIFFER from the genesis-zero `with_dims`.
        // Zero them here so the neutral header stays the TRUE neutral operating point (with_dims defaults
        // all four to 0.0). The same L96 trap discipline as the levers above — a missed zeroing breaks the
        // `from_header(neutral) == with_dims` oracle.
        c.emergence.genesis_resource_charge = 0.0;
        c.emergence.tide_lock_strength = 0.0;
        c.emergence.milankovitch_amplitude = 0.0;
        c.emergence.differentiation_rate = 0.0;
        // CHEMOSYNTHESIS ships ON (1.5) in `provisional()`; with_dims mirrors 0.0 (same L96 trap).
        c.emergence.chemosynthesis_strength = 0.0;
        // M7-CIV-SURPLUS-GPP (D-094 GAP A): `civ_emergence_maintenance_floor` (0.19) +
        // `civ_emergence_surplus_scale` (0.05) are DELIBERATELY NOT zeroed here (UNLIKE every lever
        // above). They are a THRESHOLD + a SCALE whose neutral IS the calibrated value — and `with_dims`
        // ALSO genesis-defaults them to the SAME 0.19/0.05, so `from_header(provisional)` already matches
        // `with_dims` byte-for-byte on these mirrors (zeroing them here would instead BREAK the oracle,
        // since with_dims carries the non-zero calibrated value). OD-7 byte-identity is anchored by
        // `civ_emergence_rate == 0` (the `advance_civ_emergence` early-return), which is zeroed above and
        // suppresses the whole hazard before the floor/scale are ever read (D-094 / D-075).
        // M75-RECALIBRATE (D-103): `civ_collapse_resource_gpp_scale` (now 100.0) + `tech_resource_floor`
        // (now 0.05) GRADUATED to NON-default values in `provisional()`. `with_dims` still genesis-
        // defaults them to the pre-M75 NEUTRAL operating point (0.0 and 1.0 — the values at which the
        // collapse/tech reads reproduce the historical nutrient()/hardcoded-RESOURCE_FLOOR behavior), so
        // reset them HERE to those neutrals to keep `from_header(neutral) == with_dims` byte-identical.
        // THE L96 TRAP — a missed reset leaves the graduated 100.0/0.05 in the `from_header` mirror and
        // the oracle (which compares against the with_dims neutral) BREAKS.
        c.emergence.civ_collapse_resource_gpp_scale = 0.0;
        c.emergence.tech_resource_floor = 1.0;
        Header::new(1, c, 1.0)
    }

    #[test]
    fn genesis_charge_is_byte_identical_to_with_dims_at_the_neutral_lever() {
        // (c1) D-075 OD-7 byte-identity-at-NEUTRAL: with genesis_primordial_charge == 0.0 AND the
        // abiogenesis rate == 0.0 (M7E-ABIOGENESIS) the from_header genesis world is BYTE-IDENTICAL to
        // the pre-M7 neutral with_dims(n_cells, 0) (sterile, Population sum 0, inert hazard lever
        // mirror). Proves both the charge AND the abiogenesis hazard are purely additive behind levers.
        let n_cells: u32 = 7;
        let neutral = WorldState::from_header(&neutral_header(n_cells));
        let pre_m7 = WorldState::with_dims(n_cells as usize, 0);
        assert_eq!(
            neutral, pre_m7,
            "neutral-lever from_header == pre-M7 with_dims"
        );
        assert_eq!(population_sum(&neutral).to_bits(), 0.0f64.to_bits());
        // M7E-SENESCENCE-LEVER (D-083 Fix A): at the neutral header the senescence-persistence mirror
        // is the with_dims neutral 0.0 (the L96 zeroing held — the full `neutral == pre_m7` equality
        // above already covers this, but pin the new mirror explicitly for the critic).
        assert_eq!(neutral.senescence_persistence.to_bits(), 0.0f64.to_bits());
        // M7E-SEED-RECYCLE (D-085): at the neutral header the seed-recycle-fraction mirror is the
        // with_dims neutral 0.0 (the L96 zeroing held — the full `neutral == pre_m7` equality above
        // already covers this, but pin the new mirror explicitly for the critic).
        assert_eq!(neutral.seed_recycle_fraction.to_bits(), 0.0f64.to_bits());
        // M7E-DETRITAL-LEAK (D-087): at the neutral header the detritus-decomposition-fraction mirror is
        // the with_dims neutral 0.0 (the L96 zeroing held — the full `neutral == pre_m7` equality above
        // already covers this, but pin the new mirror explicitly for the critic).
        assert_eq!(
            neutral.detritus_decomposition_fraction.to_bits(),
            0.0f64.to_bits()
        );

        // The conserved-arm KEY set is unchanged at BOTH operating points (D-040): still the frozen 10
        // (Silicate added at M7.6 DEPTH-INTERIOR), and at the neutral point the Population magnitudes
        // are byte-identical to with_dims.
        let charged = WorldState::from_header(&header_with_charge(n_cells, 1.0e-3));
        let neutral_keys: Vec<Invariant> = neutral
            .conserved_arm_magnitudes()
            .iter()
            .map(|(i, _)| *i)
            .collect();
        let charged_keys: Vec<Invariant> = charged
            .conserved_arm_magnitudes()
            .iter()
            .map(|(i, _)| *i)
            .collect();
        assert_eq!(
            neutral_keys, charged_keys,
            "arm KEYS unchanged by the charge"
        );
        assert_eq!(neutral_keys.len(), 10);

        // The Population VALUES differ at the charged point (expected) — proving the charge is the
        // only difference and it lands in the Population vector (index 9, after the Silicate arm), not
        // a new arm.
        let charged_pop = &charged.conserved_arm_magnitudes()[9].1;
        let neutral_pop = &neutral.conserved_arm_magnitudes()[9].1;
        assert!(
            neutral_pop.iter().all(|v| *v == 0.0),
            "neutral Population all zero"
        );
        assert!(
            charged_pop.iter().any(|v| *v != 0.0),
            "charge is in Population"
        );
    }

    #[test]
    fn from_header_mirrors_a_raised_senescence_persistence_into_the_committed_state() {
        // M7E-SENESCENCE-LEVER (D-083 Fix A): the lever reaches the Life engine ONLY via the
        // `from_header` mirror (the frozen `advance` carries no `&ConstantsTable`, §G / L95). A RAISED
        // table value must MOVE the committed `WorldState::senescence_persistence` (the exact scalar
        // `integrate_cohort` reads) — proving the lever is LIVE, not inert. The neutral 0.0 lives in
        // with_dims; this is the production (non-neutral) path.
        let n_cells: u32 = 5;
        let mut c = ConstantsTable::provisional();
        c.n_cells_default = n_cells;
        c.emergence.senescence_persistence = 0.73;
        let ws = WorldState::from_header(&Header::new(1, c, 1.0));
        assert_eq!(ws.senescence_persistence.to_bits(), 0.73f64.to_bits());
    }

    #[test]
    fn from_header_mirrors_a_raised_seed_recycle_fraction_into_the_committed_state() {
        // M7E-SEED-RECYCLE (D-085): the lever reaches the Life engine ONLY via the `from_header` mirror
        // (the frozen `advance` carries no `&ConstantsTable`, §G / L95). A RAISED table value must MOVE
        // the committed `WorldState::seed_recycle_fraction` (the exact scalar `advance` reads to size the
        // DEATH->SEED recycle) — proving the lever is LIVE, not inert. The neutral 0.0 lives in
        // with_dims; this is the production (non-neutral) path.
        let n_cells: u32 = 5;
        let mut c = ConstantsTable::provisional();
        c.n_cells_default = n_cells;
        c.emergence.seed_recycle_fraction = 0.41;
        let ws = WorldState::from_header(&Header::new(1, c, 1.0));
        assert_eq!(ws.seed_recycle_fraction.to_bits(), 0.41f64.to_bits());
    }

    #[test]
    fn from_header_mirrors_a_raised_detritus_decomposition_fraction_into_the_committed_state() {
        // M7E-DETRITAL-LEAK (D-087): the lever reaches the Life engine ONLY via the `from_header` mirror
        // (the frozen `advance` carries no `&ConstantsTable`, §G / L95). A RAISED table value must MOVE
        // the committed `WorldState::detritus_decomposition_fraction` (the exact scalar `advance` reads to
        // size the standing-DEATH-STOCK DEATH->SEED leak) — proving the lever is LIVE, not inert. The
        // neutral 0.0 lives in with_dims; this is the production (non-neutral) path.
        let n_cells: u32 = 5;
        let mut c = ConstantsTable::provisional();
        c.n_cells_default = n_cells;
        c.emergence.detritus_decomposition_fraction = 0.37;
        let ws = WorldState::from_header(&Header::new(1, c, 1.0));
        assert_eq!(
            ws.detritus_decomposition_fraction.to_bits(),
            0.37f64.to_bits()
        );
    }

    #[test]
    fn from_header_mirrors_a_raised_tide_lock_strength_into_the_committed_state() {
        // M7.6 (DEPTH-CLIMATE, D-113): the tide-lock cold-trap strength reaches the Climate engine ONLY
        // via the `from_header` mirror (the frozen `advance` carries no `&ConstantsTable`, §G / L95). A
        // RAISED table value must MOVE the committed `WorldState::tide_lock_strength` (the exact scalar
        // the Climate engine reads to scale the per-cell cold-trap gradient) — proving the lever is LIVE,
        // not inert. The neutral 0.0 lives in with_dims; this is the production (non-neutral) path.
        let n_cells: u32 = 5;
        let mut c = ConstantsTable::provisional();
        c.n_cells_default = n_cells;
        c.emergence.tide_lock_strength = 0.4;
        let ws = WorldState::from_header(&Header::new(1, c, 1.0));
        assert_eq!(ws.tide_lock_strength.to_bits(), 0.4f64.to_bits());
        // The genesis ice-load accumulator is empty (no ice at t=0) — the byte-identity anchor.
        assert!(ws.ice_load.iter().all(|v| *v == 0.0));
    }

    #[test]
    fn emerge_civilization_appends_dormant_empty_homed_and_returns_index() {
        // (b)(ii)(iv)(v) emerge_civilization APPENDS at the highest index, the new civ is
        // Dormant/EMPTY/FOUNDING_TICK_UNFOUNDED, and its explicit home cell is recorded (OD-4/OD-8).
        let mut ws = WorldState::with_dims(4, 0);
        assert_eq!(ws.n_civ, 0);

        let i0 = ws.emerge_civilization(2).expect("first emerge ok");
        assert_eq!(i0, 0, "first new civ is index 0");
        assert_eq!(ws.n_civ, 1);
        assert_eq!(ws.civ_state.len(), 1);
        assert_eq!(ws.collapse.len(), 1);
        assert_eq!(ws.civ_home_cell(0), Some(2), "home cell recorded (OD-4)");
        assert_eq!(ws.civ_state[0].phase, CivPhase::Dormant);
        assert_eq!(ws.civ_state[0], CivState::EMPTY);
        assert_eq!(ws.civ_state[0].founding_tick, FOUNDING_TICK_UNFOUNDED);

        // Per-(cell,civ) arrays now sized n_cells * n_civ (= 4 * 1); per-pair sized n_civ * n_civ (= 1).
        assert_eq!(ws.belief.len(), 4);
        assert_eq!(ws.knowledge.len(), 4);
        assert_eq!(ws.standing_relations.len(), 1);

        let i1 = ws.emerge_civilization(0).expect("second emerge ok");
        assert_eq!(i1, 1, "second new civ appends at index 1 (never reorders)");
        assert_eq!(ws.n_civ, 2);
        assert_eq!(ws.civ_home_cell(0), Some(2), "index 0 home unchanged");
        assert_eq!(ws.civ_home_cell(1), Some(0));
        assert_eq!(ws.belief.len(), 4 * 2);
        assert_eq!(ws.standing_relations.len(), 2 * 2);
    }

    #[test]
    fn emerge_civilization_resize_preserves_every_cell_civ_entry_deterministically() {
        // (b)(iii) OD-8 SoA coherence: the re-pack preserves every existing (cell, civ) entry by a
        // deterministic (cell,civ)->value re-position into the new stride. We plant a distinguishable
        // value at every (cell, civ) of a 2-civ world, emerge a 3rd, and assert every old entry is at
        // its NEW linear slot and the new civ's column is the genesis default.
        let n_cells = 3usize;
        let mut ws = WorldState::with_dims(n_cells, 2);
        // Plant influence[cell * 2 + civ] = a unique non-default byte per (cell, civ).
        for cell in 0..n_cells {
            for civ in 0..2 {
                ws.influence[cell * 2 + civ] = u8::try_from(cell * 2 + civ + 1).unwrap_or(0);
            }
        }
        // Plant standing_relations[a * 2 + b].
        for a in 0..2 {
            for b in 0..2 {
                ws.standing_relations[a * 2 + b] = u8::try_from(10 + a * 2 + b).unwrap_or(0);
            }
        }

        let new_i = ws.emerge_civilization(1).expect("emerge ok");
        assert_eq!(new_i, 2);
        assert_eq!(ws.n_civ, 3);

        // Every OLD (cell, civ) value is preserved at its NEW linear slot (stride 3 now).
        for cell in 0..n_cells {
            for civ in 0..2 {
                let expected = u8::try_from(cell * 2 + civ + 1).unwrap_or(0);
                assert_eq!(
                    ws.influence[cell * 3 + civ],
                    expected,
                    "(cell {cell}, civ {civ}) preserved after re-pack"
                );
            }
            // The new civ's column is the genesis default (0).
            assert_eq!(ws.influence[cell * 3 + 2], 0, "new civ column = default");
        }
        // standing_relations preserved + new row/col genesis-NEUTRAL.
        for a in 0..2 {
            for b in 0..2 {
                assert_eq!(
                    ws.standing_relations[a * 3 + b],
                    u8::try_from(10 + a * 2 + b).unwrap_or(0)
                );
            }
        }
        for k in 0..3 {
            assert_eq!(ws.standing_relations[2 * 3 + k], STANDING_RELATIONS_NEUTRAL);
            assert_eq!(ws.standing_relations[k * 3 + 2], STANDING_RELATIONS_NEUTRAL);
        }

        // Determinism (OD-8): the SAME sequence on a fresh identical world yields a byte-identical
        // grown world.
        let mut ws2 = WorldState::with_dims(n_cells, 2);
        for cell in 0..n_cells {
            for civ in 0..2 {
                ws2.influence[cell * 2 + civ] = u8::try_from(cell * 2 + civ + 1).unwrap_or(0);
            }
        }
        for a in 0..2 {
            for b in 0..2 {
                ws2.standing_relations[a * 2 + b] = u8::try_from(10 + a * 2 + b).unwrap_or(0);
            }
        }
        let _ = ws2.emerge_civilization(1).expect("emerge ok");
        assert_eq!(
            ws, ws2,
            "emerge_civilization is deterministic + order-preserving"
        );
    }

    #[test]
    fn repack_per_pair_preserves_every_pair_across_growth() {
        let old_n = 3usize;
        let old: Vec<u32> = (100..109).collect();
        let grown = repack_per_pair(&old, old_n, old_n + 1, &SINCE_INACTIVE);
        assert_eq!(grown.len(), 16);
        for a in 0..=old_n {
            for b in 0..=old_n {
                let want = if a < old_n && b < old_n {
                    old[a * old_n + b]
                } else {
                    SINCE_INACTIVE
                };
                assert_eq!(grown[a * (old_n + 1) + b], want, "pair ({a}, {b})");
            }
        }
    }

    #[test]
    fn emerge_civilization_grows_civ_detail_state_preserving_pairs() {
        let mut ws = WorldState::with_dims(4, 2);
        ws.civ_war_since[1] = 7;
        ws.civ_grudge[2] = 9;
        ws.civ_cohesion[1] = 0.5;
        let idx = ws.emerge_civilization(3).expect("emerge ok");
        assert_eq!(idx, 2);
        assert_eq!(ws.civ_war_since.len(), 9);
        assert_eq!(ws.civ_war_since[1], 7, "(0, 1) preserved");
        assert_eq!(ws.civ_grudge[3], 9, "(1, 0) preserved");
        assert_eq!(
            ws.civ_war_since[2], SINCE_INACTIVE,
            "(0, 2) new pair at peace"
        );
        assert_eq!(ws.civ_cohesion, vec![0.0, 0.5, 0.0]);
        assert_eq!(ws.civ_parent, vec![NO_CIV_PARENT; 3]);
        assert_eq!(ws.civ_clock, vec![CivClock::INACTIVE; 3]);
        assert_eq!(ws.nomad_sustain_since.len(), 4);
    }

    #[test]
    fn emerge_civilization_refuses_past_the_civ_ceiling() {
        // (b)(i) NF-7: emerge_civilization returns None (no panic) once CIV_CEILING is reached, and
        // n_civ is left untouched.
        let mut ws = WorldState::with_dims(2, CIV_CEILING);
        assert_eq!(ws.n_civ, CIV_CEILING);
        assert_eq!(ws.emerge_civilization(0), None, "at ceiling -> None");
        assert_eq!(ws.n_civ, CIV_CEILING, "n_civ untouched on refusal");

        // One below the ceiling: emerging succeeds and lands exactly AT the ceiling, then refuses.
        let mut ws2 = WorldState::with_dims(2, CIV_CEILING - 1);
        let idx = ws2.emerge_civilization(0).expect("one below ceiling ok");
        assert_eq!(idx, CIV_CEILING - 1);
        assert_eq!(ws2.n_civ, CIV_CEILING);
        assert_eq!(ws2.emerge_civilization(0), None, "now at ceiling -> None");
    }

    #[test]
    fn emerge_civilization_moves_no_conserved_quantity() {
        // §C / D-040/D-044: growing n_civ + resizing the NON-conserved SoA moves no conserved quantity.
        // conserved_arm_magnitudes() is byte-identical across the call (the Population vector is
        // untouched — it is per-(cell, slot), independent of n_civ).
        let charge = 1.0e-3;
        let mut ws = WorldState::from_header(&header_with_charge(5, charge));
        let before = ws.conserved_arm_magnitudes();
        let _ = ws.emerge_civilization(3).expect("emerge ok");
        let after = ws.conserved_arm_magnitudes();
        assert_eq!(before.len(), after.len());
        for ((i_a, m_a), (i_b, m_b)) in before.iter().zip(after.iter()) {
            assert_eq!(i_a, i_b, "arm KEYS identical across emerge");
            let bits_a: Vec<u64> = m_a.iter().map(|v| v.to_bits()).collect();
            let bits_b: Vec<u64> = m_b.iter().map(|v| v.to_bits()).collect();
            assert_eq!(
                bits_a, bits_b,
                "arm magnitudes byte-identical across emerge"
            );
        }
    }

    #[test]
    fn emerge_civilization_is_the_only_n_civ_growth_route_in_worldstate() {
        // (c)(3) Encapsulation guard (§C / OD-8): there is no other route in WorldState that GROWS
        // n_civ. with_dims sets it at construction; from_header keeps it 0; emerge_civilization is the
        // sole post-construction grower. This test documents + pins the contract: starting from a
        // genesis world, the ONLY way to reach n_civ > 0 is emerge_civilization.
        //
        // (A source-level guard test cannot grep production here, but the design makes it structural:
        // `n_civ` is read in many engines via `let n_civ = prev.n_civ;` but WRITTEN nowhere except
        // this method — verified by the orchestrator's workspace grep `\.n_civ\s*[+\-]?=`.)
        let ws = WorldState::from_header(&header_with_charge(4, 1.0e-3));
        assert_eq!(ws.n_civ, 0, "from_header leaves n_civ at 0 (no auto-grow)");
        let mut ws = ws;
        let i = ws.emerge_civilization(1).expect("emerge ok");
        assert_eq!((i, ws.n_civ), (0, 1), "emerge is the grower");
    }
}
