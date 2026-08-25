//! Ledger data model — the constraint-vs-degrees-of-freedom bookkeeping (P15-LEDGER-CORE).
//!
//! This module holds the reusable, deterministic ledger types the P1.5 solver sits on top of
//! (DECISIONS D-026, SPEC AC-P1-06):
//!
//! - [`Dof`] — one degree of freedom, tagged by its [`Owner`] and its [`Actuation`]. The honesty
//!   split (D-026 / D-001): only the genuine [`ages_constants::ConstantsTable`] fields are
//!   [`Actuation::LiveTableField`] (the solver can vary them build-time); every engine module-scope
//!   `const` is [`Actuation::SourceConst`] — fixed this milestone, encoded full + append-only for the
//!   P5 hand-off, NOT solver-actuatable.
//! - [`Band`] — an admissible interval ([`Band::Center`]) or a one-sided [`Band::Floor`], with
//!   [`Band::contains`] / [`Band::signed_residual`] (the solver's objective: 0 inside, signed
//!   distance outside).
//! - [`ScalarSource`] — a pure, read-only reader that projects a committed [`ScalarInput`] (a
//!   reduced-grid [`ages_world::WorldState`] aggregate plus optional driver-supplied window traces)
//!   down to the one *deciding scalar* a constraint grades.
//! - [`Constraint`] — a `(deciding_scalar, band)` pair.
//! - [`Ledger`] — `{ dofs, constraints }` with a canonical [`Ledger::dump`] (AC-P1-06: the ledger is
//!   PRODUCED + inspectable).
//! - [`p1_seed_dofs`] / [`p1_seed_constraints`] — the hand-transcribed `P1-PLAN` §5 seed (71 DoF rows
//!   + the census-relevant deciding-scalar constraints).
//!
//! # Honest scope (DECISIONS D-001 / D-026)
//!
//! The P1-PLAN §5 "71 degrees of freedom" are MOSTLY engine module-scope `const`s, NOT
//! [`ages_constants::ConstantsTable`] fields, and so are NOT build-time-varyable without recompiling
//! engine source. Of the 71, only the rows backed by a genuine `ConstantsTable` field (the §5.0
//! substrate table) are [`Actuation::LiveTableField`]; the rest are [`Actuation::SourceConst`]. The
//! P15-SOLVER, given a `LiveTableField` DoF and a candidate value, produces a perturbed
//! `ConstantsTable` via [`TableField::perturbed`] (a pure field-selector setter).
//!
//! # Determinism (NF-1)
//!
//! Every reader is a pure function of committed state — no RNG, no clock, no nondeterministic
//! iteration. [`Ledger::dump`] writes rows in stored (deterministic) order. `f64` comparisons in the
//! library are inequalities / sentinel checks only (no `==`).
//!
// `doc_markdown` (pedantic) fires on the domain jargon this module's prose is dense with —
// `DoF`/`DoFs`, the `P15-*` task names, hyphenated `P1-PLAN`, and the `ε_tol` / `center/half_width`
// shorthand. Backticking every occurrence hurts readability without adding value (L08/L23); the
// genuine code identifiers are already backticked. Scoped to this module only.
#![allow(clippy::doc_markdown)]

use ages_constants::ConstantsTable;
use ages_world::{ClimateMode, Invariant, SpeciesId, Stock, TectonicMode, WorldState};

/// Which P1 engine (or the shared substrate) owns a degree of freedom (P1-PLAN §5 table headers).
///
/// The seven P1 owners. Later-wave stub DoFs (P15-STUBS) for the crude P2/P3 phases attach their
/// ownership through these same variants (a stub stands IN for a phase's engine, so it labels its
/// DoF with the nearest real owner — e.g. a P2-civilizations stub uses [`Owner::Life`]) or
/// concatenate a separately-built ledger; this enum stays the minimal, stable P1 set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Owner {
    /// The shared `ConstantsTable` substrate (§5.0) — gates all engines via scheduler/classifier.
    Substrate,
    /// Star engine (§5.1).
    Star,
    /// Interior engine (§5.2).
    Interior,
    /// Climate engine (§5.3).
    Climate,
    /// Geology-deep engine (§5.4).
    GeologyDeep,
    /// Geology-surface engine (§5.5).
    GeologySurface,
    /// Life engine (§5.6).
    Life,
}

/// A genuine, solver-actuatable [`ages_constants::ConstantsTable`] scalar lever (DECISIONS D-026).
///
/// These are the ONLY degrees of freedom the build-time solver can vary WITHOUT recompiling engine
/// source: each variant names one mutable scalar slot of the table. Array-valued table fields are
/// addressed by an explicit index variant so the solver can sweep a single element. Given a candidate
/// value, [`TableField::perturbed`] returns a fresh table with exactly that slot replaced — the pure
/// "produce a perturbed `ConstantsTable`" operation P15-SOLVER needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TableField {
    /// `gate_bands[i].center`.
    GateBandCenter(usize),
    /// `gate_bands[i].half_width`.
    GateBandHalfWidth(usize),
    /// `prior_spread`.
    PriorSpread,
    /// `lambda[i]` (per-epoch accumulator decay).
    Lambda(usize),
    /// `epsilon_depletion`.
    EpsilonDepletion,
    /// `step_floor`.
    StepFloor,
    /// `n_sub[i]` (per-epoch fine sub-step count; integer-valued, set via rounding).
    NSub(usize),
    /// `hysteresis_widths[i]`.
    HysteresisWidth(usize),
    /// One of the seven `caps.*` bounded-growth ceilings, addressed by [`CapField`].
    Cap(CapField),
    /// One of the M7 emergence-ladder `emergence.*` calibration levers, addressed by
    /// [`EmergenceField`] (M7E-LEVERS). These are the from_header-actuatable emergence rates / gate
    /// levels: unlike the §H "7 inert substrate levers" (D-028), every variant registered as a live
    /// DoF below is read by an engine THROUGH the `WorldState` lever-mirror `from_header` writes (L95)
    /// — so perturbing the DoF and rebuilding via `from_header` GENUINELY moves the committed mirror
    /// the engine reads (the non-inertness AC, contra D-028). NOTE on the actuation BOUNDARY: full
    /// SOLVE-PATH lattice actuation (re-mirror per candidate so the swept lever moves the census within
    /// one `solver::solve`) is deferred to M7E-INTEGRATION (D-081); under `solve` today the committed
    /// mirror is constant across a sweep.
    Emergence(EmergenceField),
}

/// The M7 emergence-ladder `ages_constants::EmergenceLevers` scalar slots, addressed for
/// [`TableField::Emergence`] (M7E-LEVERS).
///
/// Each variant names ONE `table.emergence.*` `f64` lever. The discriminant set is EXHAUSTIVE over
/// the struct (totality / append-discipline — a future lever add is a compile error here, not a
/// silent gap), but NOT every variant is registered as a live DoF: `MindBandCenter` is read by NO
/// engine and is NOT mirrored into `WorldState` by `from_header`, so registering it would be a
/// D-028 INERT lever (a DoF that does NOT move the simulation — worthless). It is addressable for
/// totality / a future promotion but is DELIBERATELY left out of [`emergence_dofs`] (see there).
///
/// The genuinely live levers reach an engine via the `from_header` lever-mirror (L95 — the frozen
/// `advance` carries no `&ConstantsTable`, so a lever is delivered by mirroring it into a committed
/// `WorldState` scalar the engine reads): abiogenesis (R1) → complexity/oxidant (R2) →
/// focal/isolation (R3) → the three per-type mind rates (R4) → civ emergence (R5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EmergenceField {
    /// `emergence.genesis_primordial_charge` (R0 — the per-cell primordial SEED-slot endowment;
    /// a genesis-CONSTRUCTOR magnitude read by `from_header`, sets the life ceiling).
    GenesisPrimordialCharge,
    /// `emergence.abiogenesis_rate` (R1 — the abiogenesis soft-hazard SOURCE rate `r̄`).
    AbiogenesisRate,
    /// `emergence.abiogenesis_drain` (R1 — the leaky-accumulator DRAIN rate `λ`; a leaky-accumulator
    /// guard floors this strictly above 0, see [`p1_seed_constraints`] / D-077/D-079).
    AbiogenesisDrain,
    /// `emergence.abiogenesis_band_center` (R1 — the habitability-margin band center).
    AbiogenesisBandCenter,
    /// `emergence.abiogenesis_band_halfwidth` (R1 — the habitability-margin band half-width).
    AbiogenesisBandHalfwidth,
    /// `emergence.complexity_rate` (R2 — the complexity soft-hazard SOURCE rate).
    ComplexityRate,
    /// `emergence.complexity_drain` (R2 — the sustained-surplus accumulator DRAIN rate; floored > 0).
    ComplexityDrain,
    /// `emergence.oxidant_gate_level` (R2 — the free-oxidant co-gate LEVEL).
    OxidantGateLevel,
    /// `emergence.focal_split_rate` (R3 — the focal-lineage slot-split hazard rate).
    FocalSplitRate,
    /// `emergence.isolation_criterion` (R3 — the habitability-barrier divergence split threshold).
    IsolationCriterion,
    /// `emergence.mind_rate_solitary` (R4 — the solitary-mind emergence soft-hazard rate).
    MindRateSolitary,
    /// `emergence.mind_rate_hive` (R4 — the hive-mind emergence soft-hazard rate).
    MindRateHive,
    /// `emergence.mind_rate_diffuse` (R4 — the diffuse-mind emergence soft-hazard rate).
    MindRateDiffuse,
    /// `emergence.mind_band_center` (R4 — the complexity band center the mind hazards smooth around).
    /// INERT: NOT mirrored by `from_header`, read by NO engine (D-028) → NOT a registered live DoF.
    MindBandCenter,
    /// `emergence.civ_emergence_rate` (R5 — the civilization-emergence soft-hazard rate).
    CivEmergenceRate,
    /// `emergence.civ_surplus_accumulator_drain` (R5 — the territory-surplus DRAIN rate; floored > 0).
    CivSurplusAccumulatorDrain,
    /// `emergence.civ_density_secondary_threshold` (R5 — the focal-species density secondary gate).
    CivDensitySecondaryThreshold,
    /// `emergence.persistence_damping` (M7E-PERSISTENCE, D-082 — the Life-persistence DAMPING fraction
    /// `[0,1)` the Life engine multiplies into the integrate_cohort MORTALITY AMPLITUDE, lifting the
    /// boom-bust survival floor so the alive-window lengthens). Mirrored by `from_header`, read by the
    /// Life engine ⇒ a LIVE DoF. It is a DAMPING FRACTION, NOT a drain — a damping of 0 is the valid
    /// neutral, so it carries NO zero-drain floor (NOT in [`p1_seed_constraints`]); bounded `[0,1)`.
    PersistenceDamping,
    /// `emergence.senescence_persistence` (M7E-SENESCENCE-LEVER, D-083 Fix A — the SECOND-mortality-term
    /// twin of `persistence_damping`: the Life-persistence DAMPING fraction `[0,1)` the Life engine
    /// multiplies into the integrate_cohort SENESCENCE term, closing the D-083 GAP-1 alive-window ceiling
    /// that `persistence_damping` — damping ONLY `disease_term` — cannot reach, L106). Mirrored by
    /// `from_header`, read by the Life engine ⇒ a LIVE DoF. A DAMPING FRACTION, NOT a drain — a damping
    /// of 0 is the valid neutral, so NO zero-drain floor (NOT in [`p1_seed_constraints`]); bounded `[0,1)`.
    SenescencePersistence,
    /// `emergence.seed_recycle_fraction` (M7E-SEED-RECYCLE, D-085 — the RECRUITMENT-side recycle fraction
    /// `[0,1)` the Life engine multiplies into the THIS-FIRING endogenous deaths to recycle dead biomass
    /// DEATH->SEED each `advance` firing, replenishing the recruitable reservoir so a RARE high-productivity
    /// world sustains a biosphere past the SEED-exhaustion tick the alive-window was capped at — D-085 root
    /// cause). Mirrored by `from_header`, read by the Life engine ⇒ a LIVE DoF. It is a RECRUITMENT
    /// FRACTION, NOT a drain — a recycle of 0 is the valid OD-7 neutral, so it carries NO zero-drain floor
    /// (NOT in [`p1_seed_constraints`]); bounded `[0,1)`.
    SeedRecycleFraction,
    /// `emergence.detritus_decomposition_fraction` (M7E-DETRITAL-LEAK, D-087 — the STANDING-DEATH-STOCK
    /// detrital leak fraction `[0,1)` the Life engine multiplies into the SEQUESTERED cumulative DEATH stock
    /// to remineralize dead biomass DEATH->SEED each `advance` firing). The STRUCTURAL TWIN of
    /// `SeedRecycleFraction` on the OTHER source: seed-recycle returns a fraction of the per-firing death
    /// FLUX, this leak returns a fraction of the standing death STOCK — the bulk the per-firing recycle never
    /// touches (the D-086 tripwire proved per-firing alone moves max-alive only 54->64). Closes the
    /// population loop (DEATH->SEED->LIVE->DEATH) so a RARE high-productivity world sustains a biosphere to
    /// the final keyframe (D-087 real-chain fix). Mirrored by `from_header`, read by the Life engine ⇒ a LIVE
    /// DoF. It is a RECRUITMENT/RECYCLE FRACTION, NOT a drain — a leak of 0 is the valid OD-7 neutral, so it
    /// carries NO zero-drain floor (NOT in [`p1_seed_constraints`]); bounded `[0,1)`.
    DetritusDecompositionFraction,
    /// `emergence.luminosity_spread` (M7-WORLD-LUMINOSITY-SPREAD, D-096 — the PER-WORLD genesis
    /// baseline-luminosity spread `[0,1)` the STAR engine reads to size the world-ensemble thermal-
    /// diversity factor `world_lum ∈ [1−spread, 1+spread]`, applied to the age-luminosity before the
    /// per-cell jitter). Mirrored by `from_header` into the committed `WorldState.luminosity_spread`, read
    /// by the Star engine ⇒ a LIVE DoF (the world-ensemble diversity SOURCE — the D-096 calibration knob
    /// that carves Frozen/Boiled off 0 and dials Microbial from 0.97 toward 0.18). It is a SPREAD FRACTION,
    /// NOT a drain — a spread of 0 is the valid OD-7 neutral, so it carries NO zero-drain floor (NOT in
    /// [`p1_seed_constraints`]); bounded `[0,1)`. UNLIKE the other emergence levers it is owned by
    /// [`Owner::Star`] (the Star engine reads it), not [`Owner::Life`].
    LuminositySpread,
    /// `emergence.climate_feedback_gain` (M7-CLIMATE-BISTABILITY, D-097 — the bistable climate-feedback
    /// strength `[0,1)` the CLIMATE engine reads to scale the ice-albedo cold latch + the runaway-greenhouse
    /// hot latch that AMPLIFY temp DEVIATIONS past a threshold into permanent extremes). Mirrored by
    /// `from_header` into the committed `WorldState.climate_feedback_gain`, read by the Climate engine ⇒ a
    /// LIVE DoF (the AMPLIFIER that PAIRS with the D-096 luminosity-spread DRIVER: the spread creates the
    /// deviations, this gain latches the tails — the D-097 calibration knob that carves Frozen AND Boiled
    /// off 0). It is a FEEDBACK GAIN, NOT a drain — a gain of 0 is the valid OD-7 neutral (the feedback
    /// contributes EXACTLY 0 forcing), so it carries NO zero-drain floor (NOT in [`p1_seed_constraints`]);
    /// bounded `[0,1)`. Owned by [`Owner::Climate`] (the Climate engine reads it), not [`Owner::Life`].
    ClimateFeedbackGain,
    /// `emergence.civ_emergence_maintenance_floor` (M7-CIV-SURPLUS-GPP, D-094 GAP A — the GPP-scale
    /// MAINTENANCE FLOOR the re-wired civ-emergence surplus proxy keys on). The R5 emergence read was
    /// re-wired off the always-empty per-cell `nutrient()` onto the POPULATED `prev.gpp[cell]` (~0.2 on a
    /// sustained biosphere — D-093/D-094), and the surplus is `max(0, gpp − floor)`. Mirrored by
    /// `from_header` into `WorldState.civ_emergence_maintenance_floor`, read by the Civilizations engine ⇒
    /// a LIVE DoF (owned by [`Owner::Life`] per the §H stub-owner convention, like the other R5 levers).
    /// It is a THRESHOLD (NOT a drain, NOT a [0,1) fraction): the provisional 0.19 sits just under the
    /// productive gpp band so only the MOST productive cells clear it (the rarity amplifier keeping
    /// Intelligence the exception, L1713). NO zero-drain floor (it is not a leaky-accumulator λ). The OD-7
    /// inert anchor is `civ_emergence_rate == 0`, NOT this floor.
    CivEmergenceMaintenanceFloor,
    /// `emergence.civ_emergence_surplus_scale` (M7-CIV-SURPLUS-GPP, D-094 GAP A — the GPP-scale surplus
    /// saturation SCALE, the twin of `CivEmergenceMaintenanceFloor`). The R5 source gain is the bounded
    /// rational saturation `s / (s + scale) ∈ [0,1)` of `s = max(0, gpp − floor)`. Mirrored by
    /// `from_header` into `WorldState.civ_emergence_surplus_scale`, read by the Civilizations engine ⇒ a
    /// LIVE DoF (owned by [`Owner::Life`]). It is a SCALE (must stay strictly positive so the denominator
    /// is positive even at `s = 0`); NOT a drain (NO zero-drain floor). The OD-7 inert anchor is
    /// `civ_emergence_rate == 0`, NOT this scale.
    CivEmergenceSurplusScale,
}

/// The seven `ages_constants::GrowthCaps` bounded-growth ceilings, addressed for [`TableField::Cap`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CapField {
    /// `caps.h_live_hypotheses`.
    HLiveHypotheses,
    /// `caps.k_lineage_slots`.
    KLineageSlots,
    /// `caps.max_nodes`.
    MaxNodes,
    /// `caps.max_edges`.
    MaxEdges,
    /// `caps.max_derived_channels`.
    MaxDerivedChannels,
    /// `caps.figure_cap`.
    FigureCap,
    /// `caps.n_bins`.
    NBins,
}

impl TableField {
    /// Read this field's current scalar value out of `table` (a total function of the table).
    ///
    /// Integer-valued fields (`n_sub`, the caps) are widened to `f64` for the solver's continuous
    /// sweep; out-of-range array indices return `0.0` (no panic — the seed only constructs in-range
    /// variants, so this arm is defensive).
    #[must_use]
    pub fn read(self, table: &ConstantsTable) -> f64 {
        match self {
            TableField::GateBandCenter(i) => table.gate_bands.get(i).map_or(0.0, |b| b.center),
            TableField::GateBandHalfWidth(i) => {
                table.gate_bands.get(i).map_or(0.0, |b| b.half_width)
            }
            TableField::PriorSpread => table.prior_spread,
            TableField::Lambda(i) => table.lambda.get(i).copied().unwrap_or(0.0),
            TableField::EpsilonDepletion => table.epsilon_depletion,
            TableField::StepFloor => table.step_floor,
            TableField::NSub(i) => table.n_sub.get(i).map_or(0.0, |&n| f64::from(n)),
            TableField::HysteresisWidth(i) => {
                table.hysteresis_widths.get(i).copied().unwrap_or(0.0)
            }
            TableField::Cap(c) => f64::from(c.read(&table.caps)),
            TableField::Emergence(e) => e.read(&table.emergence),
        }
    }

    /// Return a fresh [`ConstantsTable`] identical to `table` except this field is set to `value`
    /// (the pure perturbation the solver applies to a `LiveTableField` candidate). Integer-valued
    /// fields round-to-nearest and clamp at `0` (no negative / non-finite cap); out-of-range array
    /// indices leave the table unchanged (defensive — the seed never constructs them).
    #[must_use]
    pub fn perturbed(self, table: &ConstantsTable, value: f64) -> ConstantsTable {
        let mut out = *table;
        match self {
            TableField::GateBandCenter(i) => {
                if let Some(b) = out.gate_bands.get_mut(i) {
                    b.center = value;
                }
            }
            TableField::GateBandHalfWidth(i) => {
                if let Some(b) = out.gate_bands.get_mut(i) {
                    b.half_width = value;
                }
            }
            TableField::PriorSpread => out.prior_spread = value,
            TableField::Lambda(i) => {
                if let Some(l) = out.lambda.get_mut(i) {
                    *l = value;
                }
            }
            TableField::EpsilonDepletion => out.epsilon_depletion = value,
            TableField::StepFloor => out.step_floor = value,
            TableField::NSub(i) => {
                if let Some(n) = out.n_sub.get_mut(i) {
                    *n = f64_to_u32(value);
                }
            }
            TableField::HysteresisWidth(i) => {
                if let Some(w) = out.hysteresis_widths.get_mut(i) {
                    *w = value;
                }
            }
            TableField::Cap(c) => c.write(&mut out.caps, f64_to_u32(value)),
            // Replace EXACTLY this emergence slot (pure — no other emergence/table slot touched; the
            // canonical-bytes purity test pins this byte-for-byte).
            TableField::Emergence(e) => e.write(&mut out.emergence, value),
        }
        out
    }
}

impl CapField {
    /// Read this cap's current value out of `caps`.
    #[must_use]
    pub fn read(self, caps: &ages_constants::GrowthCaps) -> u32 {
        match self {
            CapField::HLiveHypotheses => caps.h_live_hypotheses,
            CapField::KLineageSlots => caps.k_lineage_slots,
            CapField::MaxNodes => caps.max_nodes,
            CapField::MaxEdges => caps.max_edges,
            CapField::MaxDerivedChannels => caps.max_derived_channels,
            CapField::FigureCap => caps.figure_cap,
            CapField::NBins => caps.n_bins,
        }
    }

    /// Set this cap's value in `caps`.
    fn write(self, caps: &mut ages_constants::GrowthCaps, value: u32) {
        match self {
            CapField::HLiveHypotheses => caps.h_live_hypotheses = value,
            CapField::KLineageSlots => caps.k_lineage_slots = value,
            CapField::MaxNodes => caps.max_nodes = value,
            CapField::MaxEdges => caps.max_edges = value,
            CapField::MaxDerivedChannels => caps.max_derived_channels = value,
            CapField::FigureCap => caps.figure_cap = value,
            CapField::NBins => caps.n_bins = value,
        }
    }
}

impl EmergenceField {
    /// Read this emergence lever's current value out of `levers` (a total function — every variant is
    /// a plain scalar field read, no indexing, no panic).
    #[must_use]
    pub fn read(self, levers: &ages_constants::EmergenceLevers) -> f64 {
        match self {
            EmergenceField::GenesisPrimordialCharge => levers.genesis_primordial_charge,
            EmergenceField::AbiogenesisRate => levers.abiogenesis_rate,
            EmergenceField::AbiogenesisDrain => levers.abiogenesis_drain,
            EmergenceField::AbiogenesisBandCenter => levers.abiogenesis_band_center,
            EmergenceField::AbiogenesisBandHalfwidth => levers.abiogenesis_band_halfwidth,
            EmergenceField::ComplexityRate => levers.complexity_rate,
            EmergenceField::ComplexityDrain => levers.complexity_drain,
            EmergenceField::OxidantGateLevel => levers.oxidant_gate_level,
            EmergenceField::FocalSplitRate => levers.focal_split_rate,
            EmergenceField::IsolationCriterion => levers.isolation_criterion,
            EmergenceField::MindRateSolitary => levers.mind_rate_solitary,
            EmergenceField::MindRateHive => levers.mind_rate_hive,
            EmergenceField::MindRateDiffuse => levers.mind_rate_diffuse,
            EmergenceField::MindBandCenter => levers.mind_band_center,
            EmergenceField::CivEmergenceRate => levers.civ_emergence_rate,
            EmergenceField::CivSurplusAccumulatorDrain => levers.civ_surplus_accumulator_drain,
            EmergenceField::CivDensitySecondaryThreshold => levers.civ_density_secondary_threshold,
            EmergenceField::PersistenceDamping => levers.persistence_damping,
            EmergenceField::SenescencePersistence => levers.senescence_persistence,
            EmergenceField::SeedRecycleFraction => levers.seed_recycle_fraction,
            EmergenceField::DetritusDecompositionFraction => levers.detritus_decomposition_fraction,
            EmergenceField::LuminositySpread => levers.luminosity_spread,
            EmergenceField::ClimateFeedbackGain => levers.climate_feedback_gain,
            EmergenceField::CivEmergenceMaintenanceFloor => levers.civ_emergence_maintenance_floor,
            EmergenceField::CivEmergenceSurplusScale => levers.civ_emergence_surplus_scale,
        }
    }

    /// Set this emergence lever's value in `levers` (in place, exactly one slot — the pure perturbation
    /// [`TableField::perturbed`] applies). `f64` levers are stored raw (NO rounding/clamping — these are
    /// continuous rates / gate levels, unlike the integer-valued caps); the drain-floor / unit bounds
    /// live in the ledger's `search_bounds` + the [`p1_seed_constraints`] zero-drain guard, NOT here.
    fn write(self, levers: &mut ages_constants::EmergenceLevers, value: f64) {
        match self {
            EmergenceField::GenesisPrimordialCharge => levers.genesis_primordial_charge = value,
            EmergenceField::AbiogenesisRate => levers.abiogenesis_rate = value,
            EmergenceField::AbiogenesisDrain => levers.abiogenesis_drain = value,
            EmergenceField::AbiogenesisBandCenter => levers.abiogenesis_band_center = value,
            EmergenceField::AbiogenesisBandHalfwidth => levers.abiogenesis_band_halfwidth = value,
            EmergenceField::ComplexityRate => levers.complexity_rate = value,
            EmergenceField::ComplexityDrain => levers.complexity_drain = value,
            EmergenceField::OxidantGateLevel => levers.oxidant_gate_level = value,
            EmergenceField::FocalSplitRate => levers.focal_split_rate = value,
            EmergenceField::IsolationCriterion => levers.isolation_criterion = value,
            EmergenceField::MindRateSolitary => levers.mind_rate_solitary = value,
            EmergenceField::MindRateHive => levers.mind_rate_hive = value,
            EmergenceField::MindRateDiffuse => levers.mind_rate_diffuse = value,
            EmergenceField::MindBandCenter => levers.mind_band_center = value,
            EmergenceField::CivEmergenceRate => levers.civ_emergence_rate = value,
            EmergenceField::CivSurplusAccumulatorDrain => {
                levers.civ_surplus_accumulator_drain = value;
            }
            EmergenceField::CivDensitySecondaryThreshold => {
                levers.civ_density_secondary_threshold = value;
            }
            EmergenceField::PersistenceDamping => levers.persistence_damping = value,
            EmergenceField::SenescencePersistence => levers.senescence_persistence = value,
            EmergenceField::SeedRecycleFraction => levers.seed_recycle_fraction = value,
            EmergenceField::DetritusDecompositionFraction => {
                levers.detritus_decomposition_fraction = value;
            }
            EmergenceField::LuminositySpread => levers.luminosity_spread = value,
            EmergenceField::ClimateFeedbackGain => levers.climate_feedback_gain = value,
            EmergenceField::CivEmergenceMaintenanceFloor => {
                levers.civ_emergence_maintenance_floor = value;
            }
            EmergenceField::CivEmergenceSurplusScale => {
                levers.civ_emergence_surplus_scale = value;
            }
        }
    }
}

/// Total, no-panic `f64 -> u32` for integer-valued table fields: round-to-nearest and clamp to
/// `[0, u32::MAX]`. NaN and any value at/below `0` map to `0` (a degenerate floor cap, caught
/// downstream — never a panic); `+∞` and any value at/above `u32::MAX` saturate UP to `u32::MAX`.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn f64_to_u32(value: f64) -> u32 {
    if value.is_nan() || value <= 0.0 {
        return 0;
    }
    let rounded = value.round();
    if rounded >= f64::from(u32::MAX) {
        // Covers `+∞` (`is_finite` is not checked first, so ∞ saturates here) and large finites.
        u32::MAX
    } else {
        // In range `(0, u32::MAX)` and finite after the guards above — the cast is exact-rounded.
        rounded as u32
    }
}

/// How a degree of freedom is actuated — the honest [`Dof`] split (DECISIONS D-026 / D-001).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Actuation {
    /// A GENUINE [`ages_constants::ConstantsTable`] lever the build-time solver can vary without
    /// recompiling. Carries the [`TableField`] selector so P15-SOLVER can call
    /// [`TableField::perturbed`] to produce a candidate table.
    LiveTableField(TableField),
    /// An engine MODULE-SCOPE `const` (the bulk of the §5 "71"): FIXED this milestone, encoded full +
    /// append-only for the P5 hand-off, NOT solver-actuatable (changing it requires recompiling the
    /// engine). The solver MUST skip these when searching the live lattice.
    SourceConst,
    /// A LIVE lever of a crude-stub MODEL (P15-STUBS), NOT a `ConstantsTable` field. It indexes into
    /// the solver's stub-parameter vector (parallel to [`Actuation::LiveTableField`]): the value at
    /// `stub_params[index]` is the current `k_*` lever fed to the stub's deciding-scalar reader via
    /// [`ScalarInput::stub_params`]. Solver-actuatable (so [`Actuation::is_live`] is true) but
    /// distinct from a table field — a stub lever is a parameter of an abstract stand-in model
    /// (D-001), not a genuine constants slot. The solver sweeps it like any other live DoF, but
    /// realizes a candidate by writing `stub_params[index]` rather than by perturbing the table.
    LiveStubParam {
        /// Index into the solver's stub-parameter vector (`0..stub_param_count()`).
        index: usize,
    },
}

impl Actuation {
    /// True iff this DoF is solver-actuatable on the live lattice — either a genuine `ConstantsTable`
    /// lever ([`Actuation::LiveTableField`]) OR a crude-stub model parameter
    /// ([`Actuation::LiveStubParam`], P15-STUBS). Both are swept by the solver; they differ only in
    /// how a candidate value is REALIZED (perturb the table vs. write `stub_params[index]`).
    #[must_use]
    pub fn is_live(self) -> bool {
        matches!(
            self,
            Actuation::LiveTableField(_) | Actuation::LiveStubParam { .. }
        )
    }

    /// The backing [`TableField`] selector if this is a live TABLE lever, else `None`. A
    /// [`Actuation::LiveStubParam`] is live but has NO table field (it actuates a stub-param slot,
    /// not a constants slot) → `None`; use [`Actuation::stub_param_index`] for it.
    #[must_use]
    pub fn table_field(self) -> Option<TableField> {
        match self {
            Actuation::LiveTableField(f) => Some(f),
            Actuation::SourceConst | Actuation::LiveStubParam { .. } => None,
        }
    }

    /// The stub-parameter vector index if this is a [`Actuation::LiveStubParam`] lever, else `None`.
    /// The solver writes its candidate into `stub_params[index]` to realize this DoF.
    #[must_use]
    pub fn stub_param_index(self) -> Option<usize> {
        match self {
            Actuation::LiveStubParam { index } => Some(index),
            Actuation::LiveTableField(_) | Actuation::SourceConst => None,
        }
    }
}

/// A single degree of freedom: one tunable constant the design space can (in principle) vary.
///
/// `provisional_value` is the CURRENT accepted code value (D-006, read from the engine source /
/// `ConstantsTable::provisional()`). `search_bounds` is the defensible interval the solver may sweep
/// (see [`p1_seed_dofs`] for the convention). `actuation` is the honest live/source split.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dof {
    /// Stable string identifier (the §5 const name, prefixed by owner where a name repeats).
    pub id: &'static str,
    /// Owning engine / the shared substrate.
    pub owner: Owner,
    /// The current accepted code value (PROVISIONAL — D-006).
    pub provisional_value: f64,
    /// The defensible `(lo, hi)` interval the solver may sweep (lo `<=` provisional `<=` hi).
    pub search_bounds: (f64, f64),
    /// The honest actuation split: a live `ConstantsTable` lever or a frozen source const.
    pub actuation: Actuation,
}

/// One-/two-sidedness of a centered [`Band`] (the solver's residual sense).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BandSense {
    /// Two-sided: the scalar must land within `[center - half_width, center + half_width]`. Residual
    /// is the signed distance past whichever edge is violated.
    TwoSided,
    /// Lower-bounded: only the LOWER edge `center - half_width` is enforced; any value at or above it
    /// is admissible (e.g. a reachability fraction that must be "at least this attainable").
    AtLeast,
    /// Upper-bounded: only the UPPER edge `center + half_width` is enforced; any value at or below it
    /// is admissible (e.g. a catastrophe rate that must be "at most this frequent").
    AtMost,
}

/// An admissible region for a deciding scalar: a centered band or a one-sided floor.
///
/// MEMBERSHIP is [`Band::is_satisfied`] / [`Band::contains`] (exact-zero residual); the solver's
/// DESCENT OBJECTIVE is [`Band::violation_magnitude`] (the positive distance outside, `0.0` iff
/// satisfied). [`Band::signed_residual`] additionally carries the DIRECTION (positive above the
/// region, negative below) and is for DIAGNOSTICS only — it is NOT a feasibility predicate. NEVER
/// decide feasibility via `signed_residual() <= 0`: an `AtLeast`/`Floor` band violated from BELOW
/// yields a NEGATIVE residual, so `residual <= 0` would silently PASS a genuinely violated
/// constraint. See [`Band::signed_residual`] for the trap in full.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Band {
    /// A center `±` half-width band on the deciding-scalar axis, with a one-/two-sided sense.
    Center {
        /// Band center.
        center: f64,
        /// Half-width (band radius `>= 0`).
        half_width: f64,
        /// One-/two-sided enforcement.
        sense: BandSense,
    },
    /// A lower floor: the scalar must be `>= min` (no upper bound).
    Floor {
        /// The minimum admissible value.
        min: f64,
    },
}

impl Band {
    /// A two-sided centered band (the common case).
    #[must_use]
    pub fn center(center: f64, half_width: f64) -> Self {
        Band::Center {
            center,
            half_width,
            sense: BandSense::TwoSided,
        }
    }

    /// A lower floor band.
    #[must_use]
    pub fn floor(min: f64) -> Self {
        Band::Floor { min }
    }

    /// True iff `scalar` lies inside the admissible region (residual is exactly zero). This is the
    /// canonical MEMBERSHIP test (alias [`Band::is_satisfied`]) — feasibility is decided HERE, never
    /// by the sign of [`Band::signed_residual`].
    #[must_use]
    pub fn contains(&self, scalar: f64) -> bool {
        // Inside ⇔ residual is the +0.0 sentinel. Comparing the bit pattern (sign bit masked) avoids
        // a float `==` (clippy::float_cmp) while testing exact zero (L10 sentinel idiom).
        (self.signed_residual(scalar).to_bits() & !(1u64 << 63)) == 0
    }

    /// MEMBERSHIP predicate (alias of [`Band::contains`]): `true` iff `scalar` is admissible. Use
    /// THIS (or `contains`) to decide feasibility — NOT `signed_residual() <= 0`.
    #[must_use]
    pub fn is_satisfied(&self, scalar: f64) -> bool {
        self.contains(scalar)
    }

    /// The DESCENT OBJECTIVE: `0.0` iff `scalar` is satisfied, else the POSITIVE distance outside the
    /// band (`|signed_residual|`). This is the solver's minimization target — driving it to `0.0`
    /// drives the scalar into the band regardless of which edge was violated. Unlike
    /// [`Band::signed_residual`], it is uniformly-signed, so it composes safely across constraints
    /// (sum / max of magnitudes is a valid global infeasibility measure).
    #[must_use]
    pub fn violation_magnitude(&self, scalar: f64) -> f64 {
        self.signed_residual(scalar).abs()
    }

    /// The signed residual: `0.0` if admissible, else the signed distance outside the admissible
    /// region (positive ABOVE the region, negative BELOW). It carries the DIRECTION of violation and
    /// is for DIAGNOSTICS only.
    ///
    /// This is NOT a feasibility predicate. An `AtLeast` / [`Band::Floor`] band violated from BELOW
    /// returns a NEGATIVE residual, so a solver deciding feasibility via `residual <= 0` would
    /// SILENTLY PASS that genuinely-violated constraint. Decide membership with
    /// [`Band::is_satisfied`] / [`Band::contains`] (exact-zero residual); minimize
    /// [`Band::violation_magnitude`] (the uniformly-positive distance outside).
    #[must_use]
    pub fn signed_residual(&self, scalar: f64) -> f64 {
        match *self {
            Band::Center {
                center,
                half_width,
                sense,
            } => {
                let lo = center - half_width;
                let hi = center + half_width;
                let above = scalar - hi; // > 0 when past the upper edge
                let below = scalar - lo; // < 0 when below the lower edge
                match sense {
                    BandSense::TwoSided => {
                        if scalar > hi {
                            above
                        } else if scalar < lo {
                            below
                        } else {
                            0.0
                        }
                    }
                    BandSense::AtLeast => {
                        if scalar < lo {
                            below
                        } else {
                            0.0
                        }
                    }
                    BandSense::AtMost => {
                        if scalar > hi {
                            above
                        } else {
                            0.0
                        }
                    }
                }
            }
            Band::Floor { min } => {
                if scalar < min {
                    scalar - min
                } else {
                    0.0
                }
            }
        }
    }
}

// =================================================================================================
// M7-LEDGER-CENSUS-AXES — the REAL census-driven axes (AC-P5-01/02/03), superseding the crude
// reduced-grid stubs (IntelligenceRarity / RoadAntichainClusters / PerPathParityStraddle).
// =================================================================================================

/// A minimal, plain-data summary of the T2 outcome-census corpus — the layering-clean projection a
/// [`ScalarSource`] reads to grade the AC-P5-01/02/03 axes WITHOUT inverting the crate DAG.
///
/// # Why a local plain-data mirror, NOT a `Census` (the layering decision)
///
/// The real corpus artifact is `ages_harness_census::Census`, but that crate depends DOWN on
/// `ages-feasibility` (the harness drives the solver/ledger) — so this crate must NOT depend on it
/// (an UP edge would be a DAG cycle, D-026). Nor does `evaluate` read a `Census` directly. Instead
/// the harness, when it runs the real census, PROJECTS its `Census` into this plain `f64`/array
/// summary (a pure read of `class_fraction` / `gate_fraction` / `gate_count` / `corpus_size`) and
/// hands it to the ledger via [`ScalarInput::census`]. This keeps the feasibility crate a pure leaf
/// consumer of the kernel crates plus its OWN data model (no new dep — not even `ages-classifier`).
///
/// # Index ↔ class/extreme/path mapping (the harness fills these by THIS order)
///
/// The summary is keyed by SMALL local index enums that MIRROR the harness/classifier enums
/// 1-for-1 (documented on each enum). The harness maps `OutcomeClass`→[`CensusOutcomeClass`],
/// `CensusGate`→[`CensusExtreme`]/[`CensusPath`] by name when it fills the arrays. This crate never
/// imports `OutcomeClass`/`CensusGate` (that would force an `ages-classifier`/`ages-harness-census`
/// dep the layering forbids) — the mirror is intentional and documented.
///
/// # Totality (NF-7)
///
/// Every accessor is total over its fixed-size array. Note the TWO distinct neutrals (do not
/// conflate): (a) a FED summary whose array slot is `0.0` means that class/extreme/path was
/// genuinely "never observed" in the corpus — a `Floor` rarity constraint correctly REJECTS it (a
/// real census failure); (b) NO summary at all (`census == None` on the input) makes the READER
/// return `f64::NAN` (vacuously satisfied — ungraded), so a non-census solve is unperturbed
/// ([`ScalarSource::evaluate`] / D-081). The whole-summary [`Default`] is the empty corpus (every
/// fraction `0.0`, `corpus_size` 0) — distinct from "no summary" (the `Option` being `None`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CensusSummary {
    /// Number of runs in the corpus the summary was projected from (`Census::corpus_size`). `0` for
    /// the empty/default summary. Carried for self-description + as the rarity-floor denominator the
    /// per-extreme COUNT axis is read against (AC-P5-02 grades the fraction here; the count is the
    /// T4 binomial-bound input, retained for a downstream consumer).
    pub corpus_size: u32,
    /// Per-[`CensusOutcomeClass`] corpus FRACTION (`Census::class_fraction`), indexed by
    /// [`CensusOutcomeClass::index`]. The AC-P5-01 two-sided-band axis. Default all-`0.0`.
    pub class_fraction: [f64; CensusOutcomeClass::COUNT],
    /// Per-[`CensusExtreme`] corpus FRACTION (`Census::gate_fraction` of the mirrored gate), indexed
    /// by [`CensusExtreme::index`]. The AC-P5-02 one-sided rarity-FLOOR axis. Default all-`0.0` (an
    /// unreached extreme reads `0.0`, which a `Floor` correctly fails — D-070).
    pub extreme_fraction: [f64; CensusExtreme::COUNT],
    /// Per-[`CensusPath`] corpus FRACTION (`Census::gate_fraction` of the mirrored parity gate),
    /// indexed by [`CensusPath::index`]. The AC-P5-03 per-path-parity axis — each path on its OWN
    /// coordinate + OWN band so no path is structurally easier (L1719-class). Default all-`0.0`.
    pub path_fraction: [f64; CensusPath::COUNT],
    /// The WINDOWED averaged LIP / tip catastrophe rate over the corpus (the T2 windowed feed,
    /// F-M3-1 / D-030): the per-step-and-per-run AVERAGE of the committed `catastrophe_open()`
    /// indicator across the census (a fraction in `[0, 1]`). This is the windowed averaged rate the
    /// `lip_catastrophe_rate` axis grades against a SUB-UNIT two-sided band (so a degenerate
    /// always-fire `→1` OR never-fire `→0` corpus FAILS — the F-M3-1 un-failable `[0,1]` defect). The
    /// driver/harness fill it when projecting a real `ages_harness_census::Census`; until then it is
    /// `0.0` (the empty-corpus default — but a single-state, NON-census eval reads the `f64::NAN`
    /// ungraded sentinel instead, via [`ScalarSource::CensusCatastropheRate`], so an absent corpus is
    /// vacuously satisfied while a FED degenerate corpus genuinely violates — same `0.0`-vs-`None`
    /// split as the other census fields). Append-only field (Default `0.0`); every existing reader is
    /// unaffected.
    pub catastrophe_rate: f64,
}

impl CensusSummary {
    /// The AC-P5-01 deciding scalar for `class`: its corpus fraction (`0.0` for an unfed class). Pure
    /// total array read (NF-7).
    #[must_use]
    pub fn class_fraction(&self, class: CensusOutcomeClass) -> f64 {
        self.class_fraction[class.index()]
    }

    /// The AC-P5-02 deciding scalar for `extreme`: its corpus rarity fraction (`0.0` for an unfed /
    /// never-reached extreme — a `Floor` band correctly REJECTS it). Pure total array read (NF-7).
    #[must_use]
    pub fn extreme_fraction(&self, extreme: CensusExtreme) -> f64 {
        self.extreme_fraction[extreme.index()]
    }

    /// The AC-P5-03 deciding scalar for `path`: its corpus parity fraction (`0.0` for an unfed /
    /// starved path — its OWN band fails independently). Pure total array read (NF-7).
    #[must_use]
    pub fn path_fraction(&self, path: CensusPath) -> f64 {
        self.path_fraction[path.index()]
    }

    /// The F-M3-1 windowed averaged LIP-catastrophe rate over the corpus (the deciding scalar for
    /// `lip_catastrophe_rate`): the corpus average of the committed `catastrophe_open()` indicator, a
    /// fraction in `[0, 1]`. `0.0` for an unfed / never-catastrophic corpus — which a SUB-UNIT
    /// two-sided band correctly REJECTS as the degenerate never-fire extreme. Pure field read (NF-7).
    #[must_use]
    pub fn catastrophe_rate(&self) -> f64 {
        self.catastrophe_rate
    }
}

/// The four FROZEN outcome classes (AC-P5-01) — a local mirror of `ages_classifier::OutcomeClass`
/// (Dead / Frozen / Boiled / Microbial), kept here so the feasibility crate need not depend on the
/// classifier (the layering decision on [`CensusSummary`]). Declaration order IS the array index.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CensusOutcomeClass {
    /// Lifeless temperate/indeterminate world (mirrors `OutcomeClass::Dead`). Target ~0.30 (D-070,
    /// honest post-thermostat).
    Dead,
    /// Lifeless snowball world (mirrors `OutcomeClass::Frozen`). Target ~0.28 (D-070, honest
    /// post-thermostat).
    Frozen,
    /// Lifeless runaway-greenhouse world (mirrors `OutcomeClass::Boiled`). Target ~0.25 (D-070, honest
    /// post-thermostat).
    Boiled,
    /// Life-bearing, no-mind world (mirrors `OutcomeClass::Microbial`). Target ~0.18 (D-070).
    Microbial,
}

impl CensusOutcomeClass {
    /// The FROZEN class list in declaration (index) order.
    pub const ALL: [CensusOutcomeClass; 4] = [
        CensusOutcomeClass::Dead,
        CensusOutcomeClass::Frozen,
        CensusOutcomeClass::Boiled,
        CensusOutcomeClass::Microbial,
    ];
    /// Number of outcome classes.
    pub const COUNT: usize = Self::ALL.len();
    /// This class's stable array index (total linear scan — no panic, NF-7).
    #[must_use]
    pub fn index(self) -> usize {
        let mut i = 0;
        while i < Self::ALL.len() {
            if Self::ALL[i] == self {
                return i;
            }
            i += 1;
        }
        0
    }
}

/// The AC-P5-02 named extremes (D-070 items 1-6: intelligence + the climate/tectonic rarity floors)
/// — a local mirror of the matching `ages_harness_census::CensusGate` variants. Declaration order IS
/// the array index. Mind-type / metabolic / foundation parity gates are NOT here — they are the
/// AC-P5-03 [`CensusPath`] coordinates (own band per path), kept separate so the per-path-parity
/// structure is explicit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CensusExtreme {
    /// Intelligence / civilizational signal (mirrors `CensusGate::Intelligence`). Floor ≥1/512
    /// (D-070 item 1 — now REACHABLE post-M7E-PERSISTENCE, D-082/D-070).
    Intelligence,
    /// Runaway greenhouse (Boiled tip; mirrors `CensusGate::Runaway`). Floor ≥1/64 (D-070 item 2).
    Runaway,
    /// Snowball (Frozen tip; mirrors `CensusGate::Snowball`). Floor ≥1/64 (D-070 item 3).
    Snowball,
    /// Mobile tectonic mode (mirrors `CensusGate::TectonicMobile`). Floor ≥1/64 (D-070 item 4).
    TectonicMobile,
    /// Stagnant tectonic mode (mirrors `CensusGate::TectonicStagnant`). Floor ≥1/64 (D-070 item 5;
    /// the genesis baseline, crossed at tick 0 — recorded so the three-mode floor set is symmetric).
    TectonicStagnant,
    /// Episodic tectonic mode (mirrors `CensusGate::TectonicEpisodic`). Floor ≥1/256 (D-070 item 6).
    TectonicEpisodic,
}

impl CensusExtreme {
    /// The FROZEN extreme list in declaration (index) order.
    pub const ALL: [CensusExtreme; 6] = [
        CensusExtreme::Intelligence,
        CensusExtreme::Runaway,
        CensusExtreme::Snowball,
        CensusExtreme::TectonicMobile,
        CensusExtreme::TectonicStagnant,
        CensusExtreme::TectonicEpisodic,
    ];
    /// Number of named extremes.
    pub const COUNT: usize = Self::ALL.len();
    /// This extreme's stable array index (total linear scan — no panic, NF-7).
    #[must_use]
    pub fn index(self) -> usize {
        let mut i = 0;
        while i < Self::ALL.len() {
            if Self::ALL[i] == self {
                return i;
            }
            i += 1;
        }
        0
    }
}

/// The AC-P5-03 per-path-parity coordinates (D-070 items 7-9 mind-type, 13+ chemistry-proxy
/// metabolic tempo, and the foundation tooth) — a local mirror of the matching parity
/// `ages_harness_census::CensusGate` variants. Each path is an INDEPENDENT coordinate with its OWN
/// band so the ensemble cannot pass by funnelling onto one easy route (AC-P5-03). Declaration order
/// IS the array index.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CensusPath {
    /// Solitary mind path (mirrors `CensusGate::MindSolitary`; D-070 item 7). Own floor ≥1/512.
    MindSolitary,
    /// Hive mind path (mirrors `CensusGate::MindHive`; D-070 item 8). Own floor ≥1/512.
    MindHive,
    /// Diffuse mind path (mirrors `CensusGate::MindDiffuse`; D-070 item 9 — the SOLE mind gate the
    /// emergence levers actually move, L101). Own floor ≥1/512.
    MindDiffuse,
    /// Slow metabolic-tempo chemistry-proxy corner (mirrors `CensusGate::MetabolicSlow`; D-070 13+).
    /// Own floor ≥1/256.
    MetabolicSlow,
    /// Moderate metabolic-tempo chemistry-proxy corner (mirrors `CensusGate::MetabolicModerate`).
    /// Own floor ≥1/256.
    MetabolicModerate,
    /// Fast metabolic-tempo chemistry-proxy corner (mirrors `CensusGate::MetabolicFast`). Own floor
    /// ≥1/256.
    MetabolicFast,
    /// The foundation/antichain capability tooth (mirrors `CensusGate::FoundationCapability`; D-070
    /// items 10-12). The antichain k-cluster GRADING proper is a harness/oracle concern; this
    /// coordinate marks that SOME foundation capability was realized so the parity set has a
    /// foundation floor. Own floor ≥1/256.
    FoundationCapability,
}

impl CensusPath {
    /// The FROZEN path list in declaration (index) order.
    pub const ALL: [CensusPath; 7] = [
        CensusPath::MindSolitary,
        CensusPath::MindHive,
        CensusPath::MindDiffuse,
        CensusPath::MetabolicSlow,
        CensusPath::MetabolicModerate,
        CensusPath::MetabolicFast,
        CensusPath::FoundationCapability,
    ];
    /// Number of parity paths.
    pub const COUNT: usize = Self::ALL.len();
    /// This path's stable array index (total linear scan — no panic, NF-7).
    #[must_use]
    pub fn index(self) -> usize {
        let mut i = 0;
        while i < Self::ALL.len() {
            if Self::ALL[i] == self {
                return i;
            }
            i += 1;
        }
        0
    }
}

/// The committed input a [`ScalarSource`] reads to produce its deciding scalar.
///
/// The deciding scalars fall into two shapes: most are pure functions of ONE committed reduced-grid
/// [`ages_world::WorldState`] aggregate; a few (e.g. the endogenous boom-bust amplitude) need a
/// step-window TRACE the driver accumulates. To keep readers total and the contract stable for
/// P15-DRIVER / P15-SOLVER, `ScalarInput` carries the committed state plus the optional window
/// traces; a windowed reader returns its documented default when the driver has not (yet) supplied a
/// trace, so every reader is a total function (NF-7).
pub struct ScalarInput<'a> {
    /// The committed reduced-grid world aggregate (the always-present input).
    pub state: &'a WorldState,
    /// Optional per-step trace of the standing-Population total (driver-populated). Used by the
    /// endogenous boom-bust amplitude reader; empty until the driver supplies it.
    pub population_trace: &'a [f64],
    /// Optional per-step trace of the committed `activity` scalar. POPULATED BY P15-DRIVER (a
    /// driver-reserved window); empty until then. Consumed only by [`ScalarSource::QuiescentSpan`].
    /// NOTE for STUBS/DRIVER: [`ScalarSource::Activity`] reads the single committed `activity` scalar
    /// off [`WorldState`], NOT this trace — the trace is the windowed channel, the scalar is the
    /// point-in-time committed value.
    pub activity_trace: &'a [f64],
    /// The solver's current stub-parameter vector (the `k_*` levers of the crude P15-STUBS models,
    /// indexed by [`Actuation::LiveStubParam`]). Empty by default ([`ScalarInput::from_state`]); the
    /// solver fills it when sweeping a stub lever. A stub reader reads its lever via
    /// `stub_params.get(index)` and falls back to its documented default when the slot is absent, so
    /// every reader stays total (NF-7). Existing (non-stub) readers ignore this field — additive.
    pub stub_params: &'a [f64],
    /// The driver-supplied per-invariant conservation CLOSURE residual across the reduced-grid run
    /// (DECISIONS D-029): for each conserved invariant, `signed_total(final) − signed_total(initial)`
    /// (the SIGNED net sum, NOT Σ|arms| — conservation preserves the signed total; Σ|arms| is
    /// throughput, L15). The 9 `*ArmSum` arm-balance readers look THIS up by [`Invariant`] (via
    /// [`ScalarSource::invariant`]) and return `|residual|` — the closure axis their constraints grade.
    ///
    /// POPULATED BY P15-DRIVER ([`crate::driver::ReducedOutcome::conservation_residual`]); the SOLVER
    /// always supplies it. Empty by default ([`ScalarInput::from_state`]), in which case an arm-balance
    /// reader returns its documented default `0.0` (closure-clean — an absent residual means "not
    /// driver-supplied", e.g. a bare membership probe over a static state, which is treated as having
    /// closed). Every reader stays total (NF-7). Non-arm-balance readers ignore this field — additive.
    pub conservation_residual: &'a [(Invariant, f64)],
    /// The OPTIONAL T2 outcome-census summary (M7-LEDGER-CENSUS-AXES) the AC-P5-01/02/03
    /// census-driven readers grade against. `None` for a non-census eval (the existing closure /
    /// reachability / stub constraints ignore this field — they read only `state` and the traces), in
    /// which case the census readers return their `f64::NAN` ungraded sentinel (NF-7 — NaN reads as
    /// vacuously SATISFIED so a non-census solve is byte-unperturbed; a `0.0` here would instead make
    /// every census `Floor` a spurious unmet constraint, see the NaN rationale below). The harness fills
    /// this by projecting a real `ages_harness_census::Census` into a [`CensusSummary`] (the layering
    /// decision — feasibility never depends UP on the harness). Append-only optional field: every
    /// existing reader is unaffected; `None` is the default ([`ScalarInput::from_state`]).
    ///
    /// DEFERRED (D-081): solve-path census feed. The SOLVE path runs every candidate from a FIXED
    /// `initial` and does NOT re-run the census per candidate, so the solver currently supplies
    /// `None` here ⇒ the census readers are CONSTANT across a solve sweep (the active-lever probe
    /// drops them, L100/D-081). These constraints DEFINE + grade the census axes against a SUPPLIED
    /// summary; wiring the per-candidate census run that FILLS this field is M7E-INTEGRATION's job.
    pub census: Option<&'a CensusSummary>,
}

impl<'a> ScalarInput<'a> {
    /// Build an input from just a committed [`WorldState`] (no window traces, no census summary). The
    /// common case for the membership readers; windowed readers return their default with empty
    /// traces, and the census readers return their `f64::NAN` ungraded sentinel with no summary.
    #[must_use]
    pub fn from_state(state: &'a WorldState) -> Self {
        Self {
            state,
            population_trace: &[],
            activity_trace: &[],
            stub_params: &[],
            conservation_residual: &[],
            census: None,
        }
    }

    /// Build an input from a committed [`WorldState`] plus a census summary (M7-LEDGER-CENSUS-AXES) —
    /// attaches a corpus summary so the census-axis [`ScalarSource`] readers (AC-P5-01/02/03) can be
    /// graded. No window traces (a census-axis eval reads the corpus summary, not a per-run trace).
    ///
    /// CLEANUP-DEAD-PUB (D-127): demoted from `pub` to a `#[cfg(test)]` test-only helper — it has NO
    /// production caller (the AC-P5 census axes are dormant since AC-CIV superseded them, M76), so it was
    /// dead PUB API; but a dozen same-file tests legitimately exercise the live census-axis readers
    /// THROUGH it, so it is kept as a private test constructor (coverage preserved, production surface
    /// removed) rather than deleted + inlined a dozen times.
    #[cfg(test)]
    fn from_state_with_census(state: &'a WorldState, census: &'a CensusSummary) -> Self {
        Self {
            census: Some(census),
            ..Self::from_state(state)
        }
    }
}

/// A named, read-only projection from a committed [`ScalarInput`] down to one deciding scalar.
///
/// Modeled as an `enum` of named readers (NOT a boxed `Fn`) so the ledger stays `Clone`/`Debug`,
/// trivially deterministic (no captured environment), and inspectable by [`Ledger::dump`]. Each
/// reader is a PURE total function of committed state (no RNG, no clock, no nondeterministic
/// iteration — NF-1); out-of-range reads return a documented default (no panic — NF-7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ScalarSource {
    /// Fraction of cells whose committed `climate_mode == Runaway` (AC-P1-03 hot tip reachability).
    RunawayFraction,
    /// Fraction of cells whose committed `climate_mode == Snowball` (AC-P1-03 cold tip reachability).
    SnowballFraction,
    /// Occupancy indicator (`1.0`/`0.0`) of the committed `tectonic_mode` being [`TectonicMode::Stagnant`].
    TectonicStagnant,
    /// Occupancy indicator of the committed `tectonic_mode` being [`TectonicMode::Episodic`].
    TectonicEpisodic,
    /// Occupancy indicator of the committed `tectonic_mode` being [`TectonicMode::Mobile`].
    TectonicMobile,
    /// The single committed dynamical-`activity` scalar (NOT a grid reduction — `WorldState` carries
    /// ONE committed `activity` value, D-016, not a per-cell array). Named `Activity` (not
    /// `MeanActivity`) to stay honest: there is no mean over a grid here. A later per-cell `activity`
    /// SoA field (if added) would make this a reduction without changing the variant name.
    Activity,
    /// Catastrophe-open rate: `1.0` if the DERIVED `catastrophe_open()` accessor is true (D-092 — the
    /// current climate/tectonic mode or impact TTL), else `0.0` (the LIP / tip catastrophe axis; over a
    /// window the driver averages these).
    CatastropheRate,
    /// Σ over the committed Energy arm magnitudes — the Energy closure axis (`Σ|arms|`).
    EnergyArmSum,
    /// Σ over the committed `AngularMomentum` arm magnitudes — the `AngularMomentum` closure axis.
    AngularMomentumArmSum,
    /// Σ over the committed primary-Volatile (`SpeciesId(0)`) arm magnitudes — the Volatile closure axis.
    VolatileArmSum,
    /// Σ over the committed Carbon arm magnitudes — the Carbon closure axis.
    CarbonArmSum,
    /// Σ over the committed Nitrogen arm magnitudes — the Nitrogen closure axis.
    NitrogenArmSum,
    /// Σ over the committed deep-Volatile (`SpeciesId(1)`) arm magnitudes — the deep-Volatile axis.
    DeepVolatileArmSum,
    /// Σ over the committed signed Redox arm magnitudes (`Σ|arms|`, L15) — the Redox closure axis.
    RedoxArmSum,
    /// Σ over the committed Phosphorus (nutrient) arm magnitudes — the Phosphorus closure axis
    /// (`Σ|arms|`, same axis as the other arm-balances). Reads [`WorldState::nutrient`]
    /// ([`Invariant::Phosphorus`]). §5.5: Phosphorus is available↔buried, NEVER terminal — the closure
    /// axis grades the available+buried reservoir balance.
    PhosphorusArmSum,
    /// Σ over the committed Population reservoir magnitudes across ALL `(cell, slot)` — the conserved-
    /// Population CLOSURE axis (`Σ|arms|`, the "one mortality field" sole-death-owner balance, §5.6).
    /// Reads [`WorldState::lineage_population`] ([`Invariant::Population`]). DISTINCT from
    /// [`ScalarSource::MinLineagePopulation`] (a positivity/terminal FLOOR) and
    /// [`ScalarSource::BoomBustAmplitude`] (oscillation amplitude).
    PopulationArmSum,
    /// The MINIMUM committed lineage-population reservoir value across all (cell, slot) — the
    /// depletion-terminal landing axis (a reservoir must not sit below its depletion floor and still
    /// carry quantity; `0.0` is the clean terminal landing).
    MinLineagePopulation,
    /// The endogenous boom-bust amplitude of the standing-Population trace: `max - min` over the
    /// driver-supplied `population_trace` (AC-P1-04 non-monotonicity). Returns `0.0` (no oscillation
    /// observed) when the trace is empty / shorter than two samples.
    BoomBustAmplitude,
    /// F-M3-2 / D-030: the boom-bust amplitude graded against the MINIMUM-DEPTH floor
    /// ([`BOOM_BUST_MIN_DEPTH`]) by the `boom_bust_amplitude` axis. Identical to
    /// [`ScalarSource::BoomBustAmplitude`] when a WINDOW is observed (`>= 2` samples) — `max - min`
    /// over `population_trace`, so a TOO-SHALLOW or FLAT oscillation FAILS the floor — BUT returns the
    /// `f64::NAN` ungraded sentinel when NO window is supplied (`< 2` samples: a genesis / single-state
    /// eval has no demographic trajectory to grade). That keeps a non-trace eval VACUOUSLY satisfied
    /// (the AC-P15-01 single-state path / the genesis-satisfaction sweep are unperturbed — same D-081
    /// "ungraded ≠ failing" split the census readers use), while a FED trace is genuinely graded
    /// against the depth floor. The plain [`ScalarSource::BoomBustAmplitude`] (0.0-on-empty) is
    /// RETAINED for the AC-P1-04 reachability reader; only the `boom_bust_amplitude` DEPTH axis moves
    /// to this floor-graded reader.
    BoomBustAmplitudeFloor,
    /// Quiescent-span reachability: `1.0` if the MINIMUM committed `activity` over the
    /// `activity_trace` window sits within the small quiescent band (`<= QUIESCENT_ACTIVITY_MAX`,
    /// provisional `0.1`) — a quiescent (catastrophe-free, near-linear) span was reachable — else
    /// `0.0`. Reads the trace's MIN (not a `<= 0` sample) because committed `activity` is
    /// monotonically non-decreasing and sampled post-step, so `0` is never in the trace (MINOR-1 /
    /// D-028). With an empty trace, falls back to `1.0 - CatastropheRate` on the committed state.
    QuiescentSpan,
    // --- Crude P2/P3 + abstract late-gate STUB readers (P15-STUBS) -------------------------------
    // Each dispatches to a pure stub-MODEL free function in `crate::stubs` (the sigmoid / cluster-count
    // MATH lives there; the data-model enum stays here where `ScalarSource` lives). Each is an ABSTRACT
    // parametric scalar stand-in — NOT a real engine (D-001). They read a reduced-grid aggregate from
    // the committed state × their own `k_*` lever (`input.stub_params[index]`).
    /// STUB (crude P2 mind-type reachability, AC-P2 family): `P(mind) = sigmoid(k_mind ·
    /// activity_integral)`. Dispatches to [`crate::stubs::mind_reachability`]. NOT a real
    /// civilization engine (D-001).
    MindReachability,
    /// STUB (crude P2 science-discovery gate, AC-P2 family): `P(discovery) = sigmoid(k_sci ·
    /// biosphere_complexity)`. Dispatches to [`crate::stubs::science_discovery`]. NOT a real
    /// observation/knowledge engine (D-001).
    ScienceDiscovery,
    /// STUB (abstract intelligence-rarity floor, crude AC-P5-02): a rarity scalar `k_intel ·
    /// biosphere_complexity` that must clear a "≥ once per N" floor. Dispatches to
    /// [`crate::stubs::intelligence_rarity`]. NOT a real rarity census (D-001).
    IntelligenceRarity,
    /// STUB (abstract road-incomparability antichain cluster-count, crude AC-P3-04 / AC-P5-03): an
    /// abstract cluster-count scalar growing with `k_road · activity_integral`. Dispatches to
    /// [`crate::stubs::road_antichain_clusters`]. NOT a real foundation-antichain engine (D-001).
    RoadAntichainClusters,
    /// STUB (abstract per-path-parity straddle, crude AC-P5-04): a signed scalar
    /// `k_straddle · (activity_integral − biosphere_complexity)` that must STRADDLE a gate (a
    /// two-sided band centered on the gate). Dispatches to [`crate::stubs::per_path_parity_straddle`].
    /// NOT a real per-path parity engine (D-001).
    PerPathParityStraddle,
    // --- M7E-LEVERS leaky-accumulator DRAIN readers (the D-077/D-079 zero-drain guard) ------------
    // Each reads the committed `WorldState` MIRROR of a leaky-accumulator drain lever (`from_header`
    // writes these, L95). A drain of 0 makes a leaky accumulator's closed-form ceiling r̄/λ
    // UNBOUNDED (D-077/D-079), so a `Band::floor(DRAIN_FLOOR)` constraint over THIS scalar REJECTS a
    // zero-drain region (→ `Verdict::EmptyRegion` if a band ever demanded it) — the lattice-native
    // form of the runtime zero-drain guard. Pure committed-field reads (NF-1/NF-7).
    /// The committed `WorldState::abiogenesis_drain` mirror (R1 leaky-accumulator drain `λ`).
    AbiogenesisDrainLever,
    /// The committed `WorldState::complexity_drain` mirror (R2 sustained-surplus accumulator drain).
    ComplexityDrainLever,
    /// The committed `WorldState::civ_surplus_accumulator_drain` mirror (R5 territory-surplus drain).
    CivSurplusDrainLever,
    // --- M7-LEDGER-CENSUS-AXES: the REAL T2-census-driven readers (AC-P5-01/02/03) ----------------
    // Each reads a SUPPLIED [`CensusSummary`] off [`ScalarInput::census`] — the layering-clean
    // plain-data projection of the real-chain `ages_harness_census::Census` (NOT a reduced-grid
    // aggregate off a single committed state — that is what the crude stubs above do, which these
    // SUPERSEDE). With NO census summary (`census == None`, e.g. a non-census solve), each returns
    // the `f64::NAN` ungraded sentinel (NF-7 — vacuously satisfied) so the existing closure/stub probes
    // are unaffected (a `0.0` neutral would instead spuriously FAIL every census `Floor`).
    // DEFERRED (D-081): the SOLVE-PATH feed that fills the summary per candidate — see
    // [`ScalarInput::census`]. These readers DEFINE + grade the axes against a supplied summary.
    /// REAL (AC-P5-01, supersedes no single stub): the corpus FRACTION of runs whose final outcome
    /// class is the [`CensusOutcomeClass`] carried in the variant — the two-sided target-band axis
    /// (D-070 per-class centers). Reads [`CensusSummary::class_fraction`]; the `f64::NAN` "ungraded"
    /// sentinel (vacuously satisfied) when `census` is `None`. The CALIBRATED band centers/widths are
    /// M7-CONSTANTS-FREEZE's (PROVISIONAL here, D-006).
    CensusClassFraction(CensusOutcomeClass),
    /// REAL (AC-P5-02, supersedes the crude `IntelligenceRarity` stub): the corpus rarity FRACTION of
    /// runs that reached the named [`CensusExtreme`] — the one-sided rarity-FLOOR axis (D-070 per-
    /// extreme floors, incl. the now-reachable Intelligence floor, D-070/D-082). Reads
    /// [`CensusSummary::extreme_fraction`]; the `f64::NAN` "ungraded" sentinel when `census` is `None`
    /// (an absent corpus is not graded — a FED corpus that reached the extreme 0% of the time
    /// genuinely FAILS the `Floor`). The CALIBRATED floor-N is M7-CONSTANTS-FREEZE's (PROVISIONAL, D-006).
    CensusExtremeFloor(CensusExtreme),
    /// REAL (AC-P5-03, supersedes the crude `RoadAntichainClusters` / `PerPathParityStraddle` stubs):
    /// the corpus parity FRACTION of runs that realized the [`CensusPath`] — each path on its OWN
    /// coordinate + OWN band so no path is structurally easier (the L1719-class per-path-parity
    /// property). Reads [`CensusSummary::path_fraction`]; the `f64::NAN` "ungraded" sentinel when
    /// `census` is `None`. The CALIBRATED per-path floors are M7-CONSTANTS-FREEZE's (PROVISIONAL, D-006).
    CensusPathParity(CensusPath),
    /// REAL (F-M3-1 / D-030, the `lip_catastrophe_rate` axis): the WINDOWED averaged LIP / tip
    /// catastrophe rate over the corpus — [`CensusSummary::catastrophe_rate`], a fraction in
    /// `[0, 1]`. SUPERSEDES the single-state [`ScalarSource::CatastropheRate`] indicator (which on one
    /// committed state is binary `0.0`/`1.0`, BOTH inside the old un-failable `[0,1]` band — the
    /// F-M3-1 defect) as the deciding scalar for `lip_catastrophe_rate`: graded against a SUB-UNIT
    /// two-sided band, so a degenerate always-fire (`→1`) OR never-fire (`→0`) corpus genuinely FAILS.
    /// Reads the `f64::NAN` "ungraded" sentinel when `census` is `None` (the same D-081 split as the
    /// other census readers — a non-census `solve`/single-state eval is VACUOUSLY satisfied, so this
    /// tightening does NOT perturb the AC-P15-01 single-state path; a FED corpus is genuinely graded).
    /// The single-state [`ScalarSource::CatastropheRate`] is RETAINED (the `quiescent_span` fallback
    /// still reads it) — only the `lip_catastrophe_rate` axis moves to this windowed feed. The
    /// CALIBRATED band edges are M7-CONSTANTS-FREEZE's (PROVISIONAL here, D-006).
    CensusCatastropheRate,
}

impl ScalarSource {
    /// Evaluate this reader against a committed [`ScalarInput`]. Pure + total (NF-1 / NF-7).
    #[must_use]
    pub fn evaluate(self, input: &ScalarInput) -> f64 {
        let st = input.state;
        match self {
            ScalarSource::RunawayFraction => mode_fraction(st, ClimateMode::Runaway),
            ScalarSource::SnowballFraction => mode_fraction(st, ClimateMode::Snowball),
            ScalarSource::TectonicStagnant => indicator(st.tectonic_mode == TectonicMode::Stagnant),
            ScalarSource::TectonicEpisodic => indicator(st.tectonic_mode == TectonicMode::Episodic),
            ScalarSource::TectonicMobile => indicator(st.tectonic_mode == TectonicMode::Mobile),
            ScalarSource::Activity => st.activity,
            ScalarSource::CatastropheRate => indicator(st.catastrophe_open()),
            // The 9 arm-balance readers grade conservation CLOSURE (D-029): they return the absolute
            // per-invariant closure residual the driver supplies (`|signed_total(final) − initial|`),
            // NOT the Σ|arms| inventory magnitude. The closure residual is ≈ 0 for any COMPLETED run
            // (NF-2). The absolute Σ|arms| magnitude is still available via `abs_sum` (used by the
            // membership tests / a P5 magnitude-calibration consumer) — but the CONSTRAINT grades closure.
            ScalarSource::EnergyArmSum
            | ScalarSource::AngularMomentumArmSum
            | ScalarSource::VolatileArmSum
            | ScalarSource::CarbonArmSum
            | ScalarSource::NitrogenArmSum
            | ScalarSource::DeepVolatileArmSum
            | ScalarSource::RedoxArmSum
            | ScalarSource::PhosphorusArmSum
            | ScalarSource::PopulationArmSum => closure_residual_magnitude(self, input),
            ScalarSource::MinLineagePopulation => min_lineage_population(st),
            ScalarSource::BoomBustAmplitude => trace_amplitude(input.population_trace),
            // F-M3-2 depth-floor reader: graded `max - min` over an OBSERVED window (>= 2 samples), or
            // the NAN ungraded sentinel with NO window (genesis / single-state — vacuously satisfied,
            // D-081). A flat/too-shallow OBSERVED trace yields a small amplitude that FAILS the floor.
            ScalarSource::BoomBustAmplitudeFloor => {
                if input.population_trace.len() < 2 {
                    f64::NAN
                } else {
                    trace_amplitude(input.population_trace)
                }
            }
            ScalarSource::QuiescentSpan => quiescent_span(input),
            // Crude P15-STUBS readers — the sigmoid / cluster-count MATH lives in `crate::stubs`.
            ScalarSource::MindReachability => crate::stubs::mind_reachability(input),
            ScalarSource::ScienceDiscovery => crate::stubs::science_discovery(input),
            ScalarSource::IntelligenceRarity => crate::stubs::intelligence_rarity(input),
            ScalarSource::RoadAntichainClusters => crate::stubs::road_antichain_clusters(input),
            ScalarSource::PerPathParityStraddle => crate::stubs::per_path_parity_straddle(input),
            // M7E-LEVERS zero-drain guard: read the committed drain-lever mirror directly off the
            // committed state (a pure field read, the value the engine's leaky accumulator divides by).
            ScalarSource::AbiogenesisDrainLever => st.abiogenesis_drain,
            ScalarSource::ComplexityDrainLever => st.complexity_drain,
            ScalarSource::CivSurplusDrainLever => st.civ_surplus_accumulator_drain,
            // M7-LEDGER-CENSUS-AXES (AC-P5-01/02/03): read the SUPPLIED census summary. With a
            // summary, the reader returns the REAL corpus fraction (graded against its band). With NO
            // summary (`census == None`) — a non-census eval, or the D-081-deferred solve path that
            // supplies no census — the reader returns the documented `f64::NAN` "UNGRADED" sentinel.
            //
            // Why NAN, not 0.0 (the "non-census solve unaffected" requirement): every `Band` treats
            // NAN as SATISFIED (both `scalar > hi` and `scalar < lo` are false for NAN ⇒ `Center`
            // residual 0.0; `NAN < min` is false ⇒ `Floor` residual 0.0 — see [`Band::signed_residual`]),
            // so an UNFED census constraint is VACUOUSLY satisfied and does NOT perturb a non-census
            // `solve` (which would otherwise read a constant-0.0 census Floor as a permanent
            // `EmptyRegion`). This is the honest "ungraded ≠ failing" sentinel: an absent corpus is NOT
            // graded (vacuously passes), whereas a FED corpus OUTSIDE its band genuinely VIOLATES. A
            // `0.0` neutral would conflate "no corpus" with "a corpus that reached this 0% of the time"
            // — the latter MUST fail a rarity floor, the former must not block the solve. The
            // `Attain::observe` bounds-fold skips a non-finite scalar, so the NAN never pollutes the
            // attainable interval either. Pure + total (NF-7).
            ScalarSource::CensusClassFraction(class) => {
                input.census.map_or(f64::NAN, |c| c.class_fraction(class))
            }
            ScalarSource::CensusExtremeFloor(extreme) => input
                .census
                .map_or(f64::NAN, |c| c.extreme_fraction(extreme)),
            ScalarSource::CensusPathParity(path) => {
                input.census.map_or(f64::NAN, |c| c.path_fraction(path))
            }
            // F-M3-1 windowed LIP-catastrophe rate: the corpus average of catastrophe_open (a
            // fraction in [0,1]), or the NAN ungraded sentinel with no corpus (D-081 — a single-state
            // / non-census eval is vacuously satisfied; a FED degenerate corpus genuinely violates).
            ScalarSource::CensusCatastropheRate => input
                .census
                .map_or(f64::NAN, CensusSummary::catastrophe_rate),
        }
    }

    /// The ABSOLUTE Σ|arms| inventory MAGNITUDE this arm-balance reader's invariant carries on the
    /// committed state (`Σ|Stock::value()|` over its arms), or `None` for a non-arm-balance reader.
    ///
    /// This is the OLD arm-balance scalar (throughput/inventory, L15). Per DECISIONS D-029 the
    /// arm-balance CONSTRAINTS no longer grade this magnitude (its calibrated bands are a P5
    /// outcome-census concern, deferred); they grade conservation CLOSURE instead (see
    /// [`ScalarSource::evaluate`]). This accessor is RETAINED so a P5 magnitude-calibration consumer
    /// (or a test) can still read the inventory directly. Pure + total (NF-7).
    #[must_use]
    pub fn arm_magnitude(self, input: &ScalarInput) -> Option<f64> {
        let st = input.state;
        match self {
            ScalarSource::EnergyArmSum => Some(abs_sum(st.energy_arms())),
            ScalarSource::AngularMomentumArmSum => Some(abs_sum(st.angular_momentum_arms())),
            ScalarSource::VolatileArmSum => Some(abs_sum(st.volatile_arms())),
            ScalarSource::CarbonArmSum => Some(abs_sum(st.carbon_arms())),
            ScalarSource::NitrogenArmSum => Some(abs_sum(st.nitrogen_arms())),
            ScalarSource::DeepVolatileArmSum => Some(abs_sum(st.deep_volatile_arms())),
            ScalarSource::RedoxArmSum => Some(abs_sum(st.redox_arms())),
            ScalarSource::PhosphorusArmSum => Some(abs_sum(st.nutrient())),
            ScalarSource::PopulationArmSum => Some(population_arm_sum(st)),
            _ => None,
        }
    }

    /// The conserved [`Invariant`] this reader's closure axis tracks, if it is an arm-balance reader.
    /// Used by [`Ledger::dump`] / consumers to label the axis; `None` for the non-conservation readers.
    #[must_use]
    pub fn invariant(self) -> Option<Invariant> {
        match self {
            ScalarSource::EnergyArmSum => Some(Invariant::Energy),
            ScalarSource::AngularMomentumArmSum => Some(Invariant::AngularMomentum),
            ScalarSource::VolatileArmSum => Some(Invariant::Volatile(SpeciesId(0))),
            ScalarSource::CarbonArmSum => Some(Invariant::Carbon),
            ScalarSource::NitrogenArmSum => Some(Invariant::Nitrogen),
            ScalarSource::DeepVolatileArmSum => Some(Invariant::Volatile(SpeciesId(1))),
            ScalarSource::RedoxArmSum => Some(Invariant::Redox),
            ScalarSource::PhosphorusArmSum => Some(Invariant::Phosphorus),
            ScalarSource::PopulationArmSum => Some(Invariant::Population),
            _ => None,
        }
    }
}

/// Fraction of cells whose committed `climate_mode` equals `mode` (a runaway/snowball reachability
/// scalar in `[0, 1]`). `0.0` for an empty grid (total — NF-7).
fn mode_fraction(state: &WorldState, mode: ClimateMode) -> f64 {
    // P0/P1 `WorldState` carries ONE committed `climate_mode` scalar (a planetary mode, D-016), not a
    // per-cell array — so the fraction is the indicator of the committed mode. Modeled as a fraction
    // so a later per-cell `climate_mode` SoA field (if added) drops in without changing the contract.
    indicator(state.climate_mode == mode)
}

/// `1.0` for `true`, `0.0` for `false` — an occupancy / rate indicator scalar.
fn indicator(flag: bool) -> f64 {
    if flag {
        1.0
    } else {
        0.0
    }
}

/// Σ of absolute arm magnitudes (the `Σ|arms|` closure axis, L15). A pure left fold over a SMALL
/// fixed-shape arm vector (the global named-reservoir arrays are length `<= ~6`), so this is
/// deterministic without needing the canonical pairwise tree here (the closure CHECK that uses
/// `epsilon_tolerance` is elsewhere; this is only a scalar projection for band membership).
fn abs_sum(arms: &[Stock]) -> f64 {
    arms.iter().map(|s| s.value().abs()).sum()
}

/// The conservation CLOSURE residual MAGNITUDE for an arm-balance reader (DECISIONS D-029): the
/// absolute per-invariant closure residual the driver supplied for `source`'s [`Invariant`], looked up
/// in [`ScalarInput::conservation_residual`] by invariant.
///
/// `source` must be one of the 9 `*ArmSum` arm-balance readers (it has an [`ScalarSource::invariant`]);
/// the look-up returns `|residual|` for that invariant. Returns the documented default `0.0`
/// (closure-clean) when EITHER the reader is not an arm-balance reader (no invariant — never reached
/// from `evaluate`'s arm-balance arms) OR the driver supplied no residual for it (an absent residual
/// means "not driver-supplied", e.g. a bare membership probe over a static state — treated as closed).
/// This is what makes the arm-balance constraints grade CLOSURE (residual ≈ 0, the NF-2 property a
/// completed run satisfies by construction; a non-closing run never produces a `ReducedOutcome` at all
/// so it cannot reach here with a residual — but an INJECTED non-zero residual yields a positive
/// magnitude → a band violation, proving the check is non-vacuous). Pure + total (NF-7).
fn closure_residual_magnitude(source: ScalarSource, input: &ScalarInput) -> f64 {
    let Some(inv) = source.invariant() else {
        return 0.0;
    };
    input
        .conservation_residual
        .iter()
        .find_map(|&(r_inv, r)| (r_inv == inv).then_some(r.abs()))
        .unwrap_or(0.0)
}

/// Minimum committed lineage-population reservoir value across all (cell, slot), or `0.0` if there
/// are no slots (total — NF-7). The depletion-terminal landing axis.
fn min_lineage_population(state: &WorldState) -> f64 {
    let mut min = f64::INFINITY;
    for cell in state.lineage_population() {
        for slot in cell {
            let v: f64 = slot.value();
            if v < min {
                min = v;
            }
        }
    }
    if min.is_finite() {
        min
    } else {
        0.0
    }
}

/// Σ of absolute Population reservoir magnitudes across ALL `(cell, slot)` — the conserved-Population
/// closure axis (`Σ|arms|`, §5.6). Mirrors [`min_lineage_population`]'s `CellArena`-slot iteration but
/// accumulates `|value|` instead of taking the min. The iteration order is the stored, deterministic
/// cell-then-slot order (NF-1); the left-fold over the small fixed-shape `(cell, slot)` reservoir is
/// deterministic without the canonical pairwise tree (which is the SEPARATE runtime closure check,
/// L15). `0.0` for no cells / no slots (total — NF-7).
fn population_arm_sum(state: &WorldState) -> f64 {
    let mut sum = 0.0;
    for cell in state.lineage_population() {
        for slot in cell {
            let v: f64 = slot.value();
            sum += v.abs();
        }
    }
    sum
}

/// Peak-to-trough amplitude (`max - min`) of a step-window trace, or `0.0` if fewer than two samples
/// (no oscillation observable). Total over any trace (NF-7). `max - min` is ORDER-INVARIANT, so the
/// amplitude is deterministic for any permutation of the trace; producing the trace in a deterministic
/// order is P15-DRIVER's responsibility (this reader does not depend on it).
fn trace_amplitude(trace: &[f64]) -> f64 {
    if trace.len() < 2 {
        return 0.0;
    }
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for &v in trace {
        if v < lo {
            lo = v;
        }
        if v > hi {
            hi = v;
        }
    }
    if lo.is_finite() && hi.is_finite() {
        hi - lo
    } else {
        0.0
    }
}

/// The quiescent-activity band: the committed dynamical-`activity` scalar is considered "quiescent"
/// (a catastrophe-free, near-linear span) when it sits at-or-below this small band edge (PROVISIONAL,
/// D-006 — grades band MEMBERSHIP, not a calibrated number; tightened at P5).
///
/// Why a BAND, not `<= 0` (MINOR-1 / D-028 item 2(c)): the committed `activity` axis is
/// MONOTONICALLY non-decreasing within a run and is sampled by the driver AFTER each committed step,
/// so the genesis-0 value is never in the trace and a world that tips even slightly at tick 0 is
/// permanently above 0 — the `<= 0` predicate would make a quiescent window structurally
/// unsatisfiable on any tip-at-tick-0 seed. A small band (`<= 0.1`) instead asks "did the MINIMUM
/// activity over the window stay below the quiescent band" — robust on the monotone axis and the
/// production "the world spends an early span quiescent before it ramps" reality.
const QUIESCENT_ACTIVITY_MAX: f64 = 0.1;

/// Quiescent-span reachability indicator. If the driver supplied an `activity_trace`, returns `1.0`
/// when the MINIMUM activity over the trace sits BELOW the quiescent band ([`QUIESCENT_ACTIVITY_MAX`])
/// — i.e. the window contained a quiescent (catastrophe-free, near-linear) span — else `0.0`. With an
/// empty trace, falls back to the single-sample committed quiescence `1 - catastrophe_rate`. Total
/// (NF-7), order-invariant (the min is permutation-independent), and panic-free.
fn quiescent_span(input: &ScalarInput) -> f64 {
    if input.activity_trace.is_empty() {
        return 1.0 - indicator(input.state.catastrophe_open());
    }
    // The MINIMUM activity over the window. A non-finite sample (NaN) does not lower the min (the
    // `<` comparison is false), so it can neither spuriously mark the window quiescent nor panic.
    let mut min_activity = f64::INFINITY;
    for &a in input.activity_trace {
        if a < min_activity {
            min_activity = a;
        }
    }
    // Quiescent iff the trace's minimum activity is within the small quiescent band. A trace of all
    // non-finite samples leaves `min_activity == +∞`, which is NOT `<= MAX` ⇒ correctly non-quiescent.
    indicator(min_activity <= QUIESCENT_ACTIVITY_MAX)
}

/// A single feasibility constraint: a deciding scalar that must land inside its band.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Constraint {
    /// Stable string identifier (the census-relevant deciding scalar's name).
    pub id: &'static str,
    /// The read-only projection producing the deciding scalar.
    pub deciding_scalar: ScalarSource,
    /// The admissible band / floor for that scalar.
    pub band: Band,
}

impl Constraint {
    /// Evaluate this constraint's deciding scalar against a committed input, returning the scalar.
    #[must_use]
    pub fn scalar(&self, input: &ScalarInput) -> f64 {
        self.deciding_scalar.evaluate(input)
    }

    /// The signed band residual for this constraint against a committed input (`0.0` ⇒ satisfied).
    /// DIAGNOSTIC direction only — NOT a feasibility predicate (see [`Band::signed_residual`]); use
    /// [`Constraint::is_satisfied`] to decide feasibility and [`Constraint::violation_magnitude`] as
    /// the descent objective.
    #[must_use]
    pub fn residual(&self, input: &ScalarInput) -> f64 {
        self.band.signed_residual(self.scalar(input))
    }

    /// The DESCENT OBJECTIVE for this constraint: `0.0` iff satisfied, else the positive distance
    /// outside its band ([`Band::violation_magnitude`]). The solver minimizes this.
    #[must_use]
    pub fn violation_magnitude(&self, input: &ScalarInput) -> f64 {
        self.band.violation_magnitude(self.scalar(input))
    }

    /// True iff this constraint is satisfied by the committed input (the MEMBERSHIP test — decide
    /// feasibility HERE, never via `residual() <= 0`).
    #[must_use]
    pub fn is_satisfied(&self, input: &ScalarInput) -> bool {
        self.band.contains(self.scalar(input))
    }
}

/// The feasibility ledger: the full degree-of-freedom catalogue + the constraint set.
///
/// AC-P1-06: the ledger is a PRODUCED, inspectable artifact ([`Ledger::dump`]). P15-STUBS concatenates
/// the crude P2/P3 + late-gate constraints onto a clone of this; P15-SOLVER searches the live-lever
/// lattice ([`Ledger::live_dofs`]) against the constraints.
#[derive(Clone, Debug, PartialEq)]
pub struct Ledger {
    /// All degrees of freedom (live levers + frozen source consts).
    pub dofs: Vec<Dof>,
    /// All constraints (each a deciding scalar + band).
    pub constraints: Vec<Constraint>,
}

impl Ledger {
    /// The real-P1 ledger: the §5 71-DoF seed + the census-relevant deciding-scalar constraints.
    #[must_use]
    pub fn p1_seed() -> Self {
        Self {
            dofs: p1_seed_dofs(),
            constraints: p1_seed_constraints(),
        }
    }

    /// The subset of DoFs that are genuine, solver-actuatable `ConstantsTable` levers (the live
    /// lattice the solver searches). Preserves ledger order (deterministic).
    #[must_use]
    pub fn live_dofs(&self) -> Vec<&Dof> {
        self.dofs.iter().filter(|d| d.actuation.is_live()).collect()
    }

    /// A human-readable, deterministic dump of the ledger (AC-P1-06: the ledger is PRODUCED +
    /// inspectable). Rows are written in stored order (no map iteration), so the output is
    /// byte-stable per build (NF-1).
    #[must_use]
    pub fn dump(&self) -> String {
        use std::fmt::Write as _;
        let live = self.dofs.iter().filter(|d| d.actuation.is_live()).count();
        let mut out = String::new();
        out.push_str("=== ages-feasibility ledger (P1 seed) ===\n");
        // `write!` to a String is infallible; `let _ =` drops the always-Ok result (no panic — NF-7).
        let _ = writeln!(
            out,
            "dofs: {} ({live} live, {} source-const)",
            self.dofs.len(),
            self.dofs.len() - live,
        );
        out.push_str("--- degrees of freedom ---\n");
        for d in &self.dofs {
            let kind = match d.actuation {
                Actuation::LiveTableField(f) => format!("LIVE {f:?}"),
                Actuation::SourceConst => "source-const".to_string(),
                Actuation::LiveStubParam { index } => format!("LIVE-STUB stub_params[{index}]"),
            };
            let owner = format!("{:?}", d.owner);
            let _ = writeln!(
                out,
                "  [{owner:>14}] {:<28} = {:<12} bounds=({}, {})  {kind}",
                d.id, d.provisional_value, d.search_bounds.0, d.search_bounds.1,
            );
        }
        let _ = writeln!(out, "--- constraints ({}) ---", self.constraints.len());
        for c in &self.constraints {
            let band = match c.band {
                Band::Center {
                    center,
                    half_width,
                    sense,
                } => format!("center={center} half={half_width} {sense:?}"),
                Band::Floor { min } => format!("floor min={min}"),
            };
            let _ = writeln!(out, "  {:<34} <- {:<24?} | {band}", c.id, c.deciding_scalar);
        }
        out
    }
}

// ----------------------------------------------------------------------------------------------
// P1-PLAN §5 hand-transcribed seed (71 DoF rows + the census-relevant deciding-scalar constraints).
// ----------------------------------------------------------------------------------------------

/// `search_bounds` convention (documented, defensible — D-006: the SPEC grades band MEMBERSHIP, not
/// specific numbers, so the bounds need only be a defensible sweep interval, not calibrated):
///
/// - A non-zero provisional value `v` gets the symmetric multiplicative interval
///   `(v · (1 - SWEEP_FRAC), v · (1 + SWEEP_FRAC))` (for `v < 0` the endpoints stay ordered by
///   construction below) — a `±SWEEP_FRAC` proportional sweep around the accepted value.
/// - A value that is naturally a fraction/probability in `[0, 1]` (rates, thresholds, jitters) is
///   additionally CLAMPED to `[0, 1]` so the sweep stays physically meaningful.
/// - A provisional value of exactly `0.0` (only `lambda[0]`) gets `(0.0, SWEEP_FRAC)` — a one-sided
///   sweep up from the floor (a decay rate cannot go negative).
///
/// The genuine `ConstantsTable` levers use the SAME convention; the solver may sweep them, the
/// frozen source consts carry the bounds only as the encoded hand-off interval (D-026).
const SWEEP_FRAC: f64 = 0.5;

/// Multiplicative `±SWEEP_FRAC` bounds around `v` (ordered low..high for either sign of `v`).
fn bounds_around(v: f64) -> (f64, f64) {
    let a = v * (1.0 - SWEEP_FRAC);
    let b = v * (1.0 + SWEEP_FRAC);
    if a <= b {
        (a, b)
    } else {
        (b, a)
    }
}

/// `bounds_around`, then clamp both endpoints to `[0, 1]` (for fraction/probability-valued consts).
fn bounds_unit(v: f64) -> (f64, f64) {
    let (a, b) = bounds_around(v);
    (a.clamp(0.0, 1.0), b.clamp(0.0, 1.0))
}

/// A live `ConstantsTable`-backed DoF (substrate §5.0).
fn live(id: &'static str, value: f64, field: TableField) -> Dof {
    Dof {
        id,
        owner: Owner::Substrate,
        provisional_value: value,
        search_bounds: bounds_around(value),
        actuation: Actuation::LiveTableField(field),
    }
}

/// A frozen engine module-scope source-const DoF with the default multiplicative bounds.
fn src(id: &'static str, owner: Owner, value: f64) -> Dof {
    Dof {
        id,
        owner,
        provisional_value: value,
        search_bounds: bounds_around(value),
        actuation: Actuation::SourceConst,
    }
}

/// A frozen source-const DoF whose value is a fraction/probability (bounds clamped to `[0, 1]`).
fn src_unit(id: &'static str, owner: Owner, value: f64) -> Dof {
    Dof {
        id,
        owner,
        provisional_value: value,
        search_bounds: bounds_unit(value),
        actuation: Actuation::SourceConst,
    }
}

/// The P1-PLAN §5 71-degree-of-freedom seed (8 substrate + 12 Star + 9 Interior + 17 Climate +
/// 5 Geology-deep + 10 Geology-surface + 10 Life) PLUS the M7 emergence-ladder levers (M7E-LEVERS).
///
/// The substrate (§5.0) rows are the GENUINE `ConstantsTable` levers ([`Actuation::LiveTableField`]);
/// every engine row is a module-scope `const` ([`Actuation::SourceConst`]) — the honest split
/// (D-026 / D-001). Values are the CURRENT accepted code values (D-006); the tuned Climate /
/// Geology-deep consts use the post-D-022 values verified in engine source (RUNAWAY_TEMP=2.2,
/// SNOWBALL_TEMP=0.6, FORCING_SWING=5.0, LIP_THRESHOLD=0.993, LIP_TECTONIC_BIAS=0.005).
///
/// # M7E-LEVERS — the emergence rates are now from_header-actuatable
///
/// The §5 "71" is the FROZEN P1 transcription; the emergence-ladder levers are a SEPARATE M7 append
/// ([`emergence_dofs`]) of genuine [`Actuation::LiveTableField`] DoFs ([`TableField::Emergence`]).
/// They are LIVE but owned by [`Owner::Life`] (the nearest real owner per the stub-owner convention,
/// §H), so the seed's live set is no longer "exactly the 8 substrate rows" — it is the 8 substrate
/// rows PLUS the registered emergence levers. UNLIKE the §H 7 inert substrate levers (D-028), every
/// registered emergence lever is read by an engine through the `from_header` lever-mirror (L95), so
/// perturbing the DoF and rebuilding via `from_header` GENUINELY moves the committed mirror the engine
/// reads (the non-inertness AC — proven in tests). ACTUATION BOUNDARY: full SOLVE-PATH lattice
/// actuation (re-mirror per candidate within one `solver::solve`) is deferred to M7E-INTEGRATION
/// (D-081); under `solve` today the committed mirror is constant across a sweep.
#[must_use]
pub fn p1_seed_dofs() -> Vec<Dof> {
    let mut dofs = Vec::with_capacity(71 + EMERGENCE_DOF_COUNT);
    dofs.extend(substrate_dofs()); // §5.0 — 8 genuine ConstantsTable levers
    dofs.extend(star_dofs()); // §5.1 — 12
    dofs.extend(interior_dofs()); // §5.2 — 9
    dofs.extend(climate_dofs()); // §5.3 — 17
    dofs.extend(geology_deep_dofs()); // §5.4 — 5
    dofs.extend(geology_surface_dofs()); // §5.5 — 10
    dofs.extend(life_dofs()); // §5.6 — 10
    dofs.extend(emergence_dofs()); // M7E-LEVERS — the from_header-actuatable emergence rates
    dofs
}

/// §5.0 shared substrate — the genuine `ConstantsTable` levers (8 rows, the ONLY live DoFs).
///
/// `gate_bands` is ONE §5 row (the (center, half_width) band set) but is FOUR genuine table levers;
/// the §5 table lists `gate_bands[0..4]` as a SINGLE substrate row, so the faithful
/// one-row-per-table-line transcription is ONE live lever (the first band's center). The remaining
/// band centers / half-widths / hysteresis are reachable through the same [`TableField`] enum if a
/// later wave wants to expose them, but the §5.0 row count (8) is preserved here.
fn substrate_dofs() -> Vec<Dof> {
    vec![
        live("gate_bands[0].center", 0.25, TableField::GateBandCenter(0)),
        live("prior_spread", 1.5, TableField::PriorSpread),
        live("lambda[2]", 0.25, TableField::Lambda(2)),
        live("epsilon_depletion", 1.0e-9, TableField::EpsilonDepletion),
        live("step_floor", 1.0e-6, TableField::StepFloor),
        live("n_sub[4]", 16.0, TableField::NSub(4)),
        live("hysteresis_widths[1]", 0.02, TableField::HysteresisWidth(1)),
        live(
            "caps.figure_cap",
            512.0,
            TableField::Cap(CapField::FigureCap),
        ),
    ]
}

/// §5.1 Star (12 rows) — engine module-scope source consts.
fn star_dofs() -> Vec<Dof> {
    let o = Owner::Star;
    vec![
        src("INSOLATION_BASE", o, 1.0),
        src_unit("BRIGHTENING_RATE", o, 0.01),
        src_unit("INSOLATION_JITTER", o, 0.05),
        src("XUV_BASE", o, 1.0),
        src_unit("XUV_DECAY_RATE", o, 0.02),
        src_unit("XUV_JITTER", o, 0.05),
        src_unit("ORBITAL_RATE", o, 0.25),
        src_unit("ORBITAL_JITTER", o, 0.01),
        src_unit("TIDAL_ENERGY_FRACTION", o, 0.001),
        src_unit("TIDAL_ANGMOM_FRACTION", o, 0.001),
        src_unit("TIDAL_STAGE_FRACTION", o, 0.0005),
        src("BEAT_LABELS", o, 256.0),
    ]
}

/// §5.2 Interior (9 rows). `DYNAMO_ON_CODE` / `DYNAMO_OFF_CODE` is one §5 row (a paired
/// diagnostic-code const), transcribed as one DoF on the on-code (a label, not a physics knob).
fn interior_dofs() -> Vec<Dof> {
    let o = Owner::Interior;
    vec![
        src_unit("PRIMORDIAL_HEAT", o, 0.2),
        src_unit("RADIOGENIC_DECAY_FRACTION", o, 0.01),
        src_unit("SURFACE_LOSS_FRACTION", o, 0.3),
        src_unit("STAGNANT_CEIL", o, 0.49),
        src_unit("MOBILE_FLOOR", o, 0.51),
        src_unit("VIGOR_HEAT_BIAS", o, 0.15),
        src_unit("DYNAMO_ON_THRESHOLD", o, 0.5),
        src("DYNAMO_ON_CODE", o, f64::from(0x0D01_u32)),
        src("TECTONIC_BEAT_BASE", o, f64::from(0x7E00_u32)),
    ]
}

/// §5.3 Climate (17 rows). Three §5 rows are paired/triple consts transcribed as one DoF each:
/// `CARBON_BASELINE`/`NITROGEN_BASELINE`, `ALBEDO_BASE`/`ALBEDO_ICE`/`ALBEDO_CLOUD`,
/// `CLIMATE_BEAT_BASE`/`COUPLING_CFL_CODE` — the last is two beat/diag codes (counted as two so the
/// row total is 17, matching §5.3's 17 table lines). Tuned values use the post-D-022 figures.
fn climate_dofs() -> Vec<Dof> {
    let o = Owner::Climate;
    vec![
        src("CARBON_BASELINE", o, 1.0),
        src("TEMP_MAX", o, 4.0),
        src_unit("RELAX_FRACTION", o, 1.0),
        src("INSOLATION_GAIN", o, 6.0),
        src("GREENHOUSE_FORCING_GAIN", o, 40.0),
        src("HEATFLUX_GAIN", o, 4.0),
        src_unit("ALBEDO_BASE", o, 0.15),
        src_unit("GREENHOUSE_GAIN", o, 1.0),
        src("VAPOR_FEEDBACK_GAIN", o, 1.5),
        src("GREENHOUSE_SAT_SCALE", o, 100.0),
        src_unit("ESCAPE_FRACTION_MAX", o, 0.02),
        src("RUNAWAY_TEMP", o, 2.2),  // TUNED ↓ from 3.0 (D-022)
        src("SNOWBALL_TEMP", o, 0.6), //
        src("FORCING_SWING", o, 5.0), // TUNED ↓ from 130 (D-022)
        src("COUPLING_RATE", o, 1.0),
        src("CLIMATE_BEAT_BASE", o, f64::from(0x7C00_u32)),
        src("COUPLING_CFL_CODE", o, f64::from(0x0C0F_u32)),
    ]
}

/// §5.4 Geology-deep (5 rows). `LIP_BEAT_BASE`/`LIP_BEAT_LABELS` is one §5 row (one DoF on the base).
/// Tuned LIP values use the post-D-022 figures.
fn geology_deep_dofs() -> Vec<Dof> {
    let o = Owner::GeologyDeep;
    vec![
        src_unit("LIP_THRESHOLD", o, 0.993), // TUNED ↑ from 0.85 (D-022)
        src_unit("LIP_TECTONIC_BIAS", o, 0.005), // TUNED ↓ from 0.15 (D-022)
        src_unit("OUTGAS_SHAPE_FRACTION", o, 0.25),
        src("LIP_BEAT_BASE", o, f64::from(0x7D00_u32)),
        src_unit("LIP_ACTIVITY_BUMP", o, 0.5),
    ]
}

/// §5.5 Geology-surface (10 rows).
fn geology_surface_dofs() -> Vec<Dof> {
    let o = Owner::GeologySurface;
    vec![
        src("EPSILON_DEPLETION", o, 1.0e-9),
        src("R_MAX", o, 1.0e6),
        src_unit("WEATHERING_FRACTION_MAX", o, 0.02),
        src_unit("PHOTOSYNTHESIS_FRACTION_MAX", o, 0.03),
        src_unit("RESPIRATION_FRACTION", o, 0.4),
        src_unit("BURIAL_FRACTION", o, 0.1),
        src_unit("PHOSPHORUS_FRACTION_MAX", o, 0.02),
        src_unit("SUBDUCTION_FRACTION", o, 0.005),
        src("O2_PER_CARBON", o, 1.0),
        src("DEPLETION_TERMINAL_CODE", o, f64::from(0x0DEC_u32)),
    ]
}

/// §5.6 Life (10 rows).
fn life_dofs() -> Vec<Dof> {
    let o = Owner::Life;
    vec![
        src("GROWTH_RATE", o, 1.3),
        src_unit("SENESCENCE_RATE", o, 0.02),
        src("DISEASE_MORTALITY_GAIN", o, 1.4),
        src_unit("PATHOGEN_TRANSMISSION", o, 0.9),
        src_unit("PATHOGEN_RECOVERY", o, 0.25),
        src_unit("MATURATION_FRACTION", o, 0.6),
        src("CAPACITY_SCALE", o, 30.0),
        src("ABIOGENESIS_THRESHOLD", o, 1.0),
        src_unit("DISPERSAL_FRACTION", o, 0.05),
        src("ABIOGENESIS_BEAT_LABEL", o, f64::from(0x11FE_u32)),
    ]
}

/// The number of registered M7 emergence-ladder live DoFs ([`emergence_dofs`]) — the 19
/// `EmergenceLevers` slots MINUS the one INERT lever (`mind_band_center`, read by no engine, D-028).
/// Bumped 16 → 17 at M7E-PERSISTENCE (D-082): the new `persistence_damping` lever is mirrored by
/// `from_header` and read by the Life engine ⇒ a LIVE Life-owned DoF, bounded `[0,1)` (a damping
/// fraction, NOT a drain — NO zero-drain floor in `p1_seed_constraints`). Bumped 17 → 18 at
/// M7E-SENESCENCE-LEVER (D-083 Fix A): the new `senescence_persistence` lever (the SECOND-mortality-term
/// twin) is ALSO mirrored by `from_header` + read by the Life engine ⇒ a LIVE Life-owned DoF, bounded
/// `[0,1)` (a damping fraction, NOT a drain — NO zero-drain floor). Bumped 18 → 19 at M7E-SEED-RECYCLE
/// (D-085): the new `seed_recycle_fraction` lever (the RECRUITMENT-side inverse — it replenishes the SEED
/// reservoir rather than damping a mortality term) is ALSO mirrored by `from_header` + read by the Life
/// engine ⇒ a LIVE Life-owned DoF, bounded `[0,1)` (a recruitment fraction, NOT a drain — NO zero-drain
/// floor). Bumped 19 → 20 at M7E-DETRITAL-LEAK (D-087): the new `detritus_decomposition_fraction` lever
/// (the STANDING-DEATH-STOCK twin of seed-recycle — it remineralizes the sequestered cumulative DEATH stock,
/// the bulk the per-firing recycle never touches) is ALSO mirrored by `from_header` + read by the Life
/// engine ⇒ a LIVE Life-owned DoF, bounded `[0,1)` (a recycle fraction, NOT a drain — NO zero-drain floor).
/// Pinned in the per-owner DoF-count test so a future lever add/remove updates BOTH this and the test.
/// 20 → 21 at M7-WORLD-LUMINOSITY-SPREAD (D-096): the `luminosity_spread` per-world genesis lever (the
/// world-ensemble thermal-diversity SOURCE the Star engine reads). UNLIKE the other emergence rows it is
/// owned by [`Owner::Star`], NOT [`Owner::Life`]. 21 → 22 at M7-CLIMATE-BISTABILITY (D-097): the
/// `climate_feedback_gain` bistable-feedback lever (the AMPLIFIER that PAIRS with the D-096 spread DRIVER
/// — the Climate engine reads it to latch the spread-driven tails into Frozen/Boiled). Owned by
/// [`Owner::Climate`], NOT [`Owner::Life`]. 22 → 24 at M7-CIV-SURPLUS-GPP (D-094 GAP A): the
/// `civ_emergence_maintenance_floor` + `civ_emergence_surplus_scale` GPP-scale levers (the surplus-proxy
/// re-wire that re-keyed the R5 emergence read off the empty `nutrient()` onto the populated `gpp`).
/// BOTH are mirrored by `from_header` + read by the Civilizations engine ⇒ LIVE Life-owned DoFs (the
/// floor a [0,1] threshold, the scale a positive multiplicative — NEITHER a drain, so NO zero-drain floor).
const EMERGENCE_DOF_COUNT: usize = 24;

/// A live emergence-ladder lever DoF (M7E-LEVERS): an [`Actuation::LiveTableField`] over a
/// [`TableField::Emergence`] slot, owned by [`Owner::Life`] (the nearest real owner per the §H
/// stub-owner convention — the emergence ladder is the Life/Senses/Civ production hazard chain). The
/// id is prefixed `emergence.` so the live/source split test can recognise the M7 append distinctly
/// from the §5.0 substrate rows.
fn live_emergence(id: &'static str, value: f64, field: EmergenceField, bounds: (f64, f64)) -> Dof {
    Dof {
        id,
        owner: Owner::Life,
        provisional_value: value,
        search_bounds: bounds,
        actuation: Actuation::LiveTableField(TableField::Emergence(field)),
    }
}

/// The M7 emergence-ladder levers as from_header-actuatable live DoFs (M7E-LEVERS).
///
/// One row per SOLVER-RELEVANT emergence lever — i.e. every `emergence.*` slot the `from_header`
/// lever-mirror writes into a committed `WorldState` field an engine reads (L95): perturbing the DoF
/// and rebuilding via `from_header` moves the committed mirror. (Full SOLVE-PATH lattice actuation —
/// re-mirror per candidate within one `solver::solve` — is deferred to M7E-INTEGRATION, D-081.) The
/// one EXCLUDED slot is `mind_band_center`: it is read by NO engine and NOT mirrored, so registering it
/// would be a D-028 INERT lever (a DoF that does not move the simulation). Excluding it is the whole
/// point of the non-inertness AC (contra D-028 / the §H "7 inert substrate levers" precedent).
///
/// Values are the `ConstantsTable::provisional()` emergence figures (D-006). `search_bounds` follow
/// the §5 convention: a fraction/probability/gate-level lever is clamped to `[0, 1]` ([`bounds_unit`]);
/// a positive RATE / DRAIN gets the symmetric multiplicative `±SWEEP_FRAC` interval ([`bounds_around`])
/// — a drain's lower bound therefore stays STRICTLY above 0 (provisional `> 0` × `(1 − SWEEP_FRAC)`),
/// which the zero-drain feasibility constraint (D-077/D-079, see [`p1_seed_constraints`]) makes binding.
///
/// The builder is a flat one-row-per-lever table (17 rows × the `live_emergence(...)` call shape); the
/// §D-sanctioned fix for a legitimately-large single-narrative literal is a scoped allow (L96), NOT a
/// split that would obscure the rung-ordered (R0→R5) DoF list. `fmt` re-expands each multi-arg call to
/// one-arg-per-line, so the row count drives the line count.
#[allow(clippy::too_many_lines)]
fn emergence_dofs() -> Vec<Dof> {
    use EmergenceField as E;
    let p = ConstantsTable::provisional().emergence;
    let dofs = vec![
        // R0 genesis — the primordial SEED-slot charge; a genesis-constructor magnitude read by
        // `from_header` (sets the life ceiling), a positive multiplicative rate-like sweep.
        live_emergence(
            "emergence.genesis_primordial_charge",
            p.genesis_primordial_charge,
            E::GenesisPrimordialCharge,
            bounds_around(p.genesis_primordial_charge),
        ),
        // R1 abiogenesis (the primary Microbial-onset fix, D-074): source rate + leaky drain + a
        // [0,1] habitability-margin band (center + half-width).
        live_emergence(
            "emergence.abiogenesis_rate",
            p.abiogenesis_rate,
            E::AbiogenesisRate,
            bounds_around(p.abiogenesis_rate),
        ),
        live_emergence(
            "emergence.abiogenesis_drain",
            p.abiogenesis_drain,
            E::AbiogenesisDrain,
            bounds_around(p.abiogenesis_drain),
        ),
        live_emergence(
            "emergence.abiogenesis_band_center",
            p.abiogenesis_band_center,
            E::AbiogenesisBandCenter,
            bounds_unit(p.abiogenesis_band_center),
        ),
        live_emergence(
            "emergence.abiogenesis_band_halfwidth",
            p.abiogenesis_band_halfwidth,
            E::AbiogenesisBandHalfwidth,
            bounds_unit(p.abiogenesis_band_halfwidth),
        ),
        // R2 complexity: source rate + leaky drain + a [0,1] oxidant co-gate level.
        live_emergence(
            "emergence.complexity_rate",
            p.complexity_rate,
            E::ComplexityRate,
            bounds_around(p.complexity_rate),
        ),
        live_emergence(
            "emergence.complexity_drain",
            p.complexity_drain,
            E::ComplexityDrain,
            bounds_around(p.complexity_drain),
        ),
        live_emergence(
            "emergence.oxidant_gate_level",
            p.oxidant_gate_level,
            E::OxidantGateLevel,
            bounds_unit(p.oxidant_gate_level),
        ),
        // R3 focal lineage: split rate + a [0,1] isolation-divergence criterion.
        live_emergence(
            "emergence.focal_split_rate",
            p.focal_split_rate,
            E::FocalSplitRate,
            bounds_around(p.focal_split_rate),
        ),
        live_emergence(
            "emergence.isolation_criterion",
            p.isolation_criterion,
            E::IsolationCriterion,
            bounds_unit(p.isolation_criterion),
        ),
        // R4 mind (per-type rates — the most-constrained, last-tuned DoF, AC-P5-02 rarity floors).
        live_emergence(
            "emergence.mind_rate_solitary",
            p.mind_rate_solitary,
            E::MindRateSolitary,
            bounds_around(p.mind_rate_solitary),
        ),
        live_emergence(
            "emergence.mind_rate_hive",
            p.mind_rate_hive,
            E::MindRateHive,
            bounds_around(p.mind_rate_hive),
        ),
        live_emergence(
            "emergence.mind_rate_diffuse",
            p.mind_rate_diffuse,
            E::MindRateDiffuse,
            bounds_around(p.mind_rate_diffuse),
        ),
        // R5 civilization emergence: rate + leaky surplus drain + a [0,1] secondary density gate.
        live_emergence(
            "emergence.civ_emergence_rate",
            p.civ_emergence_rate,
            E::CivEmergenceRate,
            bounds_around(p.civ_emergence_rate),
        ),
        live_emergence(
            "emergence.civ_surplus_accumulator_drain",
            p.civ_surplus_accumulator_drain,
            E::CivSurplusAccumulatorDrain,
            bounds_around(p.civ_surplus_accumulator_drain),
        ),
        live_emergence(
            "emergence.civ_density_secondary_threshold",
            p.civ_density_secondary_threshold,
            E::CivDensitySecondaryThreshold,
            bounds_unit(p.civ_density_secondary_threshold),
        ),
        // M7E-PERSISTENCE (D-082): the Life-persistence DAMPING fraction `[0,1)` — the OD-6 alive-window
        // lever the Life engine multiplies into the integrate_cohort mortality amplitude. A DAMPING
        // FRACTION (NOT a drain): `bounds_unit` clamps the sweep to `[0,1]` and it carries NO zero-drain
        // floor (damping 0 is the valid neutral — it is deliberately EXCLUDED from `p1_seed_constraints`).
        live_emergence(
            "emergence.persistence_damping",
            p.persistence_damping,
            E::PersistenceDamping,
            bounds_unit(p.persistence_damping),
        ),
        // M7E-SENESCENCE-LEVER (D-083 Fix A): the SECOND-mortality-term twin — the Life-persistence
        // DAMPING fraction `[0,1)` the Life engine multiplies into the integrate_cohort SENESCENCE term
        // (closing the D-083 GAP-1 ceiling persistence_damping cannot reach, L106). A DAMPING FRACTION
        // (NOT a drain): `bounds_unit` clamps the sweep to `[0,1]` and it carries NO zero-drain floor
        // (damping 0 is the valid neutral — deliberately EXCLUDED from `p1_seed_constraints`).
        live_emergence(
            "emergence.senescence_persistence",
            p.senescence_persistence,
            E::SenescencePersistence,
            bounds_unit(p.senescence_persistence),
        ),
        // M7E-SEED-RECYCLE (D-085): the RECRUITMENT-side recycle fraction `[0,1)` the Life engine
        // multiplies into the THIS-FIRING endogenous deaths to recycle dead biomass DEATH->SEED, refilling
        // the recruitable reservoir so a RARE world sustains a biosphere past the SEED-exhaustion tick
        // (the alive-window cap the D-082/D-083 mortality levers could not lift — they were on the drain
        // side, not recruitment, L106). A RECRUITMENT FRACTION (NOT a drain): `bounds_unit` clamps the
        // sweep to `[0,1]` and it carries NO zero-drain floor (a recycle of 0 is the valid OD-7 neutral —
        // deliberately EXCLUDED from `p1_seed_constraints`).
        live_emergence(
            "emergence.seed_recycle_fraction",
            p.seed_recycle_fraction,
            E::SeedRecycleFraction,
            bounds_unit(p.seed_recycle_fraction),
        ),
        // M7E-DETRITAL-LEAK (D-087): the STANDING-DEATH-STOCK detrital leak fraction `[0,1)` the Life engine
        // multiplies into the SEQUESTERED cumulative DEATH stock to remineralize dead biomass DEATH->SEED,
        // closing the population loop the per-firing recycle could not (it never touched the standing stock —
        // the D-086 tripwire: 0.2->0.7 moved max-alive only 54->64). The REAL-chain D-087 fix, validated on
        // the 64-cell census (NOT a unit probe). A RECYCLE FRACTION (NOT a drain): `bounds_unit` clamps the
        // sweep to `[0,1]` and it carries NO zero-drain floor (a leak of 0 is the valid OD-7 neutral —
        // deliberately EXCLUDED from `p1_seed_constraints`).
        live_emergence(
            "emergence.detritus_decomposition_fraction",
            p.detritus_decomposition_fraction,
            E::DetritusDecompositionFraction,
            bounds_unit(p.detritus_decomposition_fraction),
        ),
        // M7-WORLD-LUMINOSITY-SPREAD (D-096): the PER-WORLD genesis baseline-luminosity spread `[0,1)` the
        // STAR engine reads to size the world-ensemble thermal-diversity factor (the SOURCE fix that
        // carves Frozen/Boiled off 0 + dials Microbial from 0.97 toward 0.18). Mirrored by `from_header`
        // into `WorldState.luminosity_spread`, read by the Star engine ⇒ a LIVE DoF. A SPREAD FRACTION
        // (NOT a drain): NO zero-drain floor (a spread of 0 is the valid OD-7 neutral). The provisional is
        // the NEUTRAL 0.0, so `bounds_unit(0.0)` would be the DEGENERATE `(0,0)` — the solver could never
        // sweep it; instead pin the EXPLICIT full unit interval `(0.0, 1.0)` so the D-096 census sweep can
        // actuate it from the neutral default. UNLIKE the other emergence rows this is `Owner::Star`.
        Dof {
            id: "emergence.luminosity_spread",
            owner: Owner::Star,
            provisional_value: p.luminosity_spread,
            search_bounds: (0.0, 1.0),
            actuation: Actuation::LiveTableField(TableField::Emergence(E::LuminositySpread)),
        },
        // M7-CLIMATE-BISTABILITY (D-097): the bistable climate-feedback gain `[0,1)` the CLIMATE engine
        // reads to scale the ice-albedo cold latch + the runaway-greenhouse hot latch (the AMPLIFIER that
        // carves Frozen AND Boiled off 0 by latching the D-096 spread-driven temp tails). Mirrored by
        // `from_header` into `WorldState.climate_feedback_gain`, read by the Climate engine ⇒ a LIVE DoF.
        // A FEEDBACK GAIN (NOT a drain): NO zero-drain floor (a gain of 0 is the valid OD-7 neutral — the
        // feedback contributes EXACTLY 0 forcing). The provisional is the NEUTRAL 0.0, so `bounds_unit(0.0)`
        // would be the DEGENERATE `(0,0)`; instead pin the EXPLICIT full unit interval `(0.0, 1.0)` so the
        // D-097 census sweep can actuate it from the neutral default. UNLIKE the Life rows this is
        // `Owner::Climate` (the Climate engine reads it).
        Dof {
            id: "emergence.climate_feedback_gain",
            owner: Owner::Climate,
            provisional_value: p.climate_feedback_gain,
            search_bounds: (0.0, 1.0),
            actuation: Actuation::LiveTableField(TableField::Emergence(E::ClimateFeedbackGain)),
        },
        // M7-CIV-SURPLUS-GPP (D-094 GAP A): the GPP-scale maintenance FLOOR the re-wired civ-emergence
        // surplus proxy keys on (the emergence read moved off the empty `nutrient()` onto the populated
        // `gpp` — D-093). Mirrored by `from_header` into `WorldState.civ_emergence_maintenance_floor`,
        // read by the Civilizations engine ⇒ a LIVE Life-owned DoF. A THRESHOLD in the gpp band (~[0,1]):
        // `bounds_unit` clamps the sweep to `[0,1]`. NOT a drain (NO zero-drain floor); the OD-7 anchor is
        // `civ_emergence_rate == 0`, not this floor.
        live_emergence(
            "emergence.civ_emergence_maintenance_floor",
            p.civ_emergence_maintenance_floor,
            E::CivEmergenceMaintenanceFloor,
            bounds_unit(p.civ_emergence_maintenance_floor),
        ),
        // M7-CIV-SURPLUS-GPP (D-094 GAP A): the GPP-scale surplus saturation SCALE (the twin of the floor).
        // Mirrored by `from_header` into `WorldState.civ_emergence_surplus_scale`, read by the
        // Civilizations engine ⇒ a LIVE Life-owned DoF. A positive SCALE: `bounds_around` gives the
        // symmetric multiplicative ±SWEEP_FRAC interval (lower bound stays STRICTLY > 0, so the saturation
        // denominator is positive even at surplus 0). NOT a drain (NO zero-drain floor — it is not a leaky-
        // accumulator λ); the OD-7 anchor is `civ_emergence_rate == 0`, not this scale.
        live_emergence(
            "emergence.civ_emergence_surplus_scale",
            p.civ_emergence_surplus_scale,
            E::CivEmergenceSurplusScale,
            bounds_around(p.civ_emergence_surplus_scale),
        ),
    ];
    debug_assert_eq!(dofs.len(), EMERGENCE_DOF_COUNT);
    dofs
}

/// The real-P1 census-relevant deciding-scalar constraints (P1-PLAN §5 "Census-relevant deciding
/// scalar(s)" lines). Each band is PROVISIONAL (D-006: SPEC grades band MEMBERSHIP, not specific
/// numbers — so a provisional center/half_width/floor is correct here); the one-line justification
/// for each is inline. The crude P2/P3 stub + abstract late-gate constraints are P15-STUBS' job — this
/// is only the real-P1 set, and [`Ledger`] can concatenate the stub set onto it.
///
/// # Documented deferral — greenhouse growth-rate `r` + scheduler shrink axes (DECISIONS D-027)
///
/// §5.7 lists the STIFF greenhouse growth-rate `r` (AC-P1-02a) and the scheduler step-floor / rΔt /
/// coupling-CFL axes as census-relevant deciding scalars, but they are DELIBERATELY NOT graded here.
/// Per D-027 they are NOT real-P1 feasibility-ledger constraints: no committed [`WorldState`]
/// aggregate exposes `greenhouse_growth_rate` (it is surfaced via `propose_fluxes` — the scheduler
/// admissibility channel, D-021 — not committed to `WorldState`), so there is no committed-state
/// reader to project. More fundamentally they are scheduler-SHRINK READINESS axes already exercised by
/// the accepted P1 multi-rate harness (AC-P1-02a/b, AC-MR-0c). If P5 calibration later needs `r`
/// graded, P15-DRIVER can expose a committed flux-rate aggregate; for P1.5 the gap is intentional and
/// documented (NOT a silent omission, NOT a constraint added here).
#[must_use]
pub fn p1_seed_constraints() -> Vec<Constraint> {
    let mut out = vec![
        // --- AC-P1-03 tectonic fork reachability (Interior). Each mode must be ATTAINABLE on the
        // lattice — a reachability AtLeast band (membership, not a tuned rate): lower edge 0.0, so any
        // occupancy >= 0 is admissible and the solver only fails if a mode is wholly unreachable. ---
        reach(
            "tectonic_stagnant_reachable",
            ScalarSource::TectonicStagnant,
        ),
        reach(
            "tectonic_episodic_reachable",
            ScalarSource::TectonicEpisodic,
        ),
        reach("tectonic_mobile_reachable", ScalarSource::TectonicMobile),
        // --- AC-P1-03 climate runaway / snowball reachability (Climate). Both tips must be reachable
        // ⇒ AtLeast band on the per-mode fraction (membership reachability, D-006). ---
        reach("climate_runaway_reachable", ScalarSource::RunawayFraction),
        reach("climate_snowball_reachable", ScalarSource::SnowballFraction),
        // --- LIP-catastrophe rate (Geology-deep), TIGHTENED at P5 (F-M3-1 / D-030). The catastrophe
        // axis must be NEITHER absent NOR saturating ⇒ a SUB-UNIT two-sided band ([0.20, 0.80], see
        // LIP_CATASTROPHE_RATE_CENTER) on the WINDOWED averaged corpus rate (CensusCatastropheRate, the
        // T2 windowed feed) so a degenerate ALWAYS-fire (rate→1) OR NEVER-fire (rate→0) corpus genuinely
        // VIOLATES. This SUPERSEDES the former un-failable `center(0.5, 0.5)` = [0,1] band over the
        // single-state `CatastropheRate` indicator (the F-M3-1 finding: a single-state indicator returns
        // 0.0 or 1.0, both inside [0,1], so nothing could fail). HONEST D-081 SCOPE: the windowed reader
        // reads the corpus `CensusSummary` (NAN-ungraded with no corpus) — the SOLVE-PATH / single-state
        // AC-P15-01 eval supplies no summary ⇒ this axis is vacuously satisfied there (UNPERTURBED), and
        // the genuine grading happens on a FED corpus (the census harness / the non-vacuity tests). The
        // per-candidate census feed that fills the summary in `solve` is M7E-INTEGRATION's (D-081). ---
        con(
            "lip_catastrophe_rate",
            ScalarSource::CensusCatastropheRate,
            Band::center(LIP_CATASTROPHE_RATE_CENTER, LIP_CATASTROPHE_RATE_HALF_WIDTH),
        ),
        // --- Endogenous boom-bust amplitude (Life, AC-P1-04), TIGHTENED at P5 (F-M3-2 / D-030). The
        // standing Population must oscillate with a MINIMUM DEPTH (BOOM_BUST_MIN_DEPTH) ⇒ a positive
        // amplitude floor so a TOO-SHALLOW (or flat) oscillation FAILS, a genuine boom-bust passes with
        // margin. This SUPERSEDES the former `Band::floor(0.0)` under which ANY oscillation (incl. a flat
        // 0.0 trace) vacuously passed (the F-M3-2 finding). ---
        con(
            "boom_bust_amplitude",
            ScalarSource::BoomBustAmplitudeFloor,
            Band::floor(BOOM_BUST_MIN_DEPTH),
        ),
        // --- Quiescent-span reachability (Life / scheduler, D-022). A catastrophe-free quiescent window
        // must be reachable ⇒ AtLeast band on the quiescence indicator. ---
        reach("quiescent_span_reachable", ScalarSource::QuiescentSpan),
        // --- Depletion-terminal landing (Geology-surface / Life, AC-P1-02c). A depleting reservoir must
        // land at EXACTLY 0.0 (clean terminal), never below ⇒ a floor at 0.0 on the minimum reservoir
        // value (negative quantity is the design fault the band catches). ---
        con(
            "depletion_terminal_floor",
            ScalarSource::MinLineagePopulation,
            Band::floor(0.0),
        ),
    ];
    out.extend(arm_balance_constraints());
    out.extend(drain_floor_constraints());
    out.extend(census_axis_constraints());
    out
}

/// The M7E-LEVERS zero-drain GUARD, expressed as feasibility CONSTRAINTS (D-077/D-079).
///
/// For each leaky-accumulator DRAIN lever (abiogenesis_drain / complexity_drain /
/// civ_surplus_accumulator_drain), a `Band::floor(DRAIN_FLOOR)` over the committed drain-lever scalar
/// floors the drain STRICTLY above 0. RATIONALE (D-077/D-079): a leaky accumulator's closed-form
/// ceiling is `r̄/λ` — a drain `λ == 0` makes that ceiling UNBOUNDED, so a marginal world could reach
/// certainty merely by waiting (the bug the leaky form exists to PREVENT, L95/L1381-1385). Expressing
/// `drain > 0` as a feasibility constraint means the solver REJECTS a zero-drain region (→
/// [`crate::solver::Verdict::EmptyRegion`] if a band ever demanded `drain == 0`) — the lattice-native
/// form of the guard. The focal hazard REUSES `complexity_drain` (no own-drain lever exists — L96/R3),
/// so the `complexity_drain` floor covers the focal path too; no separate focal-drain row is needed.
///
/// DEFERRED (D-077/D-079): the RUNTIME `ages-constants::validate()` zero-drain fail-fast (a
/// `debug_assert`/`Result` rejecting a constructed `EmergenceLevers` with a zero drain) lives in the
/// constants crate, which is OUTSIDE this owned file — it is deferred to M7-CONSTANTS-FREEZE. This
/// feasibility constraint is the design-SPACE guard; the runtime validate is the construction-TIME
/// guard. Both express the same `drain > 0` invariant.
fn drain_floor_constraints() -> Vec<Constraint> {
    let floor = || Band::floor(DRAIN_FLOOR);
    vec![
        con(
            "abiogenesis_drain_positive",
            ScalarSource::AbiogenesisDrainLever,
            floor(),
        ),
        con(
            "complexity_drain_positive",
            ScalarSource::ComplexityDrainLever,
            floor(),
        ),
        con(
            "civ_surplus_drain_positive",
            ScalarSource::CivSurplusDrainLever,
            floor(),
        ),
    ]
}

/// The REAL T2-census-driven AC-P5-01/02/03 constraints (M7-LEDGER-CENSUS-AXES) — the graded axes
/// that SUPERSEDE the crude reduced-grid stubs (`IntelligenceRarity` / `RoadAntichainClusters` /
/// `PerPathParityStraddle`). Each row's deciding scalar reads a SUPPLIED [`CensusSummary`] (the
/// layering-clean projection of the real-chain `ages_harness_census::Census`).
///
/// # The three axes (D-070 / SPEC AC-P5-01/02/03)
///
/// - **AC-P5-01 per-outcome-class target bands** — one [`Band::Center`] (two-sided) per
///   [`CensusOutcomeClass`]: each class fraction must land inside its band (HONEST post-thermostat
///   centers: Dead 0.30±0.15, Frozen 0.28±0.15, Boiled 0.25±0.15, Microbial 0.18±0.10 — see the
///   re-derivation note on `census_class_band_constraints`).
/// - **AC-P5-02 per-named-extreme rarity floors** — one [`Band::floor`] per [`CensusExtreme`]: each
///   extreme must be reached on at least a floor fraction (D-070 floors, incl. the now-reachable
///   Intelligence floor ≥1/512 — D-070/D-082).
/// - **AC-P5-03 per-path parity** — one [`Band::floor`] per [`CensusPath`] on its OWN coordinate, so
///   no path (mind-type / chemistry-proxy / foundation) is structurally easier — the ensemble cannot
///   pass by funnelling onto one easy route (the L1719-class property).
///
/// # PROVISIONAL bands (D-006)
///
/// The band centers / widths / floor fractions here are PROVISIONAL placeholders grounded in D-070;
/// grading band MEMBERSHIP, not a calibrated number. The CALIBRATED values (the frozen census table)
/// are M7-CONSTANTS-FREEZE's job (T6) — these rows DEFINE the axes + their provisional admissible
/// regions, T6 freezes the numbers against the realized corpus (D-071).
///
/// # ★ D-081 BOUNDARY (honest scope)
///
/// These constraints GRADE a SUPPLIED summary (the harness fills [`ScalarInput::census`] from a real
/// `Census`). The SOLVE-PATH wiring that RUNS the census per candidate + fills the summary inside
/// `solver::solve` is DEFERRED (M7E-INTEGRATION) — `solve` runs from a fixed `initial` and supplies
/// `census == None`, so these readers are CONSTANT across a solve sweep (the active-lever probe drops
/// them, L100/D-081). Do NOT read this as "the solver actuates the census end-to-end". The crude
/// stub readers are RETAINED (not removed — append-only §E/§G) as the reduced-grid fallback.
fn census_axis_constraints() -> Vec<Constraint> {
    let mut out = census_class_band_constraints();
    out.extend(census_extreme_floor_constraints());
    out.extend(census_path_parity_constraints());
    out
}

/// AC-P5-01: per-outcome-class two-sided target bands (D-070 provisional centers/widths, D-006). One
/// row per [`CensusOutcomeClass`]; the deciding scalar is the corpus class fraction off the supplied
/// [`CensusSummary`]. A class fraction OUTSIDE its band VIOLATES (signed residual non-zero).
fn census_class_band_constraints() -> Vec<Constraint> {
    vec![
        // HONEST post-thermostat centers (D-070 re-derived): the removed climate thermostat
        // (fix-2/10e8eeb) had RIGGED every watered world toward the habitable set-point, converting
        // would-be Frozen/Boiled worlds into temperate-Dead ones — which is why the OLD centers were
        // Dead-heavy (0.55) with rare extremes (0.12 each). With the thermostat gone the extreme
        // fraction is set by the true baseline-luminosity spread (~half the worlds fall outside the
        // viable band), so the honest realized census at the shipped provisional() (N=64) is
        // Dead 0.30 / Frozen 0.28 / Boiled 0.25 / Microbial 0.17. Widths are generous (not a tight
        // fit — see the ladder_integration requirement-bound rationale); the sharp lower teeth are the
        // per-extreme rarity floors below.
        con(
            "census_class_dead_band",
            ScalarSource::CensusClassFraction(CensusOutcomeClass::Dead),
            Band::center(0.30, 0.15),
        ),
        con(
            "census_class_frozen_band",
            ScalarSource::CensusClassFraction(CensusOutcomeClass::Frozen),
            Band::center(0.28, 0.15),
        ),
        con(
            "census_class_boiled_band",
            ScalarSource::CensusClassFraction(CensusOutcomeClass::Boiled),
            Band::center(0.25, 0.15),
        ),
        con(
            "census_class_microbial_band",
            ScalarSource::CensusClassFraction(CensusOutcomeClass::Microbial),
            Band::center(0.18, 0.10),
        ),
    ]
}

/// AC-P5-02: per-named-extreme one-sided rarity FLOORS (D-070 provisional floors, D-006). One row per
/// [`CensusExtreme`]; the deciding scalar is the corpus rarity fraction off the supplied
/// [`CensusSummary`]. An extreme BELOW its floor VIOLATES (`Band::Floor`); at/above satisfies. The
/// Intelligence floor (≥1/512) is INCLUDED — now reachable post-M7E-PERSISTENCE (D-070/D-082).
fn census_extreme_floor_constraints() -> Vec<Constraint> {
    vec![
        con(
            "census_extreme_intelligence_floor",
            ScalarSource::CensusExtremeFloor(CensusExtreme::Intelligence),
            Band::floor(FLOOR_1_OVER_512),
        ),
        con(
            "census_extreme_runaway_floor",
            ScalarSource::CensusExtremeFloor(CensusExtreme::Runaway),
            Band::floor(FLOOR_1_OVER_64),
        ),
        con(
            "census_extreme_snowball_floor",
            ScalarSource::CensusExtremeFloor(CensusExtreme::Snowball),
            Band::floor(FLOOR_1_OVER_64),
        ),
        con(
            "census_extreme_tectonic_mobile_floor",
            ScalarSource::CensusExtremeFloor(CensusExtreme::TectonicMobile),
            Band::floor(FLOOR_1_OVER_64),
        ),
        con(
            "census_extreme_tectonic_stagnant_floor",
            ScalarSource::CensusExtremeFloor(CensusExtreme::TectonicStagnant),
            Band::floor(FLOOR_1_OVER_64),
        ),
        con(
            "census_extreme_tectonic_episodic_floor",
            ScalarSource::CensusExtremeFloor(CensusExtreme::TectonicEpisodic),
            Band::floor(FLOOR_1_OVER_256),
        ),
    ]
}

/// AC-P5-03: per-path parity FLOORS (D-070 provisional floors, D-006). One row per [`CensusPath`] on
/// its OWN coordinate + OWN band — each mind-type / chemistry-proxy / foundation path graded
/// INDEPENDENTLY so a starved path fails its own floor and no path is structurally easier (the
/// L1719-class property). The deciding scalar is the corpus parity fraction off the supplied
/// [`CensusSummary`].
fn census_path_parity_constraints() -> Vec<Constraint> {
    vec![
        con(
            "census_path_mind_solitary_floor",
            ScalarSource::CensusPathParity(CensusPath::MindSolitary),
            Band::floor(FLOOR_1_OVER_512),
        ),
        con(
            "census_path_mind_hive_floor",
            ScalarSource::CensusPathParity(CensusPath::MindHive),
            Band::floor(FLOOR_1_OVER_512),
        ),
        con(
            "census_path_mind_diffuse_floor",
            ScalarSource::CensusPathParity(CensusPath::MindDiffuse),
            Band::floor(FLOOR_1_OVER_512),
        ),
        con(
            "census_path_metabolic_slow_floor",
            ScalarSource::CensusPathParity(CensusPath::MetabolicSlow),
            Band::floor(FLOOR_1_OVER_256),
        ),
        con(
            "census_path_metabolic_moderate_floor",
            ScalarSource::CensusPathParity(CensusPath::MetabolicModerate),
            Band::floor(FLOOR_1_OVER_256),
        ),
        con(
            "census_path_metabolic_fast_floor",
            ScalarSource::CensusPathParity(CensusPath::MetabolicFast),
            Band::floor(FLOOR_1_OVER_256),
        ),
        con(
            "census_path_foundation_floor",
            ScalarSource::CensusPathParity(CensusPath::FoundationCapability),
            Band::floor(FLOOR_1_OVER_256),
        ),
    ]
}

/// The conserved-arm-balance CONSERVATION-CLOSURE constraints (DECISIONS D-029) — one per invariant
/// (Energy / `AngularMomentum` / Volatile / Carbon / Nitrogen / deep-Volatile / Redox / Phosphorus /
/// Population).
///
/// # These grade conservation CLOSURE, not Σ|arms| magnitude (DECISIONS D-029)
///
/// Each constraint's deciding scalar is the per-invariant conservation CLOSURE residual the driver
/// supplies (`|signed_total(final) − signed_total(initial)|` over the reduced-grid run — see
/// [`ScalarSource::evaluate`] / [`crate::driver::ReducedOutcome::conservation_residual`]). A conserved
/// "balance" is about whether the invariant's SIGNED/net conserved total is PRESERVED across the
/// run (the NF-2 property), NOT whether the absolute Σ|arms| inventory is near zero. So the band is a
/// small CLOSURE-tolerance band `center 0 ± CONSERVATION_CLOSURE_TOL`: the residual is ≈ 0 for ANY
/// COMPLETED run (`step_with` asserts closure per committed transition or returns a `StepError` →
/// `DriverError` and never produces an outcome, L15/NF-2), so a tight band is correct and meaningful.
/// These are honestly SATISFIED-BY-CONSTRUCTION for a completed run — but NOT a tautology: the probe
/// genuinely verifies the seeded deep-time run CLOSES conservation, and a non-closing run (an INJECTED
/// non-zero residual) yields a residual past the band → a violation (proven in tests).
///
/// The ABSOLUTE Σ|arms| inventory MAGNITUDE (what the inventory SHOULD be) is a SEPARATE axis whose
/// calibrated bands are DEFERRED to P5 outcome-census calibration (D-006/D-029-style deferral) — NOT
/// graded here. It is still readable via [`ScalarSource::arm_magnitude`] for a P5 consumer. The
/// per-transition `assert_closure` ε_tol check (L15) is the underlying runtime guarantee this design-
/// space axis grades the run-level result of.
///
/// Phosphorus reads [`WorldState::nutrient`] (available↔buried, §5.5, NEVER terminal); Population sums
/// [`WorldState::lineage_population`] across all `(cell, slot)` (the conserved "one mortality field"
/// sole-death-owner closure, §5.6) — both grade the SAME closure axis as the other invariants.
fn arm_balance_constraints() -> Vec<Constraint> {
    let b = || Band::center(0.0, CONSERVATION_CLOSURE_TOL);
    vec![
        con("energy_arm_balance", ScalarSource::EnergyArmSum, b()),
        con(
            "angular_momentum_arm_balance",
            ScalarSource::AngularMomentumArmSum,
            b(),
        ),
        con("volatile_arm_balance", ScalarSource::VolatileArmSum, b()),
        con("carbon_arm_balance", ScalarSource::CarbonArmSum, b()),
        con("nitrogen_arm_balance", ScalarSource::NitrogenArmSum, b()),
        con(
            "deep_volatile_arm_balance",
            ScalarSource::DeepVolatileArmSum,
            b(),
        ),
        con("redox_arm_balance", ScalarSource::RedoxArmSum, b()),
        con(
            "phosphorus_arm_balance",
            ScalarSource::PhosphorusArmSum,
            b(),
        ),
        con(
            "population_arm_balance",
            ScalarSource::PopulationArmSum,
            b(),
        ),
    ]
}

/// Constraint builder.
fn con(id: &'static str, deciding_scalar: ScalarSource, band: Band) -> Constraint {
    Constraint {
        id,
        deciding_scalar,
        band,
    }
}

/// A reachability constraint: a one-sided `AtLeast` band `0.5 ± 0.5` (lower edge `0.0`) — the scalar
/// (an occupancy / fraction / indicator) need only be attainable; the solver fails only if it is wholly
/// unreachable over the lattice.
///
/// n2: the `center 0.5 / half_width 0.5` pair encodes "lower edge = `center - half_width` = 0.0 by
/// construction", so this region is identically `[0, ∞)` — the SAME region `Band::floor(0.0)` /
/// `depletion_terminal_floor` / `boom_bust_amplitude` spell with `Floor`. The `AtLeast`-centered
/// spelling is kept DELIBERATELY (not unified to `Floor`) because reachability is the canonical
/// one-sided-fraction sense and exercises the `BandSense::AtLeast` arm; the lower edge is documented
/// here so the two spellings are not read as a discrepancy.
fn reach(id: &'static str, deciding_scalar: ScalarSource) -> Constraint {
    con(
        id,
        deciding_scalar,
        Band::Center {
            center: 0.5,
            half_width: 0.5,
            sense: BandSense::AtLeast,
        },
    )
}

/// The conservation-CLOSURE tolerance band half-width for the arm-balance constraints (DECISIONS
/// D-029; PROVISIONAL, D-006 — grades band MEMBERSHIP, not a calibrated number; tightened at P5).
///
/// The arm-balance constraints grade the per-invariant conservation closure residual
/// (`|signed_total(final) − signed_total(initial)|` over the reduced-grid run), which is ≈ 0 for any
/// COMPLETED run: `step_with` asserts closure per committed transition to its `ε_tol` (L15/NF-2) or
/// aborts → the run never produces an outcome. The run-level residual is therefore the accumulation of
/// the per-transition round-off over `MACRO_TICK_BUDGET` committed steps, which sits FAR below this
/// band. `1e-3` is a defensible small CLOSURE tolerance at the throughput scale (the seeded biosphere's
/// per-tick conserved totals are O(1e3); `1e-3` is ~1e-6 RELATIVE) — tight enough that an INJECTED
/// non-closing residual (the non-vacuity test) FAILS the band, loose enough to absorb honest f64
/// round-off across the deep-time run. Distinct from the OLD `ARM_BALANCE_HALF_WIDTH = 1.0` Σ|arms|
/// magnitude band (the magnitude axis is deferred to P5 — D-029).
const CONSERVATION_CLOSURE_TOL: f64 = 1.0e-3;

/// The strict-positivity FLOOR for the leaky-accumulator drain levers (M7E-LEVERS zero-drain guard,
/// D-077/D-079). A leaky accumulator's closed-form ceiling is `r̄/λ`; `λ <= 0` makes it unbounded, so
/// the drain must be STRICTLY above 0. PROVISIONAL (D-006 — grades band MEMBERSHIP, not a calibrated
/// number): a tiny positive floor that REJECTS exactly the degenerate `drain == 0` (and any negative
/// drain — a sign error) while admitting every honest provisional drain (the smallest provisional
/// drain is `1e-2`, three orders of magnitude above this floor). NOT a tuned minimum drain rate; that
/// calibration is a P5 / T6 concern. The §5 `bounds_around` sweep keeps a provisional drain's lower
/// search bound at `provisional × (1 − SWEEP_FRAC) > 0`, so the live lattice never proposes a
/// zero/negative drain — the constraint is the EXPLICIT design-space statement of that invariant.
const DRAIN_FLOOR: f64 = 1.0e-12;

/// The F-M3-1 / D-030 `lip_catastrophe_rate` SUB-UNIT two-sided band: center [`LIP_CATASTROPHE_RATE_CENTER`]
/// `±` [`LIP_CATASTROPHE_RATE_HALF_WIDTH`] ⇒ admissible window `[0.20, 0.80]`. This TIGHTENS the former
/// un-failable `Band::center(0.5, 0.5)` = `[0, 1]` (which spanned the indicator's full reachable range,
/// so NEITHER a degenerate always-fire NOR a never-fire could ever violate it — the F-M3-1 finding) to a
/// genuine sub-unit window the WINDOWED averaged corpus rate ([`ScalarSource::CensusCatastropheRate`])
/// must land inside: a degenerate ALWAYS-fire corpus (`rate → 1.0`) lands ABOVE `0.80` and a NEVER-fire
/// corpus (`rate → 0.0`) lands BELOW `0.20` — BOTH now VIOLATE. The edges are placed with margin around a
/// "catastrophe is COMMON but not universal" calibration target (the realized seeded reduced-grid corpus
/// tips on a non-trivial MINORITY-to-majority of runs — the F-M3 measurement probe showed a per-seed
/// final-state catastrophe incidence of ~0.6 across the seed sample, so a windowed per-step average lands
/// comfortably inside `[0.20, 0.80]`). PROVISIONAL (D-006 — grades band MEMBERSHIP, not a calibrated
/// number); M7-CONSTANTS-FREEZE (T6) freezes the edges against the realized corpus windowed rate (D-071).
const LIP_CATASTROPHE_RATE_CENTER: f64 = 0.50;
/// Half-width of the F-M3-1 `lip_catastrophe_rate` sub-unit band (see [`LIP_CATASTROPHE_RATE_CENTER`]).
/// `0.30` ⇒ window `[0.20, 0.80]`, excluding BOTH degenerate extremes (`0.0` and `1.0`) with margin.
const LIP_CATASTROPHE_RATE_HALF_WIDTH: f64 = 0.30;

/// The F-M3-2 / D-030 `boom_bust_amplitude` MINIMUM-DEPTH floor: the standing LIVE-cohort population
/// oscillation amplitude (`max − min` over the per-tick `population_trace`, AC-P1-04) must be AT LEAST
/// this deep. This TIGHTENS the former `Band::floor(0.0)` (under which ANY oscillation — including a
/// numerically-flat `0.0` trace — vacuously passed, the F-M3-2 finding) to a calibrated minimum DEPTH so
/// a TOO-SHALLOW oscillation FAILS while a genuine endogenous boom-bust passes with margin. CALIBRATION:
/// the seeded reduced-grid biosphere realizes an amplitude of ~1.03 at the binding harness seed (the
/// F-M3 measurement probe: seed 7 → 1.027, other seeds 6.5–22.8), so `0.5` sits BELOW the realized depth
/// with comfortable margin (~0.53 at the tightest seed) while REJECTING a shallow/flat oscillation
/// (a `< 0.5` amplitude — e.g. demographic noise that never genuinely booms-and-busts). PROVISIONAL
/// (D-006 — grades band MEMBERSHIP); M7-CONSTANTS-FREEZE (T6) freezes it against the realized corpus.
const BOOM_BUST_MIN_DEPTH: f64 = 0.5;

/// PROVISIONAL census rarity floor `1/512` (the AC-P5-02 Intelligence + the AC-P5-03 mind-type per-
/// path floors, D-070). Grades MEMBERSHIP, not a calibrated number (D-006) — the realized binomial
/// lower-bound + family-wise correction (AC-P5-02 wording) is a downstream T4 concern; this row's
/// floor is the design-space statement that the extreme/path must clear at least this fraction.
/// M7-CONSTANTS-FREEZE (T6) freezes the calibrated floor-N against the realized corpus (D-071).
const FLOOR_1_OVER_512: f64 = 1.0 / 512.0;
/// PROVISIONAL census rarity floor `1/64` (the AC-P5-02 runaway/snowball/tectonic-mobile/-stagnant
/// floors, D-070). PROVISIONAL membership floor (D-006); calibrated by T6.
const FLOOR_1_OVER_64: f64 = 1.0 / 64.0;
/// PROVISIONAL census rarity floor `1/256` (the AC-P5-02 tectonic-episodic floor + the AC-P5-03
/// metabolic chemistry-proxy / foundation per-path floors, D-070). PROVISIONAL membership floor
/// (D-006); calibrated by T6.
const FLOOR_1_OVER_256: f64 = 1.0 / 256.0;

#[cfg(test)]
#[allow(
    clippy::float_cmp,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic
)]
mod tests {
    use super::*;
    use ages_world::WorldState;

    // ---------------- Band ----------------

    #[test]
    fn two_sided_band_membership_and_residual() {
        let b = Band::center(0.5, 0.1); // [0.4, 0.6]
        assert!(b.contains(0.5));
        assert!(b.contains(0.4));
        assert!(b.contains(0.6));
        assert!(!b.contains(0.3));
        assert!(!b.contains(0.7));
        assert_eq!(b.signed_residual(0.5), 0.0);
        // Above the upper edge → positive residual = distance past hi.
        assert!((b.signed_residual(0.7) - 0.1).abs() < 1e-12);
        // Below the lower edge → negative residual.
        assert!((b.signed_residual(0.3) - (-0.1)).abs() < 1e-12);
    }

    #[test]
    fn at_least_band_only_enforces_lower_edge() {
        let b = Band::Center {
            center: 0.5,
            half_width: 0.5,
            sense: BandSense::AtLeast,
        }; // lower edge 0.0
        assert!(b.contains(0.0));
        assert!(b.contains(5.0)); // above is fine
        assert!(!b.contains(-0.1)); // below the lower edge fails
        assert_eq!(b.signed_residual(100.0), 0.0);
        assert!(b.signed_residual(-0.1) < 0.0);
    }

    #[test]
    fn at_most_band_only_enforces_upper_edge() {
        let b = Band::Center {
            center: 0.5,
            half_width: 0.5,
            sense: BandSense::AtMost,
        }; // upper edge 1.0
        assert!(b.contains(1.0));
        assert!(b.contains(-5.0)); // below is fine
        assert!(!b.contains(1.1)); // above the upper edge fails
        assert_eq!(b.signed_residual(-5.0), 0.0);
        assert!(b.signed_residual(1.1) > 0.0);
    }

    #[test]
    fn floor_band_membership_and_residual() {
        let b = Band::floor(0.0);
        assert!(b.contains(0.0));
        assert!(b.contains(10.0));
        assert!(!b.contains(-1e-9));
        assert_eq!(b.signed_residual(5.0), 0.0);
        assert!(b.signed_residual(-2.0) < 0.0);
    }

    #[test]
    fn violation_magnitude_is_zero_iff_satisfied() {
        // Inside the band ⇒ magnitude 0; outside ⇒ the positive distance, regardless of edge/sign.
        let b = Band::center(0.5, 0.1); // [0.4, 0.6]
        assert_eq!(b.violation_magnitude(0.5), 0.0);
        assert!((b.violation_magnitude(0.7) - 0.1).abs() < 1e-12); // above
        assert!((b.violation_magnitude(0.3) - 0.1).abs() < 1e-12); // below — POSITIVE
    }

    #[test]
    fn signed_residual_negative_below_an_at_least_band_is_not_feasibility() {
        // M1: the trap. An AtLeast band violated from BELOW yields a NEGATIVE signed_residual, so a
        // solver deciding feasibility via `residual <= 0` would SILENTLY PASS a genuinely-violated
        // constraint. Membership (is_satisfied/contains) and the descent objective
        // (violation_magnitude) must agree on infeasibility while the raw residual is negative.
        let at_least = Band::Center {
            center: 0.5,
            half_width: 0.5,
            sense: BandSense::AtLeast,
        }; // admissible region [0.0, ∞)
        let below = -0.3_f64; // strictly below the lower edge 0.0
        assert!(
            at_least.signed_residual(below) < 0.0,
            "residual is NEGATIVE"
        );
        assert!(!at_least.is_satisfied(below), "is_satisfied == false");
        assert!(!at_least.contains(below), "contains == false");
        assert!(
            at_least.violation_magnitude(below) > 0.0,
            "violation_magnitude is POSITIVE"
        );
        // The trap made explicit: the raw `residual <= 0` predicate WRONGLY reports "feasible".
        assert!(
            at_least.signed_residual(below) <= 0.0,
            "the misleading `residual <= 0` would pass this violated constraint"
        );

        // Same trap on the `Floor` spelling of [0, ∞).
        let floor = Band::floor(0.0);
        assert!(floor.signed_residual(below) < 0.0);
        assert!(!floor.is_satisfied(below));
        assert!(floor.violation_magnitude(below) > 0.0);
    }

    #[test]
    fn constraint_violation_magnitude_tracks_membership() {
        // The Constraint pass-throughs (M1) agree: residual carries direction (diagnostic), while
        // violation_magnitude is the uniformly-positive descent objective; is_satisfied decides.
        let st = WorldState::with_dims(4, 0);
        let input = ScalarInput::from_state(&st);
        // Genesis activity is 0.0; require it land in [0.4, 0.6] (an AtLeast-from-below style miss).
        let con = Constraint {
            id: "probe",
            deciding_scalar: ScalarSource::Activity,
            band: Band::center(0.5, 0.1),
        };
        assert!(!con.is_satisfied(&input));
        assert!(
            con.residual(&input) < 0.0,
            "diagnostic residual is negative"
        );
        assert!(
            con.violation_magnitude(&input) > 0.0,
            "descent objective is positive"
        );
        // A satisfied constraint ⇒ both residual and magnitude are exactly 0.
        let con_ok = Constraint {
            id: "probe_ok",
            deciding_scalar: ScalarSource::Activity,
            band: Band::floor(0.0),
        };
        assert!(con_ok.is_satisfied(&input));
        assert_eq!(con_ok.residual(&input), 0.0);
        assert_eq!(con_ok.violation_magnitude(&input), 0.0);
    }

    // ---------------- DoF seed ----------------

    #[test]
    fn seed_has_exactly_71_section5_plus_emergence_dofs() {
        // The FROZEN §5 transcription is 71; M7E-LEVERS appends the registered emergence levers.
        assert_eq!(p1_seed_dofs().len(), 71 + EMERGENCE_DOF_COUNT);
        // The §5 subset (everything NOT an `emergence.*` row) is STILL exactly 71 — the M7 append did
        // not perturb the frozen transcription.
        let section5 = p1_seed_dofs()
            .into_iter()
            .filter(|d| !d.id.starts_with("emergence."))
            .count();
        assert_eq!(section5, 71, "the frozen §5 transcription stays 71");
    }

    #[test]
    fn per_owner_dof_counts_match_section_5_tables() {
        let dofs = p1_seed_dofs();
        // Count only the FROZEN §5 rows per owner (exclude the M7E-LEVERS `emergence.*` append, which
        // is owned by Life but is a SEPARATE M7 set, not a §5.6 row).
        let count = |o: Owner| {
            dofs.iter()
                .filter(|d| d.owner == o && !d.id.starts_with("emergence."))
                .count()
        };
        assert_eq!(count(Owner::Substrate), 8, "§5.0 substrate");
        assert_eq!(count(Owner::Star), 12, "§5.1 Star");
        assert_eq!(count(Owner::Interior), 9, "§5.2 Interior");
        assert_eq!(count(Owner::Climate), 17, "§5.3 Climate");
        assert_eq!(count(Owner::GeologyDeep), 5, "§5.4 Geology-deep");
        assert_eq!(count(Owner::GeologySurface), 10, "§5.5 Geology-surface");
        assert_eq!(count(Owner::Life), 10, "§5.6 Life");
        // The M7E-LEVERS emergence append: EMERGENCE_DOF_COUNT live `emergence.*` rows — 22 Life-owned
        // (the R0..R5 ladder + persistence/recycle levers + the M7-CIV-SURPLUS-GPP D-094 GAP A
        // maintenance-floor + surplus-scale levers the Civilizations engine reads) PLUS 1 Star-owned
        // (M7-WORLD-LUMINOSITY-SPREAD, D-096 — the per-world luminosity spread the Star engine reads) PLUS
        // 1 Climate-owned (M7-CLIMATE-BISTABILITY, D-097 — the bistable feedback gain the Climate engine
        // reads). All carry the `emergence.` id prefix, so they are excluded from the per-engine §5 counts
        // above by `count`.
        let emergence = dofs
            .iter()
            .filter(|d| d.id.starts_with("emergence."))
            .count();
        assert_eq!(
            emergence, EMERGENCE_DOF_COUNT,
            "M7E-LEVERS emergence levers"
        );
        // The Star-owned emergence row (D-096) is the SINGLE non-Life emergence DoF.
        let star_emergence = dofs
            .iter()
            .filter(|d| d.id.starts_with("emergence.") && d.owner == Owner::Star)
            .count();
        assert_eq!(star_emergence, 1, "D-096 luminosity_spread is Star-owned");
    }

    #[test]
    fn live_table_field_subset_is_substrate_plus_emergence_rows() {
        let dofs = p1_seed_dofs();
        // The genuine, solver-actuatable ConstantsTable levers are EXACTLY the §5.0 substrate rows
        // PLUS the M7E-LEVERS `emergence.*` rows (the M7 promotion — contra D-028's inert-lever risk).
        for d in &dofs {
            let expected_live = d.owner == Owner::Substrate || d.id.starts_with("emergence.");
            assert_eq!(
                d.actuation.is_live(),
                expected_live,
                "DoF {} live/source split must match Substrate-or-emergence ownership",
                d.id
            );
        }
        let live_count = dofs.iter().filter(|d| d.actuation.is_live()).count();
        assert_eq!(
            live_count,
            8 + EMERGENCE_DOF_COUNT,
            "the 8 substrate levers + the registered emergence levers are live"
        );
    }

    #[test]
    fn every_live_dof_carries_a_table_field_selector() {
        for d in p1_seed_dofs().iter().filter(|d| d.actuation.is_live()) {
            assert!(
                d.actuation.table_field().is_some(),
                "live DoF {} must carry a TableField",
                d.id
            );
        }
    }

    #[test]
    fn provisional_value_lies_within_search_bounds() {
        for d in p1_seed_dofs() {
            let (lo, hi) = d.search_bounds;
            assert!(
                lo <= d.provisional_value && d.provisional_value <= hi,
                "DoF {} provisional {} outside bounds ({lo}, {hi})",
                d.id,
                d.provisional_value
            );
        }
    }

    #[test]
    fn dof_ids_are_unique() {
        let dofs = p1_seed_dofs();
        for (i, a) in dofs.iter().enumerate() {
            for b in &dofs[i + 1..] {
                assert_ne!(a.id, b.id, "duplicate DoF id {}", a.id);
            }
        }
    }

    // ---------------- TableField perturbation (the solver's actuation contract) ----------------

    #[test]
    fn live_table_field_perturbation_round_trips_through_read() {
        let table = ConstantsTable::provisional();
        for d in p1_seed_dofs() {
            if let Some(field) = d.actuation.table_field() {
                // read of the provisional table matches the seed's provisional value.
                assert_eq!(
                    field.read(&table),
                    d.provisional_value,
                    "field {field:?} read != seed provisional for {}",
                    d.id
                );
                // perturbing to a new value then reading it back yields that value (float fields).
                let target = d.provisional_value + 0.123_45;
                let perturbed = field.perturbed(&table, target);
                // n_sub / caps round to integers; the float-valued fields recover exactly.
                let got = field.read(&perturbed);
                match field {
                    TableField::NSub(_) | TableField::Cap(_) => {
                        assert_eq!(got, target.round());
                    }
                    _ => assert_eq!(got, target),
                }
            }
        }
    }

    #[test]
    fn perturbation_changes_the_table_fingerprint() {
        let table = ConstantsTable::provisional();
        let base_fp = table.constants_content_fingerprint();
        let perturbed = TableField::PriorSpread.perturbed(&table, 9.9);
        assert_ne!(base_fp, perturbed.constants_content_fingerprint());
    }

    #[test]
    fn f64_to_u32_is_total_and_clamps() {
        assert_eq!(f64_to_u32(f64::NAN), 0);
        assert_eq!(f64_to_u32(-5.0), 0);
        assert_eq!(f64_to_u32(f64::INFINITY), u32::MAX);
        assert_eq!(f64_to_u32(1e30), u32::MAX);
        assert_eq!(f64_to_u32(2.4), 2);
        assert_eq!(f64_to_u32(2.6), 3);
    }

    #[test]
    fn cap_field_read_matches_table() {
        let caps = ConstantsTable::provisional().caps;
        assert_eq!(CapField::FigureCap.read(&caps), 512);
        assert_eq!(CapField::MaxEdges.read(&caps), 4096);
        assert_eq!(CapField::NBins.read(&caps), 32);
    }

    #[test]
    fn every_cap_field_round_trips_read_then_write() {
        // Exercise all seven cap arms (the seed only uses FigureCap) — read the provisional value,
        // perturb it, and confirm the read-back matches (read/write are inverse mappings).
        let table = ConstantsTable::provisional();
        for cap in [
            CapField::HLiveHypotheses,
            CapField::KLineageSlots,
            CapField::MaxNodes,
            CapField::MaxEdges,
            CapField::MaxDerivedChannels,
            CapField::FigureCap,
            CapField::NBins,
        ] {
            let field = TableField::Cap(cap);
            let before = field.read(&table);
            let perturbed = field.perturbed(&table, before + 7.0);
            assert_eq!(field.read(&perturbed), before + 7.0);
        }
    }

    #[test]
    fn every_table_field_read_and_perturb_covers_all_arms() {
        // Exercise the array-field arms the seed does not directly use (gate-band half-width, the
        // other lambda / hysteresis indices) so read + perturbed are total over the whole enum.
        let table = ConstantsTable::provisional();
        for field in [
            TableField::GateBandCenter(3),
            TableField::GateBandHalfWidth(0),
            TableField::Lambda(0),
            TableField::HysteresisWidth(3),
        ] {
            let before = field.read(&table);
            let perturbed = field.perturbed(&table, before + 0.01);
            assert_eq!(field.read(&perturbed), (before + 0.01));
        }
        // The integer-valued n_sub arm rounds to nearest (here +2.0 to land on a fresh integer).
        let nsub = TableField::NSub(0);
        let perturbed = nsub.perturbed(&table, nsub.read(&table) + 2.0);
        assert_eq!(nsub.read(&perturbed), nsub.read(&table) + 2.0);
        // Out-of-range array indices are total: read → 0.0 default, perturbed → unchanged table.
        let oor = TableField::Lambda(99);
        assert_eq!(oor.read(&table), 0.0);
        assert_eq!(oor.perturbed(&table, 5.0), table);
        assert_eq!(TableField::GateBandCenter(99).read(&table), 0.0);
        assert_eq!(TableField::GateBandHalfWidth(99).read(&table), 0.0);
        assert_eq!(TableField::HysteresisWidth(99).read(&table), 0.0);
        assert_eq!(TableField::NSub(99).read(&table), 0.0);
    }

    #[test]
    fn invariant_covers_all_arm_balance_readers() {
        assert_eq!(
            ScalarSource::AngularMomentumArmSum.invariant(),
            Some(Invariant::AngularMomentum)
        );
        assert_eq!(
            ScalarSource::CarbonArmSum.invariant(),
            Some(Invariant::Carbon)
        );
        assert_eq!(
            ScalarSource::NitrogenArmSum.invariant(),
            Some(Invariant::Nitrogen)
        );
    }

    #[test]
    fn bounds_around_orders_endpoints_for_negative_values() {
        // A negative provisional value still yields an ordered (lo, hi) interval (the swap branch).
        let (lo, hi) = bounds_around(-4.0);
        assert!(lo <= hi);
        assert_eq!((lo, hi), (-6.0, -2.0));
    }

    // ---------------- ScalarSource readers (pure, deterministic) ----------------

    #[test]
    fn genesis_readers_are_total_and_zeroed() {
        let st = WorldState::with_dims(8, 0);
        let input = ScalarInput::from_state(&st);
        // Genesis: Temperate climate, Stagnant tectonics, no catastrophe, zero arms/activity.
        assert_eq!(ScalarSource::RunawayFraction.evaluate(&input), 0.0);
        assert_eq!(ScalarSource::SnowballFraction.evaluate(&input), 0.0);
        assert_eq!(ScalarSource::TectonicStagnant.evaluate(&input), 1.0);
        assert_eq!(ScalarSource::TectonicEpisodic.evaluate(&input), 0.0);
        assert_eq!(ScalarSource::TectonicMobile.evaluate(&input), 0.0);
        assert_eq!(ScalarSource::Activity.evaluate(&input), 0.0);
        assert_eq!(ScalarSource::CatastropheRate.evaluate(&input), 0.0);
        assert_eq!(ScalarSource::EnergyArmSum.evaluate(&input), 0.0);
        assert_eq!(ScalarSource::AngularMomentumArmSum.evaluate(&input), 0.0);
        assert_eq!(ScalarSource::VolatileArmSum.evaluate(&input), 0.0);
        assert_eq!(ScalarSource::CarbonArmSum.evaluate(&input), 0.0);
        assert_eq!(ScalarSource::NitrogenArmSum.evaluate(&input), 0.0);
        assert_eq!(ScalarSource::DeepVolatileArmSum.evaluate(&input), 0.0);
        assert_eq!(ScalarSource::RedoxArmSum.evaluate(&input), 0.0);
        // MINOR-2 / MINOR-3: the two new arm-balance readers are total and zeroed at genesis.
        // Phosphorus reads nutrient() (available↔buried, never terminal); Population sums
        // lineage_population() over all (cell, slot).
        assert_eq!(ScalarSource::PhosphorusArmSum.evaluate(&input), 0.0);
        assert_eq!(ScalarSource::PopulationArmSum.evaluate(&input), 0.0);
        // Genesis lineage population is seeded to 0.0 everywhere.
        assert_eq!(ScalarSource::MinLineagePopulation.evaluate(&input), 0.0);
    }

    #[test]
    fn readers_are_deterministic_for_the_same_state() {
        let st = WorldState::with_dims(4, 0);
        let input = ScalarInput::from_state(&st);
        for src in [
            ScalarSource::RunawayFraction,
            ScalarSource::TectonicStagnant,
            ScalarSource::CarbonArmSum,
            ScalarSource::QuiescentSpan,
        ] {
            assert_eq!(src.evaluate(&input), src.evaluate(&input));
        }
    }

    #[test]
    fn empty_grid_readers_do_not_panic() {
        let st = WorldState::with_dims(0, 0);
        let input = ScalarInput::from_state(&st);
        // No cells / no slots: fractions are 0, min-population falls back to 0.
        assert_eq!(ScalarSource::RunawayFraction.evaluate(&input), 0.0);
        assert_eq!(ScalarSource::MinLineagePopulation.evaluate(&input), 0.0);
    }

    #[test]
    fn boom_bust_amplitude_reads_the_population_trace() {
        let st = WorldState::with_dims(2, 0);
        let trace = [1.0_f64, 5.0, 2.0, 8.0, 3.0];
        let input = ScalarInput {
            state: &st,
            population_trace: &trace,
            activity_trace: &[],
            stub_params: &[],
            conservation_residual: &[],
            census: None,
        };
        // amplitude = max - min = 8 - 1 = 7.
        assert_eq!(ScalarSource::BoomBustAmplitude.evaluate(&input), 7.0);
        // Empty / single-sample trace → 0 (no oscillation observable).
        let input0 = ScalarInput::from_state(&st);
        assert_eq!(ScalarSource::BoomBustAmplitude.evaluate(&input0), 0.0);
    }

    #[test]
    fn quiescent_span_uses_min_activity_band_then_falls_back() {
        let st = WorldState::with_dims(2, 0);
        // The window's MINIMUM activity sits within the quiescent band (a sample below 0.1, even
        // though the world later ramps up) ⇒ a quiescent span was reachable.
        let trace = [0.7_f64, 0.05, 0.3];
        let input = ScalarInput {
            state: &st,
            population_trace: &[],
            activity_trace: &trace,
            stub_params: &[],
            conservation_residual: &[],
            census: None,
        };
        assert_eq!(ScalarSource::QuiescentSpan.evaluate(&input), 1.0);

        // A monotone-non-decreasing trace whose MIN is exactly the band edge is still quiescent
        // (`<=`) — the key robustness fix: `0.1` (the band edge), never `0.0`, can mark quiescence.
        let edge = [QUIESCENT_ACTIVITY_MAX, 0.4, 1.0];
        let input_edge = ScalarInput {
            state: &st,
            population_trace: &[],
            activity_trace: &edge,
            stub_params: &[],
            conservation_residual: &[],
            census: None,
        };
        assert_eq!(ScalarSource::QuiescentSpan.evaluate(&input_edge), 1.0);

        // A trace that tipped at tick 0 and stayed above the band (the OLD `<= 0` reader would have
        // declared this PERMANENTLY non-quiescent even at activity 0.5; the band agrees here that it
        // is non-quiescent, but the EDGE case above proves the band — not `0` — is what matters).
        let busy = [0.7_f64, 0.5, 0.3];
        let input_busy = ScalarInput {
            state: &st,
            population_trace: &[],
            activity_trace: &busy,
            stub_params: &[],
            conservation_residual: &[],
            census: None,
        };
        assert_eq!(ScalarSource::QuiescentSpan.evaluate(&input_busy), 0.0);

        // A non-finite sample neither lowers the min nor panics (total — NF-7): min over {NaN, 0.5}
        // is 0.5 (> band) ⇒ non-quiescent.
        let with_nan = [f64::NAN, 0.5_f64];
        let input_nan = ScalarInput {
            state: &st,
            population_trace: &[],
            activity_trace: &with_nan,
            stub_params: &[],
            conservation_residual: &[],
            census: None,
        };
        assert_eq!(ScalarSource::QuiescentSpan.evaluate(&input_nan), 0.0);

        // Empty trace → single-sample fallback (genesis is catastrophe-free ⇒ 1.0).
        let input_fallback = ScalarInput::from_state(&st);
        assert_eq!(ScalarSource::QuiescentSpan.evaluate(&input_fallback), 1.0);
    }

    // ---------------- Mutation kills (M3 / DECISIONS D-005) ----------------

    #[test]
    fn signed_residual_floor_subtracts_min_below_a_nonzero_floor() {
        // KILLS ledger.rs:445 `- -> +` and `- -> /` in `Band::signed_residual`. The pre-existing
        // tests all used `Band::floor(0.0)`, where `scalar - 0.0 == scalar + 0.0` and `scalar / 0.0`
        // diverges harmlessly — so a sign/op flip on `scalar - min` was invisible. A floor with a
        // NON-ZERO `min` and a scalar strictly below it pins the exact residual `scalar - min`:
        // `-` gives -3.0, `+` would give +7.0, `/` would give 0.4. All three are distinguishable.
        let floor = Band::floor(5.0);
        // 2 - 5 == -3.0; NOT 2 + 5 (= 7.0) and NOT 2 / 5 (= 0.4).
        assert_eq!(floor.signed_residual(2.0), -3.0);
        // The same exactness carries to the violation magnitude (|residual|).
        assert_eq!(floor.violation_magnitude(2.0), 3.0);
    }

    #[test]
    fn min_lineage_population_returns_the_minimum_over_seeded_slots() {
        // KILLS ledger.rs:743 `< -> >` and `< -> ==` in `min_lineage_population`. Seed a multi-cell,
        // multi-slot biosphere with a known spread; the function must return the MINIMUM. `>` would
        // return the maximum; `==` never updates the `+INFINITY` accumulator (no value equals +∞),
        // so the non-finite fallback yields 0.0 — both differ from the true min of -2.0.
        let mut st = WorldState::with_dims(2, 0);
        assert!(st.seed_lineage_population(0, 0, 3.0));
        assert!(st.seed_lineage_population(0, 1, -2.0)); // the minimum
        assert!(st.seed_lineage_population(1, 0, 5.0));
        // All other slots are genesis 0.0 (> -2.0), so the min is the seeded -2.0.
        assert_eq!(min_lineage_population(&st), -2.0);
    }

    #[test]
    fn population_arm_sum_accumulates_absolute_magnitudes() {
        // KILLS ledger.rs:766 `+= -> -=` and `+= -> *=` in `population_arm_sum`. Seed a known spread
        // (including a negative, whose |value| contributes); the sum over all (cell, slot) must be
        // Σ|value| = |3| + |-2| + |5| = 10.0. `-=` would give -10.0 (and, starting from 0.0,
        // accumulate negatively); `*=` starting from 0.0 stays 0.0 (a constant-zero collapse).
        let mut st = WorldState::with_dims(2, 0);
        assert!(st.seed_lineage_population(0, 0, 3.0));
        assert!(st.seed_lineage_population(0, 1, -2.0));
        assert!(st.seed_lineage_population(1, 0, 5.0));
        assert_eq!(population_arm_sum(&st), 10.0);
    }

    #[test]
    fn trace_amplitude_is_nonzero_for_a_two_sample_trace() {
        // KILLS ledger.rs:777 `< -> ==` and `< -> <=` in `trace_amplitude`'s `trace.len() < 2`
        // early-return guard. A LEN-2 trace with a real peak-to-trough must compute amplitude
        // `max - min`; both mutants (`len() == 2` and `len() <= 2`) take the early `return 0.0`
        // branch for a 2-element trace, producing 0.0 instead of the true 4.0.
        assert_eq!(trace_amplitude(&[1.0, 5.0]), 4.0);
        // A single sample genuinely has no observable oscillation (the guard fires for both
        // original and mutants) → 0.0, so the kill rests on the LEN-2 case above.
        assert_eq!(trace_amplitude(&[7.0]), 0.0);
    }

    #[test]
    fn trace_amplitude_rejects_a_single_infinite_extreme() {
        // KILLS ledger.rs:790 `&& -> ||` in `trace_amplitude`'s finiteness guard. A trace where
        // exactly ONE extreme is infinite (`hi = +∞`, `lo = 5.0`) must return 0.0 (the result is
        // not well-defined). The original `lo.is_finite() && hi.is_finite()` is false → 0.0; the
        // `||` mutant is true → returns `hi - lo == +∞`, an observable divergence.
        let amp = trace_amplitude(&[5.0, f64::INFINITY]);
        assert_eq!(amp, 0.0);
        assert!(amp.is_finite());
    }

    #[test]
    fn quiescent_span_empty_trace_fallback_subtracts_catastrophe_indicator() {
        // KILLS ledger.rs:817 `- -> +` in `quiescent_span`'s empty-trace fallback
        // `1.0 - indicator(catastrophe_open)`. With `catastrophe_open == true` the indicator is 1.0:
        // the original returns 1.0 - 1.0 = 0.0 (NOT quiescent), the `+` mutant returns 1.0 + 1.0 = 2.0.
        // (With `catastrophe_open == false` both give 1.0, so the open-catastrophe state is required.)
        let mut st = WorldState::with_dims(2, 0);
        // D-092: catastrophe_open is now DERIVED — drive it true via the persistent Runaway climate
        // mode (one of the accessor's three disjuncts) instead of a stored flag.
        st.climate_mode = ClimateMode::Runaway;
        assert!(st.catastrophe_open());
        let input = ScalarInput::from_state(&st); // empty activity_trace → the fallback path
        assert_eq!(ScalarSource::QuiescentSpan.evaluate(&input), 0.0);
    }

    #[test]
    fn invariant_labels_the_arm_balance_readers() {
        assert_eq!(
            ScalarSource::EnergyArmSum.invariant(),
            Some(Invariant::Energy)
        );
        assert_eq!(
            ScalarSource::VolatileArmSum.invariant(),
            Some(Invariant::Volatile(SpeciesId(0)))
        );
        assert_eq!(
            ScalarSource::DeepVolatileArmSum.invariant(),
            Some(Invariant::Volatile(SpeciesId(1)))
        );
        assert_eq!(
            ScalarSource::RedoxArmSum.invariant(),
            Some(Invariant::Redox)
        );
        assert_eq!(ScalarSource::Activity.invariant(), None);
    }

    // ---------------- Constraints + Ledger ----------------

    #[test]
    fn p1_seed_constraints_are_satisfied_at_genesis() {
        // Genesis state: zero arms (closure ≈ 0), quiescent, stagnant, temperate. The reachability /
        // floor / arm-balance bands are all satisfied by this baseline (the membership the seed grades).
        //
        // The state is built via `from_header(provisional)` — the REALISTIC committed t=0 state the
        // solver actually evaluates against (NOT a bare `with_dims`): `from_header` mirrors the
        // PROVISIONAL emergence drains (1e-2 ≫ DRAIN_FLOOR) into `WorldState`, so the M7E-LEVERS
        // drain-floor constraints (D-077/D-079) are satisfied. A bare `with_dims` world leaves the
        // drain mirrors at their genesis-0 NEUTRAL default (OD-7), which would correctly VIOLATE the
        // drain-floor guard — the zero-drain region the guard exists to REJECT (proven in
        // `drain_floor_constraint_rejects_zero_drain` below). The hazard accumulators stay genesis-zero
        // either way, so every other axis (reachability / boom-bust / quiescent / closure) is unchanged.
        let c = ConstantsTable::provisional();
        // `reduced_header` clamps the grid to REDUCED_N_CELLS (8) while fingerprinting the FULL table —
        // the exact header the driver/solver build from, sized cheaply for a unit test.
        let header = crate::driver::reduced_header(&c, 7);
        let st = WorldState::from_header(&header);
        let input = ScalarInput::from_state(&st);
        for con in p1_seed_constraints() {
            // The M7-LEDGER-CENSUS-AXES rows (AC-P5-01/02/03) grade a SUPPLIED corpus
            // [`CensusSummary`], NOT a single committed genesis state. With `census == None` their
            // deciding scalar is the `f64::NAN` "ungraded" sentinel, which every `Band` treats as
            // VACUOUSLY SATISFIED (so a non-census solve is unperturbed, D-081) — they pass here
            // trivially. We ASSERT that explicitly (not skip it) so the vacuous-pass invariant is
            // pinned; the genuine fed-corpus grading lives in the census-axis tests below.
            if is_census_axis_constraint(&con) {
                assert!(
                    con.is_satisfied(&input),
                    "an UNFED census axis must be vacuously satisfied (NAN sentinel): {}",
                    con.id
                );
                continue;
            }
            assert!(
                con.is_satisfied(&input),
                "genesis must satisfy seed constraint {}: scalar={}",
                con.id,
                con.scalar(&input)
            );
        }
    }

    /// True iff `con`'s deciding scalar is one of the M7-LEDGER-CENSUS-AXES census-driven readers
    /// (AC-P5-01/02/03) — used to scope the genesis-satisfaction sweep, which grades single-state
    /// readers only (the census readers need a supplied [`CensusSummary`], D-081).
    fn is_census_axis_constraint(con: &Constraint) -> bool {
        matches!(
            con.deciding_scalar,
            ScalarSource::CensusClassFraction(_)
                | ScalarSource::CensusExtremeFloor(_)
                | ScalarSource::CensusPathParity(_)
                // F-M3-1: the tightened lip_catastrophe_rate axis is ALSO census-fed (windowed
                // averaged rate, NAN-ungraded with no corpus — D-081), so it belongs to the
                // census-graded group the single-state genesis sweep skips.
                | ScalarSource::CensusCatastropheRate
        )
    }

    #[test]
    fn constraint_residual_is_zero_iff_satisfied() {
        let st = WorldState::with_dims(4, 0);
        let input = ScalarInput::from_state(&st);
        let con = Constraint {
            id: "probe",
            deciding_scalar: ScalarSource::Activity,
            band: Band::center(0.5, 0.1),
        };
        // Genesis activity is 0.0, outside [0.4, 0.6] ⇒ a negative residual, not satisfied.
        assert!(!con.is_satisfied(&input));
        assert!(con.residual(&input) < 0.0);
    }

    // ---------------- M7-LEDGER-CENSUS-AXES (AC-P5-01/02/03) ----------------

    /// A hand-built passing census summary the AC-P5-01/02/03 rows are all satisfied against.
    /// (HONEST post-thermostat D-070 centers/floors. NOTE: the REAL corpus partitions to 1.0 —
    /// Dead/Frozen/Boiled/Microbial are a total `OutcomeClass` partition. This TEST summary uses the
    /// band centers, which sum to ≈1.0, purely to exercise each per-band MEMBERSHIP in isolation; the
    /// rows grade per-class membership, not the sum, so the exact sum is an artifact of the fixture,
    /// not a model claim. The point: each graded class lands IN its band.)
    fn passing_summary() -> CensusSummary {
        let mut s = CensusSummary {
            corpus_size: 512,
            // F-M3-1: a windowed catastrophe rate INSIDE the [0.20, 0.80] sub-unit band (neither
            // degenerate extreme) — the lip_catastrophe_rate axis is satisfied by this passing corpus.
            catastrophe_rate: 0.50,
            ..CensusSummary::default()
        };
        s.class_fraction[CensusOutcomeClass::Dead.index()] = 0.30;
        s.class_fraction[CensusOutcomeClass::Frozen.index()] = 0.28;
        s.class_fraction[CensusOutcomeClass::Boiled.index()] = 0.25;
        s.class_fraction[CensusOutcomeClass::Microbial.index()] = 0.18;
        for e in CensusExtreme::ALL {
            // Comfortably above every provisional floor (max floor is 1/64 ≈ 0.0156).
            s.extreme_fraction[e.index()] = 0.05;
        }
        for p in CensusPath::ALL {
            s.path_fraction[p.index()] = 0.05;
        }
        s
    }

    #[test]
    fn local_index_enums_have_distinct_stable_indices() {
        // The index ↔ class/extreme/path mapping the harness fills the arrays by is a bijection onto
        // 0..COUNT (no collisions), so each coordinate is independently addressable.
        let cidx: Vec<usize> = CensusOutcomeClass::ALL.iter().map(|c| c.index()).collect();
        assert_eq!(cidx, (0..CensusOutcomeClass::COUNT).collect::<Vec<_>>());
        let eidx: Vec<usize> = CensusExtreme::ALL.iter().map(|e| e.index()).collect();
        assert_eq!(eidx, (0..CensusExtreme::COUNT).collect::<Vec<_>>());
        let pidx: Vec<usize> = CensusPath::ALL.iter().map(|p| p.index()).collect();
        assert_eq!(pidx, (0..CensusPath::COUNT).collect::<Vec<_>>());
    }

    #[test]
    fn census_readers_project_the_supplied_summary() {
        // Each new ScalarSource reads its keyed fraction off a hand-built summary EXACTLY.
        let mut s = CensusSummary::default();
        s.class_fraction[CensusOutcomeClass::Microbial.index()] = 0.18;
        s.extreme_fraction[CensusExtreme::Intelligence.index()] = 0.004;
        s.path_fraction[CensusPath::MindDiffuse.index()] = 0.07;
        let st = WorldState::with_dims(4, 0);
        let input = ScalarInput::from_state_with_census(&st, &s);
        assert_eq!(
            ScalarSource::CensusClassFraction(CensusOutcomeClass::Microbial).evaluate(&input),
            0.18
        );
        assert_eq!(
            ScalarSource::CensusExtremeFloor(CensusExtreme::Intelligence).evaluate(&input),
            0.004
        );
        assert_eq!(
            ScalarSource::CensusPathParity(CensusPath::MindDiffuse).evaluate(&input),
            0.07
        );
        // An unfed coordinate reads 0.0 (the array default — "never observed").
        assert_eq!(
            ScalarSource::CensusClassFraction(CensusOutcomeClass::Dead).evaluate(&input),
            0.0
        );
    }

    #[test]
    fn census_readers_return_nan_ungraded_sentinel_with_no_summary() {
        // With `census == None` every census reader returns the documented NAN ungraded sentinel
        // (so a non-census solve is unaffected — D-081). NAN ⇒ every Band is vacuously satisfied.
        let st = WorldState::with_dims(4, 0);
        let input = ScalarInput::from_state(&st);
        for src in [
            ScalarSource::CensusClassFraction(CensusOutcomeClass::Dead),
            ScalarSource::CensusExtremeFloor(CensusExtreme::Intelligence),
            ScalarSource::CensusPathParity(CensusPath::MindHive),
            // F-M3-1: the windowed lip-catastrophe reader is ALSO NAN-ungraded with no corpus.
            ScalarSource::CensusCatastropheRate,
        ] {
            assert!(src.evaluate(&input).is_nan(), "{src:?} ungraded ⇒ NAN");
        }
        // Every census constraint is vacuously satisfied when unfed (the non-perturbation invariant).
        for con in p1_seed_constraints()
            .into_iter()
            .filter(is_census_axis_constraint)
        {
            assert!(
                con.is_satisfied(&input),
                "unfed census axis must be vacuously satisfied: {}",
                con.id
            );
            assert_eq!(
                con.violation_magnitude(&input),
                0.0,
                "unfed census axis must contribute zero violation: {}",
                con.id
            );
        }
    }

    #[test]
    fn ac_p5_01_class_band_violates_outside_satisfies_inside() {
        // AC-P5-01: a class fraction OUTSIDE its target band VIOLATES (signed residual non-zero);
        // inside satisfies. Probe the Dead band (0.30 ± 0.15 ⇒ [0.15, 0.45]).
        let st = WorldState::with_dims(4, 0);
        let dead = ScalarSource::CensusClassFraction(CensusOutcomeClass::Dead);
        let con = con("dead", dead, Band::center(0.30, 0.15));

        let mut inside = CensusSummary::default();
        inside.class_fraction[CensusOutcomeClass::Dead.index()] = 0.35;
        let inside_in = ScalarInput::from_state_with_census(&st, &inside);
        assert!(con.is_satisfied(&inside_in));
        assert_eq!(con.residual(&inside_in), 0.0);

        let mut too_few = CensusSummary::default();
        too_few.class_fraction[CensusOutcomeClass::Dead.index()] = 0.05; // below the band
        let few_in = ScalarInput::from_state_with_census(&st, &too_few);
        assert!(!con.is_satisfied(&few_in));
        assert!(
            con.residual(&few_in) < 0.0,
            "below the band ⇒ negative residual"
        );

        let mut too_many = CensusSummary::default();
        too_many.class_fraction[CensusOutcomeClass::Dead.index()] = 0.90; // above the band
        let many_in = ScalarInput::from_state_with_census(&st, &too_many);
        assert!(!con.is_satisfied(&many_in));
        assert!(
            con.residual(&many_in) > 0.0,
            "above the band ⇒ positive residual"
        );
    }

    #[test]
    fn ac_p5_02_extreme_floor_violates_below_satisfies_at_or_above() {
        // AC-P5-02: a named extreme BELOW its rarity floor VIOLATES (Band::Floor); at/above
        // satisfies. INCLUDES the Intelligence floor (now reachable, D-070/D-082).
        let st = WorldState::with_dims(4, 0);
        let intel = ScalarSource::CensusExtremeFloor(CensusExtreme::Intelligence);
        let con = con("intel", intel, Band::floor(FLOOR_1_OVER_512));

        // Below the floor (corpus reached intelligence 0 times) ⇒ violated.
        let zero = CensusSummary::default(); // intelligence_fraction == 0.0
        let zero_in = ScalarInput::from_state_with_census(&st, &zero);
        assert!(!con.is_satisfied(&zero_in), "0 < 1/512 ⇒ floor violated");
        assert!(con.violation_magnitude(&zero_in) > 0.0);

        // Exactly AT the floor (1/512) ⇒ satisfied (inclusive floor).
        let mut at = CensusSummary::default();
        at.extreme_fraction[CensusExtreme::Intelligence.index()] = FLOOR_1_OVER_512;
        let at_in = ScalarInput::from_state_with_census(&st, &at);
        assert!(con.is_satisfied(&at_in), "at the floor ⇒ satisfied");

        // Above the floor ⇒ satisfied.
        let mut above = CensusSummary::default();
        above.extreme_fraction[CensusExtreme::Intelligence.index()] = 0.05;
        let above_in = ScalarInput::from_state_with_census(&st, &above);
        assert!(con.is_satisfied(&above_in));
    }

    #[test]
    fn ac_p5_03_each_path_graded_on_its_own_coordinate() {
        // AC-P5-03: per-path parity — a STARVED path violates its OWN floor INDEPENDENTLY while the
        // others pass (no path is structurally easier; the ensemble can't funnel onto one route).
        let st = WorldState::with_dims(4, 0);
        // Every path comfortably above its floor EXCEPT MindHive, which is starved to 0.
        let mut s = CensusSummary::default();
        for p in CensusPath::ALL {
            s.path_fraction[p.index()] = 0.05;
        }
        s.path_fraction[CensusPath::MindHive.index()] = 0.0; // starved on ONE coordinate only
        let input = ScalarInput::from_state_with_census(&st, &s);

        let cons = census_path_parity_constraints();
        let hive = cons
            .iter()
            .find(|c| c.deciding_scalar == ScalarSource::CensusPathParity(CensusPath::MindHive))
            .expect("hive path constraint present");
        assert!(
            !hive.is_satisfied(&input),
            "the starved MindHive path must violate its OWN floor"
        );
        // EVERY OTHER path constraint is still satisfied — the starvation is isolated to its coord.
        for c in &cons {
            if c.deciding_scalar == ScalarSource::CensusPathParity(CensusPath::MindHive) {
                continue;
            }
            assert!(
                c.is_satisfied(&input),
                "a non-starved path must NOT fail because another path is starved: {}",
                c.id
            );
        }
    }

    /// The `lip_catastrophe_rate` / `boom_bust_amplitude` row, looked up by id from the real
    /// `p1_seed_constraints()` (so the NON-VACUITY tests grade the SHIPPING band, not a hand-rebuilt
    /// copy).
    fn seed_constraint(id: &str) -> Constraint {
        p1_seed_constraints()
            .into_iter()
            .find(|c| c.id == id)
            .expect("constraint present in p1_seed_constraints")
    }

    #[test]
    fn fm3_1_lip_catastrophe_rate_band_fails_both_degenerate_extremes() {
        // F-M3-1 / D-030 NON-VACUITY: the tightened lip_catastrophe_rate axis (a SUB-UNIT two-sided
        // band [0.20, 0.80] on the WINDOWED averaged corpus rate) genuinely FAILS a degenerate corpus
        // at BOTH extremes, where the former un-failable [0,1] band could fail NEITHER.
        let st = WorldState::with_dims(4, 0);
        let con = seed_constraint("lip_catastrophe_rate");
        assert_eq!(con.deciding_scalar, ScalarSource::CensusCatastropheRate);

        // Degenerate NEVER-fire corpus (windowed rate 0.0) ⇒ below the band ⇒ VIOLATED.
        let never = CensusSummary {
            catastrophe_rate: 0.0,
            ..CensusSummary::default()
        };
        let never_in = ScalarInput::from_state_with_census(&st, &never);
        assert!(
            !con.is_satisfied(&never_in),
            "a NEVER-fire corpus (rate 0.0) must VIOLATE the sub-unit lip band"
        );
        assert!(con.violation_magnitude(&never_in) > 0.0);

        // Degenerate ALWAYS-fire corpus (windowed rate 1.0) ⇒ above the band ⇒ VIOLATED.
        let always = CensusSummary {
            catastrophe_rate: 1.0,
            ..CensusSummary::default()
        };
        let always_in = ScalarInput::from_state_with_census(&st, &always);
        assert!(
            !con.is_satisfied(&always_in),
            "an ALWAYS-fire corpus (rate 1.0) must VIOLATE the sub-unit lip band"
        );
        assert!(con.violation_magnitude(&always_in) > 0.0);

        // A REALISTIC windowed rate (catastrophe COMMON but not universal) lands INSIDE with margin.
        let realized = CensusSummary {
            catastrophe_rate: LIP_CATASTROPHE_RATE_CENTER, // the calibrated center, 0.50
            ..CensusSummary::default()
        };
        let realized_in = ScalarInput::from_state_with_census(&st, &realized);
        assert!(
            con.is_satisfied(&realized_in),
            "a realistic windowed catastrophe rate must PASS the band"
        );
        let lo = LIP_CATASTROPHE_RATE_CENTER - LIP_CATASTROPHE_RATE_HALF_WIDTH;
        let hi = LIP_CATASTROPHE_RATE_CENTER + LIP_CATASTROPHE_RATE_HALF_WIDTH;
        let margin = (realized.catastrophe_rate - lo).min(hi - realized.catastrophe_rate);
        assert!(
            margin > 0.0,
            "the realized rate must clear the band WITH MARGIN"
        );
    }

    #[test]
    fn fm3_1_lip_catastrophe_rate_is_vacuously_satisfied_with_no_corpus() {
        // F-M3-1 D-081 SCOPE: with NO census summary (the single-state AC-P15-01 / non-census solve
        // path) the windowed reader is the NAN ungraded sentinel ⇒ the axis is VACUOUSLY satisfied, so
        // the tightening does NOT perturb the single-state path (which would otherwise read the binary
        // catastrophe indicator and break the [0.20, 0.80] band).
        let st = WorldState::with_dims(4, 0);
        let con = seed_constraint("lip_catastrophe_rate");
        let input = ScalarInput::from_state(&st); // census == None
        assert!(
            con.scalar(&input).is_nan(),
            "no corpus ⇒ NAN ungraded scalar"
        );
        assert!(
            con.is_satisfied(&input),
            "an UNFED lip-catastrophe axis is vacuously satisfied (D-081)"
        );
    }

    #[test]
    fn fm3_2_boom_bust_amplitude_floor_fails_too_shallow_passes_genuine() {
        // F-M3-2 / D-030 NON-VACUITY: the boom_bust_amplitude floor (a MINIMUM depth, BOOM_BUST_MIN_DEPTH)
        // FAILS a too-shallow / flat oscillation, where the former Floor(0.0) passed ANY oscillation.
        let st = WorldState::with_dims(4, 0);
        let con = seed_constraint("boom_bust_amplitude");
        assert_eq!(con.band, Band::floor(BOOM_BUST_MIN_DEPTH));

        // A FLAT trace (amplitude 0.0) ⇒ below the depth floor ⇒ VIOLATED (the former Floor(0.0) passed).
        let flat = [3.0_f64, 3.0, 3.0];
        let flat_in = ScalarInput {
            population_trace: &flat,
            ..ScalarInput::from_state(&st)
        };
        assert!(
            !con.is_satisfied(&flat_in),
            "a FLAT population trace (amplitude 0) must FAIL the minimum-depth floor"
        );

        // A TOO-SHALLOW oscillation (amplitude 0.2 < BOOM_BUST_MIN_DEPTH) ⇒ VIOLATED.
        let shallow = [1.0_f64, 1.2, 1.0, 1.1];
        let shallow_in = ScalarInput {
            population_trace: &shallow,
            ..ScalarInput::from_state(&st)
        };
        assert!(
            (trace_amplitude(&shallow) - 0.2).abs() < 1e-9,
            "fixture amplitude is 0.2"
        );
        assert!(
            !con.is_satisfied(&shallow_in),
            "a too-shallow oscillation (amplitude 0.2 < {BOOM_BUST_MIN_DEPTH}) must FAIL the floor"
        );

        // A GENUINE boom-bust (amplitude ~1.03, the realized seeded-corpus depth at the binding seed)
        // clears the floor WITH MARGIN.
        let genuine = [0.2_f64, 1.25, 0.22];
        let genuine_in = ScalarInput {
            population_trace: &genuine,
            ..ScalarInput::from_state(&st)
        };
        let amp = trace_amplitude(&genuine);
        assert!(amp > BOOM_BUST_MIN_DEPTH, "fixture is a genuine boom-bust");
        assert!(
            con.is_satisfied(&genuine_in),
            "a genuine boom-bust (amplitude {amp}) must PASS the depth floor"
        );
        assert!(
            amp - BOOM_BUST_MIN_DEPTH > 0.0,
            "the genuine amplitude must clear the floor WITH MARGIN"
        );
    }

    #[test]
    fn census_axis_constraints_satisfied_by_passing_summary() {
        // All 18 census-fed axes (4 class + 6 extreme + 7 path + 1 windowed lip-catastrophe, F-M3-1)
        // pass against a fed PASSING summary — the positive complement of the violation tests (the
        // rows are genuinely satisfiable).
        let st = WorldState::with_dims(4, 0);
        let s = passing_summary();
        let input = ScalarInput::from_state_with_census(&st, &s);
        let census: Vec<Constraint> = p1_seed_constraints()
            .into_iter()
            .filter(is_census_axis_constraint)
            .collect();
        assert_eq!(
            census.len(),
            18,
            "4 class + 6 extreme + 7 path + 1 windowed lip-catastrophe (F-M3-1)"
        );
        for con in census {
            assert!(
                con.is_satisfied(&input),
                "passing summary must satisfy {}: scalar={}",
                con.id,
                con.scalar(&input)
            );
        }
    }

    #[test]
    fn census_axis_constraint_counts_by_axis() {
        assert_eq!(
            census_class_band_constraints().len(),
            4,
            "AC-P5-01 class bands"
        );
        assert_eq!(
            census_extreme_floor_constraints().len(),
            6,
            "AC-P5-02 extreme floors"
        );
        assert_eq!(
            census_path_parity_constraints().len(),
            7,
            "AC-P5-03 per-path floors"
        );
        // All class bands are two-sided Center; all extreme/path are Floor (the axis-shape invariant).
        for c in census_class_band_constraints() {
            assert!(matches!(c.band, Band::Center { .. }));
        }
        for c in census_extreme_floor_constraints()
            .into_iter()
            .chain(census_path_parity_constraints())
        {
            assert!(matches!(c.band, Band::Floor { .. }));
        }
    }

    #[test]
    fn constraint_count_is_the_full_census_set() {
        // 3 tectonic + 2 climate + 1 LIP + 1 boom-bust + 1 quiescent + 1 depletion + 9 arm-balance
        // (the 9 = Energy/AngMom/Volatile/Carbon/Nitrogen/deepVolatile/Redox + Phosphorus + Population)
        // + 3 M7E-LEVERS drain-floor (D-077/D-079: abiogenesis/complexity/civ-surplus drains > 0)
        // + 17 M7-LEDGER-CENSUS-AXES (AC-P5-01 4 class bands + AC-P5-02 6 extreme floors
        //   + AC-P5-03 7 per-path parity floors).
        assert_eq!(p1_seed_constraints().len(), 18 + 3 + 17);
    }

    #[test]
    fn arm_balance_set_has_nine_constraints_including_phosphorus_and_population() {
        // MINOR-2 + MINOR-3: the conserved-arm-balance closure set grew from 7 to 9 (added Phosphorus
        // + Population). Assert the new total and that both new invariants are present, each reading the
        // correct accessor (PhosphorusArmSum ← nutrient(); PopulationArmSum ← lineage_population()).
        let arms = arm_balance_constraints();
        assert_eq!(arms.len(), 9, "9 arm-balance closure constraints");
        let find = |id: &str| arms.iter().find(|c| c.id == id).copied();
        let phos = find("phosphorus_arm_balance");
        assert_eq!(
            phos.map(|c| c.deciding_scalar),
            Some(ScalarSource::PhosphorusArmSum),
            "phosphorus arm-balance reads PhosphorusArmSum"
        );
        assert_eq!(
            phos.and_then(|c| c.deciding_scalar.invariant()),
            Some(Invariant::Phosphorus)
        );
        let pop = find("population_arm_balance");
        assert_eq!(
            pop.map(|c| c.deciding_scalar),
            Some(ScalarSource::PopulationArmSum),
            "population arm-balance reads PopulationArmSum"
        );
        assert_eq!(
            pop.and_then(|c| c.deciding_scalar.invariant()),
            Some(Invariant::Population)
        );
        // All arm-balances use the SAME conservation-CLOSURE band (D-029): center 0 ± closure tol.
        for c in &arms {
            assert_eq!(c.band, Band::center(0.0, CONSERVATION_CLOSURE_TOL));
        }
    }

    // ---------------- Arm-balance closure semantics (DECISIONS D-029) ----------------

    #[test]
    fn arm_balance_readers_grade_closure_residual_not_magnitude() {
        // D-029: the 9 *ArmSum readers return the |closure residual| the driver supplies, NOT the
        // Σ|arms| inventory magnitude. With a SUPPLIED zero residual the reader is 0.0 even when the
        // state's inventory magnitude is large — proving the constraint axis is closure, not magnitude.
        let st = WorldState::with_dims(4, 0);
        let zero_residual = [
            (Invariant::Carbon, 0.0_f64),
            (Invariant::Population, 0.0_f64),
        ];
        let input = ScalarInput {
            state: &st,
            population_trace: &[],
            activity_trace: &[],
            stub_params: &[],
            conservation_residual: &zero_residual,
            census: None,
        };
        // A closed run ⇒ residual 0 ⇒ the closure scalar is 0 (satisfies the tight closure band).
        assert_eq!(ScalarSource::CarbonArmSum.evaluate(&input), 0.0);
        assert_eq!(ScalarSource::PopulationArmSum.evaluate(&input), 0.0);
        // The magnitude axis (DEFERRED to P5) is read SEPARATELY via `arm_magnitude` — at genesis the
        // inventory is also 0, but it is a DISTINCT accessor (non-arm-balance readers return None).
        assert_eq!(ScalarSource::CarbonArmSum.arm_magnitude(&input), Some(0.0));
        assert_eq!(ScalarSource::Activity.arm_magnitude(&input), None);
    }

    #[test]
    fn injected_non_closing_residual_violates_the_closure_band() {
        // NON-VACUITY (D-029 / the critic's honesty check): a NON-CLOSING run — modeled by an INJECTED
        // non-zero closure residual for an invariant — yields a POSITIVE deciding scalar that lands
        // OUTSIDE the tight closure band ⇒ the constraint is VIOLATED (violation_magnitude > 0, NOT
        // is_satisfied). This proves the closure reframe is a REAL property the probe verifies, not a
        // constant-true tautology.
        let st = WorldState::with_dims(4, 0);
        // A residual of 0.05 (≫ CONSERVATION_CLOSURE_TOL = 1e-3) for Carbon: conservation did NOT close.
        let bad_residual = [(Invariant::Carbon, 0.05_f64)];
        let input = ScalarInput {
            state: &st,
            population_trace: &[],
            activity_trace: &[],
            stub_params: &[],
            conservation_residual: &bad_residual,
            census: None,
        };
        // The reader returns |residual| = 0.05.
        assert_eq!(ScalarSource::CarbonArmSum.evaluate(&input), 0.05);
        // The carbon arm-balance constraint is now VIOLATED.
        let carbon = arm_balance_constraints()
            .into_iter()
            .find(|c| c.id == "carbon_arm_balance")
            .unwrap_or_else(|| {
                con(
                    "carbon_arm_balance",
                    ScalarSource::CarbonArmSum,
                    Band::center(0.0, CONSERVATION_CLOSURE_TOL),
                )
            });
        assert!(
            !carbon.is_satisfied(&input),
            "a non-closing carbon residual must FAIL the closure band (non-vacuous)"
        );
        assert!(
            carbon.violation_magnitude(&input) > 0.0,
            "the descent objective is positive for a non-closing residual"
        );
        // A NEGATIVE residual of the same magnitude also fails (|·| is what's graded — direction-free).
        let neg_residual = [(Invariant::Carbon, -0.05_f64)];
        let neg_input = ScalarInput {
            state: &st,
            population_trace: &[],
            activity_trace: &[],
            stub_params: &[],
            conservation_residual: &neg_residual,
            census: None,
        };
        assert_eq!(ScalarSource::CarbonArmSum.evaluate(&neg_input), 0.05);
        assert!(!carbon.is_satisfied(&neg_input));
    }

    #[test]
    fn arm_magnitude_reads_inventory_for_every_arm_balance_reader() {
        // The retained P5-deferred magnitude accessor (D-029) is total over all 9 arm-balance readers
        // (each returns Some(Σ|arms|), genesis-zero ⇒ 0.0) and None for a non-arm-balance reader.
        let st = WorldState::with_dims(4, 0);
        let input = ScalarInput::from_state(&st);
        for src in [
            ScalarSource::EnergyArmSum,
            ScalarSource::AngularMomentumArmSum,
            ScalarSource::VolatileArmSum,
            ScalarSource::CarbonArmSum,
            ScalarSource::NitrogenArmSum,
            ScalarSource::DeepVolatileArmSum,
            ScalarSource::RedoxArmSum,
            ScalarSource::PhosphorusArmSum,
            ScalarSource::PopulationArmSum,
        ] {
            assert_eq!(
                src.arm_magnitude(&input),
                Some(0.0),
                "arm_magnitude must read the (genesis-zero) inventory for {src:?}"
            );
        }
        // Non-arm-balance readers have no magnitude axis.
        assert_eq!(ScalarSource::RunawayFraction.arm_magnitude(&input), None);
        assert_eq!(ScalarSource::BoomBustAmplitude.arm_magnitude(&input), None);
    }

    #[test]
    fn closure_residual_absent_defaults_to_clean() {
        // An ABSENT residual (no driver-supplied entry for the invariant, e.g. a bare membership probe
        // over a static state) defaults to 0.0 closure-clean — so a `from_state` membership probe still
        // satisfies the closure constraints (the SOLVER path always supplies the residual; this is the
        // documented fallback for the non-driver path).
        let st = WorldState::with_dims(4, 0);
        // Residual supplied for Carbon only; Population is absent ⇒ defaults clean.
        let partial = [(Invariant::Carbon, 0.0_f64)];
        let input = ScalarInput {
            state: &st,
            population_trace: &[],
            activity_trace: &[],
            stub_params: &[],
            conservation_residual: &partial,
            census: None,
        };
        assert_eq!(ScalarSource::PopulationArmSum.evaluate(&input), 0.0);
        // Completely empty residual (the `from_state` default) ⇒ all closure readers clean.
        let bare = ScalarInput::from_state(&st);
        assert_eq!(ScalarSource::CarbonArmSum.evaluate(&bare), 0.0);
        assert_eq!(ScalarSource::RedoxArmSum.evaluate(&bare), 0.0);
    }

    #[test]
    fn ledger_live_dofs_are_substrate_plus_emergence_levers() {
        let ledger = Ledger::p1_seed();
        assert_eq!(ledger.dofs.len(), 71 + EMERGENCE_DOF_COUNT);
        assert_eq!(ledger.constraints.len(), 18 + 3 + 17);
        // 8 substrate + EMERGENCE_DOF_COUNT emergence — the M7E-LEVERS promotion (contra D-028).
        assert_eq!(ledger.live_dofs().len(), 8 + EMERGENCE_DOF_COUNT);
        for d in ledger.live_dofs() {
            assert!(d.actuation.is_live());
        }
    }

    #[test]
    fn ledger_dump_is_deterministic_and_lists_counts() {
        let ledger = Ledger::p1_seed();
        let a = ledger.dump();
        let b = ledger.dump();
        assert_eq!(a, b, "dump must be byte-stable (NF-1)");
        let total = 71 + EMERGENCE_DOF_COUNT;
        let live = 8 + EMERGENCE_DOF_COUNT;
        let source = total - live;
        assert!(a.contains(&format!(
            "dofs: {total} ({live} live, {source} source-const)"
        )));
        assert!(a.contains("RUNAWAY_TEMP"));
        assert!(a.contains("energy_arm_balance"));
        // A live lever shows its TableField selector.
        assert!(a.contains("LIVE PriorSpread"));
        // A live emergence lever shows its Emergence(...) selector + the drain-floor constraint.
        assert!(a.contains("LIVE Emergence(AbiogenesisRate)"));
        assert!(a.contains("abiogenesis_drain_positive"));
    }

    // ---------------- M7E-LEVERS: emergence levers as from_header-actuatable DoFs ----------------

    /// A `(field, reader)` pair: an emergence field selector + a fn pulling that slot off the levers.
    type EmergenceProbe = (EmergenceField, fn(&ages_constants::EmergenceLevers) -> f64);

    /// Total `usize -> f64` for the small (`< 17`) emergence-field index — exact, but annotated since
    /// the crate denies the pedantic precision-loss lint.
    #[allow(clippy::cast_precision_loss)]
    fn usize_to_f64_probe(i: usize) -> f64 {
        i as f64
    }

    /// The full set of emergence fields the EmergenceField enum addresses, in struct order, paired
    /// with a reader that pulls the same slot off an `EmergenceLevers` value (for the purity test).
    fn all_emergence_fields() -> Vec<EmergenceProbe> {
        use EmergenceField as E;
        vec![
            (E::GenesisPrimordialCharge, |l| l.genesis_primordial_charge),
            (E::AbiogenesisRate, |l| l.abiogenesis_rate),
            (E::AbiogenesisDrain, |l| l.abiogenesis_drain),
            (E::AbiogenesisBandCenter, |l| l.abiogenesis_band_center),
            (E::AbiogenesisBandHalfwidth, |l| {
                l.abiogenesis_band_halfwidth
            }),
            (E::ComplexityRate, |l| l.complexity_rate),
            (E::ComplexityDrain, |l| l.complexity_drain),
            (E::OxidantGateLevel, |l| l.oxidant_gate_level),
            (E::FocalSplitRate, |l| l.focal_split_rate),
            (E::IsolationCriterion, |l| l.isolation_criterion),
            (E::MindRateSolitary, |l| l.mind_rate_solitary),
            (E::MindRateHive, |l| l.mind_rate_hive),
            (E::MindRateDiffuse, |l| l.mind_rate_diffuse),
            (E::MindBandCenter, |l| l.mind_band_center),
            (E::CivEmergenceRate, |l| l.civ_emergence_rate),
            (E::CivSurplusAccumulatorDrain, |l| {
                l.civ_surplus_accumulator_drain
            }),
            (E::CivDensitySecondaryThreshold, |l| {
                l.civ_density_secondary_threshold
            }),
            // M7E-PERSISTENCE (D-082): the Life-persistence damping lever.
            (E::PersistenceDamping, |l| l.persistence_damping),
            // M7E-SENESCENCE-LEVER (D-083 Fix A): the SECOND-mortality-term twin.
            (E::SenescencePersistence, |l| l.senescence_persistence),
            // M7E-SEED-RECYCLE (D-085): the RECRUITMENT-side recycle fraction.
            (E::SeedRecycleFraction, |l| l.seed_recycle_fraction),
            // M7E-DETRITAL-LEAK (D-087): the STANDING-DEATH-STOCK detrital leak fraction.
            (E::DetritusDecompositionFraction, |l| {
                l.detritus_decomposition_fraction
            }),
            // M7-WORLD-LUMINOSITY-SPREAD (D-096): the per-world genesis baseline-luminosity spread.
            (E::LuminositySpread, |l| l.luminosity_spread),
            // M7-CLIMATE-BISTABILITY (D-097): the bistable climate-feedback gain.
            (E::ClimateFeedbackGain, |l| l.climate_feedback_gain),
            // M7-CIV-SURPLUS-GPP (D-094 GAP A): the GPP-scale civ-emergence maintenance floor + surplus
            // scale (the re-wired surplus proxy's promoted shapers).
            (E::CivEmergenceMaintenanceFloor, |l| {
                l.civ_emergence_maintenance_floor
            }),
            (E::CivEmergenceSurplusScale, |l| {
                l.civ_emergence_surplus_scale
            }),
        ]
    }

    #[test]
    fn emergence_field_read_write_roundtrips_every_slot() {
        // Each EmergenceField reads back exactly what perturbed wrote (a pure scalar setter — no
        // rounding/clamping, unlike the integer caps). 20 distinct probe values pin per-slot identity.
        let base = ConstantsTable::provisional();
        for (i, (field, _)) in all_emergence_fields().into_iter().enumerate() {
            let probe = 0.123_456 + usize_to_f64_probe(i) * 0.01;
            let tf = TableField::Emergence(field);
            let out = tf.perturbed(&base, probe);
            assert_eq!(tf.read(&out), probe, "{field:?} read/write must roundtrip");
        }
    }

    #[test]
    fn emergence_perturbed_setter_is_pure_changes_only_that_slot() {
        // PURITY (the canonical-bytes test): perturbing emergence field X leaves EVERY OTHER table
        // field (and every other emergence slot) byte-identical — the canonical bytes differ in
        // EXACTLY that slot. This is the pure-setter contract the solver relies on (no cross-talk).
        let base = ConstantsTable::provisional();
        let base_bytes = base.canonical_bytes();
        let fields = all_emergence_fields();
        for (field, reader) in &fields {
            let tf = TableField::Emergence(*field);
            // Perturb to a value provably different from the provisional (×2 + 1, never a fixed point).
            let original = tf.read(&base);
            let new_value = original * 2.0 + 1.0;
            let out = tf.perturbed(&base, new_value);

            // (a) every OTHER emergence slot is unchanged.
            for (other, other_reader) in &fields {
                if other == field {
                    continue;
                }
                assert_eq!(
                    other_reader(&out.emergence),
                    other_reader(&base.emergence),
                    "perturbing {field:?} must not touch {other:?}"
                );
            }
            // (b) this slot DID change.
            assert_eq!(reader(&out.emergence), new_value);

            // (c) canonical bytes differ ONLY in this field's 8-byte big-endian slot — every other
            // byte of the WHOLE table is identical.
            let out_bytes = out.canonical_bytes();
            assert_eq!(
                base_bytes.len(),
                out_bytes.len(),
                "perturb must not change the byte layout"
            );
            let differing: Vec<usize> = base_bytes
                .iter()
                .zip(&out_bytes)
                .enumerate()
                .filter_map(|(i, (a, b))| (a != b).then_some(i))
                .collect();
            // Exactly one contiguous 8-byte f64 slot differs (≤ 8 differing bytes, contiguous).
            assert!(
                !differing.is_empty() && differing.len() <= 8,
                "{field:?}: expected ≤ one f64 slot to differ, got {} bytes",
                differing.len()
            );
            let span = differing[differing.len() - 1] - differing[0];
            assert!(
                span < 8,
                "{field:?}: differing bytes must be within ONE f64 slot (span {span})"
            );
        }
    }

    #[test]
    fn every_registered_emergence_dof_is_non_inert_through_from_header() {
        // THE HEADLINE NON-INERTNESS AC (contra D-028 / the §H 7-inert-substrate precedent): for EACH
        // registered emergence DoF, perturbing it via the DoF's OWN `TableField::perturbed` and pulling
        // it through the REAL production `from_header` lever-mirror MOVES the committed `WorldState`
        // (the exact field an engine reads, L95) — proving the DoF→field→engine-read chain is LIVE, not
        // a registered-but-dead lever. This is the table→header→world-read path the driver/solver run
        // through (NOT a grep): a moved committed mirror is a moved realized run (the engines read
        // these mirrors — confirmed: life.rs reads abiogenesis_*/complexity_*, senses read mind_rate_*,
        // civilizations read civ_*). `genesis_primordial_charge` moves the committed SEED-slot charge
        // (a t=0 census-ceiling move) rather than a scalar mirror, so it is asserted on the SEED total.
        let base = ConstantsTable::provisional();
        let base_world = WorldState::from_header(&crate::driver::reduced_header(&base, 7));

        for dof in p1_seed_dofs()
            .into_iter()
            .filter(|d| d.id.starts_with("emergence."))
        {
            let Actuation::LiveTableField(tf @ TableField::Emergence(field)) = dof.actuation else {
                panic!(
                    "emergence DoF {} must be a LiveTableField(Emergence(..))",
                    dof.id
                );
            };
            // Perturb well off the provisional (the from_header actuation path — re-mirror per
            // candidate on the SOLVE path is deferred to M7E-INTEGRATION, D-081), staying within the
            // lever's defensible range: double the rate-like, or move a fraction to 0.9.
            let provisional = tf.read(&base);
            // Perturb to a value GUARANTEED distinct from the provisional (else the non-inertness probe
            // is vacuous). The `else` arm targets a bounded fraction; if the provisional already SITS at
            // that target (e.g. the calibrated `persistence_damping = 0.9`, M7-CONSTANTS-FREEZE), step to
            // a different in-range fraction so the mirror genuinely moves.
            let perturbed_value = if provisional > 0.0 && provisional < 0.5 {
                provisional * 4.0 + 0.05
            } else if (provisional - 0.9).abs() < 1.0e-9 {
                0.5
            } else {
                0.9
            };
            let perturbed_table = tf.perturbed(&base, perturbed_value);
            let world =
                WorldState::from_header(&crate::driver::reduced_header(&perturbed_table, 7));

            // The committed state MOVED — the DoF is non-inert through the real from_header path.
            assert!(
                committed_emergence_signature(&world, field)
                    != committed_emergence_signature(&base_world, field),
                "emergence DoF {} ({field:?}) is INERT through from_header — perturbing it did not \
                 move the committed WorldState (a D-028 dead lever)",
                dof.id
            );
        }
    }

    /// The committed-`WorldState` signature the registered emergence DoF `field` moves through
    /// `from_header` — the mirrored scalar for the mirrored levers, or the SEED-slot Population total
    /// for `genesis_primordial_charge` (which charges the SEED reservoir, not a scalar mirror).
    fn committed_emergence_signature(world: &WorldState, field: EmergenceField) -> f64 {
        use EmergenceField as E;
        match field {
            E::GenesisPrimordialCharge => {
                // The genesis charge fills each cell's SEED slot — sum the committed Population to see it.
                population_arm_sum(world)
            }
            E::AbiogenesisRate => world.abiogenesis_rate,
            E::AbiogenesisDrain => world.abiogenesis_drain,
            E::AbiogenesisBandCenter => world.abiogenesis_band_center,
            E::AbiogenesisBandHalfwidth => world.abiogenesis_band_halfwidth,
            E::ComplexityRate => world.complexity_rate,
            E::ComplexityDrain => world.complexity_drain,
            E::OxidantGateLevel => world.oxidant_gate_level,
            E::FocalSplitRate => world.focal_split_rate,
            E::IsolationCriterion => world.isolation_criterion,
            E::MindRateSolitary => world.mind_rate_solitary,
            E::MindRateHive => world.mind_rate_hive,
            E::MindRateDiffuse => world.mind_rate_diffuse,
            E::CivEmergenceRate => world.civ_emergence_rate,
            E::CivSurplusAccumulatorDrain => world.civ_surplus_accumulator_drain,
            E::CivDensitySecondaryThreshold => world.civ_density_secondary_threshold,
            // M7E-PERSISTENCE (D-082): the Life-persistence damping committed mirror.
            E::PersistenceDamping => world.persistence_damping,
            // M7E-SENESCENCE-LEVER (D-083 Fix A): the SECOND-mortality-term twin committed mirror.
            E::SenescencePersistence => world.senescence_persistence,
            // M7E-SEED-RECYCLE (D-085): the RECRUITMENT-side recycle-fraction committed mirror.
            E::SeedRecycleFraction => world.seed_recycle_fraction,
            // M7E-DETRITAL-LEAK (D-087): the STANDING-DEATH-STOCK detrital-leak committed mirror.
            E::DetritusDecompositionFraction => world.detritus_decomposition_fraction,
            // M7-WORLD-LUMINOSITY-SPREAD (D-096): the per-world luminosity-spread committed mirror (read
            // by the Star engine, not the Life engine).
            E::LuminositySpread => world.luminosity_spread,
            // M7-CLIMATE-BISTABILITY (D-097): the bistable climate-feedback-gain committed mirror (read
            // by the Climate engine, not the Life engine).
            E::ClimateFeedbackGain => world.climate_feedback_gain,
            // M7-CIV-SURPLUS-GPP (D-094 GAP A): the GPP-scale maintenance-floor + surplus-scale committed
            // mirrors (read by the Civilizations engine's re-wired surplus proxy `civ_emergence_surplus_gain`).
            E::CivEmergenceMaintenanceFloor => world.civ_emergence_maintenance_floor,
            E::CivEmergenceSurplusScale => world.civ_emergence_surplus_scale,
            // MindBandCenter is NOT mirrored (the inert lever) — never reached: not a registered DoF.
            E::MindBandCenter => f64::NAN,
        }
    }

    #[test]
    fn mind_band_center_is_inert_and_deliberately_unregistered() {
        // D-028 DISCIPLINE: MindBandCenter is addressable (totality) but read by NO engine and NOT
        // mirrored by `from_header`, so registering it would be a DEAD lever. INERTNESS is carried by
        // arm (a) — it is absent from the live DoFs — plus the fact it has no `from_header` mirror and
        // no engine reader. Assert (a) NO registered DoF addresses it; arm (b) below is a separate
        // NO-CROSS-TALK / purity check (perturbing MindBandCenter leaves the OTHER emergence mirrors
        // unchanged), NOT itself the inertness proof.
        let registers_mind_band = p1_seed_dofs().into_iter().any(|d| {
            matches!(
                d.actuation,
                Actuation::LiveTableField(TableField::Emergence(EmergenceField::MindBandCenter))
            )
        });
        assert!(
            !registers_mind_band,
            "MindBandCenter is INERT (D-028) — it must NOT be a registered live DoF"
        );

        // (b) NO-CROSS-TALK / purity check (NOT the inertness proof): perturbing MindBandCenter must
        // not leak into ANY OTHER committed emergence mirror — confirm every other mirrored emergence
        // scalar is byte-identical to the unperturbed from_header world.
        let base = ConstantsTable::provisional();
        let base_world = WorldState::from_header(&crate::driver::reduced_header(&base, 7));
        let tf = TableField::Emergence(EmergenceField::MindBandCenter);
        let perturbed = tf.perturbed(&base, base.emergence.mind_band_center * 2.0 + 1.0);
        let world = WorldState::from_header(&crate::driver::reduced_header(&perturbed, 7));
        for (field, _) in all_emergence_fields() {
            if field == EmergenceField::MindBandCenter {
                continue;
            }
            assert_eq!(
                committed_emergence_signature(&world, field),
                committed_emergence_signature(&base_world, field),
                "perturbing the INERT MindBandCenter must not move {field:?}"
            );
        }
    }

    #[test]
    fn drain_floor_constraint_rejects_zero_and_negative_drain() {
        // D-077/D-079 zero-drain GUARD as a feasibility constraint: a leaky-accumulator drain of 0
        // (and any negative drain — a sign error) is INFEASIBLE; an honest positive drain satisfies.
        let constraints = p1_seed_constraints();
        let drain_con = constraints
            .iter()
            .find(|c| c.id == "abiogenesis_drain_positive")
            .expect("the abiogenesis drain-floor constraint must be present");

        let mut st = WorldState::with_dims(4, 0);

        // Zero drain → unbounded leaky ceiling r̄/λ → the design fault the guard rejects.
        st.abiogenesis_drain = 0.0;
        let input = ScalarInput::from_state(&st);
        assert!(
            !drain_con.is_satisfied(&input),
            "drain == 0 must VIOLATE the floor (unbounded leaky ceiling, D-077/D-079)"
        );
        assert!(drain_con.violation_magnitude(&input) > 0.0);

        // A negative drain (sign error) → also infeasible.
        st.abiogenesis_drain = -1.0e-3;
        let input_neg = ScalarInput::from_state(&st);
        assert!(
            !drain_con.is_satisfied(&input_neg),
            "negative drain infeasible"
        );

        // The honest provisional positive drain SATISFIES the floor.
        st.abiogenesis_drain = 1.0e-2;
        let input_ok = ScalarInput::from_state(&st);
        assert!(
            drain_con.is_satisfied(&input_ok),
            "a positive drain (1e-2) must satisfy the floor"
        );

        // All three drain-floor constraints use a strict-positive floor (NOT center 0).
        for id in [
            "abiogenesis_drain_positive",
            "complexity_drain_positive",
            "civ_surplus_drain_positive",
        ] {
            let c = constraints.iter().find(|c| c.id == id).unwrap();
            assert_eq!(c.band, Band::floor(DRAIN_FLOOR), "{id} floors drain > 0");
        }
    }

    #[test]
    fn senescence_persistence_is_a_live_unit_bounded_dof_not_a_drain() {
        // M7E-SENESCENCE-LEVER (D-083 Fix A): the senescence-persistence lever is the 18th live emergence
        // DoF (EMERGENCE_DOF_COUNT). (a) It is REGISTERED as a Life-owned LiveTableField over the
        // Emergence(SenescencePersistence) slot, bounded `[0,1]`. (b) Perturbing it via TableField MOVES
        // the committed `WorldState::senescence_persistence` mirror through `from_header` (LIVE, not a
        // D-028 dead lever). (c) It carries NO zero-drain floor in `p1_seed_constraints` (a damping of 0
        // is the valid neutral — it is NOT a drain).
        let dof = p1_seed_dofs()
            .into_iter()
            .find(|d| d.id == "emergence.senescence_persistence")
            .expect("senescence_persistence must be a registered DoF");
        assert_eq!(dof.owner, Owner::Life);
        let Actuation::LiveTableField(TableField::Emergence(EmergenceField::SenescencePersistence)) =
            dof.actuation
        else {
            panic!("must be a LiveTableField(Emergence(SenescencePersistence))");
        };
        // (a) bounded `[0,1]` (a unit damping fraction, NOT a wide rate range).
        assert!(dof.search_bounds.0 >= 0.0 && dof.search_bounds.1 <= 1.0);

        // (b) the from_header mirror MOVES under a perturbation (non-inert, contra D-028).
        let base = ConstantsTable::provisional();
        let base_world = WorldState::from_header(&crate::driver::reduced_header(&base, 7));
        let tf = TableField::Emergence(EmergenceField::SenescencePersistence);
        // Provisional is 0.9; step to a DISTINCT in-range fraction so the mirror genuinely moves.
        let perturbed = tf.perturbed(&base, 0.3);
        let world = WorldState::from_header(&crate::driver::reduced_header(&perturbed, 7));
        assert_eq!(world.senescence_persistence, 0.3);
        assert!(
            (world.senescence_persistence - base_world.senescence_persistence).abs() > 1.0e-9,
            "perturbing senescence_persistence must move the committed mirror (LIVE DoF)"
        );

        // (c) NOT a drain — no `senescence*` floor constraint exists in p1_seed_constraints.
        let has_floor = p1_seed_constraints()
            .iter()
            .any(|c| c.id.contains("senescence_persistence"));
        assert!(
            !has_floor,
            "senescence_persistence must carry NO zero-drain floor (a damping of 0 is the valid neutral)"
        );
    }

    #[test]
    fn seed_recycle_fraction_is_a_live_unit_bounded_dof_not_a_drain() {
        // M7E-SEED-RECYCLE (D-085): the seed-recycle-fraction lever is the 19th live emergence DoF
        // (EMERGENCE_DOF_COUNT). (a) It is REGISTERED as a Life-owned LiveTableField over the
        // Emergence(SeedRecycleFraction) slot, bounded `[0,1]`. (b) Perturbing it via TableField MOVES the
        // committed `WorldState::seed_recycle_fraction` mirror through `from_header` (LIVE, not a D-028
        // dead lever). (c) It carries NO zero-drain floor in `p1_seed_constraints` (a recycle of 0 is the
        // valid OD-7 neutral — it is a RECRUITMENT fraction, NOT a drain).
        let dof = p1_seed_dofs()
            .into_iter()
            .find(|d| d.id == "emergence.seed_recycle_fraction")
            .expect("seed_recycle_fraction must be a registered DoF");
        assert_eq!(dof.owner, Owner::Life);
        let Actuation::LiveTableField(TableField::Emergence(EmergenceField::SeedRecycleFraction)) =
            dof.actuation
        else {
            panic!("must be a LiveTableField(Emergence(SeedRecycleFraction))");
        };
        // (a) bounded `[0,1]` (a unit recruitment fraction, NOT a wide rate range).
        assert!(dof.search_bounds.0 >= 0.0 && dof.search_bounds.1 <= 1.0);

        // (b) the from_header mirror MOVES under a perturbation (non-inert, contra D-028).
        let base = ConstantsTable::provisional();
        let base_world = WorldState::from_header(&crate::driver::reduced_header(&base, 7));
        let tf = TableField::Emergence(EmergenceField::SeedRecycleFraction);
        // Provisional is 0.2; step to a DISTINCT in-range fraction so the mirror genuinely moves.
        let perturbed = tf.perturbed(&base, 0.55);
        let world = WorldState::from_header(&crate::driver::reduced_header(&perturbed, 7));
        assert_eq!(world.seed_recycle_fraction, 0.55);
        assert!(
            (world.seed_recycle_fraction - base_world.seed_recycle_fraction).abs() > 1.0e-9,
            "perturbing seed_recycle_fraction must move the committed mirror (LIVE DoF)"
        );

        // (c) NOT a drain — no `seed_recycle*` floor constraint exists in p1_seed_constraints.
        let has_floor = p1_seed_constraints()
            .iter()
            .any(|c| c.id.contains("seed_recycle"));
        assert!(
            !has_floor,
            "seed_recycle_fraction must carry NO zero-drain floor (a recycle of 0 is the valid neutral)"
        );
    }

    #[test]
    fn detritus_decomposition_fraction_is_a_live_unit_bounded_dof_not_a_drain() {
        // M7E-DETRITAL-LEAK (D-087): the detritus-decomposition-fraction lever is the 20th live emergence
        // DoF (EMERGENCE_DOF_COUNT). (a) It is REGISTERED as a Life-owned LiveTableField over the
        // Emergence(DetritusDecompositionFraction) slot, bounded `[0,1]`. (b) Perturbing it via TableField
        // MOVES the committed `WorldState::detritus_decomposition_fraction` mirror through `from_header`
        // (LIVE, not a D-028 dead lever). (c) It carries NO zero-drain floor in `p1_seed_constraints` (a
        // leak of 0 is the valid OD-7 neutral — it is a RECYCLE fraction, NOT a drain).
        let dof = p1_seed_dofs()
            .into_iter()
            .find(|d| d.id == "emergence.detritus_decomposition_fraction")
            .expect("detritus_decomposition_fraction must be a registered DoF");
        assert_eq!(dof.owner, Owner::Life);
        let Actuation::LiveTableField(TableField::Emergence(
            EmergenceField::DetritusDecompositionFraction,
        )) = dof.actuation
        else {
            panic!("must be a LiveTableField(Emergence(DetritusDecompositionFraction))");
        };
        // (a) bounded `[0,1]` (a unit recycle fraction, NOT a wide rate range).
        assert!(dof.search_bounds.0 >= 0.0 && dof.search_bounds.1 <= 1.0);

        // (b) the from_header mirror MOVES under a perturbation (non-inert, contra D-028).
        let base = ConstantsTable::provisional();
        let base_world = WorldState::from_header(&crate::driver::reduced_header(&base, 7));
        let tf = TableField::Emergence(EmergenceField::DetritusDecompositionFraction);
        // Provisional is 0.03; step to a DISTINCT in-range fraction so the mirror genuinely moves.
        let perturbed = tf.perturbed(&base, 0.55);
        let world = WorldState::from_header(&crate::driver::reduced_header(&perturbed, 7));
        assert_eq!(world.detritus_decomposition_fraction, 0.55);
        assert!(
            (world.detritus_decomposition_fraction - base_world.detritus_decomposition_fraction)
                .abs()
                > 1.0e-9,
            "perturbing detritus_decomposition_fraction must move the committed mirror (LIVE DoF)"
        );

        // (c) NOT a drain — no `detritus*` floor constraint exists in p1_seed_constraints.
        let has_floor = p1_seed_constraints()
            .iter()
            .any(|c| c.id.contains("detritus"));
        assert!(
            !has_floor,
            "detritus_decomposition_fraction must carry NO zero-drain floor (a leak of 0 is the valid \
             neutral)"
        );
    }

    #[test]
    fn unreachable_band_over_a_varying_lever_yields_empty_region_not_did_not_converge() {
        // AC-P15-02 EmptyRegion MECHANISM test (the SOLVE-PATH distinction between EmptyRegion and
        // DidNotConverge), proven over a deciding scalar that GENUINELY VARIES across the swept lattice.
        //
        // HONESTY (D-081): this is NOT an emergence-lever lattice-unreachability proof. Under
        // `solver::solve` the emergence DoFs are from_header-actuatable ONLY — their committed mirrors
        // (e.g. `AbiogenesisDrainLever => st.abiogenesis_drain`) are written by `from_header` and stay
        // CONSTANT across a solve sweep (the candidate re-runs the engine from a fixed `initial` and
        // never re-mirrors the perturbed lever), so a drain-lever EmptyRegion would be a DEGENERATE
        // point and would pass IDENTICALLY for a fully-inert lever — it would NOT discriminate. The
        // emergence-lever CENSUS-chain EmptyRegion (re-mirror per candidate) is deferred to
        // M7E-INTEGRATION (D-081). To prove the MECHANISM honestly we use the stub Straddle lever, whose
        // deciding scalar `PerPathParityStraddle = k·(activity − biosphere)` is GENUINELY moved by the
        // swept `k` (a non-degenerate attainable interval ~[0, 8·d]), and demand it sit at 1000 ± 0.5 —
        // far above the whole interval ⇒ no node reaches the band ⇒ EmptyRegion (a DESIGN FAULT — fix by
        // the next lever promotion), NEVER `DidNotConverge` and NEVER an auto-widen / band relax.
        use crate::solver::{solve, Verdict};
        use crate::stubs::{stub_dofs, StubParam};

        let ledger = Ledger {
            dofs: vec![stub_dofs()[StubParam::Straddle.index()]],
            constraints: vec![Constraint {
                id: "SYNTH:straddle_unreachable_band",
                deciding_scalar: ScalarSource::PerPathParityStraddle,
                band: Band::center(1000.0, 0.5),
            }],
        };

        let c = ConstantsTable::provisional();
        let seed = 7;
        let initial = WorldState::from_header(&crate::driver::reduced_header(&c, seed));
        match solve(&ledger, &initial, seed) {
            Verdict::EmptyRegion {
                offending_constraint,
                attainable,
                band,
            } => {
                assert_eq!(offending_constraint, "SYNTH:straddle_unreachable_band");
                // The swept lever moves the scalar across a GENUINE, non-degenerate interval — this is
                // what makes the test discriminate EmptyRegion from DidNotConverge (the interval was
                // OBSERVED, it simply never intersects the band), not a degenerate point that would
                // pass for an inert lever.
                assert!(
                    attainable.1 > attainable.0,
                    "the swept Straddle lever must move the scalar across a REAL interval \
                     (got the degenerate point [{}, {}])",
                    attainable.0,
                    attainable.1
                );
                assert!(
                    attainable.1 < 999.0,
                    "attainable max {} must miss the band at 1000 (EmptyRegion, not auto-widen)",
                    attainable.1
                );
                assert_eq!(band, Band::center(1000.0, 0.5));
            }
            other => panic!(
                "an unreachable band over a genuinely-varying lever must be EmptyRegion (a design \
                 fault, AC-P15-02), NOT {other:?}"
            ),
        }
    }

    #[test]
    fn registering_emergence_dofs_does_not_perturb_the_seed_table_or_a_default_run() {
        // DETERMINISM / NEUTRALITY (NF-1/NF-2, OD-7): registering the emergence DoFs is pure
        // CALIBRATION METADATA — it does NOT mutate any constants or perturb a default run. The seed
        // table the solver starts from is the unmodified provisional (the DoFs only DESCRIBE levers;
        // the solver perturbs a COPY). Two `from_header` worlds from the provisional table are
        // byte-identical, and the provisional emergence levers are untouched by building the ledger.
        let before = ConstantsTable::provisional();
        let _ledger = Ledger::p1_seed(); // building the ledger must not touch any global / the table
        let after = ConstantsTable::provisional();
        assert_eq!(
            before.canonical_bytes(),
            after.canonical_bytes(),
            "registering DoFs must not perturb the provisional table (calibration metadata only)"
        );

        // A default-table from_header run is reproducible (the DoF registration adds no state).
        let w1 = WorldState::from_header(&crate::driver::reduced_header(&before, 7));
        let w2 = WorldState::from_header(&crate::driver::reduced_header(&before, 7));
        assert_eq!(
            population_arm_sum(&w1),
            population_arm_sum(&w2),
            "the seed run is deterministic; DoF registration perturbs nothing"
        );
    }
}
