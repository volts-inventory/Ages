//! Reduced-grid real-engine runner (P15-DRIVER).
//!
//! This module holds the deterministic, build-time, NON-random reduced-grid driver that exercises
//! the REAL lower-half engine set and produces the committed aggregates the ledger's
//! [`crate::ledger::ScalarSource`] readers consume. [`run_reduced`] builds a real
//! [`ages_world::Header`] from a candidate [`ages_constants::ConstantsTable`] + a seed, constructs
//! the full life set ([`ages_engines::full_life_set`]), and steps it through the pure kernel
//! ([`ages_engine::step_with`]) on a deliberately SMALL grid for a FIXED macro-tick budget — the
//! genuine engine code path, kept cheap enough that the solver can call it on every lattice node.
//!
//! # The one live P1 lever, and the seven inert substrate levers (DECISIONS D-028 item 1)
//!
//! The P1 engines HARDCODE their provisional physics constants and read NO
//! [`ages_constants::ConstantsTable`] directly — the frozen `Engine::advance` takes no
//! `&ConstantsTable`. The table reaches a committed run ONLY through the `Schedule` the scheduler
//! plans each tick ([`ages_schedule::plan_step`] consumes `n_sub[epoch]` and the `step_floor`-shrunk
//! `Δt`). So of the 8 genuine `ConstantsTable` LiveDof levers the P1.5 seed exposes
//! ([`crate::ledger::p1_seed_dofs`]):
//!
//! - the run-epoch **`n_sub`** is the ONE genuinely live P1 lever — it shapes the fine sub-step count
//!   the host fires the Fast/Intermediate tiers at, so perturbing it moves the committed trajectory
//!   (proven non-vacuously by `seeded_run_responds_to_the_p1_seed_n_sub_dof`, perturbing the actual
//!   [`crate::ledger::p1_seed_dofs`] `n_sub` DoF). It is live ONLY at an epoch the run actually
//!   VISITS — which is why this driver RE-CLASSIFIES the epoch each tick (below);
//! - `step_floor` is NOT live on this world — it only binds when an admissibility ceiling shrinks
//!   `Δt` below it, and the reduced-grid genesis world's fluxes never push `Δt` that low (NIT-1);
//! - the other **7** substrate levers (`prior_spread`, `lambda[*]`, `epsilon_depletion`,
//!   `gate_bands[*].center`, `hysteresis_widths[*]`, `caps.*`) are read by NO engine and so are INERT
//!   through this driver — they are encoded in the 71-DoF seed for the P5 hand-off but UN-ACTUATED at
//!   P1.5. Wiring the table into engine physics (so `lambda`/`gate_bands`/caps move a committed run)
//!   is a **P5 calibration / engine-wiring task, explicitly OUT of scope here** (D-028). This is not a
//!   probe defect: surfacing exactly this inert-lever reality is what P1.5 exists to do (SPEC §P1.5).
//!
//! # Epoch faithfulness: re-classify each tick from the committed aggregates (D-028 item 2(a))
//!
//! The run does NOT pin a single epoch. Each tick it RE-CLASSIFIES the committed world via the REAL
//! production classifier ([`ages_schedule::classify`], the same hysteresis classifier the CLI drives),
//! so the world naturally moves through epochs (a seeded biosphere ramps through
//! `BiosphericQuiescent → BiosphericActive → CatastropheActive`). This is what makes the seed's
//! `n_sub` DoF — `TableField::NSub(CatastropheActive.index())`, an index the seeded run reliably
//! REACHES — a LIVE lever: `plan_step` reads `n_sub[that visited epoch]` into the firing structure.
//! The classifier is a pure, deterministic function of committed state (no RNG/clock), so the run
//! stays a pure function of its inputs (NF-1).
//!
//! # What the solver gets
//!
//! [`run_reduced`] returns a [`ReducedOutcome`] bundling the final committed [`ages_world::WorldState`]
//! plus two per-macro-tick window traces (one sample appended after each committed macro step):
//!
//! - `population_trace` — the standing LIVE-cohort population (`Σ value` over the [`LIVE_SLOT`] of
//!   every cell, the boom-bust observable). Consumed by the
//!   [`crate::ledger::ScalarSource::BoomBustAmplitude`] reader (its `max - min` over the trace). NOT
//!   the conserved Σ-over-all-slots total (which is flat by construction — see the field doc on
//!   [`ReducedOutcome::population_trace`]).
//! - `activity_trace` — the single committed dynamical-`activity` scalar
//!   ([`ages_world::WorldState::activity`]) at each tick. Consumed by the
//!   [`crate::ledger::ScalarSource::QuiescentSpan`] reader.
//!
//! Both traces are `Vec<f64>` — EXACTLY the element type of the ledger's
//! [`crate::ledger::ScalarInput`] `population_trace` / `activity_trace` slices, so the SOLVER can
//! build a `ScalarInput { state, population_trace, activity_trace, .. }` directly from a
//! `ReducedOutcome` (borrowing the final state + the two `Vec`s as slices). The driver does NOT
//! construct a `ScalarInput` itself (that is the solver's job — D-026); it only matches the
//! representation.
//!
//! # Determinism (NF-1)
//!
//! [`run_reduced`] is a PURE function of `(constants, seed)`: it introduces NO RNG, no clock, no
//! thread spawning, and holds no global state. All randomness inside the engines is the kernel's
//! coordinate-addressed, pinned-FP path (the seed + draw-schema version travel through the
//! [`ages_world::Header`] into each [`ages_engine::RunCtx`] / `StepCtx`), so the byte-determinism is
//! inherited from `step_with` (the same path the multi-rate harness drives). Two calls with equal
//! `(constants, seed)` therefore yield field-identical outcomes.
//!
//! # NF-7 (engines never panic)
//!
//! Every failure is returned as a VALUE: [`run_reduced`] returns `Result<ReducedOutcome,
//! DriverError>`, where [`DriverError`] honestly distinguishes the two failure modes — an engine-set
//! registration error ([`DriverError::EngineSet`], structurally impossible for [`full_life_set`]'s
//! IDs `1..=6` but surfaced as a value rather than `unwrap`ped) and a per-macro-step kernel failure
//! ([`DriverError::Step`], e.g. a conservation residual past tolerance). A terminal error is a
//! documented outcome the solver reads as an infeasible candidate; it is NEVER `unwrap`ped or
//! silently swallowed.
//
// `doc_markdown` (pedantic) fires on the domain jargon this module's prose uses — `DoF` (degrees of
// freedom), `SoA` (structure-of-arrays), `NF-1`/`NF-7` — backticking every prose occurrence hurts
// readability without value (L08/L23/L27); the genuine code identifiers are already backticked.
#![allow(clippy::doc_markdown)]

use ages_constants::ConstantsTable;
use ages_engine::{step_with, EngineSetError, RunCtx};
use ages_engines::full_life_set;
use ages_schedule::{classify, plan_step, EpochClass};
use ages_world::{Header, Invariant, StepError, WorldState};

/// The reduced grid cell count the build-time driver runs on (VERSIONED module const).
///
/// The solver calls [`run_reduced`] on every node of a DoF lattice, so the per-call cost must stay
/// small. The engine code path is grid-`O(n_cells)` per sub-step; a SMALL cell count keeps a full
/// `MACRO_TICK_BUDGET` run cheap while still exercising the real per-cell SoA arrays (insolation,
/// surface temperature, nutrient/Phosphorus, lineage population) so the modes / arms / boom-bust
/// genuinely evolve. `8` is small enough that `8 cells × budget` is a handful of millimeter-scale
/// steps yet large enough that the equal-area grid has real polar caps + a collar band (the
/// `ages-grid` tessellation needs `>= 2` cells; `8` gives non-degenerate adjacency).
///
/// Cost/fidelity tradeoff: a finer grid would only refine the *spatial* resolution of fields the
/// feasibility readers already reduce to scalars (mode fractions, arm sums, the standing-Population
/// total); the deciding dynamics (climate/tectonic modes, catastrophe tipping, boom-bust demography)
/// are driven by the per-cell forcing which is already present at `8` cells. Refining cells buys no
/// new *structural* reachability for the census-relevant scalars, only longer build-time evaluation.
pub const REDUCED_N_CELLS: u32 = 8;

/// The fixed number of committed macro steps the driver advances (VERSIONED module const).
///
/// Long enough that the slow/intermediate/fast tiers all fire many times and the endogenous
/// boom-bust demography + mode transitions have room to MOVE (so the windowed readers — boom-bust
/// amplitude, quiescent span — see real traces), but bounded so the solver's per-node cost is a
/// fixed, small constant. The trace length equals this budget (one sample per committed macro tick).
///
/// Cost/fidelity tradeoff: the total per-call work is `MACRO_TICK_BUDGET × n_sub × REDUCED_N_CELLS`
/// engine firings. A larger budget would let slower attractors settle, but the feasibility ledger
/// grades REACHABILITY of the deciding regimes (does a mode / a boom-bust amplitude / a quiescent
/// span occur within the window), not a converged steady state — so a modest budget that lets the
/// transients fire is the right fidelity for the structural verdict.
///
/// SUFFICIENCY (NIT-2): 48 ticks suffices UNCONDITIONALLY for the mode / tectonic axes (the
/// climate / tectonic transitions fire within the first handful of macro steps) and, WITH a seeded
/// biosphere (the [`run_reduced_from_state`] injection path the harness drives), for the demographic
/// axes (the boom-bust LIVE-cohort oscillation has tens of cycles' room). It is NOT a claim that the
/// genesis-ZERO population channel becomes non-degenerate — that channel stays flat without a seeded
/// biosphere (the Life boom-bust needs a starter cohort; see [`run_reduced`]).
pub const MACRO_TICK_BUDGET: u64 = 48;

/// The epoch the per-tick re-classification STARTS from (the genesis `prev_epoch` seed for the
/// hysteresis classifier; VERSIONED module const).
///
/// The driver does NOT pin the run to one epoch (D-028 item 2(a)): each tick it RE-CLASSIFIES the
/// committed world via [`ages_schedule::classify`] (the production hysteresis classifier), threading
/// the previous committed class through as the hysteresis `prev_epoch`. `BiosphericQuiescent` is the
/// natural genesis seed for a (possibly) biospheric world — the classifier then walks the run up
/// through `BiosphericActive`/`CatastropheActive` as the committed aggregates demand. Holding the
/// SEED fixed keeps the run a PURE deterministic function of its inputs (the classifier reads only
/// committed state — no RNG/clock); the `n_sub`/`Δt` for each VISITED epoch are derived from the
/// candidate constants via [`ages_schedule::plan_step`], so the run-epoch `n_sub` lever moves the
/// firing structure at whatever epoch the run actually reaches.
const INITIAL_EPOCH: EpochClass = EpochClass::BiosphericQuiescent;

/// The standing live-cohort lineage slot (the boom-bust trajectory observable). Mirrors `life.rs`'s
/// private `LIVE_SLOT = 0`: births move `SEED_SLOT → LIVE_SLOT`, deaths move `LIVE_SLOT → DEATH_SLOT`,
/// so the LIVE slot is the oscillating standing-population channel (AC-P1-04). The conserved Σ over
/// ALL slots is invariant (births/deaths are within-pool paired transfers), so the boom-bust signal
/// lives in the LIVE slot ALONE — that is what the `population_trace` samples (see
/// [`standing_live_population`]).
const LIVE_SLOT: usize = 0;

/// A terminal failure of [`run_reduced`], returned as a VALUE (NF-7 — never a panic).
///
/// Honestly distinguishes the two failure modes so the solver can diagnose an infeasible candidate:
/// an engine-set registration error (structurally impossible for [`full_life_set`], but surfaced
/// rather than `unwrap`ped) versus a per-macro-step kernel failure (the real one — a conservation
/// residual past tolerance, an admissibility exhaustion, etc.).
#[derive(Clone, PartialEq, Debug)]
pub enum DriverError {
    /// The engine set failed to register (cannot occur for [`full_life_set`]'s IDs `1..=6`; carried
    /// as a value for honest totality, NF-7).
    EngineSet(EngineSetError),
    /// A committed macro step returned a [`ages_world::StepError`] (the genuine failure path — a
    /// conservation residual, an admissibility exhaustion, or a schema mismatch). Surfaced verbatim
    /// so the solver reads the candidate as infeasible WITHOUT clamping or retrying.
    Step(StepError),
}

impl From<EngineSetError> for DriverError {
    fn from(e: EngineSetError) -> Self {
        DriverError::EngineSet(e)
    }
}

impl From<StepError> for DriverError {
    fn from(e: StepError) -> Self {
        DriverError::Step(e)
    }
}

/// The committed outcome of a reduced-grid real-engine run (P15-DRIVER → P15-SOLVER hand-off).
///
/// Bundles the final committed [`ages_world::WorldState`] with the two per-macro-tick window traces
/// the ledger's windowed readers consume. The solver borrows `state` + the two `Vec`s as slices to
/// build a [`crate::ledger::ScalarInput`] (the trace element types — `f64` — MATCH the ledger's
/// `population_trace` / `activity_trace` slices by construction).
#[derive(Clone, Debug)]
pub struct ReducedOutcome {
    /// The final committed reduced-grid world state (after `MACRO_TICK_BUDGET` macro steps). The
    /// always-present input to the membership readers (mode fractions, arm sums, catastrophe rate).
    pub state: WorldState,
    /// One sample per macro tick of the STANDING LIVE-cohort population — `Σ value` over the
    /// [`LIVE_SLOT`] of every cell (the boom-bust trajectory observable, AC-P1-04). Length
    /// `== MACRO_TICK_BUDGET`. Consumed by the boom-bust amplitude reader (its `max - min`).
    ///
    /// NOTE: this is the LIVE-cohort channel, NOT the conserved Σ-over-ALL-slots Population total.
    /// The full Population pool is CONSERVED (births/deaths are within-pool paired transfers), so the
    /// all-slots total is flat by construction and would make boom-bust amplitude trivially `0`; the
    /// oscillation lives in the LIVE slot. The conserved all-slots total remains available on `state`
    /// via [`crate::ledger::ScalarSource::PopulationArmSum`] (the closure-axis membership reader).
    pub population_trace: Vec<f64>,
    /// One sample per macro tick of the committed dynamical-`activity` scalar
    /// ([`ages_world::WorldState::activity`]). Length `== MACRO_TICK_BUDGET`. Consumed by the
    /// quiescent-span reader.
    pub activity_trace: Vec<f64>,
    /// The per-invariant conservation CLOSURE residual across the whole reduced-grid run (DECISIONS
    /// D-029): for each conserved invariant, `signed_total(final_state) − signed_total(initial_state)`,
    /// where the signed total is `Σ Stock::value()` (WITH sign — NOT `Σ|value|`) over that invariant's
    /// committed arms. Conservation preserves the SIGNED / net sum (Σ|arms| is throughput, not the
    /// conserved quantity — L15), so for ANY COMPLETED run this residual is `≈ 0` to the closure
    /// tolerance: `step_with` asserts closure per committed transition (NF-2), so a run that did NOT
    /// close returns a [`DriverError::Step`] and never produces a [`ReducedOutcome`] at all.
    ///
    /// One entry per invariant the 9 ledger arm-balance constraints grade — Energy, AngularMomentum,
    /// Volatile(`SpeciesId(0)`), Carbon, Nitrogen, deep-Volatile(`SpeciesId(1)`), Redox, Phosphorus,
    /// Population — in the deterministic order [`ages_world::WorldState::conserved_arm_magnitudes`]
    /// returns them (the ledger looks the residual up by [`Invariant`], so the order is informational).
    /// The ledger's `*ArmSum` arm-balance readers read THIS (the closure axis, D-029), NOT the absolute
    /// Σ|arms| magnitude (whose calibrated bands are deferred to P5).
    pub conservation_residual: Vec<(Invariant, f64)>,
}

/// Drive the REAL lower-half engine set from the GENESIS-ZERO reduced world for a fixed macro-tick
/// budget and return the committed [`ReducedOutcome`] (final state + the two window traces).
///
/// The genesis-zero convenience wrapper: it builds a [`ages_world::Header`] that fingerprints
/// `constants` (D-007) + carries `seed`, sizes the world to [`REDUCED_N_CELLS`], constructs the
/// genesis [`ages_world::WorldState::from_header`] (every lineage reservoir at `0.0`), and delegates
/// to [`run_reduced_from_state`]. A PURE deterministic function of `(constants, seed)`.
///
/// HONEST SCOPE (D-001 / D-028): from a genesis-ZERO world the `population_trace` is FLAT — Life's
/// boom-bust needs a SEEDED starter biosphere, and the only genesis-seed door
/// (`WorldState::seed_lineage_population`) is `testonly`-gated (the AC-P0-06 firewall, L18), ABSENT
/// from this LIBRARY crate's default-feature API. This LIBRARY does NOT fabricate a biosphere. The
/// HARNESS (with the `ages-world/testonly` DEV-dependency) builds a seeded initial state and calls
/// [`run_reduced_from_state`] to get a non-degenerate demographic trace; the genesis-zero
/// `activity_trace` is still non-vacuous (a transient ramps over the budget). The library staying
/// production-clean (no `testonly` in its `[dependencies]`) is what keeps AC-P0-06 intact.
///
/// # Errors
///
/// See [`run_reduced_from_state`] — [`DriverError::Step`] (a committed-step kernel failure) or
/// [`DriverError::EngineSet`] (registration, structurally impossible for [`full_life_set`]).
pub fn run_reduced(constants: &ConstantsTable, seed: u64) -> Result<ReducedOutcome, DriverError> {
    let header = reduced_header(constants, seed);
    let initial = WorldState::from_header(&header);
    run_reduced_from_state(initial, constants, seed)
}

/// Build the reduced-grid [`ages_world::Header`] for `(constants, seed)`: the candidate table with
/// its grid clamped to [`REDUCED_N_CELLS`] (so the build-time cost is bounded) while still
/// fingerprinting the FULL candidate table (D-007 — every lever the solver moves is honored
/// verbatim). The single source of truth for the header the genesis-zero and injection paths share,
/// so a caller seeding a biosphere sizes its initial state to the SAME grid the run uses.
#[must_use]
pub fn reduced_header(constants: &ConstantsTable, seed: u64) -> Header {
    let mut reduced = *constants;
    reduced.n_cells_default = REDUCED_N_CELLS;
    // Planet radius is a fixed structural scale (1.0); it is not a feasibility lever.
    Header::new(seed, reduced, 1.0)
}

/// Drive the REAL lower-half engine set from a CALLER-SUPPLIED initial [`ages_world::WorldState`] for
/// a fixed macro-tick budget and return the committed [`ReducedOutcome`] (final state + window traces).
///
/// The injection entry point (D-028 item 2(b)): the caller supplies the genesis world to step FROM,
/// instead of always [`ages_world::WorldState::from_header`]. This is how the HARNESS seeds a
/// biosphere — it builds an initial state (via [`reduced_header`] + the `testonly`
/// `seed_lineage_population` genesis ctor, which it has as a DEV-dependency) and passes it in. The
/// LIBRARY itself NEVER calls `seed_lineage_population` (that would pull `testonly` into the
/// production `[dependencies]` and re-open AC-P0-06, L18); seeding is entirely caller-supplied.
/// [`run_reduced`] is the genesis-zero convenience wrapper that builds `from_header` and calls this.
///
/// `constants` + `seed` are passed alongside `initial` so the run re-fingerprints / re-plans against
/// the SAME candidate the caller built the state under (the header is rebuilt internally via
/// [`reduced_header`] for the per-tick schedule + the `RunCtx` coordinate). The caller is responsible
/// for sizing `initial` to [`REDUCED_N_CELLS`] (use [`reduced_header`]); a mismatched grid is not a
/// panic — it simply runs the world as supplied (the engines are total over any committed shape).
///
/// # Epoch faithfulness + lever responsiveness
///
/// Each tick the run RE-CLASSIFIES the committed world via [`ages_schedule::classify`] (the
/// production hysteresis classifier, threading the previous committed class as `prev_epoch` from the
/// [`INITIAL_EPOCH`] seed), then plans the macro step from the CANDIDATE constants via
/// [`ages_schedule::plan_step`] for that VISITED epoch. The engines read NO `ConstantsTable` directly
/// — the table reaches them ONLY through the `Schedule` (`n_sub[epoch]`, the `step_floor`-shrunk
/// `Δt`). So the run-epoch `n_sub` lever moves the firing structure → moves the committed trajectory
/// AT an epoch the run actually visits (a seeded biosphere reaches `CatastropheActive`, the seed's
/// `n_sub` DoF index — D-028 item 2(a)). After each committed step it appends the standing LIVE-cohort
/// population + the committed `activity` to the two traces.
///
/// PURE + deterministic (NF-1): no RNG / clock / thread is introduced; the classifier + planner read
/// only committed state, and all engine randomness is the kernel's coordinate-addressed path. Two
/// calls with field-identical `(initial, constants, seed)` yield byte-identical outcomes.
///
/// # Errors
///
/// Returns a [`DriverError`]: [`DriverError::Step`] if a macro step returned a
/// [`ages_world::StepError`] (a conservation residual past tolerance, an engine abort, etc.), or
/// [`DriverError::EngineSet`] if the engine set failed to register (structurally impossible for
/// [`full_life_set`]). Failures-as-values (NF-7) — a terminal error is a documented outcome the
/// solver reads as an infeasible candidate; it is NEVER `unwrap`ped or silently swallowed.
pub fn run_reduced_from_state(
    initial: WorldState,
    constants: &ConstantsTable,
    seed: u64,
) -> Result<ReducedOutcome, DriverError> {
    let header = reduced_header(constants, seed);

    // The real engine set (Star + Interior + Climate + Geology-deep + Geology-surface + Life). The
    // only failure is a duplicate/out-of-range register ID, which `full_life_set` cannot trigger
    // (IDs 1..=6) — surfaced honestly as a `DriverError::EngineSet` value rather than a panic (NF-7).
    let set = full_life_set()?;

    // read-old / write-new committed state, advanced one macro step per tick (the same pattern the
    // multi-rate harness drives). The traces are pre-sized to the fixed budget (no reallocation);
    // `try_from` keeps the cast total (the crate denies `unwrap`, so `unwrap_or` is the fallback).
    let budget = usize::try_from(MACRO_TICK_BUDGET).unwrap_or(0);
    // Capture the initial SIGNED conserved totals BEFORE the run (the conservation "before"), so the
    // final residual can be computed against it (D-029). Conservation closure is about whether the
    // SIGNED net sum is preserved across the deep-time run, not the absolute magnitude (L15).
    let initial_totals = signed_conserved_totals(&initial);
    let mut committed = initial;
    let mut epoch = INITIAL_EPOCH;
    let mut population_trace: Vec<f64> = Vec::with_capacity(budget);
    let mut activity_trace: Vec<f64> = Vec::with_capacity(budget);

    for tick in 0..MACRO_TICK_BUDGET {
        // RE-CLASSIFY the committed world each tick via the REAL production classifier (the CLI path,
        // a pure deterministic fn of committed state + the table + the previous committed class). The
        // world naturally moves through epochs (a seeded biosphere ramps Quiescent→Active→Catastrophe),
        // so the run VISITS the epoch whose `n_sub` the P1.5 seed exposes — making that the one live
        // P1 lever (D-028 item 2(a)). Thread the new class forward as the next tick's `prev_epoch`.
        epoch = classify(&committed, epoch, &header.constants);
        // Plan the macro step from the CANDIDATE constants for that VISITED epoch. The engines read no
        // `ConstantsTable` directly — the table reaches them ONLY through the `Schedule` (fine
        // sub-step count `n_sub[epoch]`, the `Δt` after the scheduler's ceiling/floor shrink). So the
        // run-epoch `n_sub` lever moves the firing structure → moves the committed trajectory.
        let schedule = plan_step(&committed, epoch, &header.constants);
        let (next, _events) = step_with(
            &committed,
            &schedule,
            &set,
            RunCtx::from_header(&header, tick),
        )?;
        committed = next;
        // Sample the committed state AFTER the transition: the standing LIVE-cohort population (the
        // boom-bust observable) + the committed activity scalar. These are the ledger's window-trace
        // channels (boom-bust amplitude over the LIVE cohort; quiescent span over activity).
        population_trace.push(standing_live_population(&committed));
        activity_trace.push(committed.activity);
    }

    // The conservation closure residual across the whole run (D-029): signed final − signed initial,
    // per invariant. ≈ 0 by construction for this COMPLETED run (each committed transition asserted
    // closure or the run would have returned a DriverError above). This is the closure axis the
    // ledger's 9 arm-balance constraints grade — NOT the absolute Σ|arms| magnitude.
    let conservation_residual = closure_residual(&initial_totals, &committed);

    Ok(ReducedOutcome {
        state: committed,
        population_trace,
        activity_trace,
        conservation_residual,
    })
}

/// The standing LIVE-cohort population: `Σ value` over the [`LIVE_SLOT`] of every cell — the
/// boom-bust trajectory observable (AC-P1-04).
///
/// This is the OSCILLATING channel: births move `SEED_SLOT → LIVE_SLOT` and deaths move
/// `LIVE_SLOT → DEATH_SLOT`, so the LIVE slot rises and falls while the conserved Σ over ALL slots
/// stays invariant. Sampling the LIVE slot (not the conserved all-slots total) is what makes
/// `population_trace` non-degenerate under a seeded biosphere. The iteration order is the stored,
/// deterministic cell order (NF-1); a left fold over the small fixed grid is deterministic without
/// the canonical pairwise tree (the closure CHECK that needs it is elsewhere, L15). `0.0` for no
/// cells (total — NF-7).
fn standing_live_population(state: &WorldState) -> f64 {
    let mut sum = 0.0;
    for cell in state.lineage_population() {
        if let Some(slot) = cell.get(LIVE_SLOT) {
            sum += slot.value();
        }
    }
    sum
}

/// The SIGNED conserved total per invariant: for each conserved invariant, `Σ Stock::value()` over its
/// committed arms WITH sign (NOT `Σ|value|`). Conservation preserves the SIGNED / net sum of an
/// invariant's arms (Σ|arms| is throughput/inventory, L15); the closure residual D-029 grades is the
/// difference of THIS quantity between two committed states.
///
/// Delegates to [`ages_world::WorldState::conserved_arm_magnitudes`] (the single source of truth for
/// the per-invariant committed arm arrays, in its deterministic order), summing each arm array with
/// sign. A left fold over the small fixed-shape arm vectors is deterministic without the canonical
/// pairwise tree (the per-transition closure CHECK that uses it is `step_with`'s, L15); this is a
/// run-level diagnostic projection, not the per-transition ε_tol check. Total (NF-7) — no panic.
fn signed_conserved_totals(state: &WorldState) -> Vec<(Invariant, f64)> {
    state
        .conserved_arm_magnitudes()
        .into_iter()
        .map(|(inv, arms)| (inv, arms.iter().sum()))
        .collect()
}

/// The per-invariant conservation CLOSURE residual between a captured `before` set of signed totals
/// and `final_state` (D-029): `signed_total(final) − before_total` per invariant, paired by
/// [`Invariant`]. For any COMPLETED run this is `≈ 0` to closure tolerance (`step_with` asserts closure
/// per transition, NF-2, or aborts → the run never reaches here). Both ends expose the SAME invariant
/// set in the SAME order ([`ages_world::WorldState::conserved_arm_magnitudes`] is a pure fn of the
/// fixed schema), so the pairing is exact; a defensive `0.0` is used for any (impossible) missing
/// pairing rather than a panic. Total (NF-7).
fn closure_residual(
    before: &[(Invariant, f64)],
    final_state: &WorldState,
) -> Vec<(Invariant, f64)> {
    signed_conserved_totals(final_state)
        .into_iter()
        .map(|(inv, after_total)| {
            let before_total = before
                .iter()
                .find_map(|&(b_inv, b_total)| (b_inv == inv).then_some(b_total))
                .unwrap_or(0.0);
            (inv, after_total - before_total)
        })
        .collect()
}

/// The standing-Population total: `Σ|value|` over every `(cell, slot)` lineage-population reservoir.
///
/// Mirrors the ledger's `population_arm_sum` (the [`crate::ledger::ScalarSource::PopulationArmSum`]
/// closure-axis reader) so a membership check on the committed final state agrees with that reader —
/// the iteration order is the stored, deterministic cell-then-slot order (NF-1). A left fold over the
/// small fixed-shape reservoir is deterministic without the canonical pairwise tree (the separate
/// runtime closure check, L15). `0.0` for no cells / no slots (total — NF-7). This is the CONSERVED
/// all-slots total (invariant by construction); the `population_trace` instead samples the LIVE
/// cohort ([`standing_live_population`]) for the boom-bust signal. TEST-only — the run samples the
/// LIVE cohort; this proves the conserved-total view matches the ledger's closure-axis reader.
#[cfg(test)]
fn standing_population_total(state: &WorldState) -> f64 {
    let mut sum = 0.0;
    for cell in state.lineage_population() {
        for slot in cell {
            let v: f64 = slot.value();
            sum += v.abs();
        }
    }
    sum
}

#[cfg(test)]
#[allow(
    clippy::float_cmp,
    clippy::expect_used,
    clippy::cast_possible_truncation
)]
mod tests {
    use super::*;
    use ages_world::{Invariant, Stock};

    /// The bit-exact determinism fingerprint of an outcome: per-invariant final conserved arm
    /// magnitudes + both traces, all as `u64` bit patterns (the byte-identity NF-1 wants).
    type OutcomeBits = (Vec<(Invariant, Vec<u64>)>, Vec<u64>, Vec<u64>);

    /// A canonical fingerprint of an outcome for determinism comparison: the final committed
    /// conserved arm sums (bit-exact, per invariant) PLUS both traces (bit-exact). Comparing
    /// `f64` bit patterns (not `==`) proves byte-identity, which is what NF-1 wants (L10).
    fn outcome_bits(o: &ReducedOutcome) -> OutcomeBits {
        let arms: Vec<(Invariant, Vec<u64>)> = o
            .state
            .conserved_arm_magnitudes()
            .into_iter()
            .map(|(inv, mags)| (inv, mags.iter().map(|m| m.to_bits()).collect()))
            .collect();
        let pop: Vec<u64> = o.population_trace.iter().map(|v| v.to_bits()).collect();
        let act: Vec<u64> = o.activity_trace.iter().map(|v| v.to_bits()).collect();
        (arms, pop, act)
    }

    /// AC-P15 determinism (the AC-P0-01 analogue): `run_reduced(&c, s)` called twice yields a
    /// field-identical outcome — bit-exact final conserved sums AND bit-exact traces.
    #[test]
    fn run_reduced_is_deterministic() {
        let c = ConstantsTable::provisional();
        let seed = 0x0123_4567_89ab_cdef;
        let a = run_reduced(&c, seed).expect("reduced run closes");
        let b = run_reduced(&c, seed).expect("reduced run closes (replay)");
        assert_eq!(
            outcome_bits(&a),
            outcome_bits(&b),
            "run_reduced must be a pure function of (constants, seed) — byte-identical (NF-1)"
        );
    }

    /// The traces are sized to the fixed budget (one sample per committed macro tick).
    #[test]
    fn traces_have_one_sample_per_macro_tick() {
        let c = ConstantsTable::provisional();
        let o = run_reduced(&c, 7).expect("reduced run closes");
        assert_eq!(o.population_trace.len(), MACRO_TICK_BUDGET as usize);
        assert_eq!(o.activity_trace.len(), MACRO_TICK_BUDGET as usize);
    }

    /// The driver's conserved `standing_population_total` helper EQUALS the ledger's
    /// `PopulationArmSum` ARM-MAGNITUDE reader (`arm_magnitude`, the Σ|slots| inventory) on the SAME
    /// committed state — proving the membership-reader representation matches the driver's view.
    /// (NOTE: `PopulationArmSum.evaluate()` is a DIFFERENT channel — the conservation CLOSURE residual,
    /// ≈0 for any completed run — so this compares against `arm_magnitude`, not `evaluate`. The
    /// `population_trace` samples the LIVE cohort, yet another channel — see
    /// `population_trace_samples_the_live_cohort`.)
    #[test]
    fn standing_population_matches_ledger_population_arm_sum() {
        use crate::ledger::{ScalarInput, ScalarSource};
        let c = ConstantsTable::provisional();
        let o = run_reduced(&c, 11).expect("reduced run closes");
        let input = ScalarInput::from_state(&o.state);
        let ledger_sum = ScalarSource::PopulationArmSum
            .arm_magnitude(&input)
            .expect("PopulationArmSum exposes an arm-magnitude inventory reader");
        assert_eq!(
            standing_population_total(&o.state).to_bits(),
            ledger_sum.to_bits(),
            "the driver's standing-Population total must equal the ledger's PopulationArmSum arm-magnitude reader"
        );
    }

    /// The `population_trace`'s LAST sample is the committed final state's standing LIVE-cohort
    /// population (the boom-bust observable, [`standing_live_population`]) — proving the trace channel
    /// is the LIVE cohort, distinct from the conserved all-slots `PopulationArmSum` total.
    #[test]
    fn population_trace_samples_the_live_cohort() {
        let c = ConstantsTable::provisional();
        let o = run_reduced(&c, 11).expect("reduced run closes");
        assert_eq!(
            o.population_trace.last().map(|v| v.to_bits()),
            Some(standing_live_population(&o.state).to_bits()),
            "the last population_trace sample must be the committed final LIVE-cohort population"
        );
    }

    /// A trace `varies` iff some entry differs (bit-exact) from its first entry.
    fn varies(t: &[f64]) -> bool {
        match t.split_first() {
            Some((first, rest)) => rest.iter().any(|v| v.to_bits() != first.to_bits()),
            None => false,
        }
    }

    /// NON-VACUITY (genesis-zero path): over the default-constants genesis-ZERO run the world
    /// genuinely MOVES — the committed `activity` trace is non-degenerate (a transient ramps over the
    /// budget), so the windowed quiescent-span reader sees real data rather than a flat trace.
    ///
    /// HONEST SCOPE (D-001 / D-028 NIT-2): on the genesis-ZERO path the `population_trace` is FLAT —
    /// [`WorldState::from_header`] seeds every lineage reservoir to `0.0`, Life's boom-bust needs a
    /// SEEDED starter biosphere, and the only genesis-seed door (`seed_lineage_population`) is
    /// `testonly`-gated (the AC-P0-06 firewall, L18), absent from this LIBRARY crate's default API.
    /// The library does NOT fabricate population; the population channel becomes non-degenerate ONLY
    /// through the [`run_reduced_from_state`] injection path a seeded HARNESS drives (proven by
    /// `seeded_biosphere_population_trace_is_non_degenerate`). The `activity` channel is non-vacuous
    /// either way.
    #[test]
    fn activity_trace_is_non_degenerate() {
        let c = ConstantsTable::provisional();
        // NON-VACUITY is a property of the activity CHANNEL, not of one fixed seed: SOME world must have
        // a committed `activity` transient over the budget (else the windowed quiescent-span reader is
        // vacuous). The specific seed that transients is calibration-dependent (M7-CONSTANTS-FREEZE
        // re-tuned the luminosity-spread/climate levers, so which seeds tip climate / move `activity`
        // shifted), so scan a small seed range and require at least one varying trace rather than pinning
        // a single seed.
        let found = (0u64..32).any(|seed| {
            run_reduced(&c, seed)
                .ok()
                .is_some_and(|o| varies(&o.activity_trace))
        });
        assert!(
            found,
            "at least one of seeds 0..32 must have a committed activity trace that MOVES over the budget \
             (else the quiescent-span reader is vacuous)"
        );
    }

    /// Build a SEEDED-biosphere initial state for the reduced grid (the HARNESS's job, replicated in
    /// these `#[cfg(test)]` tests so the driver's seeded-path responsiveness is provable in-crate).
    ///
    /// Uses the `testonly` `WorldState::seed_lineage_population` genesis ctor (the crate has
    /// `ages-world/testonly` as a DEV-dependency, L29) — this is TEST-only, NOT a library route, so
    /// AC-P0-06 stays intact (the library's `[dependencies]` ages-world is default-features). Mirrors
    /// `life.rs`'s `quiescent_biosphere`: a small starter cohort in [`LIVE_SLOT`] + a large
    /// reproduction reservoir in `SEED_SLOT` (index 1) so the boom is reachable, warm low-radiation
    /// clement cells so productivity is high.
    fn seeded_biosphere(constants: &ConstantsTable, seed: u64) -> WorldState {
        const SEED_SLOT: usize = 1;
        let header = reduced_header(constants, seed);
        let mut ws = WorldState::from_header(&header);
        ws.climate_mode = ages_world::ClimateMode::Temperate;
        for c in 0..ws.n_cells {
            ws.surface_temp[c] = 1.5;
            ws.radiation_dose[c] = 0.1;
            ws.seed_lineage_population(c, LIVE_SLOT, 0.2);
            ws.seed_lineage_population(c, SEED_SLOT, 1000.0);
        }
        ws
    }

    /// NON-DEGENERACY of the demographic channel under a SEEDED biosphere (D-028 item 2(b)(i)): with
    /// a seeded starter biosphere injected via [`run_reduced_from_state`], the `population_trace` (the
    /// standing LIVE cohort) genuinely OSCILLATES — its boom-bust amplitude (`max - min`) is strictly
    /// positive — proving the demographic axes are reachable on the seeded path (where the genesis-zero
    /// path is honestly flat). Also asserts the ledger's `BoomBustAmplitude` reader on this trace is
    /// `> 0` (the exact channel the AC-P1-04 constraint grades).
    #[test]
    fn seeded_biosphere_population_trace_is_non_degenerate() {
        use crate::ledger::{ScalarInput, ScalarSource};
        let c = ConstantsTable::provisional();
        let seed = 7;
        let initial = seeded_biosphere(&c, seed);
        let o = run_reduced_from_state(initial, &c, seed).expect("seeded run closes");

        // The LIVE-cohort trace MOVES (boom-bust), unlike the flat genesis-zero population channel.
        assert!(
            varies(&o.population_trace),
            "a seeded biosphere must make the LIVE-cohort population_trace oscillate (boom-bust): {:?}",
            o.population_trace
        );
        // The ledger's boom-bust amplitude reader sees a strictly positive amplitude on this trace.
        let input = ScalarInput {
            state: &o.state,
            population_trace: &o.population_trace,
            activity_trace: &o.activity_trace,
            stub_params: &[],
            conservation_residual: &o.conservation_residual,
            census: None,
        };
        let amplitude = ScalarSource::BoomBustAmplitude.evaluate(&input);
        assert!(
            amplitude > 0.0,
            "seeded boom-bust amplitude must be > 0 (the AC-P1-04 demographic axis): {amplitude}"
        );
    }

    /// LEVER RESPONSIVENESS — the headline fix (D-028 item 2(a) / EX-SCHED MAJOR-1): perturbing the
    /// ACTUAL `p1_seed_dofs()` `n_sub` DoF (`TableField::NSub(4)` — CatastropheActive, the index the
    /// SOLVER sweeps) yields a DIFFERENT [`ReducedOutcome`] under a SEEDED biosphere, proving the
    /// solver's swept lever is genuinely LIVE through `run_reduced_from_state`.
    ///
    /// WHY a seeded biosphere + re-classification + `NSub(4)` (the honest reality, D-028): the engines
    /// read NO `ConstantsTable` directly — the table reaches the run ONLY via the planned `Schedule`
    /// (`n_sub[VISITED epoch]`). A seeded biosphere ramps the run up into `CatastropheActive` (index
    /// 4 — verified reachable), so `n_sub[4]` (the exact DoF the seed exposes,
    /// `substrate_dofs()` row `n_sub[4]`) is live and moves the firing structure → the committed
    /// trajectory. On the GENESIS-ZERO world the abiotic activity/conserved-arm trajectory still
    /// responds to `n_sub`, but the `population_trace` stays flat (no seeded cohort) — so the FULL
    /// demographic + n_sub responsiveness is demonstrated where it is real: a seeded biosphere.
    ///
    /// This pulls the perturbed table through the ledger's `TableField::perturbed` (read-only) — the
    /// exact actuation the solver performs — and asserts the seed's own `n_sub` DoF is the one moved.
    #[test]
    fn seeded_run_responds_to_the_p1_seed_n_sub_dof() {
        use crate::ledger::{p1_seed_dofs, Actuation, TableField};

        // Locate the ACTUAL `n_sub` LiveTableField DoF the P1.5 seed exposes (not a hand-picked
        // index) — proving the lever the SOLVER sweeps is the one that moves the run.
        let nsub_field = p1_seed_dofs()
            .into_iter()
            .find_map(|d| match d.actuation {
                Actuation::LiveTableField(tf @ TableField::NSub(_)) => Some(tf),
                _ => None,
            })
            .expect("the P1.5 seed exposes an n_sub LiveTableField DoF");
        // Sanity: it is the CatastropheActive index (4) — the epoch the seeded run reaches.
        assert_eq!(
            nsub_field,
            TableField::NSub(EpochClass::CatastropheActive.index())
        );

        let base = ConstantsTable::provisional();
        let seed = 7;
        // Perturb the seed's n_sub DoF well off its provisional value (the solver's actuation path).
        let perturbed_table = nsub_field.perturbed(&base, 4.0);

        let base_out = run_reduced_from_state(seeded_biosphere(&base, seed), &base, seed)
            .expect("base seeded run closes");
        let pert_out = run_reduced_from_state(
            seeded_biosphere(&perturbed_table, seed),
            &perturbed_table,
            seed,
        )
        .expect("perturbed seeded run closes");

        assert_ne!(
            outcome_bits(&base_out),
            outcome_bits(&pert_out),
            "perturbing the P1-seed n_sub DoF must change the seeded reduced outcome — the solver's \
             swept lever must be LIVE (else AC-P15-01 cannot be demonstrated as a moved trajectory)"
        );
    }

    /// DETERMINISM of the injection path (NF-1): two `run_reduced_from_state` calls with a
    /// field-identical seeded initial state + `(constants, seed)` are byte-identical — the
    /// re-classification uses the deterministic classifier, no RNG/clock/thread.
    #[test]
    fn run_reduced_from_state_is_deterministic() {
        let c = ConstantsTable::provisional();
        let seed = 0x0123_4567_89ab_cdef;
        let a = run_reduced_from_state(seeded_biosphere(&c, seed), &c, seed).expect("seeded run a");
        let b = run_reduced_from_state(seeded_biosphere(&c, seed), &c, seed).expect("seeded run b");
        assert_eq!(
            outcome_bits(&a),
            outcome_bits(&b),
            "run_reduced_from_state must be a pure function of its inputs — byte-identical (NF-1)"
        );
    }

    /// The genesis-zero wrapper equals the injection path from the genesis state (the wrapper is a
    /// thin convenience over `run_reduced_from_state` — D-028 item 2(b)).
    #[test]
    fn run_reduced_equals_injection_from_genesis_state() {
        let c = ConstantsTable::provisional();
        let seed = 11;
        let via_wrapper = run_reduced(&c, seed).expect("wrapper run closes");
        let header = reduced_header(&c, seed);
        let via_inject = run_reduced_from_state(WorldState::from_header(&header), &c, seed)
            .expect("injection run closes");
        assert_eq!(outcome_bits(&via_wrapper), outcome_bits(&via_inject));
    }

    /// The final committed state's conserved arms are finite (a closed run never emits a NaN/∞ arm
    /// magnitude — a sanity guard on the genuine engine path).
    #[test]
    fn final_conserved_arms_are_finite() {
        let c = ConstantsTable::provisional();
        let o = run_reduced(&c, 3).expect("reduced run closes");
        for (_inv, mags) in o.state.conserved_arm_magnitudes() {
            for m in mags {
                assert!(m.is_finite(), "a committed arm magnitude must be finite");
            }
        }
        // `Stock` is reachable through the conserved arms; touch the import so the genesis-zero
        // baseline assumption is documented in the test (the run started from a zero endowment).
        let zero = Stock::genesis(0.0);
        assert_eq!(zero.value(), 0.0);
    }

    /// The NF-7 error contract: both failure modes surface as `DriverError` VALUES (never panics).
    /// `run_reduced` cannot be driven to fail in a closing run, so we exercise the `From`
    /// conversions + variant shape directly (the documented infeasible-candidate channels the solver
    /// reads). This is a real test of the error-surfacing contract, not coverage padding.
    #[test]
    fn driver_error_surfaces_both_failure_modes_as_values() {
        // A `StepError` (a conservation residual) converts to `DriverError::Step` verbatim.
        let step_err = StepError::ConservationResidual {
            inv: Invariant::Carbon,
            residual: 1.0e-3,
            tol: 1.0e-9,
        };
        let de: DriverError = step_err.clone().into();
        assert_eq!(de, DriverError::Step(step_err));

        // An `EngineSetError` (structurally impossible for `full_life_set`, but a returned value)
        // converts to `DriverError::EngineSet` verbatim.
        let set_err = EngineSetError::DuplicateId { id: 3 };
        let de2: DriverError = set_err.into();
        assert_eq!(de2, DriverError::EngineSet(set_err));

        // The two variants are distinct (the solver can tell a step failure from a registration one).
        assert_ne!(de2, de);
    }

    /// The `varies` helper is total on the empty trace (returns `false` — no movement observable).
    #[test]
    fn varies_is_false_on_empty_trace() {
        assert!(!varies(&[]));
        assert!(!varies(&[1.0]));
        assert!(varies(&[1.0, 2.0]));
    }
}
