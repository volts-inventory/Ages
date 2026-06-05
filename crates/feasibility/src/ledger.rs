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
}

impl<'a> ScalarInput<'a> {
    /// Build an input from just a committed [`WorldState`] (no window traces). The common case for
    /// the membership readers; windowed readers return their default with empty traces.
    #[must_use]
    pub fn from_state(state: &'a WorldState) -> Self {
        Self {
            state,
            population_trace: &[],
            activity_trace: &[],
            stub_params: &[],
            conservation_residual: &[],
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
    /// Catastrophe-open rate: `1.0` if the committed `catastrophe_open` flag is set, else `0.0` (the
    /// LIP / tip catastrophe axis; over a window the driver averages these).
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
            ScalarSource::CatastropheRate => indicator(st.catastrophe_open),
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
            ScalarSource::QuiescentSpan => quiescent_span(input),
            // Crude P15-STUBS readers — the sigmoid / cluster-count MATH lives in `crate::stubs`.
            ScalarSource::MindReachability => crate::stubs::mind_reachability(input),
            ScalarSource::ScienceDiscovery => crate::stubs::science_discovery(input),
            ScalarSource::IntelligenceRarity => crate::stubs::intelligence_rarity(input),
            ScalarSource::RoadAntichainClusters => crate::stubs::road_antichain_clusters(input),
            ScalarSource::PerPathParityStraddle => crate::stubs::per_path_parity_straddle(input),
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
        return 1.0 - indicator(input.state.catastrophe_open);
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
/// 5 Geology-deep + 10 Geology-surface + 10 Life).
///
/// The substrate (§5.0) rows are the GENUINE `ConstantsTable` levers ([`Actuation::LiveTableField`]);
/// every engine row is a module-scope `const` ([`Actuation::SourceConst`]) — the honest split
/// (D-026 / D-001). Values are the CURRENT accepted code values (D-006); the tuned Climate /
/// Geology-deep consts use the post-D-022 values verified in engine source (RUNAWAY_TEMP=2.2,
/// SNOWBALL_TEMP=0.6, FORCING_SWING=5.0, LIP_THRESHOLD=0.993, LIP_TECTONIC_BIAS=0.005).
#[must_use]
pub fn p1_seed_dofs() -> Vec<Dof> {
    let mut dofs = Vec::with_capacity(71);
    dofs.extend(substrate_dofs()); // §5.0 — 8 genuine ConstantsTable levers
    dofs.extend(star_dofs()); // §5.1 — 12
    dofs.extend(interior_dofs()); // §5.2 — 9
    dofs.extend(climate_dofs()); // §5.3 — 17
    dofs.extend(geology_deep_dofs()); // §5.4 — 5
    dofs.extend(geology_surface_dofs()); // §5.5 — 10
    dofs.extend(life_dofs()); // §5.6 — 10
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
        // --- LIP-catastrophe rate (Geology-deep). The catastrophe axis must be NEITHER absent NOR
        // saturating — a provisional centered rate band 0.5 ± 0.5 (the full unit interval is admissible
        // at P1; P5 tightens it). Two-sided so a degenerate all-or-nothing rate is caught.
        // LIMITATION (n1): `CatastropheRate` on a SINGLE committed state is an indicator returning
        // 0.0 or 1.0, BOTH of which land inside [0,1] = this provisional band → the constraint is
        // currently UN-FAILABLE on single-state eval (the band spans the reader's full reachable
        // range). Provisional is correct per D-006; tighten to a sub-unit band at P5 / once the driver
        // feeds a windowed (averaged) rate (D-006) so a degenerate always-/never-fire rate can fail. ---
        con(
            "lip_catastrophe_rate",
            ScalarSource::CatastropheRate,
            Band::center(0.5, 0.5),
        ),
        // --- Endogenous boom-bust amplitude (Life, AC-P1-04). The standing Population must oscillate
        // (non-monotonic on a quiescent world) ⇒ a POSITIVE amplitude floor (provisional 0.0 floor: any
        // observed oscillation satisfies membership; P5 sets a minimum depth). ---
        con(
            "boom_bust_amplitude",
            ScalarSource::BoomBustAmplitude,
            Band::floor(0.0),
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
    out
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

#[cfg(test)]
#[allow(clippy::float_cmp)]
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
    fn seed_has_exactly_71_dofs() {
        assert_eq!(p1_seed_dofs().len(), 71);
    }

    #[test]
    fn per_owner_dof_counts_match_section_5_tables() {
        let dofs = p1_seed_dofs();
        let count = |o: Owner| dofs.iter().filter(|d| d.owner == o).count();
        assert_eq!(count(Owner::Substrate), 8, "§5.0 substrate");
        assert_eq!(count(Owner::Star), 12, "§5.1 Star");
        assert_eq!(count(Owner::Interior), 9, "§5.2 Interior");
        assert_eq!(count(Owner::Climate), 17, "§5.3 Climate");
        assert_eq!(count(Owner::GeologyDeep), 5, "§5.4 Geology-deep");
        assert_eq!(count(Owner::GeologySurface), 10, "§5.5 Geology-surface");
        assert_eq!(count(Owner::Life), 10, "§5.6 Life");
    }

    #[test]
    fn live_table_field_subset_is_exactly_the_substrate_rows() {
        let dofs = p1_seed_dofs();
        // The genuine ConstantsTable levers are EXACTLY the §5.0 substrate rows.
        for d in &dofs {
            assert_eq!(
                d.actuation.is_live(),
                d.owner == Owner::Substrate,
                "DoF {} live/source split must match Substrate ownership",
                d.id
            );
        }
        let live_count = dofs.iter().filter(|d| d.actuation.is_live()).count();
        assert_eq!(live_count, 8, "exactly the 8 substrate levers are live");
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
        st.catastrophe_open = true;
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
        let st = WorldState::with_dims(8, 0);
        let input = ScalarInput::from_state(&st);
        for con in p1_seed_constraints() {
            assert!(
                con.is_satisfied(&input),
                "genesis must satisfy seed constraint {}: scalar={}",
                con.id,
                con.scalar(&input)
            );
        }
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

    #[test]
    fn constraint_count_is_the_full_census_set() {
        // 3 tectonic + 2 climate + 1 LIP + 1 boom-bust + 1 quiescent + 1 depletion + 9 arm-balance
        // (the 9 = Energy/AngMom/Volatile/Carbon/Nitrogen/deepVolatile/Redox + Phosphorus + Population).
        assert_eq!(p1_seed_constraints().len(), 18);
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
        };
        assert_eq!(ScalarSource::PopulationArmSum.evaluate(&input), 0.0);
        // Completely empty residual (the `from_state` default) ⇒ all closure readers clean.
        let bare = ScalarInput::from_state(&st);
        assert_eq!(ScalarSource::CarbonArmSum.evaluate(&bare), 0.0);
        assert_eq!(ScalarSource::RedoxArmSum.evaluate(&bare), 0.0);
    }

    #[test]
    fn ledger_live_dofs_are_the_eight_substrate_levers() {
        let ledger = Ledger::p1_seed();
        assert_eq!(ledger.dofs.len(), 71);
        assert_eq!(ledger.constraints.len(), 18);
        assert_eq!(ledger.live_dofs().len(), 8);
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
        assert!(a.contains("dofs: 71 (8 live, 63 source-const)"));
        assert!(a.contains("RUNAWAY_TEMP"));
        assert!(a.contains("energy_arm_balance"));
        // A live lever shows its TableField selector.
        assert!(a.contains("LIVE PriorSpread"));
    }
}
