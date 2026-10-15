//! Engine 10 (CONCEPTUAL) / REGISTER `const ID = 11` — the **Technology** engine (Fast tier), M5/P3,
//! BACKLOG `P3-TECH` / `P3D-TECH-SUBGRAPH`, M5-DEEPEN Wave 1, AUDIT F-M5-2 + F-M5-6. Satisfies
//! **AC-P3-03**: realized CAPABILITY appears ONLY where the THREE foundations coincide — a confirmed-
//! knowledge SUBGRAPH × the realized MANIPULATOR capability × the available RESOURCES. A world lacking
//! ANY ONE foundation takes a DIFFERENT road: it does NOT realize that capability (and does NOT "catch
//! up late" without the foundation — the bit is re-derived from the CURRENT foundations every step,
//! never latched).
//!
//! # F-M5-2 — capability EMERGES from the confirmed-subgraph SHAPE, NOT an authored count ladder
//!
//! REQUIREMENTS "Tools and the shape of progress" is emphatic: there is **deliberately no single ladder
//! of progress**, a capability is **not an authored tree node on a menu**, "combustion is not a menu
//! entry" — capability is **whatever capability emerges from the subgraph the civilization actually
//! discovered**. The unit that gates a capability is therefore a **graph NODE / small subgraph** (a
//! confirmed relation over manipulable observed variables), NOT a node COUNT and NOT an arm-labelled
//! ladder. This module derives the realized-capability identity from the confirmed subgraph's SHAPE:
//!
//! - A **foundation** is a CONFIRMED relation node in the cell/civ's `prev.knowledge` arena,
//!   characterized by its bound CHANNEL identity `(sense, phenomenon)` crossed with its `(relation
//!   FORM, dependency DEPTH)` — its position in the knowledge graph AND which observed channels the
//!   relation actually binds, read by scanning the arena's PUBLIC `Node` slots (the `content_key`
//!   already carries `{sense, phenomenon, relation}`) + the `DependsOn` edge structure (the §J /
//!   D-035(a) public-field graph query, NF-1; depth via [`ages_science::graph::dependency_depth`],
//!   form via [`ages_science::grammar`]). NO node count gates anything.
//! - The realized-capability IDENTITY is [`capability_bit`]`(content_key, depth)` — a deterministic,
//!   content-free integer reduction of the SHAPE *and* the bound CHANNELS into the versioned basis
//!   (the F-M5-2 deepest fidelity, D-047 / D-051 OQ-1(a): module-scope PROVISIONAL integer logic, NOT
//!   a `ConstantsTable` field — no constants fingerprint move, no schema bump). Two civs that confirm
//!   relations binding DIFFERENT observed channels — even at the SAME relation FORM and the SAME
//!   dependency DEPTH — realize genuinely DIFFERENT capability bits (and a DIFFERENT bound resource
//!   arm); two that confirm the SAME channel realize the SAME bit. A different ROAD, not a later rung
//!   of one shared ladder (strengthening AC-P3-03's "different road" from FORM-keyed to CHANNEL-CONTENT-
//!   keyed; REQUIREMENTS L2414-2417 "a fuel channel / an oxidizer channel / an ignition-precedence
//!   relation — capability = the subgraph the civ discovered crossed with manipulator + resources").
//! - The named RESOURCE arm a capability acts back on is DERIVED from the bound CHANNEL ([`channel_arm`]
//!   — a content-free reduction of `(sense, phenomenon)` onto the fixed [`RESOURCE_ARMS`] order), never
//!   an authored per-bit arm label nor the bare relation FORM. So the back-action's accounting (D-040)
//!   is unchanged — still the FOUR existing named arms via paired [`Reservoirs::transfer_arm`], so
//!   [`WorldState::conserved_arm_magnitudes`] stays BYTE-IDENTICAL (D-044, no new arm) and the L60 per-
//!   arm transfer dedup is preserved — but WHICH arm a discovered foundation draws on is read off the
//!   bound channel, not the bare form, not picked from a menu.
//!
//! # The AC-P3-03 three-way coincidence (subgraph-SHAPE ∩ manipulator ∩ resources)
//!
//! For each `(cell, civ)` whose knowledge arena exists (`prev.knowledge[cell * n_civ + civ]`, when
//! `n_civ > 0`), each confirmed-subgraph foundation realizes its capability bit iff ALL THREE hold:
//!
//! 1. **Subgraph SHAPE** — the cell/civ holds a CONFIRMED node of this relation FORM at this dependency
//!    DEPTH (a held relation, the gating graph node — read ONE-STEP-LAGGED from `prev.knowledge`, never
//!    the freshly-updated same-step graph, the REQUIREMENTS observation-mediated one-step-lag rule).
//! 2. **Manipulator** — engine 6's realized [`WorldState::manipulator_capability`] at the cell reaches
//!    the form's manipulator demand ([`form_manipulator_floor`] — a cohort trait-frequency in `[0, 1]`;
//!    a richer/deeper form demands stronger manipulators, a radial sessile colony realizes nothing).
//! 3. **Resources** — the FORM-BOUND resource arm balance (read-only via `arms` / `prev`, NEVER a
//!    write) reaches [`RESOURCE_FLOOR`].
//!
//! Missing the subgraph-shape OR the manipulator OR the resources ⇒ the capability stays UNREALIZED.
//! The bitset is written into the per-(cell, civ) [`WorldState::tech_capability`] (`TechCapabilitySet`,
//! bounded over the versioned [`ages_world::TECH_CAPABILITY_BASIS`], NF-3).
//!
//! # F-M5-2 teeth 3 + 4 (grammar-symmetry + path-divergence) — mechanized, not asserted
//!
//! - **Tooth 3 (grammar-symmetry):** no relation FORM is reachable by fewer dependency edges than its
//!   channel-relabeling rotations. Mechanized by reading the existing grammar lattice-symmetry property
//!   [`ages_science::grammar::assert_lattice_symmetry`] — a depth-derivation that respects it cannot
//!   encode a preferred road by making one form structurally cheaper. [`grammar_symmetry_holds`] surfaces
//!   it; the capability-from-depth derivation is only meaningful BECAUSE the lattice is symmetric.
//! - **Tooth 4 (path-divergence):** the minimal FOUNDATIONAL subgraph of a road (its confirmed nodes
//!   that are NOT mere dependents — the road's formative prerequisites) EXCLUDES the universal channel-
//!   adjacency seeding step (a depth-0 base form with no `DependsOn` prerequisite — universal by
//!   construction, so never a road-distinguishing ancestor). [`minimal_foundational_forms`] computes it;
//!   two roads whose minimal foundational subgraphs are an antichain (neither a subset of the other,
//!   seed-step excluded) are GENUINELY divergent in their formative phase. The AC-P3-04 ensemble oracle
//!   grades the antichain; this module supplies the seed-excluding minimal-subgraph reader it needs.
//!
//! # Experiments + conservative back-action (the conserved MOVES Tech OWNS — L45 single-writer)
//!
//! Once a `(cell, civ)` realizes ≥ 1 rung, Technology applies two CONSERVED, PAIRED moves on the EXISTING
//! resource arms (it adds NO new conserved arm — L45):
//!
//! - **Experiment** — a SMALL conserved perturbation: a paired [`Reservoirs::transfer_arm`] within a
//!   resource arm (both legs from ONE `amount` binding ⇒ the invariant's global sum is unchanged, closes
//!   to `ε_tol`).
//! - **Back-action** — conservative draw-down / emissions / land-use: paired [`Reservoirs::transfer_arm`]
//!   legs on the NAMED resource arms (Carbon land-use biomass → atmospheric CO2; Redox emissions
//!   reduced-gas → atmospheric O2; Volatile draw-down atmosphere → escape; Phosphorus land-use available
//!   → buried). EVERY leg is paired (debit == credit by construction), so the global sum CLOSES. Tech is
//!   the SOLE ACCOUNTANT of its anthropogenic draw-down / emissions / land-use PROCESS (single-writer per
//!   PROCESS — D-040). The Carbon biomass ↔ atm-CO2, Redox reduced-gas → atm-O2, and Volatile atmosphere
//!   ↔ escape LEGS are SHARED with Geology-surface (photosynthesis / respiration) and Climate (thermal
//!   escape) as DISTINCT independently-paired fluxes — no single physical flux is double-counted, and
//!   conservation closes per-invariant via the host `assert_closure`. The outflow is NEVER
//!   clamped/rescaled: positivity is the scheduler's concern — [`propose_fluxes`] reports the binding
//!   outflow so an over-large back-action SHRINKS the step (like Life / Civ), never a clamp.
//!
//! # A Beat on a capability emergence (REUSE — no new variant, NF-6)
//!
//! When a `(cell, civ)` realizes a NEW rung this step (a bit set that was clear in `prev`), Technology
//! emits an [`Event::Beat`] carrying the capability-rung archetype label ([`CAPABILITY_RUNG_BEAT_LABEL`]
//! — the P3 beats REUSE [`BeatKind`], the label id distinguishes the kind; D-039 / event.rs).
//!
//! # Time-addressed draws (D-014, AC-P0-04 / NF-1) + totality (NF-7)
//!
//! Capability realization is a PURE THRESHOLD function of the committed foundations (no draw — byte
//! identical run-to-run). The FROZEN per-purpose `purpose_tag` consts (experiment / back-action) are
//! pinned so a later stochastic refinement has a stable, distinct coordinate; the one audit-visible draw
//! (the experiment perturbation magnitude jitter) is addressed by `(cell, civ, tag)` so it perturbs no
//! other engine's or cell's draw. Every per-cell read is a total `.get(..)`; every map is rational +
//! bounded (no transcendental — NF-1); `n_civ == 0` (no arenas) is a total no-op.
// domain jargon (SoA, NF-*, AC-*, D-0*, P3-*, ε_tol) reads better unbackticked
#![allow(clippy::doc_markdown)]
// The crate-root `pub use technology::{technology_engine_set, TechnologyEngine};` re-export is now wired in
// `lib.rs` (the deferred orchestrator-serialized step after Wave 2), so the API is LIVE — the temporary
// module-scope `#![allow(dead_code)]` export seam has been removed. Reserved FROZEN consts keep their own
// per-const `#[allow(dead_code)]`.

use ages_conserve::{ArmId, Flux};
use ages_engine::{Engine, EngineSet, EngineSetError, RateClass, Reservoirs, StepCtx};
use ages_numerics::{draw_unit, DrawAddr};
use ages_schedule::Schedule;
use ages_science::grammar;
use ages_world::{
    BeatKind, ConfirmationState, ContentKey, DriverBand, Event, Invariant, KnowledgeArena, Node,
    NodeId, PhenomenonId, RelationType, SenseId, StepError, Stock, SurvivalLift, TechCapabilitySet,
    WorldState, CARBON_ARM_ATM_CO2, CARBON_ARM_BIOMASS, CARBON_ARM_BURIED_ORGANIC, CAUSE_NONE,
    CLIMATE_VOLATILE_INVARIANT, NO_CIV_PARENT, REDOX_ARM_ATM_O2, REDOX_ARM_REDUCED_GAS,
    REDOX_INVARIANT, TECH_CAPABILITY_BASIS, VOLATILE_ARM_ATMOSPHERE, VOLATILE_ARM_ESCAPE,
};

/// The engine number (`1..=12`). Technology's REGISTER `const ID = 11` (the conceptual engine 10 takes
/// register slot 11 — the +1 conceptual→register offset the dual-tier Geology introduced, D-033/D-039;
/// register slots 1..=10 are Star/Interior/Climate/Geology-deep/Geology-surface/Life/Senses-Minds/
/// Science/Belief/Civilizations). Single source of truth: used BOTH as `const ID` and as the
/// `DrawAddr.engine_id` (a divergence would be a determinism footgun). [`EngineSet::register`] enforces
/// ID uniqueness + range.
const TECHNOLOGY_REGISTER_ID: u8 = 11;

/// The PROVISIONAL beat archetype label for a capability-rung EMERGENCE (a new rung realized this step).
/// P3 beats REUSE [`BeatKind`] (no new `Event`/`BeatKind` variant — D-039 / event.rs); the label id
/// distinguishes the kind. Sits in its OWN FREE band `0x7F00` (D-065): re-assigned from the former
/// `0x7E00`, which COLLIDED with interior's `TECTONIC_BEAT_BASE` Stagnant-mode tip — after the move
/// `0x7E00` is unambiguously interior-tectonic and `0x7F00` is unambiguously technology. PROVISIONAL
/// (the label table is versioned, frozen at P4 — AC-P4-04).
const CAPABILITY_RUNG_BEAT_LABEL: u16 = 0x7F00;

// --- Frozen `purpose_tag` consts (AC-P0-04 / NF-1). Technology owns these; the enum→u16 mapping is
//     FROZEN (pinned forever — a draw-schema bump, not a silent reorder, is the only way to change them).
//     Each engine addresses by its OWN `engine_id`, so the tags need only be distinct WITHIN engine 11. ---

/// `purpose_tag` for the experiment-perturbation magnitude jitter (the one audit-visible draw — a small
/// coordinate-addressed factor on the conserved experiment move; never perturbs the capability bits).
const TECH_EXPERIMENT: u16 = 0;
/// `purpose_tag` for a back-action refinement draw — RESERVED for a future stochastic refinement (the
/// back-action magnitude is a deterministic fraction this task; the tag is pinned but not consumed by a
/// `draw_unit` so a later refinement has a stable, distinct coordinate). Referenced by the schema test.
#[allow(dead_code)]
const TECH_BACK_ACTION: u16 = 1;

// =====================================================================================================
// Provisional module-scope physics consts (D-028 / D-006). DIRECTIONALLY sensible, NOT P5-calibrated.
// RATIONAL only (no transcendental — NF-1). There is NO authored capability ladder: a capability EMERGES
// from the SHAPE of the confirmed knowledge subgraph (the relation FORM + dependency DEPTH of a confirmed
// node), crossed with the manipulator capability + the FORM-derived resource arm. A world LACKING a
// foundation does NOT realize the capability (the AC-P3-03 coincidence + "different road"; F-M5-2).
// =====================================================================================================

/// The named RESOURCE invariant a capability's back-action draws on — DERIVED from the relation FORM of
/// the discovered foundation ([`form_arm`]), NOT an authored per-capability label. A small closed enum
/// (NOT a float) selecting which of the FOUR named arms (Carbon / Redox / Volatile / Phosphorus) the
/// foundation's process is bound to — the L45 / D-040 single-writer back-action legs Tech OWNS.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ResourceArm {
    /// The Carbon arm (land-use / agriculture processes — biomass ↔ atmospheric CO2).
    Carbon,
    /// The signed Redox electron-equivalent ledger (combustion / metallurgy — reduced-gas ↔ O2).
    Redox,
    /// The Climate Volatile arm (atmospheric draw-down — atmosphere ↔ the terminal escape sink).
    Volatile,
    /// The per-cell Phosphorus nutrient arm (intensive land-use — available ↔ buried nutrient).
    Phosphorus,
}

/// The fixed iteration order of the four named resource arms (NF-1 — a stable scan order for the
/// per-arm back-action accumulation + the per-cell realization scan; no `HashMap` iteration).
const RESOURCE_ARMS: [ResourceArm; 4] = [
    ResourceArm::Carbon,
    ResourceArm::Redox,
    ResourceArm::Volatile,
    ResourceArm::Phosphorus,
];

/// The NEUTRAL/default minimum FORM-bound resource-arm balance a discovered foundation needs to realize
/// its capability (the resource foundation of the three-way coincidence). A single floor (NOT a
/// per-capability ladder rung): the menu is gone — what differs between roads is WHICH arm a discovered
/// form binds, read off the subgraph SHAPE, not an authored increasing threshold.
///
/// M75-TECH-PREREQ (D-101 — the 3rd GAP-A leg): this is now the NEUTRAL ANCHOR of the
/// `tech_resource_floor` lever (the committed mirror `WorldState::tech_resource_floor`, genesis-default
/// `1.0`). The engine reads the LEVER per firing (threaded in from `prev`); this const is the byte-
/// identity reference the neutral default reproduces AND the conservative fallback when the committed
/// lever is non-finite. PROVISIONAL (D-006).
const RESOURCE_FLOOR: f64 = 1.0;

/// The dependency-DEPTH cap the foundation reader passes to [`ages_science::graph::dependency_depth`]
/// (NF-3 bound on the longest `DependsOn` walk). Mirrors the constants `graph_depth_cap` magnitude; a
/// deeper-than-cap chain reports the cap (the walk is depth-limited, never unbounded).
const DEPTH_CAP: u32 = 16;

/// The capability-basis bit a confirmed foundation of content-key `key` (its bound CHANNELS
/// `(sense, phenomenon)` + relation FORM) at dependency `depth` realizes — a deterministic, content-free
/// INTEGER reduction of the subgraph SHAPE *and* the bound channels into the versioned basis (F-M5-2 /
/// D-047, the deepest fidelity). The bit is
///
/// ```text
/// bit = (form_id * DEPTH_BANDS + depth_band) * CHANNEL_BUCKETS + channel_bucket
/// ```
///
/// so two foundations of DIFFERENT relation FORM, the SAME form at a DIFFERENT depth band, OR the SAME
/// form+depth binding DIFFERENT observed CHANNELS realize DIFFERENT bits (a genuinely different road —
/// REQUIREMENTS L2414-2417: which channels the relation binds is the capability identity); the SAME
/// channel+form+depth realizes the SAME bit. NOT a node count, NOT an arm-labelled menu entry. The
/// channel bucket is a pure integer reduction of the two `u16` channel ids (no float, no HashMap, no
/// transcendental — NF-1; module-scope PROVISIONAL logic, NOT a `ConstantsTable` field — D-051 OQ-1(a),
/// no constants fingerprint move). Out-of-basis shapes map to no bit (a total `None`).
///
/// The depth is BANDED (coarse buckets) and the channel is BUCKETED so the bit space stays bounded by the
/// basis (NF-3) regardless of how deep a road's chain grows or how large the channel ids are. The mapping
/// is read-never-chosen: the engine never picks a bit, it reads the channel + form + depth off the
/// confirmed subgraph node's `content_key` and reduces it.
#[must_use]
fn capability_bit(key: ContentKey, depth: u32) -> Option<usize> {
    // The relation-form id (the FROZEN discriminant order shared by the grammar + content-key order).
    let form_id = usize::from(grammar::form_of(key.relation).relation as u8);
    // Coarse depth band (DEPTH_BANDS buckets): a base/seed form (depth 0) is band 0; a derived form one
    // edge deep is band 1; deeper composed forms are band 2 (saturating). Banding keeps the basis bound.
    let band = depth_band(depth);
    // The bound-CHANNEL bucket (CHANNEL_BUCKETS): a content-free integer reduction of the two channel
    // ids onto a small bucket, so a DIFFERENT bound channel lands in a DIFFERENT low bit even at the same
    // form+depth. Read off the confirmed node's `content_key`, never authored.
    let channel = channel_bucket(key.sense, key.phenomenon);
    // The SHAPE coordinate (form × depth band), then crossed with the channel bucket in the low position.
    let shape = form_id
        .checked_mul(DEPTH_BANDS)
        .and_then(|b| b.checked_add(band))?;
    let bit = shape
        .checked_mul(CHANNEL_BUCKETS)
        .and_then(|b| b.checked_add(channel))?;
    (bit < TECH_CAPABILITY_BASIS).then_some(bit)
}

/// The number of coarse dependency-DEPTH bands a foundation's bit is keyed on (NF-3 — keeps the
/// `(form_id * DEPTH_BANDS + band) * CHANNEL_BUCKETS + channel` bit space within the basis). A base/seed
/// form is band 0, a derived form band 1, a deeper composed chain band 2 (saturating).
const DEPTH_BANDS: usize = 3;

/// The number of coarse bound-CHANNEL buckets a foundation's bit is keyed on (D-047). Two so the SHAPE ×
/// channel cross `(form_id * DEPTH_BANDS + band) * CHANNEL_BUCKETS + channel` stays within the versioned
/// basis (NF-3): the widest reachable bit is `(form_id 4 × DEPTH_BANDS + band) * 2 + 1`; with the four
/// binary FORMS (ids 1..=4) at depth band 0 the bits are `{6,7,9,..,25}` and Periodic@band0 maps to
/// `30/31` — all `< TECH_CAPABILITY_BASIS = 32`. A third bucket would overflow the basis, so two distinct
/// channel-classes per (form, band) is the channel resolution the basis affords. PROVISIONAL (D-006).
const CHANNEL_BUCKETS: usize = 2;

/// The bound-CHANNEL bucket (`0..CHANNEL_BUCKETS`) of a confirmed foundation's content key — a CONTENT-
/// FREE integer reduction of the two `u16` channel ids `(sense, phenomenon)` onto a small bucket (D-047).
/// The bucket is the parity of `sense XOR phenomenon`: XOR mixes both channel components (so neither is
/// ignored — swapping sense and phenomenon is the same channel-pair, which is the intended modality/
/// phenomenon symmetry), and the low-bit reduction is deterministic, total, and free of float / HashMap /
/// transcendental (NF-1). Two relations binding DIFFERENT channels land (modulo the bucket collision rate
/// the basis affords) in DIFFERENT buckets ⇒ DIFFERENT bits even at the same form+depth.
#[must_use]
fn channel_bucket(sense: SenseId, phenomenon: PhenomenonId) -> usize {
    // Reduce in the `usize` domain (the XOR of two u16 is a small non-negative integer) to avoid a
    // lossy `usize → u16` cast on the modulus; CHANNEL_BUCKETS is tiny, so this never overflows.
    usize::from(sense.0 ^ phenomenon.0) % CHANNEL_BUCKETS
}

/// Coarse depth band of a confirmed foundation (`0..DEPTH_BANDS`): depth 0 (base/seed, all-raw form) is
/// band 0; depth 1 (one `DependsOn` edge onto a producer) is band 1; depth ≥ 2 (a deeper composed
/// chain) saturates to band 2. Total / no panic (NF-7).
#[must_use]
fn depth_band(depth: u32) -> usize {
    match depth {
        0 => 0,
        1 => 1,
        _ => DEPTH_BANDS - 1,
    }
}

/// The named RESOURCE arm a foundation's process acts back on — a CONTENT-FREE reduction of the bound
/// CHANNEL `(sense, phenomenon)` onto the fixed [`RESOURCE_ARMS`] order (D-047: which arm a discovered
/// foundation draws on is read off WHICH CHANNELS the relation binds, not the bare relation FORM nor an
/// authored menu — REQUIREMENTS L2414-2417, "a fuel channel / an oxidizer channel"). The reduction is the
/// channel-id SUM modulo the four named arms: a content-free integer fold of the two `u16` ids (no float,
/// no HashMap, no transcendental — NF-1) that names which of the FOUR physical PROCESS classes (Carbon
/// land-use / Redox combustion / Volatile draw-down / Phosphorus land-use) the channel's foundation is
/// bound to. Two foundations binding DIFFERENT channels may draw on DIFFERENT arms even at the same FORM;
/// the same channel always draws on the same arm. The back-action still moves ONLY these four existing
/// arms via paired [`Reservoirs::transfer_arm`], so [`WorldState::conserved_arm_magnitudes`] stays
/// byte-identical (D-040 / D-044). PROVISIONAL (D-006).
#[must_use]
fn channel_arm(sense: SenseId, phenomenon: PhenomenonId) -> ResourceArm {
    // A content-free fold of the bound-channel ids onto the fixed four-arm order. The wrapping SUM of the
    // two ids (widened to usize to avoid a lossy cast on the modulus) mod the arm count mixes both channel
    // components; the result indexes RESOURCE_ARMS in its frozen scan order. Total / no panic (the index
    // is always `< RESOURCE_ARMS.len()`).
    let idx = (usize::from(sense.0) + usize::from(phenomenon.0)) % RESOURCE_ARMS.len();
    RESOURCE_ARMS[idx]
}

/// The minimum realized MANIPULATOR capability (engine 6's cohort trait-frequency, `[0, 1]`) a relation
/// FORM demands to be acted upon — a CONTENT-FREE form→demand map (a richer / structurally-deeper form
/// binds variables a stronger body must manipulate). Read off the SHAPE, not an authored per-rung floor.
/// PROVISIONAL (D-006).
#[must_use]
fn form_manipulator_floor(form: RelationType) -> f64 {
    match form {
        // A base periodicity observable demands only modest manipulators (a present body).
        RelationType::Periodic | RelationType::None => 0.2,
        // The co-variation forms demand a working manipulator (act on a pair of variables).
        RelationType::MonotoneIncreasing | RelationType::MonotoneDecreasing => 0.4,
        // A gated threshold regime demands stronger manipulators (act precisely on a tipping band).
        RelationType::Threshold => 0.5,
        // A conserved trade-off demands the strongest manipulators (intensive intervention).
        RelationType::Conservation => 0.6,
    }
}

/// The fraction of the bound resource arm's source balance a realized capability's BACK-ACTION draws down per
/// step (a conservative draw-down / emission / land-use — PROVISIONAL D-006). Small so a single step's
/// back-action is sub-stock on a healthy arm (the over-large case shrinks the step via `propose_fluxes`).
const BACK_ACTION_FRACTION: f64 = 0.05;

/// The BASE fraction of the bound resource arm's source balance a realized capability's EXPERIMENT
/// perturbation moves (a SMALL conserved perturbation — PROVISIONAL D-006). Modulated by the audit-
/// visible experiment draw `[0, 1)` so the magnitude is coordinate-addressed (never perturbing the bits).
const EXPERIMENT_BASE_FRACTION: f64 = 0.005;

/// TECH-CLIMATE — the half-saturation breadth `K` in the industrialization emission ramp
/// `breadth/(breadth + K)`: a world whose peak civ holds ~K realized capabilities emits at HALF the
/// `tech_emission_scale` lift; deeper-industrial breadths approach the full multiplier. PROVISIONAL (D-006).
const EMISSION_BREADTH_HALF: f64 = 8.0;

/// TECH-CLIMATE — the hard cap on the Carbon emission multiplier, keeping the back-action SUB-THROUGHPUT
/// (`BACK_ACTION_FRACTION 0.05 · mult ≤ 0.8 < 1` ⇒ self-limiting, never drives biomass negative). PROVISIONAL.
const EMISSION_MULT_CAP: f64 = 16.0;

/// The Carbon ANTHROPOGENIC-EMISSION multiplier (≥ 1.0) for the committed world `prev` — the TECH-CLIMATE
/// industrialization → climate coupling. Scales Technology's Carbon (biomass → atm-CO2) back-action by
/// `1 + tech_emission_scale · breadth/(breadth + EMISSION_BREADTH_HALF)`, where `breadth` is the PEAK
/// realized capability count (popcount) across all (cell, civ) committed bitsets — so an industrialized
/// world (many realized capabilities) emits proportionally more CO2 and warms its climate. A PURE, TOTAL,
/// RATIONAL fn of committed state (no draw, no transcendental, denominator always > 0 — NF-1 / NF-7). At
/// the NEUTRAL lever (`tech_emission_scale <= 0` / non-finite) it returns EXACTLY 1.0 for every world ⇒
/// the Carbon emission reproduces the historical fixed `BACK_ACTION_FRACTION · throughput` BYTE-IDENTICALLY
/// (the OD-7 / provisional anchor). Applied IDENTICALLY in [`TechnologyEngine::advance`] (the live move) and
/// [`TechnologyEngine::worst_back_action`] (the admissibility projection), so the proposed outflow scales
/// with the applied one and the positivity (never-go-negative) bound is preserved.
#[must_use]
fn carbon_emission_mult(prev: &WorldState) -> f64 {
    #![allow(clippy::neg_cmp_op_on_partial_ord)]
    let scale = prev.tech_emission_scale;
    if !(scale > 0.0) {
        return 1.0; // NEUTRAL (or non-finite / negative): exact 1.0 ⇒ byte-identical emission.
    }
    // The PEAK realized capability breadth across all (cell, civ) committed bitsets (the world's most
    // industrialized civilization sets the anthropogenic forcing). Total scan in stable order (NF-1).
    let mut peak: u32 = 0;
    for set in &prev.tech_capability {
        let pop: u32 = set.bits.iter().map(|w| w.count_ones()).sum();
        if pop > peak {
            peak = pop;
        }
    }
    let breadth = f64::from(peak);
    let ramp = breadth / (breadth + EMISSION_BREADTH_HALF); // [0, 1) — denominator ≥ HALF > 0, total
    (1.0 + scale * ramp).clamp(1.0, EMISSION_MULT_CAP)
}

/// Engine 10 (conceptual) / register-id 11 — the Technology engine (D-039). ZERO-SIZED: all run
/// coordinates arrive per-firing in the [`StepCtx`] the host threads into [`Engine::advance`] (D-014).
///
/// Build one with [`TechnologyEngine::new`], then register it into a host [`EngineSet`] (directly or via
/// [`technology_engine_set`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct TechnologyEngine;

impl TechnologyEngine {
    /// Build the Technology engine (zero-sized — all run coordinates arrive via [`StepCtx`]).
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// The per-(cell, civ) [`DrawAddr`] for purpose `tag` (a distinct coordinate per (cell, civ, purpose)
    /// triple — AC-P0-04; changing one cell/civ's experiment draw perturbs no other).
    fn cell_addr(ctx: &StepCtx, cell: u32, civ: u16, tag: u16) -> DrawAddr {
        DrawAddr {
            seed: ctx.seed,
            draw_schema_version: ctx.draw_schema_version,
            macro_tick: ctx.macro_tick,
            sub_step_coord: ctx.sub_step_coord,
            engine_id: Self::ID,
            cell_index: cell,
            civ_index: civ,
            purpose_tag: tag,
        }
    }

    /// The BINDING per-arm back-action outflow over the committed world — a PURE function of `prev`. For
    /// each named resource arm Tech draws on, derives the total proposed back-action outflow (summed over
    /// the cells/civs that REALIZE a capability whose discovered FORM binds that arm) and reports the
    /// SINGLE worst-binding arm's `(outflow_rate, standing)` — the one whose projected balance `standing +
    /// (-rate)·dt` reaches zero soonest. Returned by [`TechnologyEngine::propose_fluxes`] so the scheduler
    /// shrinks for the actual offending arm (the AC-P1-02b discipline). `None` when no realized capability
    /// draws on a positive arm.
    ///
    /// Determinism (NF-1): scans arms in the fixed [`RESOURCE_ARMS`] order, cells/civs in ascending index
    /// order, the confirmed foundations of each arena in stable slot order; the "binds sooner" compare is
    /// by CROSS-MULTIPLICATION (no division → no NaN), strict `>` keeps the first arm on ties. No `HashMap`
    /// iteration. The realization reads `prev.knowledge` (the one-step-lag SHAPE) + `prev` resource arms.
    #[must_use]
    fn worst_back_action(prev: &WorldState) -> Option<(ArmId, f64, f64)> {
        let n_cells = prev.n_cells;
        let n_civ = prev.n_civ;
        if n_civ == 0 {
            return None;
        }
        // Accumulate the proposed back-action outflow PER named arm (fixed order), then pick the binding
        // one. The outflow on an arm is the sum over the (cell, civ) pairs that REALIZE that arm of
        // `fraction · source` — ONE draw per realizing (arm, cell, civ), NOT one per confirmed node
        // (B1 / D-040 §C): `advance` applies a SINGLE paired move per realized arm per (cell, civ)
        // (the per-arm dedup), so the proposed outflow mirrors that count exactly — many confirmed
        // Periodic nodes that all bind Carbon are ONE Carbon draw, not one per node. This keeps the
        // count of independent rounding operations bounded by `4 arms × n_cells × n_civ`, well within
        // ε_tol, instead of scaling with the (unbounded) confirmed-node count.
        // TECH-CLIMATE: the SAME pure-`prev` Carbon multiplier `advance` applies, so the proposed outflow
        // scales with the applied one (positivity preserved — the projection never under-shrinks).
        let carbon_mult = carbon_emission_mult(prev);
        let mut best: Option<(ArmId, f64, f64)> = None;
        for &arm in &RESOURCE_ARMS {
            // D-120: the back-action is now applied ONCE PER ARM PER STEP (NOT per realizing pair), sized
            // by THROUGHPUT (biomass for Carbon). So the PROPOSED outflow is a SINGLE `BACK_ACTION_FRACTION
            // · throughput` iff ANY (cell, civ) realizes the arm — mirroring `advance` exactly. The
            // positivity STANDING is the committed `source_balance` (= biomass + buried reserve for Carbon)
            // — the genuine headroom the draw has — and `0.05 × biomass ≤ biomass ≤ source_balance`, so the
            // single draw can never drive the source negative.
            let throughput = back_action_throughput(prev, arm);
            let standing = source_balance(prev, arm);
            if !(throughput.is_finite() && throughput > 0.0 && standing > 0.0) {
                continue;
            }
            // Is this arm realized by ANY (cell, civ)? (the per-step dedup — one move per arm.)
            let mut realized_anywhere = false;
            'pairs: for cell in 0..n_cells {
                let manipulator = manipulator_at(prev, cell);
                for civ in 0..n_civ {
                    let idx = cell.saturating_mul(n_civ).saturating_add(civ);
                    let Some(arena) = prev.knowledge.get(idx) else {
                        continue;
                    };
                    if realized_arms_of(arena, manipulator, resource_floor_of(prev), &|f_arm| {
                        source_balance(prev, f_arm)
                    })
                    .contains(&arm)
                    {
                        realized_anywhere = true;
                        break 'pairs;
                    }
                }
            }
            if !realized_anywhere {
                continue;
            }
            let back_mult = if arm == ResourceArm::Carbon {
                carbon_mult
            } else {
                1.0
            };
            let rate = BACK_ACTION_FRACTION * throughput * back_mult;
            if !(rate.is_finite() && rate > 0.0) {
                continue;
            }
            let candidate = (back_action_arm_id(arm), rate, standing);
            // Pick the BINDING arm: the smallest dt-to-negative `standing / rate`. Cross-multiply to
            // avoid division: `candidate` binds strictly sooner than `best` iff `rate · best_standing >
            // best_rate · standing` (all four strictly positive). Strict `>` keeps the first arm on ties.
            let binds_sooner = best.is_none_or(|(_id, best_rate, best_standing)| {
                rate * best_standing > best_rate * standing
            });
            if binds_sooner {
                best = Some(candidate);
            }
        }
        best
    }

    /// The committed arm BALANCES the host pairs with [`TechnologyEngine::propose_fluxes`] when it calls
    /// [`ages_schedule::plan_step_with_fluxes`] (the AC-P1-02b analogue). [`ages_conserve::admissible`]
    /// projects against `balances[flux.arm.index]`, so the standing source is placed AT the back-action
    /// arm's own index (the source-cell index WITHIN its invariant), the rest zero-filled. A PURE function
    /// of `prev`. Empty when no realized capability draws on a positive arm.
    #[must_use]
    pub fn back_action_arm_balances(prev: &WorldState) -> Vec<f64> {
        match Self::worst_back_action(prev) {
            Some((arm, rate, standing)) if rate > 0.0 => {
                let idx = arm.index as usize;
                let mut balances = vec![0.0; idx + 1];
                balances[idx] = standing.max(0.0);
                balances
            }
            _ => Vec::new(),
        }
    }

    // ----- F-M5-2 SHAPE-grading surface (the AC-P3-04 ensemble oracle's PUBLIC readers) -----
    //
    // These three associated functions expose the engine's OWN content-free SHAPE→capability map + the
    // two F-M5-2 teeth (grammar-symmetry + the seed-excluding minimal foundational subgraph) so a
    // DOWNSTREAM consumer — the `harness/oracle` AC-P3-04 ensemble oracle — grades the antichain / road-
    // incomparability against the REAL engine output (not a re-derived menu) and mechanizes teeth 3 + 4
    // with genuine non-test callers (B2 / Q2). The type is already `pub` (re-exported from `lib.rs`), so
    // these are reachable cross-crate WITHOUT touching the private `mod technology;` declaration.

    /// The capability-basis bit a confirmed foundation of content-key `key` (its bound CHANNELS
    /// `(sense, phenomenon)` + relation FORM) at dependency `depth` realizes — the engine's OWN content-
    /// free CHANNEL×SHAPE→bit map ([`capability_bit`]), exposed so the AC-P3-04 oracle grades the antichain
    /// against the bit the REAL engine emits (not a re-derived menu). Takes the WHOLE `content_key` (gains
    /// the channel over the former FORM-only signature — D-047) so two roads binding DIFFERENT channels at
    /// the same form+depth grade as DISTINCT bits. `None` for an out-of-basis shape (F-M5-2). Pure / total
    /// (NF-1 / NF-7).
    #[must_use]
    pub fn capability_bit_of(key: ContentKey, depth: u32) -> Option<usize> {
        capability_bit(key, depth)
    }

    /// **Tooth 3 (grammar-symmetry)** — exposed for the AC-P3-04 oracle to enforce as a REAL precondition
    /// of its grading (a depth-derived capability is only road-neutral BECAUSE the grammar lattice is
    /// symmetric — [`grammar_symmetry_holds`]). A pure read of the grammar lattice (no RNG / float / map).
    #[must_use]
    pub fn grammar_symmetry_holds() -> bool {
        grammar_symmetry_holds()
    }

    /// **Tooth 4 (path-divergence)** — the seed-excluding MINIMAL FOUNDATIONAL capability-bit set of one
    /// `(cell, civ)` arena ([`minimal_foundational_forms`]), exposed so the AC-P3-04 oracle grades road-
    /// incomparability over the formative subgraph the engine actually reads (the universal depth-0 seed
    /// step excluded). A `[bool; TECH_CAPABILITY_BASIS]` over the capability BIT each foundational node
    /// realizes — keyed on the bound CHANNELS × FORM × depth band (D-047), so two roads whose foundational
    /// nodes bind DIFFERENT channels (even at the same FORM) read as an ANTICHAIN, not merely two roads of
    /// different relation FORMS (the F-M5-2 deepest fidelity — capability from WHICH channels the relation
    /// binds, not the bare form). Pure / total (NF-1 / NF-7).
    #[must_use]
    pub fn minimal_foundational_forms<const HH: usize, const EE: usize, const DD: usize>(
        arena: &KnowledgeArena<HH, EE, DD>,
    ) -> [bool; TECH_CAPABILITY_BASIS] {
        minimal_foundational_forms(arena)
    }
}

impl Engine for TechnologyEngine {
    /// Register-id `11` (D-039 / D-033): the conceptual "Engine 10 = Technology" takes register slot 11
    /// (the +1 conceptual→register offset; slots 1..=10 are taken). [`EngineSet::register`] enforces ID
    /// uniqueness — Technology must NOT collide with 1..10.
    const ID: u8 = TECHNOLOGY_REGISTER_ID;
    /// Fast tier: Technology fires PER fine sub-step, AFTER the Intermediate engines, in canonical
    /// ascending-ID order (so it reads the CURRENT sub-step's committed state). Its back-action moves are
    /// closed paired `transfer_arm`s, so each resource invariant closes regardless of `n_sub`.
    const RATE: RateClass = RateClass::Fast;

    /// Advance one fast-tier firing (AC-P3-03 / F-M5-2): for each `(cell, civ)`, REALIZE the capability
    /// bits that EMERGE from the confirmed-subgraph SHAPE × manipulator × FORM-bound resources, WRITE the
    /// bitset into `next.tech_capability`, WRITE the F-M5-6 [`SurvivalLift`] driver (a bounded non-conserved
    /// function of the realized capability), emit a [`Event::Beat`] on a NEWLY-realized capability, then
    /// apply the conserved EXPERIMENT + BACK-ACTION moves on the FORM-bound resource arms (paired
    /// `transfer_arm` — closes).
    ///
    /// The subgraph foundation is read ONE-STEP-LAGGED from `prev.knowledge` (the REQUIREMENTS observation-
    /// mediated lag — a hypothesis confirmed THIS step's science run is unavailable to the unlock until the
    /// next step; no same-step circularity), NOT the freshly-updated `next.knowledge`.
    ///
    /// # Totality (NF-7)
    ///
    /// `n_civ == 0` (no arenas) is a total no-op; every per-cell read is a total `.get(..)`; every map is
    /// rational + bounded (no NaN escape — NF-1 / NF-7); a conserved-move error is a total no-op for that
    /// move (the move never goes negative thanks to the `propose_fluxes` shrink + a defensive read-gate).
    fn advance(
        &self,
        ctx: &StepCtx,
        prev: &WorldState,
        next: &mut WorldState,
        arms: &mut Reservoirs,
        _sched: &Schedule,
        evs: &mut Vec<Event>,
    ) -> Result<(), StepError> {
        let n_civ = next.n_civ;
        if n_civ == 0 {
            // No civilizations ⇒ no knowledge arenas ⇒ no capability to realize (total, NF-7).
            return Ok(());
        }
        let n_cells = next.n_cells;
        let prev_n_civ = prev.n_civ;
        // M75-TECH-PREREQ (D-101 — the 3rd GAP-A leg): the committed Technology RESOURCE-realization floor
        // lever, read ONCE from `prev` (pure committed read; NEUTRAL `1.0` == the historical hardcoded
        // `RESOURCE_FLOOR`, so the realization is byte-identical at the default; the `civ_rich` profile
        // lowers it so the populated census arm band crosses).
        let resource_floor = resource_floor_of(prev);
        // D-120 (band-2): which resource arms ANY (cell, civ) realizes this step. The conserved
        // experiment + back-action is applied ONCE PER ARM PER STEP (after the loops) — NOT once per
        // realizing (cell, civ) — so the per-step Carbon transfer count is bounded by `RESOURCE_ARMS.len()`
        // (≤ 4) instead of `n_cells × n_civ`. The capability BITS still realize per-(cell, civ) (the
        // knowledge), but opening the gate to biomass+buried makes MANY more pairs realize the shared
        // global arms, and one paired transfer per pair overran ε_tol on Carbon (the L60 lesson — residual
        // scales with the move COUNT). Accumulating to one move per arm keeps the rounding-op count tiny
        // ⇒ NF-2 closure holds, while the apex (band-2) capabilities still realize.
        let mut arm_realized = [false; RESOURCE_ARMS.len()];
        for cell in 0..n_cells {
            let cell_u32 = u32::try_from(cell).unwrap_or(u32::MAX);
            // Engine 6's realized manipulator capability at this cell (the manipulator foundation). Total.
            let manipulator = manipulator_at(prev, cell);
            for civ in 0..n_civ {
                let idx = cell.saturating_mul(n_civ).saturating_add(civ);
                // A civ founded earlier in this firing (Civ runs before Technology) has no committed arena
                // yet; committed columns are read at `prev`'s own stride.
                if civ >= prev_n_civ {
                    continue;
                }
                let prev_idx = cell.saturating_mul(prev_n_civ).saturating_add(civ);
                // (1) The confirmed-knowledge SUBGRAPH foundation, read ONE-STEP-LAGGED from `prev` (NOT
                //     `next` — the observation-mediated lag, F-M5-2 / REQUIREMENTS). The arena's confirmed
                //     nodes + DependsOn structure are scanned via the public-field graph query (§J/D-035(a)).
                let Some(arena) = prev.knowledge.get(prev_idx) else {
                    continue; // total (NF-7): an out-of-range index is a no-op.
                };

                // Realize the capability bits that EMERGE from the subgraph SHAPE where ALL THREE
                // foundations COINCIDE (AC-P3-03): a confirmed foundation of relation FORM at dependency
                // DEPTH (the gating graph node), AND the manipulator clears the form's demand, AND the
                // form-bound resource arm clears the floor. A world missing the subgraph-shape OR the
                // manipulator OR the resources does NOT realize it — a genuinely DIFFERENT road (F-M5-2),
                // re-derived every step from the CURRENT foundations (never latched → no catch-up-late).
                //
                // INTRA-STEP ORDER (F-M5W2-T7): the resource foundation reads the LIVE shared `arms`
                // (`source_balance_via_arms`), which earlier (cell, civ) pairs in THIS firing may already
                // have drawn down via their experiment/back-action moves. So a capability's realization is
                // processing-order-PATH-DEPENDENT within a step (a later cell sees a slightly smaller
                // source). This is DETERMINISTIC (a FIXED canonical order: cells ascending, civs ascending,
                // foundations in stable slot order) and conservation-safe (every move is a closed paired
                // transfer) — INTENDED: it models real contention for a shared resource within a tick.
                //
                // INACTIVE-PAIR FAST-SKIP (D-107 PERF re-profile — the M75-SPARSE-BIOSPHERE precedent):
                // both the realization scan (`for_each_realized_foundation`) and the conserved-move arm
                // collection (`realized_arms_of`) iterate ONLY `Confirmed` nodes, and each builds the
                // expensive cap-independent depth memo (`dependency_depth_memo`, O(nodes + edges)). Under
                // civ-rich MOST (cell, civ) arenas hold NO confirmed knowledge yet (a civ confirms in only
                // a few cells), so this work is pure waste on the empty majority. An arena with NO confirmed
                // node realizes the EMPTY capability set (the scan visits nothing) and draws on NO resource
                // arm (`realized_arms` is empty), so we skip BOTH expensive calls and write the EMPTY result
                // directly — BYTE-IDENTICAL: `realized` is exactly what `for_each_realized_foundation` would
                // have OR'd in (nothing), and `realized_arms` is exactly what `realized_arms_of` would have
                // returned (empty). The cheap writes below (tech_capability ← EMPTY, survival_lift ← EMPTY)
                // STILL run, so a pair whose committed `prev` held a stale non-EMPTY set is still cleared to
                // EMPTY exactly as the full body would (the skip narrows ONLY the expensive subgraph compute,
                // never the writes). RNG-PARITY: the per-arm `draw_unit` fires ONLY inside the realized-arms
                // loop, which is empty here, so an inactive pair issues ZERO draws — and the draws are
                // STATELESS coordinate-addressed hashes (no shared RNG stream between pairs), so skipping a
                // pair cannot desync any other pair's draw. Predicate is O(1)-typical (early-exit on the
                // first confirmed slot), far cheaper than the depth-memo build it guards.
                let has_confirmed = ages_science::graph::has_confirmed_node(arena);
                let mut realized = TechCapabilitySet::EMPTY;
                if has_confirmed {
                    for_each_realized_foundation(
                        arena,
                        manipulator,
                        resource_floor,
                        &|f_arm| source_balance_via_arms(arms, f_arm),
                        |bit, _f_arm| set_bit(&mut realized, bit),
                    );
                }

                // The PRIOR realized set (committed `prev`) — a NEW capability is a bit set now that was
                // clear before (the emergence beat trigger; also the "no catch-up-late" witness — a bit
                // only ever set when its foundations coincide THIS step).
                let prior = prev
                    .tech_capability
                    .get(prev_idx)
                    .copied()
                    .unwrap_or(TechCapabilitySet::EMPTY);

                // WRITE the realized-capability bitset into the per-(cell, civ) carrier (NF-3 bounded).
                if let Some(slot) = next.tech_capability.get_mut(idx) {
                    *slot = realized;
                }

                // (F-M5-6 WRITE half, D-045): WRITE the per-(cell, civ) survival-lift DRIVER as a bounded
                // NON-conserved function of the realized capability (Life READS it in a later Wave-2 task;
                // we own ONLY the write). Genesis-zero when no capability is realized.
                if let Some(slot) = next.survival_lift.get_mut(idx) {
                    *slot = survival_lift_of(realized);
                }

                // Emit a Beat on each NEWLY-realized capability (a bit set now, clear in `prev`) — REUSE
                // `BeatKind` (no new variant, NF-6); the label id distinguishes the capability kind.
                let civ_u16 = u16::try_from(civ).unwrap_or(u16::MAX);
                let tick = ctx.macro_tick;
                for_each_set_bit(realized, |bit| {
                    if !prior.has(bit) {
                        evs.push(Event::Beat(BeatKind::civ(
                            CAPABILITY_RUNG_BEAT_LABEL,
                            tick,
                            civ_u16,
                            CAUSE_NONE,
                        )));
                    }
                });

                // (2) The conserved EXPERIMENT + BACK-ACTION moves on the FORM-bound resource arms (paired
                //     `transfer_arm` — both legs from one `amount` binding ⇒ the invariant closes). Tech is
                //     the sole accountant of its anthropogenic PROCESS (single-writer per PROCESS — D-040;
                //     the legs are SHARED with Geology-surface / Climate as distinct paired fluxes). Only a
                //     realized foundation draws on its FORM-bound arm.
                //
                // BORROW DISCIPLINE: `for_each_realized_foundation`'s `resource` closure borrows `arms`
                // immutably (it reads the live source for the resource-foundation gate); the paired
                // `transfer_arm` moves need `&mut arms`. So we FIRST collect the realized foundations'
                // bound arms (the immutable realization read, in fixed `RESOURCE_ARMS` order — F-M5-2
                // SHAPE gate), THEN apply the paired moves in a plain loop holding `&mut arms`.
                //
                // PER-ARM DEDUP (B1 / D-040 §C): we draw the experiment + back-action ONCE per REALIZED
                // (arm, cell, civ) — NOT once per confirmed node. Several confirmed forms can bind the
                // SAME arm (e.g. every Periodic node binds Carbon), and firing one paired `transfer_arm`
                // per node accumulates an independent rounding residual per move; on a small arm the
                // ~4×n_cells×n_civ Carbon moves overran ε_tol. Drawing once per realized arm bounds the
                // independent rounding operations by `4 arms × n_cells × n_civ` (well within ε_tol) while
                // keeping the closed PAIRED move + the no-clamp / over-large-shrinks-the-step discipline.
                // The move loop re-reads the LIVE source per arm, so the intra-step processing-order
                // path-dependence (L149 — each later move sees a slightly smaller source) is preserved.
                // INACTIVE-PAIR FAST-SKIP (cont.): `realized_arms_of` ALSO scans only confirmed nodes and
                // rebuilds the depth memo — an arena with no confirmed node realizes no arm, so we skip the
                // call and use the empty set (byte-identical: same `Vec::new()` it would return; the per-arm
                // experiment/back-action loop then never iterates ⇒ no `draw_unit`, no `transfer_arm`).
                // D-120: ACCUMULATE which arms this (cell, civ) realizes (the per-arm dedup over confirmed
                // nodes) into the step-wide `arm_realized` set. The conserved experiment + back-action is
                // NOT applied here — it is applied ONCE PER ARM after the loops (so the per-step transfer
                // count is ≤ RESOURCE_ARMS.len(), keeping the Carbon closure within ε_tol even when many
                // pairs realize the shared arm — the L60 lesson). An inactive arena realizes no arm.
                let _ = (cell_u32, civ_u16); // (still used by the beat above; kept for the addr coords)
                if has_confirmed {
                    for f_arm in realized_arms_of(arena, manipulator, resource_floor, &|f_arm| {
                        source_balance_via_arms(arms, f_arm)
                    }) {
                        if let Some(pos) = RESOURCE_ARMS.iter().position(|&a| a == f_arm) {
                            arm_realized[pos] = true;
                        }
                    }
                }
            }
        }

        inherit_from_parent(prev, next);

        // D-120: the conserved EXPERIMENT + BACK-ACTION, applied ONCE PER REALIZED ARM PER STEP. Sized by
        // THROUGHPUT (biomass for Carbon, so `0.05 × biomass ≤ biomass` ⇒ self-limiting, no negative, and
        // the emission stays bounded — no greenhouse runaway — even though the gate read the large fossil
        // reserve). One paired `transfer_arm` per arm ⇒ ≤ 4 Carbon-scale rounding ops/step ⇒ NF-2 closure
        // holds. The per-arm jitter is coordinate-addressed at a FIXED, distinct (cell=arm-index, civ=0)
        // address so it is deterministic (NF-1) and audit-visible. The capability bits already realized
        // per-(cell, civ) above — this only redistributes the conserved arm.
        // TECH-CLIMATE: the Carbon (biomass → atm-CO2) emission is scaled by the world's industrialization
        // multiplier (a pure fn of committed `prev`, EXACTLY 1.0 at the neutral lever ⇒ byte-identical).
        let carbon_mult = carbon_emission_mult(prev);
        for (pos, &arm) in RESOURCE_ARMS.iter().enumerate() {
            if !arm_realized[pos] {
                continue;
            }
            let source = back_action_throughput_via_arms(arms, arm);
            if !(source.is_finite() && source > 0.0) {
                continue;
            }
            let arm_coord = u32::try_from(pos).unwrap_or(u32::MAX);
            let jitter = draw_unit(Self::cell_addr(ctx, arm_coord, 0, TECH_EXPERIMENT));
            let experiment = (EXPERIMENT_BASE_FRACTION * source * jitter).max(0.0);
            // Only the Carbon arm carries the anthropogenic-emission scaling (the greenhouse driver);
            // the other three arms keep the base fraction (`mult == 1.0`).
            let back_mult = if arm == ResourceArm::Carbon {
                carbon_mult
            } else {
                1.0
            };
            let back = (BACK_ACTION_FRACTION * source * back_mult).max(0.0);
            apply_experiment_and_back_action(arms, arm, experiment, back);
        }
        Ok(())
    }

    /// Declare Technology's back-action outflow as a proposed [`Flux`] (the admissibility wiring — the
    /// AC-P1-02b analogue). A PURE function of the COMMITTED `prev`: it derives the BINDING resource arm's
    /// back-action outflow ([`TechnologyEngine::worst_back_action`]) — a CONSERVATIVE UPPER BOUND on the
    /// applied outflow (it sums `BACK_ACTION_FRACTION · source` over the realizing cells/civs from the SAME
    /// `prev` snapshot, whereas `advance` applies the back-actions SEQUENTIALLY on the LIVE arm so each
    /// later draw reads an already-shrunk source — so the proposed outflow OVER-shrinks, NEVER under; safe
    /// for positivity) — and reports it as a NEGATIVE additive [`Flux`] on that arm's SOURCE cell. Reads no
    /// `arms` handle, mutates nothing, moves no quantity.
    ///
    /// The host pairs it with the standing-stock balances ([`TechnologyEngine::back_action_arm_balances`])
    /// and feeds both to [`ages_schedule::plan_step_with_fluxes`]: when the integrated outflow `rate·dt`
    /// would drive the source arm negative, [`ages_conserve::admissible`] reports `WouldGoNegative` and the
    /// scheduler SHRINKS `dt` so the projected balance stays non-negative — back-action shrinks the step,
    /// never clamps it. A benign (resource-rich) world yields a small outflow that does NOT exceed the
    /// stock at the base step ⇒ no shrink (non-vacuous). At most ONE flux (the binding arm) is reported ⇒
    /// the flux `Vec` order is trivially fixed (AC-P1-05 determinism).
    fn propose_fluxes(&self, prev: &WorldState, _ctx: &StepCtx) -> Vec<Flux> {
        match Self::worst_back_action(prev) {
            Some((arm, rate, _standing)) if rate > 0.0 => vec![Flux::additive(arm, -rate)],
            _ => Vec::new(),
        }
    }
}

// =====================================================================================================
// The three-way coincidence + capability-bit helpers (deterministic, total, no panic)
// =====================================================================================================

/// Visit EVERY realized capability FOUNDATION of one `(cell, civ)` arena — the AC-P3-03 three-way
/// COINCIDENCE re-expressed over the subgraph SHAPE (F-M5-2). For each CONFIRMED node in the arena (a
/// confirmed relation over manipulable observed variables — the gating graph node), read its relation
/// FORM + dependency DEPTH (the SHAPE), map it to a capability `bit` ([`capability_bit`]) and a FORM-bound
/// resource arm ([`form_arm`]); the foundation is REALIZED iff ALL THREE coincide:
///
/// 1. the confirmed-subgraph foundation EXISTS (this confirmed node, of a basis-mappable form/depth);
/// 2. the realized MANIPULATOR reaches the FORM's demand ([`form_manipulator_floor`]);
/// 3. the FORM-bound resource arm's balance (read via `resource`) reaches `resource_floor` (the committed
///    `tech_resource_floor` lever threaded in from `prev`; NEUTRAL `1.0` == the historical hardcoded
///    [`RESOURCE_FLOOR`] — M75-TECH-PREREQ, D-101).
///
/// Missing ANY ONE ⇒ the foundation is NOT realized (a genuinely DIFFERENT road — F-M5-2). NO node count
/// gates anything; the identity is the SHAPE. `visit(bit, arm)` is called once per realized foundation
/// (a bit may repeat across distinct confirmed nodes of the same form/depth — the caller idempotently
/// OR's it into the bitset for the capability identity). The CONSERVED back-action / experiment moves do
/// NOT fire per visit — they fire once per REALIZED ARM (the per-arm dedup in [`realized_arms_of`], B1 /
/// D-040 §C), so the count of independent rounding operations stays bounded by the four named arms.
/// Scans nodes in stable slot order (NF-1). Total / no panic (NF-7): a non-finite manipulator / resource
/// fails the `>=` compare conservatively (`NaN >= x` is false).
///
/// `resource` is a closure (NOT a direct `prev` / `arms` read) so the SAME logic serves both the `prev`-
/// snapshot reader (`worst_back_action`) and the live-`arms` reader (`advance`) without duplicating it.
fn for_each_realized_foundation<const H: usize, const E: usize, const D: usize>(
    arena: &KnowledgeArena<H, E, D>,
    manipulator: f64,
    resource_floor: f64,
    resource: &dyn Fn(ResourceArm) -> f64,
    mut visit: impl FnMut(usize, ResourceArm),
) {
    // Build the cap-independent longest-chain memo ONCE per arena (D-107 PERF-REPROFILE), then do an
    // O(1) cached lookup per node — instead of `node_depth` (which rebuilt the whole memo per node →
    // O(nodes × (nodes + edges))). Same id derivation + cap + value as `node_depth`, so byte-identical.
    let depth_memo = ages_science::graph::dependency_depth_memo(arena);
    for i in 0..arena.nodes.capacity() {
        let Some(&Node::Live {
            content_key,
            confirmation: ConfirmationState::Confirmed,
            ..
        }) = arena.nodes.get(i)
        else {
            continue;
        };
        let form = content_key.relation;
        let depth = ages_science::graph::dependency_depth_cached(
            &depth_memo,
            NodeId(u16::try_from(i).unwrap_or(u16::MAX)),
            DEPTH_CAP,
        );
        // The capability bit is keyed on the bound CHANNELS (content_key) × FORM × depth band (D-047) —
        // a relation binding DIFFERENT channels realizes a DIFFERENT bit even at the same form+depth.
        let Some(bit) = capability_bit(content_key, depth) else {
            continue; // a shape that maps outside the basis realizes no capability (total, NF-3).
        };
        // The bound resource arm is derived from the bound CHANNEL (not the bare form) — which physical
        // process the discovered foundation draws on is read off WHICH channels the relation binds.
        let arm = channel_arm(content_key.sense, content_key.phenomenon);
        // The three-way coincidence: manipulator demand of the form + the channel-bound resource arm.
        // M75-TECH-PREREQ (D-101 — the 3rd GAP-A leg): the resource leg compares against the committed
        // `resource_floor` lever (the promoted former hardcoded `RESOURCE_FLOOR`), threaded in from
        // `prev.tech_resource_floor` at the call site. At the NEUTRAL `1.0` this is the historical
        // hardcoded floor verbatim (byte-identical, 0 tools on the sparse arms); the `civ_rich` profile
        // lowers it (~0.05) so the populated census arm band crosses. Total / no panic: a non-finite
        // floor fails the `>=` conservatively (`x >= NaN` is false).
        if manipulator >= form_manipulator_floor(form) && resource(arm) >= resource_floor {
            visit(bit, arm);
        }
    }
}

/// The DEDUPLICATED set of resource arms an arena REALIZES, in the fixed [`RESOURCE_ARMS`] order — the
/// per-arm collapse the conserved back-action / experiment moves draw on ONCE each (B1 / D-040 §C). A
/// `(cell, civ)` may hold MANY confirmed foundations that bind the SAME arm (e.g. several Periodic nodes
/// all bind Carbon); each realizes its capability bit (the bitset OR's them idempotently), but the
/// conserved move on that arm fires ONCE — accumulating one paired `transfer_arm` per realized arm, not
/// one per confirmed node, so the count of independent rounding operations stays bounded by the four
/// named arms (the leak in B1 was the unbounded per-node move count, never broken pairing). Returns at
/// most four arms, in `RESOURCE_ARMS` order (NF-1 deterministic; no `HashMap`). `resource` is the same
/// closure [`for_each_realized_foundation`] takes (the `prev`-snapshot or live-`arms` source reader).
fn realized_arms_of<const H: usize, const E: usize, const D: usize>(
    arena: &KnowledgeArena<H, E, D>,
    manipulator: f64,
    resource_floor: f64,
    resource: &dyn Fn(ResourceArm) -> f64,
) -> Vec<ResourceArm> {
    let mut seen = [false; RESOURCE_ARMS.len()];
    for_each_realized_foundation(
        arena,
        manipulator,
        resource_floor,
        resource,
        |_bit, f_arm| {
            if let Some(pos) = RESOURCE_ARMS.iter().position(|&a| a == f_arm) {
                seen[pos] = true;
            }
        },
    );
    RESOURCE_ARMS
        .iter()
        .zip(seen.iter())
        .filter_map(|(&arm, &hit)| hit.then_some(arm))
        .collect()
}

/// The dependency DEPTH of the confirmed node at `slot` — its longest outgoing `DependsOn` chain, via
/// [`ages_science::graph::dependency_depth`] (bounded by [`DEPTH_CAP`], NF-3). The SHAPE coordinate the
/// capability bit is keyed on (a base/seed form is depth 0, a derived form one edge deep is depth 1).
///
/// Production loops ([`for_each_realized_foundation`] / [`minimal_foundational_forms`]) no longer call
/// this single-shot helper; they build the memo ONCE per arena ([`ages_science::graph::dependency_depth_memo`])
/// and look up cached (D-107 PERF-REPROFILE). It is retained as a `#[cfg(test)]` depth ORACLE — the same
/// `min(memo[id], DEPTH_CAP)` value the cached path produces — so it would be unused (`dead_code`) outside
/// tests.
#[cfg(test)]
fn node_depth<const H: usize, const E: usize, const D: usize>(
    arena: &KnowledgeArena<H, E, D>,
    slot: usize,
) -> u32 {
    let id = NodeId(u16::try_from(slot).unwrap_or(u16::MAX));
    ages_science::graph::dependency_depth(arena, id, DEPTH_CAP)
}

/// Visit each SET capability bit of a [`TechCapabilitySet`] in ascending bit order (NF-1) — the
/// emergence-beat scan + a deterministic bit enumerator (replaces iterating an authored rung list).
fn for_each_set_bit(set: TechCapabilitySet, mut visit: impl FnMut(usize)) {
    for bit in 0..TECH_CAPABILITY_BASIS {
        if set.has(bit) {
            visit(bit);
        }
    }
}

// =====================================================================================================
// F-M5-2 teeth 3 + 4 readers (grammar-symmetry + the seed-excluding minimal foundational subgraph)
// =====================================================================================================

/// **Tooth 3 (grammar-symmetry).** Whether the authored relation grammar is lattice-symmetric — no
/// relation FORM is reachable by fewer dependency edges than its channel-relabeling rotations
/// ([`ages_science::grammar::assert_lattice_symmetry`]). The capability-from-DEPTH derivation
/// ([`capability_bit`]) is only road-neutral BECAUSE this holds: a depth band cannot be a preferred road
/// made structurally cheaper. A pure, deterministic read of the grammar lattice (no RNG / float / map).
///
/// CONSUMED by [`TechnologyEngine::grammar_symmetry_holds`] (the public SHAPE-grading surface) — the
/// AC-P3-04 ensemble oracle enforces it as a REAL precondition of its grading, and the tooth-3 test below
/// exercises it directly (a genuine non-test caller now exists, so no `#[allow(dead_code)]` seam — Q2).
#[must_use]
fn grammar_symmetry_holds() -> bool {
    grammar::assert_lattice_symmetry()
}

/// **Tooth 4 (path-divergence).** The MINIMAL FOUNDATIONAL capability-bit set of one `(cell, civ)` arena
/// — the set of capability BITS of confirmed nodes that are the road's formative PREREQUISITES, EXCLUDING
/// the universal channel-adjacency SEEDING step (a depth-0 base node with no `DependsOn` prerequisite —
/// universal by construction, so never a road-distinguishing ancestor; counting it would make the
/// antichain trivially unsatisfiable). A confirmed node counts as foundational iff it is at dependency
/// DEPTH ≥ 1 (it consumes a prior producer — it is past the seed step). Returned as a
/// `[bool; TECH_CAPABILITY_BASIS]` over the capability BIT each foundational node realizes — keyed on the
/// bound CHANNELS × FORM × depth band (D-047, via [`capability_bit`]), so two roads whose foundational
/// nodes bind DIFFERENT channels (even at the same relation FORM) record DIFFERENT bits and read as an
/// ANTICHAIN (the F-M5-2 deepest fidelity — formative divergence is over WHICH channels the relation
/// binds, not merely the bare form). A content-free set membership (NF-1 — no map iteration). A node whose
/// (channel, form, depth) maps out of basis contributes no bit (total, NF-3/NF-7). Two roads whose minimal
/// foundational bit-sets are an ANTICHAIN (neither a subset of the other) are formative-phase divergent.
///
/// CONSUMED by [`TechnologyEngine::minimal_foundational_forms`] (the public SHAPE-grading surface) — the
/// AC-P3-04 ensemble oracle grades road-incomparability over this seed-excluding minimal subgraph, and the
/// tooth-4 test below exercises it directly (a genuine non-test caller now exists — no dead-code seam, Q2).
#[must_use]
fn minimal_foundational_forms<const H: usize, const E: usize, const D: usize>(
    arena: &KnowledgeArena<H, E, D>,
) -> [bool; TECH_CAPABILITY_BASIS] {
    let mut present = [false; TECH_CAPABILITY_BASIS];
    // Hoist the memo build out of the per-node loop (D-107 PERF-REPROFILE): build once, look up cached.
    // Same id derivation + cap + value as `node_depth`, so byte-identical.
    let depth_memo = ages_science::graph::dependency_depth_memo(arena);
    for i in 0..arena.nodes.capacity() {
        let Some(&Node::Live {
            content_key,
            confirmation: ConfirmationState::Confirmed,
            ..
        }) = arena.nodes.get(i)
        else {
            continue;
        };
        let depth = ages_science::graph::dependency_depth_cached(
            &depth_memo,
            NodeId(u16::try_from(i).unwrap_or(u16::MAX)),
            DEPTH_CAP,
        );
        // EXCLUDE the universal seed-adjacency step: a depth-0 base node (all-raw operands, no DependsOn
        // prerequisite) is universal by construction — not a road-distinguishing foundational prerequisite.
        if depth == 0 {
            continue;
        }
        // The foundational identity is the capability BIT (channel × form × depth band, D-047) — a node
        // binding a different channel records a different bit even at the same form+depth.
        if let Some(bit) = capability_bit(content_key, depth) {
            if let Some(slot) = present.get_mut(bit) {
                *slot = true;
            }
        }
    }
    present
}

// =====================================================================================================
// The F-M5-6 survival-lift WRITE (a bounded NON-conserved function of the realized capability — D-045)
// =====================================================================================================

/// D-136 breakaway fill: a civ founded this firing with a `civ_parent` starts from its parent's
/// committed capability (and the survival lift it implies) wherever its own column is still unset. It
/// runs only on the founding firing — afterwards the child realizes from the knowledge arenas Civ copied.
fn inherit_from_parent(prev: &WorldState, next: &mut WorldState) {
    let (prev_n_civ, n_civ, n_cells) = (prev.n_civ, next.n_civ, next.n_cells);
    for civ in prev_n_civ..n_civ {
        let Some(parent) = next
            .civ_parent
            .get(civ)
            .copied()
            .filter(|&p| p != NO_CIV_PARENT)
            .map(usize::from)
            .filter(|&p| p < prev_n_civ)
        else {
            continue;
        };
        for cell in 0..n_cells {
            let Some(src) = prev
                .tech_capability
                .get(cell.saturating_mul(prev_n_civ).saturating_add(parent))
                .copied()
            else {
                continue;
            };
            let idx = cell.saturating_mul(n_civ).saturating_add(civ);
            if next.tech_capability.get(idx) != Some(&TechCapabilitySet::EMPTY) {
                continue;
            }
            if let Some(slot) = next.tech_capability.get_mut(idx) {
                *slot = src;
            }
            if let Some(slot) = next.survival_lift.get_mut(idx) {
                *slot = survival_lift_of(src);
            }
        }
    }
}

/// The per-(cell, civ) [`SurvivalLift`] DRIVER for a realized capability bitset (F-M5-6 WRITE half,
/// D-045) — a bounded NON-conserved function of the realized capability. Genesis-zero ([`SurvivalLift::
/// EMPTY`]) when NO capability is realized; otherwise the three named bands rise with the BREADTH of the
/// realized capability (the count of realized bits, banded into the closed [`DriverBand`] buckets):
///
/// - **carrying-capacity lift** — the broadest term (any realized capability raises the cell's carrying
///   capacity); rises soonest.
/// - **disease reduction** — a richer capability blunts the disease mortality term; rises at a moderate
///   breadth.
/// - **hazard blunting** — the deepest term (a broad capability base blunts environmental hazard); rises
///   last.
///
/// Life READS this in a later Wave-2 task and reshapes its EXISTING carrying-capacity ceiling + named
/// mortality terms WITHIN band (Population stays the single conserved sink — D-045). NON-conserved, a
/// pure function of the bitset (NF-1, deterministic; bounded — every output is a closed `DriverBand`).
#[must_use]
fn survival_lift_of(realized: TechCapabilitySet) -> SurvivalLift {
    let mut breadth = 0usize;
    for_each_set_bit(realized, |_bit| breadth += 1);
    if breadth == 0 {
        return SurvivalLift::EMPTY; // genesis-zero: no capability ⇒ no survival lift.
    }
    SurvivalLift {
        carrying_capacity_lift: band_at(breadth, 1, 2, 3),
        disease_reduction: band_at(breadth, 2, 3, 4),
        hazard_blunt: band_at(breadth, 3, 4, 5),
    }
}

/// Band a capability BREADTH (count of realized bits) into a closed [`DriverBand`] via three ascending
/// thresholds (`low`/`mod`/`high`): `< low` → None, `< mod` → Low, `< high` → Moderate, else High. A
/// pure, bounded, monotone map (NF-1 — no float, no transcendental). The deeper survival terms use higher
/// thresholds so they rise only at a broader realized base (carrying-capacity lift rises first).
#[must_use]
fn band_at(breadth: usize, low: usize, moderate: usize, high: usize) -> DriverBand {
    if breadth >= high {
        DriverBand::High
    } else if breadth >= moderate {
        DriverBand::Moderate
    } else if breadth >= low {
        DriverBand::Low
    } else {
        DriverBand::None
    }
}

/// Engine 6's realized manipulator capability at `cell` (the manipulator foundation), read total from
/// `prev` (`.get(..).copied().unwrap_or(0.0)`), mapped finite + non-negative (a non-finite field fails
/// every `>=` floor conservatively). NEVER a conserved value.
fn manipulator_at(prev: &WorldState, cell: usize) -> f64 {
    finite_nonneg(
        prev.manipulator_capability
            .get(cell)
            .copied()
            .unwrap_or(0.0),
    )
}

/// The committed Technology RESOURCE-realization floor lever (M75-TECH-PREREQ, D-101 — the 3rd GAP-A
/// leg), read total from `prev`'s committed mirror. A non-finite committed value falls back to the
/// NEUTRAL [`RESOURCE_FLOOR`] (the historical hardcoded floor) so the gate stays conservative + total
/// (NF-7). The Technology engine carries no `&ConstantsTable`, so the lever is mirrored into the
/// committed `WorldState` (`from_header` from the constants table; genesis-default `1.0` in `with_dims`).
fn resource_floor_of(prev: &WorldState) -> f64 {
    let floor = prev.tech_resource_floor;
    if floor.is_finite() {
        floor
    } else {
        RESOURCE_FLOOR
    }
}

/// Set capability bit `bit` (`0..TECH_CAPABILITY_BASIS`) in a [`TechCapabilitySet`]. Out-of-range is a
/// total no-op (NF-7) — the basis bounds the bitset (NF-3). Writes the public `bits` words directly.
fn set_bit(set: &mut TechCapabilitySet, bit: usize) {
    if bit >= TECH_CAPABILITY_BASIS {
        return; // total: the basis bounds the bitset (NF-3).
    }
    let word = bit / 64;
    if let Some(slot) = set.bits.get_mut(word) {
        *slot |= 1u64 << (bit % 64);
    }
}

// =====================================================================================================
// Resource-arm reads (read-only — NEVER a write) + the named back-action legs (paired — closes)
// =====================================================================================================

/// The SOURCE-arm balance of a resource arm (the resource foundation + the back-action source leg),
/// read READ-ONLY from `prev` (the committed arm states). Finite + non-negative. Carbon → the standing
/// biomass cell (land-use draws it down); Redox → the reduced-gas magnitude (combustion oxidizes it);
/// Volatile → the atmosphere cell (draw-down to escape); Phosphorus → the per-cell available nutrient
/// total (intensive land-use buries it). NEVER mutates.
fn source_balance(prev: &WorldState, arm: ResourceArm) -> f64 {
    let v = match arm {
        // D-120: the GATE resource ("can the civ build apex tech?") = standing biomass + the ACCUMULATED
        // buried-organic reserve (fossil fuels). The reserve is what gates the apex tools once biomass has
        // drained (how the fossil reserve enabled human industrialization). The per-step BURN is sized
        // separately by `back_action_throughput` (biomass) and applied ONCE per arm per step (D-120
        // accumulate), so the emission is bounded + conservation holds. OD-7: provisional charge 0 ⇒ both 0.
        ResourceArm::Carbon => {
            let c = prev.carbon_arms();
            c.get(CARBON_ARM_BIOMASS).map_or(0.0, Stock::value)
                + c.get(CARBON_ARM_BURIED_ORGANIC).map_or(0.0, Stock::value)
        }
        ResourceArm::Redox => prev
            .redox_arms()
            .get(REDOX_ARM_REDUCED_GAS)
            .map_or(0.0, Stock::value),
        ResourceArm::Volatile => prev
            .volatile_arms()
            .get(VOLATILE_ARM_ATMOSPHERE)
            .map_or(0.0, Stock::value),
        // Phosphorus is PER-CELL; the land-use source is the AVAILABLE nutrient cell (cell 0). Reading the
        // per-cell total would always read the genesis-conserved SUM (invariant — a seed redistributes it
        // sum-neutrally), so the foundation reads the available cell the land-use move debits.
        ResourceArm::Phosphorus => prev.nutrient().first().map_or(0.0, Stock::value),
    };
    finite_nonneg(v)
}

/// The SOURCE-arm balance read via the live `arms` handle when inside `advance` (the conserved arms are
/// detached into `Reservoirs` for the firing — the mid-advance read rule, §G: read committed arm state
/// via `arms`, NEVER via `next.*_arms()`). Mirrors [`source_balance`] arm-for-arm; Phosphorus reads the
/// per-cell nutrient via `arms.nutrient()`. READ-ONLY. Finite + non-negative.
fn source_balance_via_arms(arms: &Reservoirs, arm: ResourceArm) -> f64 {
    let v = match arm {
        // D-120 (see `source_balance`): the GATE resource = biomass + accumulated buried-organic reserve.
        ResourceArm::Carbon => {
            let c = arms.arms(Invariant::Carbon);
            c.get(CARBON_ARM_BIOMASS).map_or(0.0, Stock::value)
                + c.get(CARBON_ARM_BURIED_ORGANIC).map_or(0.0, Stock::value)
        }
        ResourceArm::Redox => arms
            .arms(REDOX_INVARIANT)
            .get(REDOX_ARM_REDUCED_GAS)
            .map_or(0.0, Stock::value),
        ResourceArm::Volatile => arms
            .arms(CLIMATE_VOLATILE_INVARIANT)
            .get(VOLATILE_ARM_ATMOSPHERE)
            .map_or(0.0, Stock::value),
        ResourceArm::Phosphorus => arms.nutrient().first().map_or(0.0, Stock::value),
    };
    finite_nonneg(v)
}

/// The per-step BURN-RATE sizing for a resource arm's back-action (D-120) — bounded by current
/// THROUGHPUT, NOT total reserves. DISTINCT from [`source_balance`] (the GATE resource). For Carbon the
/// throughput is standing biomass (the renewable flux): `0.05 × biomass ≤ biomass`, so the draw can never
/// go negative and the emission is bounded (no greenhouse) even though the gate reads the large fossil
/// reserve. Other arms have no split, so throughput IS their `source_balance`. Finite + non-negative.
fn back_action_throughput(prev: &WorldState, arm: ResourceArm) -> f64 {
    match arm {
        ResourceArm::Carbon => finite_nonneg(
            prev.carbon_arms()
                .get(CARBON_ARM_BIOMASS)
                .map_or(0.0, Stock::value),
        ),
        _ => source_balance(prev, arm),
    }
}

/// The live-`arms` mirror of [`back_action_throughput`] (the mid-advance committed-arm read, §G).
fn back_action_throughput_via_arms(arms: &Reservoirs, arm: ResourceArm) -> f64 {
    match arm {
        ResourceArm::Carbon => finite_nonneg(
            arms.arms(Invariant::Carbon)
                .get(CARBON_ARM_BIOMASS)
                .map_or(0.0, Stock::value),
        ),
        _ => source_balance_via_arms(arms, arm),
    }
}

/// The [`ArmId`] of a resource arm's BACK-ACTION SOURCE cell — the cell the negative back-action [`Flux`]
/// debits (the one the positivity probe projects against). Carbon → biomass; Redox → reduced-gas;
/// Volatile → atmosphere; Phosphorus → nutrient cell 0 (the per-cell available nutrient the land-use move
/// debits). The index addresses the cell WITHIN its invariant (matching the balances order).
fn back_action_arm_id(arm: ResourceArm) -> ArmId {
    match arm {
        ResourceArm::Carbon => ArmId::reservoir(Invariant::Carbon, arm_u32(CARBON_ARM_BIOMASS)),
        ResourceArm::Redox => ArmId::reservoir(REDOX_INVARIANT, arm_u32(REDOX_ARM_REDUCED_GAS)),
        ResourceArm::Volatile => {
            ArmId::reservoir(CLIMATE_VOLATILE_INVARIANT, arm_u32(VOLATILE_ARM_ATMOSPHERE))
        }
        ResourceArm::Phosphorus => ArmId::reservoir(Invariant::Phosphorus, 0),
    }
}

/// Apply a realized rung's EXPERIMENT (a SMALL conserved sink→source perturbation) and BACK-ACTION (a
/// conservative source→sink draw-down / emission / land-use) as a SINGLE NET paired
/// [`Reservoirs::transfer_arm`] within the bound resource arm (D-047 L60-closure). Both are paired moves
/// in OPPOSITE directions within the SAME arm; applying their NET as ONE `transfer_arm` HALVES the
/// independent f64 rounding ops per (cell, civ, arm) versus two separate moves (each move's two legs round
/// independently, so closure residual scales with the move COUNT — the L60 lesson). The SUM is identical
/// (both directions are individually sum-neutral), so closure is preserved; the realized capability bits
/// are untouched (they read the live source BEFORE this redistribution).
///
/// Positivity (preserved leg-for-leg from the separate moves):
/// - **EXPERIMENT (sink → source)** is POSITIVITY-EXEMPT-BY-BOUND (F-M5W2-T2): it is NOT reported to the
///   scheduler, so it is GATED to fire ONLY when the live SINK balance strictly exceeds `experiment` —
///   sub-stock by construction, never driving the sink negative. A near-zero sink ⇒ the experiment is
///   SKIPPED (only the back-action then runs).
/// - **BACK-ACTION (source → sink)** is reported via [`TechnologyEngine::propose_fluxes`], so the
///   scheduler SHRINKS the step if `back` would drive the source negative (never a clamp).
///
/// The NET source→sink amount is `back - experiment` (when the experiment fires) or `back` (when it
/// skips). When the net is POSITIVE it debits the source by `≤ back` (scheduler-covered); when NEGATIVE it
/// debits the sink by `experiment - back ≤ experiment` (covered by the experiment's `sink > experiment`
/// gate). Total / no panic: a non-finite / non-positive net, or an out-of-range / degenerate leg, is a
/// no-op (NF-7).
fn apply_experiment_and_back_action(
    arms: &mut Reservoirs,
    arm: ResourceArm,
    experiment: f64,
    back: f64,
) {
    let (inv, source, sink) = arm_legs(arm);
    // The EXPERIMENT fires only when its SINK leg has strictly more standing than `experiment` (the
    // F-M5W2-T2 positivity gate); a near-zero sink ⇒ it is skipped and only the back-action contributes.
    let experiment_fires = experiment.is_finite()
        && experiment > 0.0
        && arm_cell_balance_via_arms(arms, inv, sink) > experiment;
    let effective_experiment = if experiment_fires { experiment } else { 0.0 };
    let effective_back = if back.is_finite() && back > 0.0 {
        back
    } else {
        0.0
    };
    // NET source→sink = back - experiment. One paired `transfer_arm` (both legs from one `amount`
    // binding ⇒ sum-neutral, closes), in whichever direction the net runs.
    let net = effective_back - effective_experiment;
    if !net.is_finite() || net == 0.0 {
        return; // a balanced (or empty) move is a deterministic no-op (NF-7).
    }
    if net > 0.0 {
        // Back-action-dominant: source → sink by `net` (≤ back ⇒ scheduler-covered for positivity).
        let _ = arms.transfer_arm(inv, source, sink, net);
    } else {
        // Experiment-dominant: sink → source by `-net` (= experiment - back ≤ experiment ⇒ covered by
        // the `sink > experiment` gate above, since the sink debit `-net` is strictly less than `sink`).
        let _ = arms.transfer_arm(inv, sink, source, -net);
    }
}

/// Read one arm CELL's live balance via the `arms` handle (the mid-advance committed-arm read, §G),
/// finite + non-negative. Phosphorus's per-cell nutrient lives at [`Invariant::Phosphorus`] like the
/// other named arms, so a single `arms.arms(inv).get(cell)` serves every resource arm. READ-ONLY.
fn arm_cell_balance_via_arms(arms: &Reservoirs, inv: Invariant, cell: usize) -> f64 {
    finite_nonneg(arms.arms(inv).get(cell).map_or(0.0, Stock::value))
}

/// The `(invariant, source_index, sink_index)` legs of a resource arm's back-action paired move (the
/// named source → sink within the arm). Phosphorus is per-cell — its land-use move is available (cell 0)
/// → buried (cell 1), WITHIN the registered Phosphorus arm (never terminal).
fn arm_legs(arm: ResourceArm) -> (Invariant, usize, usize) {
    match arm {
        ResourceArm::Carbon => (Invariant::Carbon, CARBON_ARM_BIOMASS, CARBON_ARM_ATM_CO2),
        ResourceArm::Redox => (REDOX_INVARIANT, REDOX_ARM_REDUCED_GAS, REDOX_ARM_ATM_O2),
        ResourceArm::Volatile => (
            CLIMATE_VOLATILE_INVARIANT,
            VOLATILE_ARM_ATMOSPHERE,
            VOLATILE_ARM_ESCAPE,
        ),
        ResourceArm::Phosphorus => (Invariant::Phosphorus, 0, 1),
    }
}

/// Convert an arm index to the `u32` [`ArmId`] index width, total: a small named-arm index always fits
/// (the `unwrap_or` is a never-taken fallback).
fn arm_u32(i: usize) -> u32 {
    u32::try_from(i).unwrap_or(u32::MAX)
}

/// Map any input to a finite, non-negative value (`NaN` / `∞` → `0.0`). Keeps the rational reads TOTAL
/// (NF-7) — a non-finite field must not produce a `NaN` ratio or escape a bounded threshold test.
fn finite_nonneg(x: f64) -> f64 {
    if x.is_finite() {
        x.max(0.0)
    } else {
        0.0
    }
}

/// Build a host [`EngineSet`] containing ONLY the Technology engine (engine 10, register-id 11).
///
/// This is the SEPARATE single-engine set the P3-INTEGRATION task composes into the full P3 engine set.
/// It is NOT added to `life::full_life_set` (which the P1 golden-byte tests pin) — adding engine 11 there
/// would change the committed `tech_capability` arenas + resource arms and perturb those frozen records.
///
/// # Errors
///
/// Returns the [`EngineSetError`] from [`EngineSet::register`] (it cannot trigger here — the engine's `ID`
/// is the in-range, non-duplicated `11` — but the result is surfaced honestly, NF-7).
pub fn technology_engine_set() -> Result<EngineSet, EngineSetError> {
    EngineSet::new().register(TechnologyEngine::new())
}

#[cfg(test)]
#[allow(clippy::float_cmp, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use ages_conserve::admissible;
    use ages_engine::{step_with, RunCtx};
    use ages_numerics::epsilon_tolerance;
    use ages_schedule::EpochClass;
    use ages_world::{
        ContentKey, PhenomenonId, QualBand, QualSign, RelationType, SenseId, CARBON_ARM_CRUST, H,
        MAX_DERIVED_CHANNELS, MAX_EDGES,
    };

    const TEST_DSV: u16 = 1;

    fn schedule(n_sub: u32) -> Schedule {
        Schedule {
            dt_macro: 1.0,
            n_sub,
            epoch: EpochClass::BiosphericQuiescent,
        }
    }

    fn run_ctx(seed: u64, macro_tick: u64) -> RunCtx {
        RunCtx {
            seed,
            draw_schema_version: TEST_DSV,
            macro_tick,
        }
    }

    /// A leaked default fixture grid for this engine's ctx-builder — Technology does NOT read
    /// `ctx.grid` (only `civilizations` does, D-048#4), so a single small leaked grid satisfies
    /// the `StepCtx<'g>` borrow without per-call churn.
    fn fixture_grid() -> &'static ages_engine::Grid {
        use std::sync::OnceLock;
        static GRID: OnceLock<ages_engine::Grid> = OnceLock::new();
        GRID.get_or_init(|| ages_engine::Grid::new(8, 1.0))
    }

    fn sub_ctx(seed: u64, macro_tick: u64) -> StepCtx<'static> {
        StepCtx {
            seed,
            draw_schema_version: TEST_DSV,
            macro_tick,
            sub_step_coord: 0,
            dt: 1.0,
            grid: fixture_grid(),
        }
    }

    fn tech_only() -> EngineSet {
        technology_engine_set().expect("technology id 11 registers")
    }

    /// The CANONICAL `(sense, phenomenon)` channel a test FORM binds, chosen (D-047) so the engine's
    /// content-free [`channel_arm`] reduces it to the historically-intended resource arm for that FORM:
    /// `MonotoneIncreasing`→Carbon, `MonotoneDecreasing`→Redox, `Threshold`→Volatile, `Conservation`→
    /// Phosphorus (the inert `None`/`Periodic` seed channels onto Carbon). The arm is now CHANNEL-keyed,
    /// not form-keyed, so the fixtures pick channels that yield the intended arm: `phenomenon = 100`
    /// (≡ 0 mod 4) fixed, `sense = arm_index` so `(sense + phenomenon) % 4 == arm_index`. This keeps the
    /// per-arm AC-P3-03 fixtures readable while exercising the real channel→arm reduction.
    fn canonical_channel(form: RelationType) -> (SenseId, PhenomenonId) {
        let arm_index: u16 = match form {
            RelationType::MonotoneDecreasing => 1, // → Redox
            RelationType::Threshold => 2,          // → Volatile
            RelationType::Conservation => 3,       // → Phosphorus
            // MonotoneIncreasing / Periodic / None → Carbon (arm index 0).
            _ => 0,
        };
        (SenseId(arm_index), PhenomenonId(100))
    }

    /// Insert + CONFIRM one knowledge node of relation FORM `form` over its CANONICAL channel (D-047 —
    /// chosen so the engine's [`channel_arm`] binds the historically-intended arm; see
    /// [`canonical_channel`]) into the `(cell, civ)` arena, via the public §J arena ops. The `tag` keeps
    /// repeated calls of the SAME form DISTINCT content keys (it offsets the phenomenon id WITHOUT changing
    /// the form's canonical arm/bucket — see [`seed_form_node_tagged`]). Returns its [`NodeId`] (so a
    /// caller can wire a `DependsOn` edge to build a DEEPER subgraph). The realized-capability bit EMERGES
    /// from the node's bound CHANNELS × `(form, depth)` SHAPE ([`capability_bit`]), NOT a node count.
    fn seed_form_node(
        ws: &mut WorldState,
        cell: usize,
        civ: usize,
        form: RelationType,
        tag: u16,
    ) -> NodeId {
        let (sense, phenomenon) = canonical_channel(form);
        seed_form_node_tagged(ws, cell, civ, form, sense, phenomenon, tag)
    }

    /// Insert + CONFIRM one knowledge node of relation FORM `form` over an EXPLICIT channel
    /// `(sense, phenomenon)` (D-047 — the channel is the capability-bit + arm differentiator). The `tag`
    /// offsets the phenomenon id by a multiple of [`CHANNEL_BUCKETS`]×[`RESOURCE_ARMS`] (≡ 0 mod 8) so
    /// repeated calls stay DISTINCT content keys WITHOUT changing the channel bucket or the bound arm
    /// (`+8·tag` is ≡ 0 mod 4 and mod 2), letting a test seed several nodes on the "same channel class".
    /// Returns the [`NodeId`].
    fn seed_form_node_tagged(
        ws: &mut WorldState,
        cell: usize,
        civ: usize,
        form: RelationType,
        sense: SenseId,
        phenomenon: PhenomenonId,
        tag: u16,
    ) -> NodeId {
        let n_civ = ws.n_civ;
        let idx = cell * n_civ + civ;
        let arena = std::sync::Arc::make_mut(&mut ws.knowledge[idx]);
        let key = ContentKey {
            sense,
            // `+8·tag` keeps the content key distinct but preserves the channel class: 8 ≡ 0 mod 4 (arm)
            // and mod 2 (bucket), so the bound arm + the capability bit are unchanged by the tag.
            phenomenon: PhenomenonId(phenomenon.0.wrapping_add(tag.wrapping_mul(8))),
            relation: form,
        };
        let outcome =
            ages_science::graph::insert_node(arena, key, QualBand::Strong, QualSign::Positive);
        let ages_science::graph::InsertOutcome::Inserted(id) = outcome else {
            panic!("expected an empty slot for a confirmed node");
        };
        assert!(ages_science::graph::confirm_node(arena, id));
        id
    }

    /// Seed a CONFIRMED node of relation FORM `form` at dependency DEPTH 1: a base node (depth 0) plus the
    /// `form` node `DependsOn` it, so [`node_depth`] of the `form` node is 1 (a different SHAPE band, hence
    /// a DIFFERENT capability bit than the same form at depth 0). Returns `(base_id, deep_id)`. The base
    /// uses a form whose MANIPULATOR demand the caller's manipulator clears, so the base realizes its OWN
    /// (depth-0) bit too — tests account for both.
    fn seed_form_node_depth1(
        ws: &mut WorldState,
        cell: usize,
        civ: usize,
        base_form: RelationType,
        deep_form: RelationType,
        tag: u16,
    ) -> (NodeId, NodeId) {
        let base = seed_form_node(ws, cell, civ, base_form, tag);
        let deep = seed_form_node(ws, cell, civ, deep_form, tag + 1);
        let n_civ = ws.n_civ;
        let idx = cell * n_civ + civ;
        let arena = std::sync::Arc::make_mut(&mut ws.knowledge[idx]);
        // `deep` DEPENDS ON `base` ⇒ `deep`'s longest DependsOn chain is 1 (a depth-1 SHAPE).
        let outcome =
            ages_science::graph::add_edge(arena, deep, base, ages_world::EdgeKind::DependsOn);
        assert!(
            matches!(outcome, ages_science::graph::EdgeOutcome::Inserted(_)),
            "the DependsOn edge that makes the deep node depth-1 must insert"
        );
        assert_eq!(
            node_depth(arena, deep.0 as usize),
            1,
            "the deep node sits one DependsOn edge deep (depth band 1 — a different SHAPE)"
        );
        (base, deep)
    }

    /// Seed ONE confirmed node of EACH binary co-variation / regime / conserved FORM at depth 0, so a
    /// `(cell, civ)` realizes the four DISTINCT arm-bound capability bits (one per named resource arm): a
    /// `MonotoneIncreasing`→Carbon, `MonotoneDecreasing`→Redox, `Threshold`→Volatile, `Conservation`→
    /// Phosphorus. The realized identity is the SHAPE (the four FORMS), not a count. Mirrors the four
    /// FORM→arm bits the positive control expects.
    fn seed_four_form_subgraph(ws: &mut WorldState, cell: usize, civ: usize) {
        seed_form_node(ws, cell, civ, RelationType::MonotoneIncreasing, 1);
        seed_form_node(ws, cell, civ, RelationType::MonotoneDecreasing, 2);
        seed_form_node(ws, cell, civ, RelationType::Threshold, 3);
        seed_form_node(ws, cell, civ, RelationType::Conservation, 4);
    }

    /// The capability bit a confirmed node of relation `form` over its CANONICAL channel at depth-0
    /// realizes (the CHANNEL×SHAPE→bit map, the verbatim-mirror oracle the tests compare against — NOT a
    /// `!= None` weak check). The channel is [`canonical_channel`] (the same one [`seed_form_node`] seeds),
    /// so `bit_of(form)` is exactly the bit the seeded node realizes. Panics on an out-of-basis shape
    /// (never the case for the authored forms over their canonical channels here).
    fn bit_of(form: RelationType) -> usize {
        let (sense, phenomenon) = canonical_channel(form);
        let key = ContentKey {
            sense,
            phenomenon,
            relation: form,
        };
        capability_bit(key, 0).expect("an authored form maps into the basis at depth 0")
    }

    /// The capability bit a node of EXPLICIT content key `key` at `depth` realizes — the verbatim-mirror
    /// channel-aware oracle for tests that vary `(sense, phenomenon)` directly (D-047). Panics on an out-
    /// of-basis shape.
    fn bit_of_key(key: ContentKey, depth: u32) -> usize {
        capability_bit(key, depth).expect("the test content key maps into the basis")
    }

    /// Seed a resource arm so its SOURCE balance clears the rung floor. Seeds by a paired `transfer_arm`
    /// (offsetting two arms — closure checks the SUM not per-arm sign, §C); the SOURCE cell ends positive.
    ///
    /// Phosphorus is PER-CELL (no named buried sub-arm), so its land-use legs are nutrient cells `0 → 1`:
    /// seeding it requires `n_cells >= 2` (a single-cell world cannot redistribute nutrient — production's
    /// Phosphorus back-action is a total no-op there, the swallowed `IndexOutOfRange` value). On a 1-cell
    /// world the Phosphorus seed is a no-op (the Phosphorus rung simply does not realize — by design).
    fn seed_resource_arm(ws: &mut WorldState, arm: ResourceArm, source_amount: f64) {
        let (inv, source, sink) = arm_legs(arm);
        if matches!(arm, ResourceArm::Phosphorus) && ws.n_cells < 2 {
            return; // per-cell Phosphorus needs >= 2 cells to redistribute (total no-op otherwise).
        }
        // Move `source_amount` from the SINK into the SOURCE so the source clears the floor (the sink goes
        // negative, which is FINE — closure is on the SUM; we only need a positive source balance).
        ws.with_reservoirs(|_n, arms| {
            arms.transfer_arm(inv, sink, source, source_amount)
                .expect("seed resource arm");
        });
    }

    /// A perceiving, knowledge-rich, resource-rich world: `n_cells` × `n_civ`, every (cell, civ) seeded
    /// with the FOUR-FORM confirmed subgraph (one node per named-arm FORM, depth 0) + a strong manipulator
    /// capability + every resource arm above its floor. All three foundations present ⇒ the four arm-bound
    /// capability bits EMERGE from the subgraph SHAPE (the positive control). `manipulator` clears every
    /// form's demand when ≥ 0.6.
    fn full_foundation_world(n_cells: usize, n_civ: usize, manipulator: f64) -> WorldState {
        let mut ws = WorldState::with_dims(n_cells, n_civ);
        for c in 0..n_cells {
            ws.manipulator_capability[c] = manipulator;
        }
        for c in 0..n_cells {
            for v in 0..n_civ {
                seed_four_form_subgraph(&mut ws, c, v);
            }
        }
        // Every named resource arm well above its floor.
        seed_resource_arm(&mut ws, ResourceArm::Carbon, 100.0);
        seed_resource_arm(&mut ws, ResourceArm::Redox, 100.0);
        seed_resource_arm(&mut ws, ResourceArm::Volatile, 100.0);
        seed_resource_arm(&mut ws, ResourceArm::Phosphorus, 100.0);
        ws
    }

    /// Drive Technology alone on `prev` for one macro step; return the committed `next` + events.
    fn advance_once(prev: &WorldState, seed: u64) -> (WorldState, Vec<Event>) {
        step_with(prev, &schedule(1), &tech_only(), run_ctx(seed, 1))
            .expect("technology step closes")
    }

    /// The per-arm conserved magnitudes (the absolute values; a signed set still has non-zero tolerance —
    /// §C). One entry per (invariant, arm-cell), in the fixed registry order.
    fn arm_values(ws: &WorldState, inv: Invariant) -> Vec<f64> {
        ws.conserved_arm_magnitudes()
            .into_iter()
            .find(|(i, _)| *i == inv)
            .map(|(_, v)| v)
            .unwrap_or_default()
    }

    /// Assert one invariant's global sum CLOSES across a transition to `ε_tol` (the canonical
    /// `epsilon_tolerance` over the after-arms, §C/§J — NOT `to_bits`; a signed sum still has tolerance).
    fn assert_arm_closes(before: &WorldState, after: &WorldState, inv: Invariant, n_cells: usize) {
        let before_v = arm_values(before, inv);
        let after_v = arm_values(after, inv);
        let tol = epsilon_tolerance(&after_v, n_cells);
        let drift = (before_v.iter().sum::<f64>() - after_v.iter().sum::<f64>()).abs();
        assert!(
            drift <= tol,
            "{inv:?} global sum closes to ε_tol (drift {drift} > tol {tol})"
        );
    }

    // =================================================================================================
    // Registration (D-039 / D-033).
    // =================================================================================================

    #[test]
    fn technology_registers_with_id_eleven_fast() {
        // D-039 / D-033: Technology's REGISTER const ID = 11 (conceptual engine 10), Fast tier.
        assert_eq!(TechnologyEngine::ID, 11);
        assert_eq!(TechnologyEngine::RATE, RateClass::Fast);
        assert_eq!(TECHNOLOGY_REGISTER_ID, 11);
        assert!(technology_engine_set().is_ok());
    }

    #[test]
    fn registers_alongside_engines_one_through_ten_without_collision() {
        // Technology (id 11) registers alongside Civilizations (id 10) without a DuplicateId.
        let with_civ = crate::civilizations::engine_set().expect("civilizations id 10 registers");
        let with_tech = with_civ.register(TechnologyEngine::new());
        assert!(
            with_tech.is_ok(),
            "Technology (id 11) registers alongside Civilizations (id 10) without collision"
        );
        assert_ne!(
            TechnologyEngine::ID,
            crate::civilizations::CivilizationsEngine::ID
        );
    }

    // =================================================================================================
    // AC-P3-03 — the KEY test: capability emerges ONLY when subgraph AND manipulator AND resources ALL
    // coincide; three negative controls (drop each foundation in turn → the rung stays unrealized).
    // =================================================================================================

    #[test]
    fn ac_p3_03_capability_emerges_only_where_all_three_foundations_coincide() {
        // POSITIVE control: all three foundations present ⇒ the four arm-bound capability bits EMERGE from
        // the subgraph SHAPE (the four FORMS — MonotoneIncreasing→Carbon, MonotoneDecreasing→Redox,
        // Threshold→Volatile, Conservation→Phosphorus). Two cells so the per-cell Phosphorus arm can be
        // seeded (it redistributes nutrient cell 0 ↔ 1). VERBATIM-MIRROR: the realized set is EXACTLY the
        // four SHAPE→bit mappings, not a `!= None` check.
        let prev = full_foundation_world(2, 1, 0.9);
        let (next, _evs) = advance_once(&prev, 0x7EC1);
        let cap = next.tech_capability[0];
        let mut expected = TechCapabilitySet::EMPTY;
        for form in [
            RelationType::MonotoneIncreasing,
            RelationType::MonotoneDecreasing,
            RelationType::Threshold,
            RelationType::Conservation,
        ] {
            set_bit(&mut expected, bit_of(form));
        }
        assert_eq!(
            cap, expected,
            "all foundations present ⇒ EXACTLY the four FORM→arm SHAPE bits realize (bits {:#018b})",
            cap.bits[0]
        );
    }

    #[test]
    fn ac_p3_03_negative_control_missing_subgraph_no_capability() {
        // NEGATIVE control 1 — DROP the confirmed SUBGRAPH (zero confirmed nodes), keep manipulator +
        // resources. No rung realizes (every rung needs subgraph_floor >= 1). The "different road".
        // PURE single-variable drop (F-M5W2-T6): derive from the POSITIVE control and clear ONLY the
        // knowledge arenas (manipulator + every resource arm stay byte-identical to the realizing world),
        // so the ONLY thing that changed vs the all-realize control is the subgraph foundation.
        let mut prev = full_foundation_world(2, 1, 0.9);
        for arena in &mut prev.knowledge {
            // clear ONLY the knowledge arena (the §J genesis-empty form)
            *arena = std::sync::Arc::new(KnowledgeArena::empty());
        }
        assert_eq!(
            ages_science::graph::live_node_count(&prev.knowledge[0]),
            0,
            "the subgraph foundation is absent (only variable dropped)"
        );
        // The manipulator + resources are STILL present (the positive-control seeding is intact).
        assert!(prev.manipulator_capability[0] >= 0.6);
        assert!(source_balance(&prev, ResourceArm::Carbon) >= 1.0);
        let (next, evs) = advance_once(&prev, 0x7EC2);
        assert_eq!(
            next.tech_capability[0],
            TechCapabilitySet::EMPTY,
            "no confirmed subgraph ⇒ NO capability (different road)"
        );
        assert!(
            !evs.iter().any(|e| matches!(e, Event::Beat(_))),
            "no rung realized ⇒ no emergence beat"
        );
    }

    #[test]
    fn ac_p3_03_negative_control_missing_manipulator_no_capability() {
        // NEGATIVE control 2 — DROP the MANIPULATOR (0.0 — a sessile cohort), keep subgraph + resources.
        // No rung realizes (every rung needs manipulator_floor > 0). The "different road".
        let prev = full_foundation_world(1, 1, 0.0); // manipulator absent
        assert_eq!(prev.manipulator_capability[0], 0.0);
        // The subgraph + resources ARE present (proven: the positive control with the same seeding fires).
        assert!(ages_science::graph::live_node_count(&prev.knowledge[0]) >= 4);
        let (next, evs) = advance_once(&prev, 0x7EC3);
        assert_eq!(
            next.tech_capability[0],
            TechCapabilitySet::EMPTY,
            "no manipulator ⇒ NO capability (different road)"
        );
        assert!(!evs.iter().any(|e| matches!(e, Event::Beat(_))));
    }

    #[test]
    fn ac_p3_03_negative_control_missing_resources_no_capability() {
        // NEGATIVE control 3 — DROP the RESOURCES (every resource arm at genesis-zero), keep subgraph +
        // manipulator. No rung realizes (every rung needs resource_floor > 0). The "different road".
        let mut ws = WorldState::with_dims(1, 1);
        ws.manipulator_capability[0] = 0.9;
        seed_four_form_subgraph(&mut ws, 0, 0);
        // NO resource seeding ⇒ every named resource arm is genesis-zero (below every floor).
        assert_eq!(source_balance(&ws, ResourceArm::Carbon), 0.0);
        assert_eq!(source_balance(&ws, ResourceArm::Redox), 0.0);
        assert_eq!(source_balance(&ws, ResourceArm::Volatile), 0.0);
        assert_eq!(source_balance(&ws, ResourceArm::Phosphorus), 0.0);
        let (next, evs) = advance_once(&ws, 0x7EC4);
        assert_eq!(
            next.tech_capability[0],
            TechCapabilitySet::EMPTY,
            "no resources ⇒ NO capability (different road)"
        );
        assert!(!evs.iter().any(|e| matches!(e, Event::Beat(_))));
    }

    #[test]
    fn ac_p3_03_per_form_resource_gating_is_independent() {
        // A world with subgraph + manipulator for ALL four FORMS but ONLY the Carbon resource present
        // realizes ONLY the Carbon-bound FORM's bit (MonotoneIncreasing → bit 3) — the resource foundation
        // gates each FORM independently (a different road per missing arm), proving the coincidence is
        // per-FORM, not all-or-nothing. VERBATIM-MIRROR expectation (exactly the one Carbon-bound bit).
        let mut ws = WorldState::with_dims(1, 1);
        ws.manipulator_capability[0] = 0.9;
        seed_four_form_subgraph(&mut ws, 0, 0); // all four FORMS confirmed
        seed_resource_arm(&mut ws, ResourceArm::Carbon, 100.0); // ONLY Carbon present
        let (next, _evs) = advance_once(&ws, 0x7EC5);
        let cap = next.tech_capability[0];
        let mut expected = TechCapabilitySet::EMPTY;
        set_bit(&mut expected, bit_of(RelationType::MonotoneIncreasing)); // the Carbon-bound FORM only
        assert_eq!(
            cap, expected,
            "ONLY the Carbon-bound FORM's SHAPE bit realized (its resource present); the Redox/Volatile/\
             Phosphorus FORMS did not (their resource absent)"
        );
    }

    /// Count the realized capability bits (the "tool count") of one `(cell, civ)` carrier — `count_ones`
    /// over the bitset words. The number of realized tool-rungs the three-way coincidence yields.
    fn tool_count(set: TechCapabilitySet) -> u32 {
        set.bits.iter().map(|w| w.count_ones()).sum()
    }

    /// A SPARSE-biosphere tool-realization probe world (M75-TECH-PREREQ, D-101 — the 3rd GAP-A leg): the
    /// full three-way foundation (four confirmed FORM nodes + manipulator) but with the resource arms at
    /// the REALISTIC sparse census band (~0.05-0.1), NOT the unit-demo 100.0. This is the census condition
    /// the diagnosis found: confirmed knowledge present, manipulator present, but `source_balance(arm) ~
    /// 0.05-0.1` sits BELOW the historical hardcoded `RESOURCE_FLOOR` 1.0 ⇒ the resource leg of the
    /// coincidence is UNFED ⇒ 0 tools. `tech_resource_floor` is the lever under test (NEUTRAL 1.0 ⇒ the
    /// sparse arms never clear ⇒ 0 tools; civ-rich 0.05 ⇒ the sparse arm band crosses ⇒ tools realize).
    /// `manipulator` is set explicitly so the manipulator leg can be MEASURED independently of the
    /// resource leg (the realized census manipulator oscillates 0.0↔~0.59 with the gpp ring).
    fn sparse_tool_probe_world(
        arm_balance: f64,
        manipulator: f64,
        resource_floor: f64,
    ) -> WorldState {
        // Two cells so the per-cell Phosphorus arm is seedable (seed_resource_arm needs n_cells >= 2).
        let mut ws = WorldState::with_dims(2, 1);
        ws.manipulator_capability[0] = manipulator;
        seed_four_form_subgraph(&mut ws, 0, 0); // all four FORMS confirmed (the knowledge leg, present).
                                                // Seed every named arm to the REALISTIC sparse census band (~0.05-0.1), NOT the unit-demo 100.0.
        seed_resource_arm(&mut ws, ResourceArm::Carbon, arm_balance);
        seed_resource_arm(&mut ws, ResourceArm::Redox, arm_balance);
        seed_resource_arm(&mut ws, ResourceArm::Volatile, arm_balance);
        seed_resource_arm(&mut ws, ResourceArm::Phosphorus, arm_balance);
        // The lever under test, mirrored into committed state (the engine reads THIS, not the const).
        ws.tech_resource_floor = resource_floor;
        ws
    }

    /// ★ M75-TECH-PREREQ (D-101 — the 3rd GAP-A leg) ACCEPTANCE PROBE: a persisting civ that has confirmed
    /// knowledge + a manipulator but only SPARSE census-band resource arms (~0.05-0.1) realizes **0 tools**
    /// at the NEUTRAL `tech_resource_floor` (1.0 — today's hardcoded floor), but realizes tools once the
    /// civ-rich profile LOWERS the floor to the sparse arm band (0.05). Pure, deterministic, milliseconds
    /// (one `tech_only` step, no census). Also MEASURES the manipulator leg: at the realistic peak census
    /// manipulator (~0.59) the resource-floor fix ALONE realizes tools (the manipulator leg does NOT block
    /// the lower-floored forms), so NO separate manipulator lever is needed.
    #[test]
    fn m75_tech_prereq_sparse_civ_realizes_tools_only_under_civ_rich_floor() {
        // The realistic sparse census `source_balance` arm band (the diagnosis: ~0-0.1). 0.08 sits ABOVE
        // the civ-rich floor 0.05 (crosses) but FAR below the neutral 1.0 (never crosses).
        const SPARSE_ARM: f64 = 0.08;
        // The realistic PEAK census manipulator (the gpp ring oscillates 0.0↔~0.59). At 0.59 every FORM
        // floor EXCEPT Conservation (0.6) is cleared, so the manipulator leg is satisfiable for most forms.
        const PEAK_MANIPULATOR: f64 = 0.59;
        const NEUTRAL_FLOOR: f64 = 1.0;
        const CIV_RICH_FLOOR: f64 = 0.05;

        // (A) NEUTRAL floor (1.0): the sparse arms (~0.08) never reach 1.0 ⇒ the resource leg is UNFED ⇒
        // 0 tools, EVEN with confirmed knowledge + a strong manipulator present. THIS is today's bug.
        let neutral = sparse_tool_probe_world(SPARSE_ARM, PEAK_MANIPULATOR, NEUTRAL_FLOOR);
        let (neutral_next, _e) = advance_once(&neutral, 0x7EC9);
        let neutral_tools = tool_count(neutral_next.tech_capability[0]);
        println!(
            "M75 TECH-PREREQ — NEUTRAL floor (1.0), sparse arms ({SPARSE_ARM}), manipulator \
             {PEAK_MANIPULATOR}: tool_count = {neutral_tools} (the bug: 0)"
        );
        assert_eq!(
            neutral_tools, 0,
            "NEUTRAL floor must reproduce today's 0-tools bug (sparse arms never reach 1.0)"
        );

        // (B) CIV-RICH floor (0.05): the sparse arms (~0.08) now CLEAR the floor ⇒ the resource leg is fed
        // ⇒ a civ that ALSO clears the knowledge + manipulator legs realizes tools. EARNED (the arms are
        // real + nonzero; a 0.0 arm would still NOT realize — see the resource-leg negative control test).
        let rich = sparse_tool_probe_world(SPARSE_ARM, PEAK_MANIPULATOR, CIV_RICH_FLOOR);
        let (rich_next, _e) = advance_once(&rich, 0x7EC9);
        let rich_tools = tool_count(rich_next.tech_capability[0]);
        println!(
            "M75 TECH-PREREQ — CIV-RICH floor (0.05), sparse arms ({SPARSE_ARM}), manipulator \
             {PEAK_MANIPULATOR}: tool_count = {rich_tools} (tools now build)"
        );
        assert!(
            rich_tools > 0,
            "CIV-RICH floor must let the sparse-but-real arms FEED the resource leg ⇒ tools realize \
             (got {rich_tools}); the resource-floor lever is the 0-tools fix"
        );
        // It climbs >1 rung over the four confirmed FORMS (the lower-floored forms all realize at the peak
        // manipulator — the civ builds a TOOLKIT, not a single tool).
        assert!(
            rich_tools > 1,
            "CIV-RICH: a civ with four confirmed FORMS + a peak manipulator climbs >1 rung (got \
             {rich_tools}) — the toolkit, not a single tool"
        );

        // (C) MANIPULATOR-LEG MEASUREMENT (decides whether a second lever is needed): with ONLY the
        // resource floor lowered, sweep the realistic census manipulator band (0.0↔~0.59). At the floor of
        // the ring (0.0) NO form clears its manipulator demand (every floor > 0) ⇒ 0 tools; at the PEAK
        // (0.59) the lower-floored forms clear ⇒ tools realize. So a persisting civ that crosses productive
        // (high-manipulator) ticks DOES realize tools with the resource floor lever ALONE — the manipulator
        // leg SELF-SATISFIES over the civ lifespan. NO separate manipulator lever is added (no gold-plating).
        let zero_manip = sparse_tool_probe_world(SPARSE_ARM, 0.0, CIV_RICH_FLOOR);
        let (zero_next, _e) = advance_once(&zero_manip, 0x7EC9);
        let zero_manip_tools = tool_count(zero_next.tech_capability[0]);
        println!(
            "M75 TECH-PREREQ — manipulator-leg measurement: at manipulator 0.0 tools = \
             {zero_manip_tools}, at manipulator {PEAK_MANIPULATOR} tools = {rich_tools} — the manipulator \
             leg SELF-SATISFIES at the productive (high-manipulator) ticks ⇒ NO second lever needed"
        );
        assert_eq!(
            zero_manip_tools, 0,
            "at the bottom of the manipulator ring (0.0) the manipulator leg blocks (every form floor > 0)"
        );
        // The decisive measurement: lowering the resource floor ALONE (manipulator unchanged at the census
        // peak) takes tools from 0 → >0. The manipulator leg is satisfiable at the productive ticks, so the
        // resource floor is the SOLE lever this task needs.
        assert!(
            rich_tools > zero_manip_tools,
            "the resource-floor lever ALONE (at a productive manipulator) is sufficient to realize tools"
        );
    }

    #[test]
    fn ac_p3_04_different_foundation_menus_yield_an_antichain_seed() {
        // AC-P3-04 antichain SEED (F-M5W2-T4): two worlds whose FOUNDATION MENUS differ realize DIFFERENT,
        // PAIRWISE NON-SUBSET (incomparable) capability sets — neither dominates the other. This is the
        // antichain SEED property the P3-ANTICHAIN-ORACLE later grades: a Carbon/Volatile-foundation world
        // and a Redox/Phosphorus-foundation world take INCOMPARABLE roads (neither is a "more advanced"
        // version of the other). Two cells so the per-cell Phosphorus rung (bit 3) is seedable.
        // The Carbon/Volatile/Redox/Phosphorus arms are bound (FORM→arm) by MonotoneIncreasing/Threshold/
        // MonotoneDecreasing/Conservation respectively, so the SHAPE bits are 3/9/6/12.
        let carbon_bit = bit_of(RelationType::MonotoneIncreasing);
        let volatile_bit = bit_of(RelationType::Threshold);
        let redox_bit = bit_of(RelationType::MonotoneDecreasing);
        let phosphorus_bit = bit_of(RelationType::Conservation);
        let build = |arms: &[ResourceArm]| {
            let mut ws = WorldState::with_dims(2, 1);
            for c in 0..2 {
                ws.manipulator_capability[c] = 0.9; // manipulator + subgraph present for EVERY FORM, so
                seed_four_form_subgraph(&mut ws, c, 0); // the ONLY differentiator is the resource MENU.
            }
            for &arm in arms {
                seed_resource_arm(&mut ws, arm, 100.0);
            }
            let (next, _evs) = advance_once(&ws, 0x7EC0);
            next.tech_capability[0]
        };
        // World A's menu = {Carbon, Volatile} ⇒ realizes the {Carbon, Volatile} SHAPE bits.
        let a = build(&[ResourceArm::Carbon, ResourceArm::Volatile]);
        // World B's menu = {Redox, Phosphorus} ⇒ realizes the {Redox, Phosphorus} SHAPE bits.
        let b = build(&[ResourceArm::Redox, ResourceArm::Phosphorus]);

        // Non-vacuity: each world realized a NON-EMPTY, DIFFERENT, verbatim-mirrored SHAPE-bit set.
        assert!(
            a.has(carbon_bit) && a.has(volatile_bit) && !a.has(redox_bit) && !a.has(phosphorus_bit),
            "World A realizes {{Carbon, Volatile}} SHAPE bits"
        );
        assert!(
            b.has(redox_bit) && b.has(phosphorus_bit) && !b.has(carbon_bit) && !b.has(volatile_bit),
            "World B realizes {{Redox, Phosphorus}} SHAPE bits"
        );
        assert_ne!(
            a, b,
            "the two foundation menus realize DIFFERENT capability sets"
        );

        // `a ⊆ b` iff every word of `a` is covered by `b` (`a & !b == 0` per word) — exact on the bitset.
        let is_subset = |x: &TechCapabilitySet, y: &TechCapabilitySet| {
            x.bits
                .iter()
                .zip(y.bits.iter())
                .all(|(xw, yw)| xw & !yw == 0)
        };
        // The antichain seed: PAIRWISE NON-SUBSET / incomparable — neither dominates.
        assert!(
            !is_subset(&a, &b) && !is_subset(&b, &a),
            "the capability sets are incomparable (antichain seed: !a⊆b && !b⊆a)"
        );
    }

    #[test]
    fn ac_p3_03_no_catch_up_late_without_the_foundation() {
        // The "does not catch up late on the same rung without the foundation" property (structural):
        // running MANY steps on a world that PERMANENTLY lacks the manipulator foundation never realizes
        // the rung — the bit is re-derived from the CURRENT foundations each step, never latched in.
        let mut ws = WorldState::with_dims(1, 1);
        ws.manipulator_capability[0] = 0.0; // the manipulator foundation is permanently absent
        seed_four_form_subgraph(&mut ws, 0, 0);
        seed_resource_arm(&mut ws, ResourceArm::Carbon, 100.0);
        seed_resource_arm(&mut ws, ResourceArm::Redox, 100.0);
        seed_resource_arm(&mut ws, ResourceArm::Volatile, 100.0);
        seed_resource_arm(&mut ws, ResourceArm::Phosphorus, 100.0);
        let set = tech_only();
        let mut cur = ws;
        for t in 0..20u64 {
            let (next, _evs) =
                step_with(&cur, &schedule(1), &set, run_ctx(0x7EC6, t + 1)).expect("step closes");
            cur = next;
        }
        assert_eq!(
            cur.tech_capability[0],
            TechCapabilitySet::EMPTY,
            "20 steps without the manipulator foundation ⇒ STILL no capability (no catch-up-late)"
        );
    }

    #[test]
    fn ac_p3_03_emergence_emits_a_beat() {
        // A NEW rung realized this step emits an Event::Beat (REUSE BeatKind; the capability-rung label).
        // Two cells × four rungs all newly realized ⇒ eight emergence beats.
        let prev = full_foundation_world(2, 1, 0.9);
        let (_next, evs) = advance_once(&prev, 0x7EC7);
        let beats = evs
            .iter()
            .filter(
                |e| matches!(e, Event::Beat(b) if b.archetype_label == CAPABILITY_RUNG_BEAT_LABEL),
            )
            .count();
        assert_eq!(
            beats, 8,
            "two cells × four newly-realized rungs ⇒ eight capability-emergence beats (got {beats})"
        );
    }

    // =================================================================================================
    // Conservation — the experiment + back-action close their resource arms to ε_tol (paired legs);
    // no new conserved arm beyond the existing named ones; Tech touches only its named legs (the legs
    // themselves are SHARED with Geology-surface / Climate as distinct paired fluxes — D-040).
    // =================================================================================================

    #[test]
    fn back_action_and_experiment_close_their_resource_arms_to_eps_tol() {
        // The conserved EXPERIMENT + BACK-ACTION moves are paired `transfer_arm`s, so EVERY named resource
        // invariant closes to ε_tol across the advance (the step_with `expect` proves the host's per-
        // invariant closure check passed; here we additionally assert each arm's sum is invariant).
        let prev = full_foundation_world(2, 1, 0.9);
        let (next, _evs) = advance_once(&prev, 0x7EC8);
        for inv in [
            Invariant::Carbon,
            REDOX_INVARIANT,
            CLIMATE_VOLATILE_INVARIANT,
            Invariant::Phosphorus,
        ] {
            assert_arm_closes(&prev, &next, inv, 2);
        }
    }

    #[test]
    fn near_zero_experiment_sink_is_skipped_and_does_not_go_negative() {
        // F-M5W2-T2 — the experiment SINK leg is positivity-EXEMPT-BY-BOUND: it is NOT reported to the
        // scheduler (no shrink), so it is GATED to fire only when the sink balance strictly exceeds the
        // amount. Here the Carbon biomass SOURCE clears the floor (rung 0 realizes) but the atm-CO2 SINK
        // starts at genesis-ZERO ⇒ the experiment (sink → source) is SKIPPED — it can never drive the sink
        // negative. The back-action (source → sink) still fires, so the sink only ever RISES. Conservation
        // still closes (a skipped move is a deterministic no-op).
        let mut ws = WorldState::with_dims(1, 1);
        ws.manipulator_capability[0] = 0.9;
        // ONE confirmed Carbon-bound FORM (MonotoneIncreasing) → exactly one Carbon foundation draws, so
        // the expected back-action is a single `BACK_ACTION_FRACTION · source` move on atm-CO2.
        seed_form_node(&mut ws, 0, 0, RelationType::MonotoneIncreasing, 1);
        // Seed the BIOMASS source from the CRUST cell (NOT from atm-CO2), so the atm-CO2 SINK stays at its
        // genesis-zero value (a near-zero experiment sink) while the source clears the FORM's floor.
        ws.with_reservoirs(|_n, arms| {
            arms.transfer_arm(
                Invariant::Carbon,
                CARBON_ARM_CRUST,
                CARBON_ARM_BIOMASS,
                100.0,
            )
            .expect("seed biomass from crust");
        });
        let atm_before = ws.carbon_arms()[CARBON_ARM_ATM_CO2].value();
        assert_eq!(
            atm_before, 0.0,
            "the atm-CO2 experiment SINK starts near-zero"
        );
        assert!(
            source_balance(&ws, ResourceArm::Carbon) >= 1.0,
            "the biomass source clears the rung floor (the rung realizes, the experiment is attempted)"
        );

        let (next, _evs) = advance_once(&ws, 0x7ECC);
        let atm_after = next.carbon_arms()[CARBON_ARM_ATM_CO2].value();
        // The experiment (which would DEBIT the sink) was skipped; only the back-action (which CREDITS the
        // sink) ran ⇒ the sink stayed NON-NEGATIVE and rose by exactly the back-action amount.
        assert!(
            atm_after >= 0.0,
            "the near-zero experiment sink never went negative (gated, not clamped): atm-CO2={atm_after}"
        );
        let expected_back = BACK_ACTION_FRACTION * source_balance(&ws, ResourceArm::Carbon);
        assert!(
            (atm_after - (atm_before + expected_back)).abs() <= 1e-9,
            "the sink rose by exactly the back-action (experiment skipped — no sink debit): \
             atm-CO2={atm_after}, expected={}",
            atm_before + expected_back
        );
        // Conservation still closes despite the skipped experiment.
        assert_arm_closes(&ws, &next, Invariant::Carbon, 1);
    }

    #[test]
    fn back_action_actually_moves_quantity_within_the_arms_non_vacuous() {
        // Non-vacuity: a realized rung's back-action ACTUALLY moves quantity within its bound arm (the
        // source cell falls, the sink rises) — the closure is meaningful, not a no-op. Carbon: biomass
        // falls, atm-CO2 rises.
        let prev = full_foundation_world(1, 1, 0.9);
        let biomass_before = prev.carbon_arms()[CARBON_ARM_BIOMASS].value();
        let atm_before = prev.carbon_arms()[CARBON_ARM_ATM_CO2].value();
        let (next, _evs) = advance_once(&prev, 0x7EC9);
        assert!(
            next.carbon_arms()[CARBON_ARM_BIOMASS].value() < biomass_before,
            "land-use back-action drew down the biomass source"
        );
        assert!(
            next.carbon_arms()[CARBON_ARM_ATM_CO2].value() > atm_before,
            "the drawn-down carbon landed in the atmospheric CO2 sink"
        );
    }

    #[test]
    fn no_new_conserved_arm_beyond_the_existing_named_ones() {
        // Tech adds NO new conserved arm (L45) — the conserved-invariant SET is byte-identical to the
        // genesis world's (same 9 invariants, same arm shapes). The capability bitset is NON-conserved.
        let prev = full_foundation_world(1, 1, 0.9);
        let (next, _evs) = advance_once(&prev, 0x7ECA);
        let before_invs: Vec<Invariant> = prev
            .conserved_arm_magnitudes()
            .into_iter()
            .map(|(i, _)| i)
            .collect();
        let after_invs: Vec<Invariant> = next
            .conserved_arm_magnitudes()
            .into_iter()
            .map(|(i, _)| i)
            .collect();
        assert_eq!(
            before_invs, after_invs,
            "no new conserved invariant introduced by Technology"
        );
    }

    // =================================================================================================
    // Admissibility — D-120: the ONCE-PER-ARM back-action is BOUNDED (`0.05 · throughput ≤ source`), so a
    // SINGLE realized arm's back-action can NEVER over-draw at the base step (no shrink needed) — even
    // with a tiny source AND many realizing (cell, civ) pairs. This is the property that keeps the
    // positivity sound after the gate opened to biomass+buried (which made many more pairs realize the
    // shared arm); the prior per-pair-summed back-action would over-draw and overrun ε_tol. The shrink
    // MACHINERY (admissible / plan_step_with_fluxes) is exercised by the over-drawing Geology/Climate
    // back-actions in their own suites — Tech's bounded once-per-arm draw is admissible by construction.
    // =================================================================================================

    #[test]
    fn once_per_arm_back_action_is_admissible_even_with_a_tiny_source_and_many_pairs() {
        use ages_constants::ConstantsTable;
        use ages_schedule::{plan_step_with_fluxes, DT_MACRO_BASE, R_DT_CEILING};

        let c = ConstantsTable::provisional();
        let set = tech_only();

        // TINY source + MANY realizing pairs: 40 cells each realizing a Carbon-bound FORM, with a small
        // Carbon source (2.0). Pre-D-120 the SUMMED per-pair back-action (40 × 0.05 × 2.0 = 4.0 > 2.0)
        // would over-draw → shrink. With the once-per-arm back-action it is a SINGLE 0.05 × throughput
        // (≤ source) ⇒ ADMISSIBLE at the base step, NO shrink (the conservation-safe property).
        let mut over = WorldState::with_dims(40, 1);
        for cc in 0..40 {
            over.manipulator_capability[cc] = 0.9;
            seed_form_node(&mut over, cc, 0, RelationType::MonotoneIncreasing, 1);
        }
        seed_resource_arm(&mut over, ResourceArm::Carbon, 2.0);

        let fluxes = set.proposed_fluxes(&over, &sub_ctx(0xDEAD, 1));
        let balances = TechnologyEngine::back_action_arm_balances(&over);
        assert!(!fluxes.is_empty(), "a realized Carbon arm proposes a flux");
        assert!(fluxes[0].rate < 0.0, "back-action is a NEGATIVE outflow");
        assert!(
            admissible(&balances, &fluxes, DT_MACRO_BASE, R_DT_CEILING).is_admissible(),
            "the ONCE-PER-ARM back-action (0.05·source ≤ source) does NOT over-draw at the base step"
        );
        let sched =
            plan_step_with_fluxes(&over, EpochClass::BiosphericActive, &fluxes, &balances, &c);
        assert_eq!(
            sched.dt_macro, DT_MACRO_BASE,
            "the bounded once-per-arm back-action does NOT shrink the step: dt={}",
            sched.dt_macro
        );

        // BENIGN: a large Carbon source ⇒ a small outflow that does NOT exceed the stock at the
        // base step ⇒ NO shrink (non-vacuous discriminator).
        let mut benign = WorldState::with_dims(1, 1);
        benign.manipulator_capability[0] = 0.9;
        seed_form_node(&mut benign, 0, 0, RelationType::MonotoneIncreasing, 1); // a Carbon-bound FORM
        seed_resource_arm(&mut benign, ResourceArm::Carbon, 10_000.0);
        let benign_fluxes = set.proposed_fluxes(&benign, &sub_ctx(0xDEAD, 1));
        let benign_balances = TechnologyEngine::back_action_arm_balances(&benign);
        assert!(
            admissible(
                &benign_balances,
                &benign_fluxes,
                DT_MACRO_BASE,
                R_DT_CEILING
            )
            .is_admissible(),
            "a benign back-action does NOT exceed the stock at the base step"
        );
        let benign_sched = plan_step_with_fluxes(
            &benign,
            EpochClass::BiosphericActive,
            &benign_fluxes,
            &benign_balances,
            &c,
        );
        assert_eq!(
            benign_sched.dt_macro, DT_MACRO_BASE,
            "a benign back-action does NOT shrink the step (non-vacuous)"
        );
    }

    // =================================================================================================
    // Caps / NF-3 + determinism + totality.
    // =================================================================================================

    #[test]
    fn capability_bits_respect_the_basis_nf3() {
        // Every confirmable SHAPE (bound CHANNELS × relation FORM × depth band) maps to a bit WITHIN the
        // versioned basis (NF-3) — `capability_bit` returns `Some(bit < TECH_CAPABILITY_BASIS)` or `None`
        // for an out-of-basis shape, for EVERY authored form at every band over EVERY channel bucket. The
        // bit space is `(form_id * DEPTH_BANDS + band) * CHANNEL_BUCKETS + channel_bucket`, bounded by the
        // basis (D-047). We sweep channels that produce BOTH buckets (sense 0 → bucket 0, sense 1 → 1).
        for form in [
            RelationType::None,
            RelationType::MonotoneIncreasing,
            RelationType::MonotoneDecreasing,
            RelationType::Threshold,
            RelationType::Conservation,
            RelationType::Periodic,
        ] {
            for sense in 0..2u16 {
                for depth in 0..u32::try_from(DEPTH_BANDS).unwrap_or(u32::MAX) {
                    let key = ContentKey {
                        sense: SenseId(sense),
                        phenomenon: PhenomenonId(0),
                        relation: form,
                    };
                    if let Some(bit) = capability_bit(key, depth) {
                        assert!(
                            bit < TECH_CAPABILITY_BASIS,
                            "bit {bit} for {form:?}@depth{depth} ch{sense} within basis {TECH_CAPABILITY_BASIS}"
                        );
                    }
                }
            }
        }
        let mut set = TechCapabilitySet::EMPTY;
        set_bit(&mut set, TECH_CAPABILITY_BASIS); // out-of-range — a total no-op
        assert_eq!(
            set,
            TechCapabilitySet::EMPTY,
            "out-of-range set_bit is a no-op"
        );
        set_bit(&mut set, 0);
        assert!(set.has(0));
        assert!(
            !set.has(TECH_CAPABILITY_BASIS),
            "has is bounded by the basis"
        );
    }

    #[test]
    fn advance_is_byte_identical_on_repeat() {
        // NF-1: advance twice on the same prev + coords ⇒ byte-identical capability bitset AND byte-
        // identical resource arms (the experiment draw is coordinate-addressed; no shared stream).
        let ws = full_foundation_world(3, 2, 0.9);
        let (a, _ea) = advance_once(&ws, 0x1234_5678_9ABC_DEF0);
        let (b, _eb) = advance_once(&ws, 0x1234_5678_9ABC_DEF0);
        assert_eq!(
            a.tech_capability, b.tech_capability,
            "the capability bitsets are byte-identical on repeat (NF-1)"
        );
        for inv in [
            Invariant::Carbon,
            REDOX_INVARIANT,
            CLIMATE_VOLATILE_INVARIANT,
        ] {
            let av = arm_values(&a, inv);
            let bv = arm_values(&b, inv);
            for (x, y) in av.iter().zip(bv.iter()) {
                assert_eq!(
                    x.to_bits(),
                    y.to_bits(),
                    "{inv:?} arm byte-identical on repeat"
                );
            }
        }
    }

    #[test]
    fn one_cell_civ_capability_does_not_change_anothers() {
        // Per-(cell, civ) independence: changing ONE (cell, civ)'s knowledge (which feeds only its own
        // capability) does not change another (cell, civ)'s realized bitset.
        // `cell0_full` toggles cell 0's SUBGRAPH SHAPE (one Carbon FORM vs the full four-FORM subgraph);
        // cell 1 always holds the full four-FORM subgraph. Cell 1's realized bits must be unaffected.
        let build = |cell0_full: bool| {
            let mut ws = WorldState::with_dims(2, 1);
            for c in 0..2 {
                ws.manipulator_capability[c] = 0.9;
            }
            if cell0_full {
                seed_four_form_subgraph(&mut ws, 0, 0);
            } else {
                seed_form_node(&mut ws, 0, 0, RelationType::MonotoneIncreasing, 1);
            }
            seed_four_form_subgraph(&mut ws, 1, 0);
            seed_resource_arm(&mut ws, ResourceArm::Carbon, 100.0);
            seed_resource_arm(&mut ws, ResourceArm::Redox, 100.0);
            seed_resource_arm(&mut ws, ResourceArm::Volatile, 100.0);
            seed_resource_arm(&mut ws, ResourceArm::Phosphorus, 100.0);
            ws
        };
        let (a, _ea) = advance_once(&build(false), 0xFEED_FACE);
        let (b, _eb) = advance_once(&build(true), 0xFEED_FACE);
        // Cell 0 may differ (its own knowledge changed); cell 1 must be byte-identical.
        assert_eq!(
            a.tech_capability[1], b.tech_capability[1],
            "cell 1's capability is unchanged by cell 0's knowledge"
        );
    }

    #[test]
    fn advance_is_total_on_a_no_civ_world() {
        // n_civ == 0 ⇒ no arenas ⇒ a no-op (no panic); no capability written, no conserved move.
        let ws = WorldState::with_dims(4, 0);
        let before = ws.conserved_arm_magnitudes();
        let (next, evs) = advance_once(&ws, 7);
        assert_eq!(next.n_civ, 0);
        assert!(next.tech_capability.is_empty());
        assert!(evs.iter().all(|e| !matches!(e, Event::Beat(_))));
        assert_eq!(
            before,
            next.conserved_arm_magnitudes(),
            "a no-civ world moves no conserved quantity"
        );
    }

    #[test]
    fn advance_is_total_on_non_finite_manipulator() {
        // NF-7: a NaN / ∞ manipulator field fails every `>=` floor conservatively (no NaN escape, no
        // panic); no rung realizes; the step closes.
        let mut ws = full_foundation_world(1, 1, 0.9);
        ws.manipulator_capability[0] = f64::NAN;
        let (next, _evs) = advance_once(&ws, 9);
        assert_eq!(
            next.tech_capability[0],
            TechCapabilitySet::EMPTY,
            "a non-finite manipulator realizes no capability (total)"
        );
    }

    #[test]
    fn degenerate_genesis_world_is_a_total_noop() {
        // A genesis world (n_civ >= 1 but empty knowledge + zero resources + zero manipulator) realizes
        // nothing and moves no conserved quantity (total, NF-7).
        let ws = WorldState::with_dims(3, 2);
        let before = ws.conserved_arm_magnitudes();
        let (next, evs) = advance_once(&ws, 11);
        assert!(
            next.tech_capability
                .iter()
                .all(|&t| t == TechCapabilitySet::EMPTY),
            "a genesis world realizes no capability"
        );
        assert!(evs.iter().all(|e| !matches!(e, Event::Beat(_))));
        assert_eq!(before, next.conserved_arm_magnitudes(), "no conserved move");
    }

    #[test]
    fn purpose_tags_are_frozen_and_distinct() {
        // AC-P0-04: the Technology purpose tags are pinned + distinct (a draw-schema bump, not a silent
        // reorder, is the only way to change them).
        assert_eq!(TECH_EXPERIMENT, 0);
        assert_eq!(TECH_BACK_ACTION, 1);
        assert_ne!(TECH_EXPERIMENT, TECH_BACK_ACTION);
    }

    #[test]
    fn only_confirmed_nodes_are_subgraph_foundations() {
        // The subgraph foundation is a CONFIRMED node (a Proposed node is NOT a foundation — it realizes
        // no capability). Insert a Proposed Carbon-bound FORM with manipulator + Carbon resource present:
        // nothing realizes until the node is CONFIRMED.
        let mut ws = WorldState::with_dims(1, 1);
        ws.manipulator_capability[0] = 0.9;
        seed_resource_arm(&mut ws, ResourceArm::Carbon, 100.0);
        let key = ContentKey {
            sense: SenseId(0),
            phenomenon: PhenomenonId(0),
            relation: RelationType::MonotoneIncreasing,
        };
        let ages_science::graph::InsertOutcome::Inserted(id) = ages_science::graph::insert_node(
            std::sync::Arc::make_mut(&mut ws.knowledge[0]),
            key,
            QualBand::Strong,
            QualSign::Positive,
        ) else {
            panic!("insert");
        };
        let (proposed_next, _e) = advance_once(&ws, 0x7ECD);
        assert_eq!(
            proposed_next.tech_capability[0],
            TechCapabilitySet::EMPTY,
            "a Proposed (un-confirmed) node is NOT a foundation — no capability realizes"
        );
        // Confirm it ⇒ the SHAPE foundation now exists and the Carbon-bound bit realizes.
        assert!(ages_science::graph::confirm_node(
            std::sync::Arc::make_mut(&mut ws.knowledge[0]),
            id
        ));
        let (confirmed_next, _e) = advance_once(&ws, 0x7ECD);
        let mut expected = TechCapabilitySet::EMPTY;
        set_bit(&mut expected, bit_of(RelationType::MonotoneIncreasing));
        assert_eq!(
            confirmed_next.tech_capability[0], expected,
            "confirming the node makes it a SHAPE foundation ⇒ its Carbon-bound bit realizes"
        );
    }

    // =================================================================================================
    // F-M5-2 — capability EMERGES from the subgraph SHAPE (not a node count, not an arm-labelled menu):
    // two structurally-DIFFERENT confirmed subgraphs realize DIFFERENT bits; the SAME shape the SAME.
    // =================================================================================================

    #[test]
    fn capability_identity_comes_from_subgraph_shape_not_node_count() {
        // F-M5-2: two (cell, civ)s with the SAME NUMBER of confirmed nodes but STRUCTURALLY DIFFERENT
        // SHAPES (different relation FORMS) realize DIFFERENT capability bits — the identity is the SHAPE,
        // not a count. Both worlds have one confirmed node + manipulator + EVERY resource arm present.
        let build = |form: RelationType| {
            let mut ws = WorldState::with_dims(2, 1);
            ws.manipulator_capability[0] = 0.9;
            seed_form_node(&mut ws, 0, 0, form, 1);
            seed_resource_arm(&mut ws, ResourceArm::Carbon, 100.0);
            seed_resource_arm(&mut ws, ResourceArm::Redox, 100.0);
            seed_resource_arm(&mut ws, ResourceArm::Volatile, 100.0);
            seed_resource_arm(&mut ws, ResourceArm::Phosphorus, 100.0);
            advance_once(&ws, 0x5AFE).0.tech_capability[0]
        };
        // Two DIFFERENT single-node shapes (same count = 1) realize DIFFERENT, verbatim-mirrored bits.
        let inc = build(RelationType::MonotoneIncreasing); // Carbon-bound, bit 3
        let thr = build(RelationType::Threshold); // Volatile-bound, bit 9
        let mut expect_inc = TechCapabilitySet::EMPTY;
        set_bit(&mut expect_inc, bit_of(RelationType::MonotoneIncreasing));
        let mut expect_thr = TechCapabilitySet::EMPTY;
        set_bit(&mut expect_thr, bit_of(RelationType::Threshold));
        assert_eq!(
            inc, expect_inc,
            "the MonotoneIncreasing shape realizes EXACTLY its Carbon bit"
        );
        assert_eq!(
            thr, expect_thr,
            "the Threshold shape realizes EXACTLY its Volatile bit"
        );
        assert_ne!(
            inc, thr,
            "structurally-different subgraphs (same count) realize DIFFERENT capability — a different ROAD"
        );

        // The SAME shape ⇒ the SAME realized capability (re-derived, deterministic).
        assert_eq!(
            build(RelationType::MonotoneIncreasing),
            inc,
            "the SAME subgraph shape realizes the SAME capability bit"
        );
    }

    #[test]
    fn dependency_depth_changes_the_realized_capability_bit() {
        // F-M5-2: the SAME relation FORM at a DIFFERENT dependency DEPTH realizes a DIFFERENT bit (the SHAPE
        // includes the depth band) — a deeper composed road is a genuinely different capability, not a
        // later rung of one shared count. A depth-1 Threshold node sits one DependsOn edge deep.
        let mut depth0 = WorldState::with_dims(1, 1);
        depth0.manipulator_capability[0] = 0.9;
        seed_form_node(&mut depth0, 0, 0, RelationType::Threshold, 1);
        seed_resource_arm(&mut depth0, ResourceArm::Volatile, 100.0);
        let cap0 = advance_once(&depth0, 0x0DEE).0.tech_capability[0];

        let mut depth1 = WorldState::with_dims(1, 1);
        depth1.manipulator_capability[0] = 0.9;
        // A base Threshold (depth 0) + a Threshold depending on it (depth 1). The base also realizes its
        // own depth-0 bit, so the depth-1 world realizes BOTH the depth-0 and the depth-1 Threshold bits.
        seed_form_node_depth1(
            &mut depth1,
            0,
            0,
            RelationType::Threshold,
            RelationType::Threshold,
            1,
        );
        seed_resource_arm(&mut depth1, ResourceArm::Volatile, 100.0);
        let cap1 = advance_once(&depth1, 0x0DEE).0.tech_capability[0];

        let thr_key = {
            let (sense, phenomenon) = canonical_channel(RelationType::Threshold);
            ContentKey {
                sense,
                phenomenon,
                relation: RelationType::Threshold,
            }
        };
        let bit0 = capability_bit(thr_key, 0).expect("depth-0 Threshold bit");
        let bit1 = capability_bit(thr_key, 1).expect("depth-1 Threshold bit");
        assert_ne!(bit0, bit1, "the depth band moves the SHAPE bit");
        assert!(
            cap0.has(bit0) && !cap0.has(bit1),
            "depth-0 world realizes only the depth-0 band bit"
        );
        assert!(
            cap1.has(bit0) && cap1.has(bit1),
            "depth-1 world realizes the deeper band bit too (a different ROAD, not a node count)"
        );
        assert_ne!(
            cap0, cap1,
            "a deeper subgraph realizes a genuinely different capability"
        );
    }

    // =================================================================================================
    // D-047 — capability from WHICH CHANNELS the confirmed relation binds (the deepest F-M5-2 fidelity):
    // the SAME form+depth on DIFFERENT channels realizes DISTINCT bits + a DISTINCT bound arm; the SAME
    // channel realizes the SAME bit + arm. The channel reductions are pure / total / integer (NF-1).
    // =================================================================================================

    #[test]
    fn channel_bucket_and_arm_are_pure_integer_reductions_of_the_channel() {
        // VERBATIM-MIRROR the two channel reductions (no float / HashMap / transcendental — NF-1).
        // channel_bucket = (sense ^ phenomenon) % CHANNEL_BUCKETS (parity of the XOR).
        assert_eq!(CHANNEL_BUCKETS, 2, "two channel buckets fit the basis");
        assert_eq!(channel_bucket(SenseId(0), PhenomenonId(0)), 0);
        assert_eq!(channel_bucket(SenseId(1), PhenomenonId(0)), 1);
        assert_eq!(channel_bucket(SenseId(0), PhenomenonId(1)), 1);
        assert_eq!(
            channel_bucket(SenseId(3), PhenomenonId(1)),
            0,
            "3^1=2 → even → 0"
        );
        // The reduction is SYMMETRIC in (sense, phenomenon) (XOR commutes) — the modality/phenomenon
        // swap is the same channel pair (a deliberate property, not an accident).
        assert_eq!(
            channel_bucket(SenseId(7), PhenomenonId(42)),
            channel_bucket(SenseId(42), PhenomenonId(7))
        );
        // channel_arm = RESOURCE_ARMS[(sense + phenomenon) % 4] — the four named arms in scan order.
        assert_eq!(
            channel_arm(SenseId(0), PhenomenonId(0)),
            ResourceArm::Carbon
        );
        assert_eq!(channel_arm(SenseId(1), PhenomenonId(0)), ResourceArm::Redox);
        assert_eq!(
            channel_arm(SenseId(2), PhenomenonId(0)),
            ResourceArm::Volatile
        );
        assert_eq!(
            channel_arm(SenseId(3), PhenomenonId(0)),
            ResourceArm::Phosphorus
        );
        assert_eq!(
            channel_arm(SenseId(4), PhenomenonId(0)),
            ResourceArm::Carbon,
            "the fold wraps (4 % 4 = 0 → Carbon)"
        );
        // Totality: the largest possible ids never panic (wrapping add, modulo a small constant).
        let _ = channel_arm(SenseId(u16::MAX), PhenomenonId(u16::MAX));
        let _ = channel_bucket(SenseId(u16::MAX), PhenomenonId(u16::MAX));
    }

    #[test]
    fn same_form_depth_different_channel_realizes_distinct_bits_and_arms() {
        // D-047 / REQUIREMENTS L2414-2417: two confirmed relations of the SAME relation FORM at the SAME
        // dependency DEPTH but binding DIFFERENT observed CHANNELS realize DISTINCT capability bits AND a
        // DISTINCT bound resource arm. We seed two MonotoneIncreasing nodes whose channels reduce to a
        // DIFFERENT (bucket, arm): channel X = (sense 0, phenomenon 0) → bucket 0, arm Carbon; channel Y =
        // (sense 1, phenomenon 0) → bucket 1, arm Redox. With EVERY resource arm present, both realize.
        let chan_x = ContentKey {
            sense: SenseId(0),
            phenomenon: PhenomenonId(0),
            relation: RelationType::MonotoneIncreasing,
        };
        let chan_y = ContentKey {
            sense: SenseId(1),
            phenomenon: PhenomenonId(0),
            relation: RelationType::MonotoneIncreasing,
        };
        // The pure maps already disagree (the engine's own reductions).
        assert_ne!(
            capability_bit(chan_x, 0),
            capability_bit(chan_y, 0),
            "same form+depth, different channel ⇒ DIFFERENT bit"
        );
        assert_ne!(
            channel_arm(chan_x.sense, chan_x.phenomenon),
            channel_arm(chan_y.sense, chan_y.phenomenon),
            "same form, different channel ⇒ DIFFERENT bound arm"
        );
        assert_eq!(
            channel_arm(chan_x.sense, chan_x.phenomenon),
            ResourceArm::Carbon
        );
        assert_eq!(
            channel_arm(chan_y.sense, chan_y.phenomenon),
            ResourceArm::Redox
        );

        // Observed on the LIVE engine: two worlds differing ONLY in the bound channel realize the two
        // distinct bits (each on its own bound arm), and NEITHER realizes the other's bit.
        let build = |key: ContentKey| {
            let mut ws = WorldState::with_dims(2, 1);
            ws.manipulator_capability[0] = 0.9;
            seed_form_node_tagged(&mut ws, 0, 0, key.relation, key.sense, key.phenomenon, 0);
            seed_resource_arm(&mut ws, ResourceArm::Carbon, 100.0);
            seed_resource_arm(&mut ws, ResourceArm::Redox, 100.0);
            seed_resource_arm(&mut ws, ResourceArm::Volatile, 100.0);
            seed_resource_arm(&mut ws, ResourceArm::Phosphorus, 100.0);
            advance_once(&ws, 0xC4A0).0.tech_capability[0]
        };
        let cap_x = build(chan_x);
        let cap_y = build(chan_y);
        let bit_x = bit_of_key(chan_x, 0);
        let bit_y = bit_of_key(chan_y, 0);
        assert!(
            cap_x.has(bit_x) && !cap_x.has(bit_y),
            "channel X realizes ONLY its bit (not channel Y's)"
        );
        assert!(
            cap_y.has(bit_y) && !cap_y.has(bit_x),
            "channel Y realizes ONLY its bit (not channel X's)"
        );
        assert_ne!(
            cap_x, cap_y,
            "the SAME form+depth on DIFFERENT channels realizes a DIFFERENT capability (a different ROAD)"
        );
    }

    #[test]
    fn same_channel_realizes_the_same_bit_and_arm() {
        // D-047: the SAME bound channel (and form + depth) always realizes the SAME bit + arm — the map is
        // a deterministic function of the channel content, not the node identity / slot / tag.
        let key = ContentKey {
            sense: SenseId(5),
            phenomenon: PhenomenonId(11),
            relation: RelationType::Threshold,
        };
        assert_eq!(capability_bit(key, 0), capability_bit(key, 0));
        // Two DISTINCT nodes over the SAME channel class (the +8·tag offset preserves bucket + arm) realize
        // the same single bit on the same arm — one realized bit, not two.
        let mut ws = WorldState::with_dims(2, 1);
        ws.manipulator_capability[0] = 0.9;
        seed_form_node_tagged(&mut ws, 0, 0, key.relation, key.sense, key.phenomenon, 0);
        seed_form_node_tagged(&mut ws, 0, 0, key.relation, key.sense, key.phenomenon, 1);
        for arm in RESOURCE_ARMS {
            seed_resource_arm(&mut ws, arm, 100.0);
        }
        let cap = advance_once(&ws, 0xC4A1).0.tech_capability[0];
        let mut expected = TechCapabilitySet::EMPTY;
        set_bit(&mut expected, bit_of_key(key, 0));
        assert_eq!(
            cap, expected,
            "two nodes on the SAME channel realize EXACTLY the one shared bit (idempotent OR)"
        );
    }

    // =================================================================================================
    // F-M5-2 teeth 3 + 4 — grammar-symmetry + path-divergence MECHANIZED (read from the grammar/graph
    // ops, not count-gated).
    // =================================================================================================

    #[test]
    fn grammar_symmetry_tooth_holds_so_depth_derivation_is_road_neutral() {
        // Tooth 3: the capability-from-DEPTH derivation is only road-neutral BECAUSE the grammar lattice
        // is symmetric — no FORM is reachable by fewer dependency edges than its channel-relabeling
        // rotations. Mechanized by reading the grammar lattice-symmetry property (not asserted in prose).
        assert!(
            grammar_symmetry_holds(),
            "grammar lattice-symmetry must hold — else a depth band could encode a preferred road"
        );
        // It reads the SAME property the grammar's own grammar-lock assertion does (a real read, not a
        // hardcoded true).
        assert_eq!(grammar_symmetry_holds(), grammar::assert_lattice_symmetry());
        // EQUIVALENT MUTANT (technology.rs:732): `grammar_symmetry_holds -> bool` replaced with `true`.
        // `grammar_symmetry_holds` takes NO arguments and is a pure invariant over the FIXED canonical
        // grammar lattice — it delegates to `grammar::assert_lattice_symmetry()`, which ranges over the
        // hard-coded `authored_configs()` with the real `rotation_depth_structural` and is invariantly
        // `true` for the correctly-authored grammar (the science crate's own non-vacuity test injects a
        // BROKEN rotation-depth fn to prove the check CAN fail, but that injection is NOT reachable through
        // this nullary wrapper). No test-constructible input yields `false`, so `-> true` is unobservable.
    }

    #[test]
    fn path_divergence_tooth_minimal_foundational_subgraph_excludes_the_seed_step() {
        // Tooth 4: the minimal FOUNDATIONAL subgraph EXCLUDES the universal depth-0 seed-adjacency step (a
        // confirmed node counts as foundational iff it is at dependency DEPTH >= 1). Two roads whose
        // minimal foundational FORM-sets are an ANTICHAIN (neither a subset of the other, seed excluded)
        // are formative-phase divergent. Mechanized by reading `minimal_foundational_forms`, not a count.
        type Arena = KnowledgeArena<H, MAX_EDGES, MAX_DERIVED_CHANNELS>;

        // Road A: a depth-0 base (the SEED) + a depth-1 MonotoneIncreasing foundational node.
        let mut a = WorldState::with_dims(1, 1);
        a.manipulator_capability[0] = 0.9;
        seed_form_node_depth1(
            &mut a,
            0,
            0,
            RelationType::Periodic, // the universal depth-0 seed base
            RelationType::MonotoneIncreasing,
            1,
        );
        // Road B: the same seed + a depth-1 Threshold foundational node (a DIFFERENT formative form).
        let mut b = WorldState::with_dims(1, 1);
        b.manipulator_capability[0] = 0.9;
        seed_form_node_depth1(
            &mut b,
            0,
            0,
            RelationType::Periodic,
            RelationType::Threshold,
            1,
        );

        // Tooth-4 is now CHANNEL-keyed (D-047): the minimal foundational set is over the capability BIT
        // each depth-≥1 node realizes (channel × form × depth band), a `[bool; TECH_CAPABILITY_BASIS]`.
        let fa: [bool; TECH_CAPABILITY_BASIS] =
            minimal_foundational_forms::<H, MAX_EDGES, MAX_DERIVED_CHANNELS>(&a.knowledge[0]);
        let fb: [bool; TECH_CAPABILITY_BASIS] = minimal_foundational_forms(&b.knowledge[0]);

        // The seed step (depth-0 Periodic) is EXCLUDED ⇒ its depth-0 bit is NOT in either set.
        let periodic_seed_bit = bit_of(RelationType::Periodic); // depth-0 Periodic over its canonical channel
        assert!(
            !fa[periodic_seed_bit] && !fb[periodic_seed_bit],
            "the universal depth-0 seed-adjacency step is excluded from the minimal foundational subgraph"
        );
        // The depth-1 foundational nodes' BITS ARE present (past the seed step). Their bit is the depth-1
        // capability bit of the foundational form over its canonical channel.
        let inc_bit = bit_of_key(
            ContentKey {
                sense: canonical_channel(RelationType::MonotoneIncreasing).0,
                phenomenon: canonical_channel(RelationType::MonotoneIncreasing).1,
                relation: RelationType::MonotoneIncreasing,
            },
            1,
        );
        let thr_bit = bit_of_key(
            ContentKey {
                sense: canonical_channel(RelationType::Threshold).0,
                phenomenon: canonical_channel(RelationType::Threshold).1,
                relation: RelationType::Threshold,
            },
            1,
        );
        assert!(
            fa[inc_bit],
            "road A's depth-1 MonotoneIncreasing is foundational"
        );
        assert!(fb[thr_bit], "road B's depth-1 Threshold is foundational");

        // The two minimal foundational bit-sets are an ANTICHAIN (neither a subset of the other).
        let subset = |x: &[bool; TECH_CAPABILITY_BASIS], y: &[bool; TECH_CAPABILITY_BASIS]| {
            x.iter().zip(y.iter()).all(|(&xi, &yi)| !xi || yi)
        };
        assert!(
            !subset(&fa, &fb) && !subset(&fb, &fa),
            "the minimal foundational subgraphs are an antichain (formative-phase divergent, seed excluded)"
        );

        // Type-pin: an explicit empty arena yields the all-false foundational set (no foundational node).
        let empty = Arena::empty();
        assert_eq!(
            minimal_foundational_forms(&empty),
            [false; TECH_CAPABILITY_BASIS]
        );
    }

    // =================================================================================================
    // F-M5-6 — the survival-lift WRITE: bounded, a deterministic function of capability, genesis-zero.
    // =================================================================================================

    #[test]
    fn survival_lift_is_genesis_zero_with_no_capability() {
        // F-M5-6 / D-045: no realized capability ⇒ SurvivalLift::EMPTY (genesis-zero along every band).
        assert_eq!(
            survival_lift_of(TechCapabilitySet::EMPTY),
            SurvivalLift::EMPTY
        );
        // And the engine WRITES genesis-zero on a world that realizes nothing (degenerate genesis world).
        let ws = WorldState::with_dims(2, 1);
        let (next, _e) = advance_once(&ws, 0x11FE);
        assert!(
            next.survival_lift.iter().all(|&s| s == SurvivalLift::EMPTY),
            "no capability ⇒ the survival-lift driver is genesis-zero"
        );
    }

    #[test]
    fn survival_lift_is_a_bounded_monotone_function_of_capability_breadth() {
        // F-M5-6 / D-045: the three named bands are a bounded NON-conserved function of the realized
        // capability BREADTH (the count of realized SHAPE bits), banded into the closed DriverBand buckets.
        // Wider capability ⇒ the bands rise (never fall) and stay within the closed enum (bounded).
        let lift_for_breadth = |n: usize| {
            let mut set = TechCapabilitySet::EMPTY;
            // Set the lowest `n` distinct in-basis bits (breadth = n).
            for bit in (0..TECH_CAPABILITY_BASIS).take(n) {
                set_bit(&mut set, bit);
            }
            survival_lift_of(set)
        };
        let band_rank = |b: DriverBand| match b {
            DriverBand::None => 0u8,
            DriverBand::Low => 1,
            DriverBand::Moderate => 2,
            DriverBand::High => 3,
        };
        // MONOTONE non-decreasing in breadth along every band (a wider base never lowers a lift).
        let mut prev_cc = 0u8;
        let mut prev_dis = 0u8;
        let mut prev_haz = 0u8;
        for n in 0..=6usize {
            let l = lift_for_breadth(n);
            assert!(
                band_rank(l.carrying_capacity_lift) >= prev_cc,
                "carrying-cap lift monotone"
            );
            assert!(
                band_rank(l.disease_reduction) >= prev_dis,
                "disease reduction monotone"
            );
            assert!(
                band_rank(l.hazard_blunt) >= prev_haz,
                "hazard blunt monotone"
            );
            prev_cc = band_rank(l.carrying_capacity_lift);
            prev_dis = band_rank(l.disease_reduction);
            prev_haz = band_rank(l.hazard_blunt);
        }
        // The carrying-capacity lift rises SOONEST (any capability lifts it before the deeper terms): at
        // breadth 1 it is already > None while disease/hazard are still None.
        let one = lift_for_breadth(1);
        assert_ne!(
            one.carrying_capacity_lift,
            DriverBand::None,
            "any capability lifts carrying capacity"
        );
        assert_eq!(
            one.disease_reduction,
            DriverBand::None,
            "disease reduction needs a broader base"
        );
        assert_eq!(
            one.hazard_blunt,
            DriverBand::None,
            "hazard blunting is the deepest term"
        );
    }

    #[test]
    fn survival_lift_write_matches_the_realized_capability_deterministically() {
        // F-M5-6: the WRITTEN per-(cell, civ) survival lift equals `survival_lift_of(realized)` — a
        // deterministic function of the realized capability bitset (verbatim-mirror, not a `!= EMPTY`).
        let prev = full_foundation_world(2, 1, 0.9);
        let (next, _e) = advance_once(&prev, 0x11FF);
        for idx in 0..next.survival_lift.len() {
            assert_eq!(
                next.survival_lift[idx],
                survival_lift_of(next.tech_capability[idx]),
                "the survival-lift write is a deterministic function of the realized capability"
            );
        }
        // Non-vacuity: the realizing world wrote a NON-empty lift (capability is broad here).
        assert_ne!(
            next.survival_lift[0],
            SurvivalLift::EMPTY,
            "a four-FORM realizing world writes a non-zero survival lift"
        );
    }

    #[test]
    fn back_action_touches_only_its_named_legs_deep_non_leg_cells_untouched() {
        // Tech's back-action touches ONLY its NAMED legs (source/sink) within each arm — e.g. the Carbon
        // CRUST cell (a deep-owned cell, NOT a Tech leg) is byte-untouched. NOTE (D-040): this proves Tech
        // leaves non-leg cells alone, NOT that Tech is the unique writer of the legs it DOES touch — the
        // Carbon biomass ↔ atm-CO2 legs are SHARED with Geology-surface as distinct paired fluxes. The
        // single-writer rule is per PROCESS (Tech's anthropogenic draw-down), not per leg.
        let prev = full_foundation_world(1, 1, 0.9);
        let crust_before = prev.carbon_arms()[CARBON_ARM_CRUST].value();
        let (next, _evs) = advance_once(&prev, 0x7ECB);
        assert_eq!(
            next.carbon_arms()[CARBON_ARM_CRUST].value().to_bits(),
            crust_before.to_bits(),
            "the deep-owned Carbon CRUST cell is NOT a Tech back-action leg — untouched"
        );
    }

    // =================================================================================================
    // M5-DEEPEN mutation-hardening: EXACT bit-math kills for `capability_bit` / `depth_band` / the
    // experiment-magnitude composition in `advance`. These pin the EXACT realized values at the band
    // edges + the exact moved magnitude (verbatim-mirror oracles), killing the surviving delta-mutants.
    // =================================================================================================

    #[test]
    fn depth_band_is_exact_at_every_edge() {
        // KILLS depth_band line 224/225/226 mutants:
        //   `delete match arm 0` (0 => 0): depth 0 would fall to band DEPTH_BANDS-1 (=2) ≠ 0.
        //   `delete match arm 1` (1 => 1): depth 1 would fall to band DEPTH_BANDS-1 (=2) ≠ 1.
        //   `DEPTH_BANDS - 1` → `+`: band of depth ≥ 2 would be DEPTH_BANDS+1 (=4) ≠ 2.
        //   `DEPTH_BANDS - 1` → `/`: band of depth ≥ 2 would be DEPTH_BANDS/1 (=3) ≠ 2.
        // VERBATIM-MIRROR: the EXACT band per depth — distinct values at every edge.
        assert_eq!(depth_band(0), 0, "depth 0 (base/seed form) is band 0");
        assert_eq!(depth_band(1), 1, "depth 1 (one DependsOn edge) is band 1");
        assert_eq!(
            depth_band(2),
            DEPTH_BANDS - 1,
            "depth 2 saturates to the last band (DEPTH_BANDS - 1 = 2)"
        );
        // The saturating band is EXACTLY 2 (catches `- → +` (=4) and `- → /` (=3) — both ≠ 2), and the
        // three bands are PAIRWISE DISTINCT (catches the two arm-deletions collapsing 0/1 onto 2).
        assert_eq!(DEPTH_BANDS, 3, "three bands key the SHAPE-bit space");
        assert_eq!(
            depth_band(2),
            2,
            "the saturating band is exactly 2, not 3 (÷) and not 4 (+)"
        );
        assert_ne!(
            depth_band(0),
            depth_band(2),
            "depth-0 band ≠ saturating band"
        );
        assert_ne!(
            depth_band(1),
            depth_band(2),
            "depth-1 band ≠ saturating band"
        );
        assert_ne!(depth_band(0), depth_band(1), "depth-0 band ≠ depth-1 band");
        // Deeper depths all saturate to the SAME last band (the `_ =>` arm is depth-monotone-flat ≥ 2).
        assert_eq!(depth_band(3), 2, "depth 3 saturates to band 2");
        assert_eq!(depth_band(16), 2, "a deep chain still saturates to band 2");
    }

    #[test]
    fn capability_bit_is_exact_at_the_depth_band_edges() {
        // KILLS depth_band mutants THROUGH the CHANNEL×SHAPE→bit map (the band feeds the bit), AND pins
        // the exact `(form_id * DEPTH_BANDS + band) * CHANNEL_BUCKETS + channel` composition (D-047). A
        // confirmed Threshold (form_id 3) over a BUCKET-0 channel (sense 0 ^ phenomenon 0 = 0) realizes
        // `(3*3 + band)*2 + 0`: depth-0 → 18, depth-1 → 20, depth-2 → 22. A depth_band mutant moves the
        // band and so moves the bit; a CHANNEL_BUCKETS mutant changes the stride.
        let form_id = usize::from(grammar::form_of(RelationType::Threshold).relation as u8);
        assert_eq!(form_id, 3, "Threshold's frozen discriminant id is 3");
        // A bucket-0 channel: sense ^ phenomenon == 0 (both 0) ⇒ channel_bucket 0.
        let key = |relation| ContentKey {
            sense: SenseId(0),
            phenomenon: PhenomenonId(0),
            relation,
        };
        assert_eq!(channel_bucket(SenseId(0), PhenomenonId(0)), 0, "bucket 0");
        let thr = key(RelationType::Threshold);
        assert_eq!(
            capability_bit(thr, 0),
            Some(form_id * DEPTH_BANDS * CHANNEL_BUCKETS), // (9)*2 + 0 = 18
            "depth-0 bucket-0 Threshold realizes bit 18 (band 0)"
        );
        assert_eq!(
            capability_bit(thr, 1),
            Some((form_id * DEPTH_BANDS + 1) * CHANNEL_BUCKETS), // (10)*2 = 20
            "depth-1 bucket-0 Threshold realizes bit 20 (band 1)"
        );
        assert_eq!(
            capability_bit(thr, 2),
            Some((form_id * DEPTH_BANDS + 2) * CHANNEL_BUCKETS), // (11)*2 = 22
            "depth-2 bucket-0 Threshold realizes bit 22 (saturating band 2)"
        );
        // The three depth bands realize THREE DISTINCT bits (a delete-arm / band-math mutant collapses or
        // shifts them — caught here too).
        assert_eq!(capability_bit(thr, 0), Some(18));
        assert_eq!(capability_bit(thr, 1), Some(20));
        assert_eq!(capability_bit(thr, 2), Some(22));
        // And a deep chain saturates onto the SAME bit-22 as depth 2 (the `_ =>` flat arm).
        assert_eq!(capability_bit(thr, 9), Some(22));
        // The SAME form+depth over a BUCKET-1 channel (sense 1 ^ phenomenon 0 = 1) realizes the ADJACENT
        // odd bit — the channel is what distinguishes them (D-047: different channel → different bit).
        assert_eq!(channel_bucket(SenseId(1), PhenomenonId(0)), 1, "bucket 1");
        let thr_b1 = ContentKey {
            sense: SenseId(1),
            phenomenon: PhenomenonId(0),
            relation: RelationType::Threshold,
        };
        assert_eq!(
            capability_bit(thr_b1, 0),
            Some(form_id * DEPTH_BANDS * CHANNEL_BUCKETS + 1), // 19
            "depth-0 bucket-1 Threshold realizes bit 19 (a DIFFERENT channel ⇒ a different bit)"
        );
        assert_ne!(
            capability_bit(thr, 0),
            capability_bit(thr_b1, 0),
            "same form+depth, DIFFERENT channel ⇒ DIFFERENT capability bit (D-047)"
        );
    }

    #[test]
    fn capability_bit_reachable_set_after_d116_basis_unclip() {
        // M7.6 (D-116 — tech-tree DEPTH): the basis was RAISED 32 → 64 so the DEEP-Periodic bits realize.
        // The bit (D-047 CHANNEL×SHAPE) is `(form_id * DEPTH_BANDS + band) * CHANNEL_BUCKETS + channel`.
        // The WIDEST reachable bit is now Periodic (form_id 5) @ band 2 @ bucket 1 = (5*3+2)*2 + 1 = 35
        // (< 64 — in basis), and EVERY producible bit (≤ 35) is in basis. We pin the max reachable bit and
        // the formerly-CLIPPED deep-Periodic bits that now realize (the unlock that lets deep knowledge
        // become tools).
        let mut max_bit = 0usize;
        for form in [
            RelationType::None,
            RelationType::MonotoneIncreasing,
            RelationType::MonotoneDecreasing,
            RelationType::Threshold,
            RelationType::Conservation,
            RelationType::Periodic,
        ] {
            for sense in 0..2u16 {
                for depth in 0..32u32 {
                    let key = ContentKey {
                        sense: SenseId(sense),
                        phenomenon: PhenomenonId(0),
                        relation: form,
                    };
                    if let Some(bit) = capability_bit(key, depth) {
                        assert!(bit < TECH_CAPABILITY_BASIS, "bit {bit} within basis 64");
                        max_bit = max_bit.max(bit);
                    }
                }
            }
        }
        assert_eq!(
            max_bit, 35,
            "the MAX reachable bit is Periodic@band2@bucket1 = (5*3+2)*2+1 = 35 (< 64)"
        );
        // The D-116 UNLOCK: the deep-Periodic bits that were CLIPPED at the old basis 32 now realize.
        // Periodic@band1@bucket0 = (5*3+1)*2+0 = 32; Periodic@band2@bucket0 = (5*3+2)*2+0 = 34. Both were
        // `None` (≥ 32) pre-D-116 — the whole reason deep Periodic knowledge realized no tool — and are
        // now `Some` (< 64). `depth 1` = band 1, `depth 2` = band 2; sense 0 ^ phenomenon 0 = 0 ⇒ bucket 0.
        let periodic = ContentKey {
            sense: SenseId(0),
            phenomenon: PhenomenonId(0),
            relation: RelationType::Periodic,
        };
        assert_eq!(
            capability_bit(periodic, 1),
            Some(32),
            "Periodic@band1@bucket0 = 32 now realizes (< 64) — the D-116 deep-Periodic unlock"
        );
        assert_eq!(
            capability_bit(periodic, 2),
            Some(34),
            "Periodic@band2@bucket0 = 34 now realizes (< 64) — the D-116 deep-Periodic unlock"
        );
    }

    #[test]
    fn experiment_moves_exactly_base_fraction_times_source_times_jitter() {
        // KILLS the line-578 experiment-magnitude composition mutants:
        //   col 64 `EXPERIMENT_BASE_FRACTION * source` → `+` / `/`
        //   col 73 `source * jitter`                   → `+` / `/`
        // Drive ONE Carbon-bound rung (MonotoneIncreasing) so EXACTLY one Carbon experiment + back-action
        // fire, with the atm-CO2 SINK seeded large enough that the experiment GATE passes (sink > amount).
        // Then assert the EXACT post-advance biomass = source + experiment - back_action, with `jitter`
        // RECONSTRUCTED from the same DrawAddr `advance` uses (n_sub=1 ⇒ sub_step_coord 0; macro_tick 1).
        // ANY of the four `*`-mutants changes `experiment`, moving biomass off the verbatim-mirror value.
        const SEED: u64 = 0x7E51;
        let mut ws = WorldState::with_dims(1, 1);
        ws.manipulator_capability[0] = 0.9;
        seed_form_node(&mut ws, 0, 0, RelationType::MonotoneIncreasing, 1); // a single Carbon-bound FORM
                                                                            // Seed the biomass SOURCE from the CRUST cell (so atm-CO2 stays clean), then seed the atm-CO2 SINK
                                                                            // positive (big enough the experiment gate `sink > amount` passes). The experiment moves
                                                                            // sink → source, the back-action source → sink — both read `source` once (= biomass at line 570).
        ws.with_reservoirs(|_n, arms| {
            arms.transfer_arm(
                Invariant::Carbon,
                CARBON_ARM_CRUST,
                CARBON_ARM_BIOMASS,
                100.0,
            )
            .expect("seed biomass source from crust");
            arms.transfer_arm(
                Invariant::Carbon,
                CARBON_ARM_CRUST,
                CARBON_ARM_ATM_CO2,
                50.0,
            )
            .expect("seed atm-CO2 sink positive so the experiment gate passes");
        });
        let source = source_balance(&ws, ResourceArm::Carbon);
        assert_eq!(
            source, 100.0,
            "the biomass source is exactly 100 (clears the floor)"
        );

        // Reconstruct the EXACT jitter `advance` draws: the same (seed, dsv, macro_tick=1, sub_step_coord=0,
        // engine 11, cell 0, civ 0, TECH_EXPERIMENT) coordinate (n_sub=1 ⇒ the fine sub-step coord is 0).
        let jitter = draw_unit(TechnologyEngine::cell_addr(
            &sub_ctx(SEED, 1),
            0,
            0,
            TECH_EXPERIMENT,
        ));
        let experiment = (EXPERIMENT_BASE_FRACTION * source * jitter).max(0.0);
        let back = (BACK_ACTION_FRACTION * source).max(0.0);
        // The experiment must actually FIRE (gate: sink 50 > amount) — else the line-578 value is unused
        // and the mutants survive. With source 100 and jitter < 1, amount = 0.005·100·jitter < 0.5 < 50.
        assert!(
            experiment > 0.0 && 50.0 > experiment,
            "the experiment fires (gate passes): amount={experiment}"
        );

        let (next, _evs) = advance_once(&ws, SEED);
        // biomass_after = source + experiment (sink→source) − back_action (source→sink). VERBATIM-MIRROR:
        // a `*`→`+`/`/` mutant on either factor changes `experiment` ⇒ biomass_after diverges from this.
        let biomass_after = next.carbon_arms()[CARBON_ARM_BIOMASS].value();
        let expected = source + experiment - back;
        assert!(
            (biomass_after - expected).abs() <= 1e-9,
            "biomass moved by EXACTLY (experiment − back_action): got {biomass_after}, expected {expected} \
             (experiment={experiment}, back={back}, jitter={jitter})"
        );
        // And the atm-CO2 SINK mirrors it (it received back, gave up experiment) — the paired-leg witness.
        let atm_after = next.carbon_arms()[CARBON_ARM_ATM_CO2].value();
        let atm_expected = 50.0 - experiment + back;
        assert!(
            (atm_after - atm_expected).abs() <= 1e-9,
            "atm-CO2 moved by EXACTLY (back_action − experiment): got {atm_after}, expected {atm_expected}"
        );
        // (Conservation closure is already proven by `advance_once`'s `step_with` `expect`, which runs the
        // host per-invariant closure check; we don't re-assert it here — the per-arm ε_tol over this tiny
        // value set is degenerate-zero, so the host's basis is the canonical witness.)
    }

    // =================================================================================================
    // D-047 L60-closure: the combined experiment+back-action NET paired move (a SINGLE transfer_arm,
    // halving the rounding ops). Direct unit tests over a constructed `Reservoirs` pin the three
    // behaviours that distinguish the gate + direction edges (mutation-hardening on the new helper).
    // =================================================================================================

    /// The live Carbon source (biomass) + sink (atm-CO2) balances of a world (helper for the direct tests).
    fn carbon_legs(ws: &WorldState) -> (f64, f64) {
        (
            ws.carbon_arms()[CARBON_ARM_BIOMASS].value(),
            ws.carbon_arms()[CARBON_ARM_ATM_CO2].value(),
        )
    }

    #[test]
    fn combined_move_back_dominant_pushes_source_to_sink() {
        // BACK-DOMINANT net (back > experiment): the NET source→sink move debits the source (biomass) and
        // credits the sink (atm-CO2) by EXACTLY `back - experiment`. The sink is seeded ABOVE `experiment`
        // so the experiment gate FIRES (so the net is back-experiment, not just back). VERBATIM-MIRROR.
        let mut ws = WorldState::with_dims(1, 1);
        ws.with_reservoirs(|_n, arms| {
            // biomass source 100, atm-CO2 sink 10 (> experiment so the gate fires).
            arms.transfer_arm(
                Invariant::Carbon,
                CARBON_ARM_CRUST,
                CARBON_ARM_BIOMASS,
                100.0,
            )
            .expect("seed source");
            arms.transfer_arm(
                Invariant::Carbon,
                CARBON_ARM_CRUST,
                CARBON_ARM_ATM_CO2,
                10.0,
            )
            .expect("seed sink");
        });
        let (src0, sink0) = carbon_legs(&ws);
        let (experiment, back) = (2.0_f64, 5.0_f64); // back > experiment ⇒ net = +3 source→sink
        ws.with_reservoirs(|_n, arms| {
            apply_experiment_and_back_action(arms, ResourceArm::Carbon, experiment, back);
        });
        let (src1, sink1) = carbon_legs(&ws);
        assert!(
            (src1 - (src0 - (back - experiment))).abs() <= 1e-9,
            "source fell by EXACTLY back-experiment (net source→sink): {src1}"
        );
        assert!(
            (sink1 - (sink0 + (back - experiment))).abs() <= 1e-9,
            "sink rose by EXACTLY back-experiment: {sink1}"
        );
    }

    #[test]
    fn combined_move_experiment_dominant_pushes_sink_to_source() {
        // EXPERIMENT-DOMINANT net (experiment > back): the NET runs sink→source by `experiment - back`.
        // KILLS `delete -` (the else leg must transfer `-net = experiment-back > 0`, not the negative
        // `net`). The sink is seeded above `experiment` so the gate fires. VERBATIM-MIRROR.
        let mut ws = WorldState::with_dims(1, 1);
        ws.with_reservoirs(|_n, arms| {
            arms.transfer_arm(
                Invariant::Carbon,
                CARBON_ARM_CRUST,
                CARBON_ARM_BIOMASS,
                100.0,
            )
            .expect("seed source");
            arms.transfer_arm(
                Invariant::Carbon,
                CARBON_ARM_CRUST,
                CARBON_ARM_ATM_CO2,
                50.0,
            )
            .expect("seed sink above experiment");
        });
        let (src0, sink0) = carbon_legs(&ws);
        let (experiment, back) = (8.0_f64, 3.0_f64); // experiment > back ⇒ net = -5 ⇒ sink→source by 5
        ws.with_reservoirs(|_n, arms| {
            apply_experiment_and_back_action(arms, ResourceArm::Carbon, experiment, back);
        });
        let (src1, sink1) = carbon_legs(&ws);
        assert!(
            (src1 - (src0 + (experiment - back))).abs() <= 1e-9,
            "source ROSE by EXACTLY experiment-back (net sink→source): {src1} (kills `delete -`)"
        );
        assert!(
            (sink1 - (sink0 - (experiment - back))).abs() <= 1e-9,
            "sink FELL by EXACTLY experiment-back: {sink1}"
        );
    }

    #[test]
    fn combined_move_gate_skips_experiment_when_sink_not_strictly_above_amount() {
        // GATE BOUNDARY: when the live sink balance EQUALS `experiment` (not strictly greater), the
        // experiment is SKIPPED ⇒ only the back-action contributes ⇒ net = back, source→sink by `back`.
        // KILLS `>` → `>=` on the sink gate (with `>=` the experiment would fire at sink == experiment,
        // making net = back - experiment instead of back).
        let mut ws = WorldState::with_dims(1, 1);
        ws.with_reservoirs(|_n, arms| {
            arms.transfer_arm(
                Invariant::Carbon,
                CARBON_ARM_CRUST,
                CARBON_ARM_BIOMASS,
                100.0,
            )
            .expect("seed source");
            arms.transfer_arm(Invariant::Carbon, CARBON_ARM_CRUST, CARBON_ARM_ATM_CO2, 4.0)
                .expect("seed sink EXACTLY at experiment");
        });
        let (src0, sink0) = carbon_legs(&ws);
        let (experiment, back) = (4.0_f64, 1.0_f64); // sink == experiment ⇒ gate fails ⇒ net = back
        ws.with_reservoirs(|_n, arms| {
            apply_experiment_and_back_action(arms, ResourceArm::Carbon, experiment, back);
        });
        let (src1, sink1) = carbon_legs(&ws);
        assert!(
            (src1 - (src0 - back)).abs() <= 1e-9,
            "experiment SKIPPED at sink == amount ⇒ net is exactly `back` source→sink: {src1}"
        );
        assert!(
            (sink1 - (sink0 + back)).abs() <= 1e-9,
            "sink rose by EXACTLY back (experiment did not fire): {sink1}"
        );
    }

    #[test]
    fn combined_move_negative_back_is_treated_as_zero_not_added() {
        // KILLS `&&` → `||` on the `back.is_finite() && back > 0.0` gate: a NEGATIVE (finite) `back` must
        // be treated as ZERO (`effective_back = 0`), NOT folded into the net. With the `||` mutant the
        // negative back would be used (effective_back = back < 0), changing the net. Here experiment fires
        // (sink above it), back is negative ⇒ effective_back 0 ⇒ net = -experiment ⇒ sink→source by
        // `experiment`. A `||`-mutant would compute net = back - experiment (more negative) ⇒ a LARGER
        // sink→source move.
        let mut ws = WorldState::with_dims(1, 1);
        ws.with_reservoirs(|_n, arms| {
            arms.transfer_arm(
                Invariant::Carbon,
                CARBON_ARM_CRUST,
                CARBON_ARM_BIOMASS,
                100.0,
            )
            .expect("seed source");
            arms.transfer_arm(
                Invariant::Carbon,
                CARBON_ARM_CRUST,
                CARBON_ARM_ATM_CO2,
                50.0,
            )
            .expect("seed sink above experiment");
        });
        let (src0, sink0) = carbon_legs(&ws);
        let (experiment, back) = (6.0_f64, -10.0_f64); // back < 0 ⇒ effective_back 0 ⇒ net = -6
        ws.with_reservoirs(|_n, arms| {
            apply_experiment_and_back_action(arms, ResourceArm::Carbon, experiment, back);
        });
        let (src1, sink1) = carbon_legs(&ws);
        assert!(
            (src1 - (src0 + experiment)).abs() <= 1e-9,
            "negative back is zeroed ⇒ source rose by EXACTLY experiment (sink→source): {src1}"
        );
        assert!(
            (sink1 - (sink0 - experiment)).abs() <= 1e-9,
            "sink fell by EXACTLY experiment (negative back NOT folded in): {sink1}"
        );
    }

    // EQUIVALENT MUTANTS in `apply_experiment_and_back_action` (documented, honest classification):
    // - `experiment > 0.0` → `>=` (line ~1027): at experiment == 0.0 the `>=` still yields
    //   `effective_experiment = experiment = 0.0` (the value is 0 either way), so net = back — identical.
    // - `back > 0.0` → `>=` (line ~1030): at back == 0.0 the true-branch yields `effective_back = 0.0`,
    //   identical to the false-branch 0.0 — unobservable.
    // - `!net.is_finite() || net == 0.0` → `&&` (line ~1038): a net of 0.0 falls to the else leg and
    //   transfers `-0.0` (a zero, no-op move); a non-finite net transfers a non-finite amount which
    //   `transfer` rejects (no-op) — both observationally identical to the early return.
    // - `net > 0.0` → `>=` (line ~1041): the early return at line ~1038 guarantees `net != 0.0` here, so
    //   `>` and `>=` agree on every reachable value.

    #[test]
    fn a_breakaway_child_starts_from_its_parents_capability_once() {
        let mut prev = WorldState::with_dims(2, 1);
        prev.tech_capability[0].bits[0] = 0b101;
        prev.tech_capability[1].bits[0] = 0b011;
        let mut next = prev.clone();
        assert_eq!(next.emerge_civilization(1), Some(1));
        next.civ_parent[1] = 0;
        let mut own = TechCapabilitySet::EMPTY;
        own.bits[0] = 0b1000;
        next.tech_capability[3] = own;

        inherit_from_parent(&prev, &mut next);
        assert_eq!(next.tech_capability[1], prev.tech_capability[0]);
        assert_eq!(
            next.survival_lift[1],
            survival_lift_of(prev.tech_capability[0])
        );
        assert_eq!(
            next.tech_capability[3], own,
            "an own capability is never overwritten"
        );
        assert_eq!(next.tech_capability[0], prev.tech_capability[0]);

        let founded = next.clone();
        let mut later = founded.clone();
        later.tech_capability[1] = TechCapabilitySet::EMPTY;
        let before = later.clone();
        inherit_from_parent(&founded, &mut later);
        assert_eq!(later, before, "only the founding firing copies");
    }
}
