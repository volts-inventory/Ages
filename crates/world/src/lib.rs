//! `ages-world` — the schema-versioned `Header`, the `WorldState` structure-of-arrays
//! plus bounded arenas, the `Event`/keyframe value, and `StepError`. The shared registry of
//! state types.
//!
//! CROSS-CUTTING: the `WorldState` field registry and `Header` are single-owner — every
//! engine that owns a new quantity edits this crate (ARCHITECTURE §2).
//!
//! # FROZEN vs PROVISIONAL
//!
//! FROZEN (ARCHITECTURE §3.1/§3.2/§3.8): the [`Header`] field set + the
//! [`Header::reproduce_key`]/[`Header::render_key`] **split version gate** (NF-6), the [`WorldState`]
//! structure-of-arrays SHAPE + the bounded-arena discipline (§6 — ceilings are array bounds, not
//! counters), the [`Event`] variant set, and the [`StepError`] variant set. PROVISIONAL (single-owner
//! edits land here in P1+): the concrete per-engine scalar field set on [`WorldState`], the
//! per-variant payload LAYOUTS of [`Event`] (versioned by `feed_schema_version`), the arena element
//! payload types, and the numeric constant VALUES inside the embedded `ConstantsTable` (D-006).
//!
//! ## Split version gate (NF-6 / LEARNINGS L06)
//!
//! [`Header::reproduce_key`] gates a reproduce on the FULL identity (draw-schema +
//! constants-content fingerprint + build/platform fingerprint); [`Header::render_key`] gates a
//! re-render on the feed/projection schema version ONLY. The two keys share NO field, so a
//! layout-only feed bump never blocks reproduce and a draw/constants bump never blocks re-render.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

mod arena;
mod error;
mod event;
mod header;
// M8-CHECKPOINT-SERDE (D-124): the manual, length-validating serde impls for the bounded-array
// primitives (`FixedCap` / `TraitVec`). Compiled ONLY behind the opt-in `checkpoint` feature; the
// default kernel build never sees it, staying serde-free + byte-identical (D-124).
#[cfg(feature = "checkpoint")]
mod serde_impls;
mod state;

pub use arena::{
    CellArena, ChannelState, CollapseTag, ConfirmationState, ContentKey, DerivedChannel,
    DerivedChannelId, Edge, EdgeId, EdgeKind, FixedCap, KnowledgeArena, Node, NodeId, PhenomenonId,
    QualBand, QualSign, RecordRef, RelationType, SenseId, TraitVec,
};
pub use error::{SchemaError, StepError};
pub use event::{
    AbortCause, BeatKind, CommittedEpochClass, Diagnostic, Event, Keyframe, LineageRender,
    RenderDigest, RenderState, CAUSE_CIVIL_WAR, CAUSE_COHESION_FRACTURE,
    CAUSE_COMPOUNDING_PRESSURE, CAUSE_CULTURAL_LOCK, CAUSE_DEPOPULATION, CAUSE_DYNASTY,
    CAUSE_FOOD_CRISIS, CAUSE_KNOWLEDGE_PLATEAU, CAUSE_NONE, CAUSE_RESOURCE_DEFICIT,
    CAUSE_RESOURCE_EXHAUSTION, CAUSE_SUCCESSION, CAUSE_TERRITORY_TOO_SMALL, CAUSE_WAR,
    NO_OBJECT_CIV, NO_SUBJECT_CIV,
};
pub use header::{
    build_platform_fp, EngineOrder, GridParams, Header, ScheduleParams, HEADER_SCHEMA_VERSION,
};
pub use state::{
    BeliefDescriptor, BeliefIntensity, BodyPlan, BodySizeClass, CellTransferError, CivBand,
    CivClock, CivDetailLevers, CivPhase, CivState, ClimateMode, CollapseScalar, CollapseSeverity,
    DriverBand, DynamoState, FigureProminence, FigureRole, FigureSlot, FigureState,
    FinalPopulation, InheritanceDescriptor, LifeExpectancyBand, LineageSlot, MetabolicTempo,
    MindType, MythTag, PopTransferError, PressureKind, Reservoirs, SenseModalitySet,
    SurplusReserveBand, SurvivalLift, SurvivorFraction, TechCapabilitySet, TectonicMode, WorldEra,
    WorldState, ANGMOM_ARM_COMPANION, ANGMOM_ARM_COUNT, ANGMOM_ARM_ORBITAL, ANGMOM_ARM_SPIN,
    BELIEF_DESCRIPTOR_WIDTH, CARBON_ARM_ATM_CO2, CARBON_ARM_BIOMASS, CARBON_ARM_BURIED_ORGANIC,
    CARBON_ARM_COUNT, CARBON_ARM_CRUST, CARBON_ARM_MANTLE_CARBONATE, CIV_CEILING, CIV_ELITE_MAX,
    CLIMATE_VOLATILE_INVARIANT, CLIMATE_VOLATILE_SPECIES, DEEP_VOLATILE_ARM_COUNT,
    DEEP_VOLATILE_ARM_MANTLE, DEEP_VOLATILE_ARM_SURFACE, DEEP_VOLATILE_INVARIANT,
    DEEP_VOLATILE_SPECIES, DOGMATISM_ACCUMULATOR_MAX, ENERGY_ARM_COUNT, ENERGY_ARM_ESCAPE,
    ENERGY_ARM_INTERIOR_THERMAL, ENERGY_ARM_ORBITAL, ENERGY_ARM_RADIOGENIC, ENERGY_ARM_SPIN,
    FIGURE_CAP, FOCAL_SLOT, FOUNDING_TICK_UNFOUNDED, H, INFLUENCE_LEVEL_MAX, K,
    MAX_DERIVED_CHANNELS, MAX_EDGES, MYTH_INHERITANCE_WIDTH, NITROGEN_ARM_COUNT,
    NITROGEN_ARM_CRUST, NITROGEN_ARM_MANTLE, NO_CIV_PARENT, NUTRIENT_INVARIANT, N_BINS,
    N_PRESSURES, REDOX_ARM_ATM_O2, REDOX_ARM_BURIED_ORGANIC, REDOX_ARM_COUNT, REDOX_ARM_ESCAPE,
    REDOX_ARM_OXIDIZED_MINERAL, REDOX_ARM_REDUCED_CRUST, REDOX_ARM_REDUCED_GAS, REDOX_INVARIANT,
    SILICATE_ARM_CONTINENTAL_CRUST, SILICATE_ARM_COUNT, SILICATE_ARM_MANTLE_BUDGET,
    SILICATE_INVARIANT, SINCE_INACTIVE, STANDING_RELATIONS_MAX, STANDING_RELATIONS_NEUTRAL,
    TECH_CAPABILITY_BASIS, VOLATILE_ARM_ATMOSPHERE, VOLATILE_ARM_COUNT, VOLATILE_ARM_ESCAPE,
};

// Re-export the foundation types the shared schema is expressed in terms of, so downstream crates
// (engine/record/cli) build the FROZEN signatures against ONE canonical path (ARCHITECTURE §3).
pub use ages_conserve::{ArmId, ConserveError, Invariant, SpeciesId, Stock, TransferReceipt};
