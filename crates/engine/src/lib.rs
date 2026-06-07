//! `ages-engine` — the [`Engine`] trait and the pure [`step`] kernel host that drives the fixed
//! engine order under read-old / write-new, then runs the per-transition conservation closure check.
//!
//! # The pure deterministic kernel (ARCHITECTURE §3.7, SPEC NF-7)
//!
//! [`step`] is the pure deterministic kernel: NO I/O, NO logging / `eprintln`, NO clock, NO global
//! mutable state, and NO threads spawned inside it. Every failure is a returned VALUE
//! ([`StepError`]), never a panic. Quantity moves ONLY through `ages_conserve::transfer` (here,
//! through [`Reservoirs::transfer_cells`], reachable solely inside the scoped
//! [`ages_world::WorldState::with_reservoirs`] accessor); nothing in the host fabricates or
//! duplicates quantity off-book.
//!
//! The kernel is meant to run on a dedicated FP-env-owning thread (`ages_numerics::fpenv`) wired at
//! the EDGE / CLI layer (P0-CLI), NOT here — [`step`] itself spawns no thread and touches no FP
//! environment. That wiring is a documented *expectation* of the caller, not a call this kernel makes.
//!
//! # What [`step`] does (P0 scope, ARCHITECTURE §3.6 nesting)
//!
//! 1. Build the macro-step nesting from the schedule via [`ages_schedule::MacroStepPlan::new`] and
//!    walk it in canonical firing order: the **slow** tier once at macro-step start, then for each of
//!    `n_sub` fine sub-steps the **intermediate** engines then the **fast** engines, each in
//!    canonical ascending-`ID` order, under read-old / write-new (each sub-step reads the previous
//!    committed intermediate state and writes a fresh one).
//! 2. Invoke each registered engine's [`Engine::advance`], threading a [`Reservoirs`] handle (the
//!    transfer-mediated route to the conserved cell arrays of `next`) and the event sink.
//! 3. After the committed macro transition (the final sub-step — [`ages_schedule::SubStepPlan::is_macro_commit`]),
//!    run the conservation closure check on the P0 nutrient reservoir: capture the arm magnitudes
//!    BEFORE (from `prev`) and AFTER (from the committed `next`) and call
//!    [`ages_conserve::assert_closure`]. A residual past tolerance is returned as
//!    [`StepError::ConservationResidual`] — the kernel NEVER clamps or rescales.
//! 4. Any engine returning `Err(StepError)` aborts the step with that value (failures-as-values).
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use ages_conserve::{assert_closure, ClosureResidual, Flux, Invariant};
use ages_numerics::SLOW_TIER_SENTINEL;

/// The real equal-area 2-D cell topology (ARCHITECTURE §3.5) carried by [`StepCtx`] (D-048#4 / OQ-2).
///
/// Re-exported from the std-only leaf `ages-grid` so a registered engine (only
/// `ages-engines::civilizations` today) can name the type behind `ctx.grid` WITHOUT taking its own
/// direct dependency on `ages-grid` — the grid arrives THROUGH `ages-engine`, the single seam that
/// owns the `StepCtx` contract.
pub use ages_grid::Grid;
use ages_schedule::{MacroStepPlan, RateTier, Schedule, SubStepPlan};
use ages_world::{Event, StepError, WorldState};

/// The per-(sub-)step coordinate the host threads into every [`Engine::advance`] so an engine can
/// build a **time-addressed** [`ages_numerics::DrawAddr`] without HOLDING the run seed (D-014,
/// ARCHITECTURE §4.1-A).
///
/// The host owns `seed` + `draw_schema_version` (from the run [`ages_world::Header`]) and builds a
/// fresh `StepCtx` for EACH tier firing, setting `macro_tick` from its committed macro-step counter
/// and `sub_step_coord` from the firing's position in the macro-step nesting:
/// - the **slow** tier fires once at macro-start → `sub_step_coord = SLOW_TIER_SENTINEL`
///   ([`ages_numerics::SLOW_TIER_SENTINEL`], the single source of truth — Mi1),
/// - each **fine** sub-step → its [`ages_schedule::SubStepPlan::sub_step_coord`] (the schedule-
///   invariant sim-time fraction).
///
/// # No absolute `t` (OQ-P1-A resolved — D-014)
///
/// `StepCtx` deliberately carries NO absolute simulation time. An engine derives elapsed time
/// LOCALLY from `macro_tick × dt`; a host-carried `t += dt` accumulator would be order-sensitive and
/// drift (a determinism hazard). `dt` is the current (sub-)step size (from [`Schedule::dt_macro`]);
/// `r̄ · dt` is the integrated amount a closed-form `accumulate` consumes.
///
/// Determinism (AC-P0-01) and perturbation independence (AC-P0-04) are preserved: each draw is still
/// a pure function of a distinct address (the coordinate RNG is stateless).
///
/// # Real-grid topology (OQ-2, D-048#4)
///
/// `StepCtx<'g>` also carries a borrowed [`Grid`] (`grid`) — the real equal-area 2-D cell topology
/// (ARCHITECTURE §3.5) the host builds ONCE per run from `header.grid` and lends to every firing. The
/// influence flux (F-M5-3, `ages-engines::civilizations`) advances over `grid.neighbors(c)` (the
/// canonical neighbor adjacency) instead of the 1-D cell-index chain. The borrow keeps `StepCtx`
/// `Copy` (a shared `&Grid` is `Copy`) and adds no per-firing allocation. Every OTHER engine's
/// `advance`/`propose_fluxes` ignores `grid`; the method SIGNATURES are unchanged (the grid rides
/// inside the existing `&StepCtx`). `PartialEq` is NOT derived: [`Grid`] is not `PartialEq` and the
/// equality was never used (engines compare the scalar coordinate fields they need directly).
#[derive(Clone, Copy, Debug)]
pub struct StepCtx<'g> {
    /// The run seed (the single addressing primitive — from the [`ages_world::Header`], host-held).
    pub seed: u64,
    /// The RNG draw-schema version (from the [`ages_world::Header`], host-held).
    pub draw_schema_version: u16,
    /// The committed macro-step index (monotone). Engines derive stellar/elapsed time from this × `dt`.
    pub macro_tick: u64,
    /// The sim-time FRACTION coordinate within the macro-step, or [`ages_numerics::SLOW_TIER_SENTINEL`]
    /// for the once-per-macro slow-tier firing (NOT an ordinal sub-step index — L10).
    pub sub_step_coord: u32,
    /// The current (sub-)step size (`Schedule::dt_macro`); `r̄ · dt` is the integrated amount.
    pub dt: f64,
    /// The real equal-area 2-D cell [`Grid`] (D-048#4 / OQ-2): the canonical neighbor adjacency the
    /// influence flux advances over. Built ONCE per run by the host from `header.grid` and lent by
    /// shared borrow to every firing (so `StepCtx` stays `Copy`). Only `civilizations` reads it.
    pub grid: &'g Grid,
}

/// The run-level coordinate the host needs to build a [`StepCtx`] for each firing: the seed +
/// draw-schema version (from the [`ages_world::Header`]) and the committed macro-step tick.
///
/// `step_with` takes a `RunCtx` so the host — NOT the engine — holds the run seed (D-014). The CLI /
/// harness already has the seed + draw-schema version from the Header and the macro tick from its
/// committed step loop, so threading it costs them one small `Copy` value at the call site.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct RunCtx {
    /// The run seed (from the [`ages_world::Header`]).
    pub seed: u64,
    /// The RNG draw-schema version (from the [`ages_world::Header`]).
    pub draw_schema_version: u16,
    /// The committed macro-step index this `step_with` call is driving (the host's loop counter).
    pub macro_tick: u64,
}

impl RunCtx {
    /// Build a [`RunCtx`] from a run [`ages_world::Header`] and the current committed macro tick.
    #[must_use]
    pub fn from_header(header: &ages_world::Header, macro_tick: u64) -> Self {
        Self {
            seed: header.seed,
            draw_schema_version: header.draw_schema_version,
            macro_tick,
        }
    }

    /// Build the [`StepCtx`] for one tier firing: this run coordinate, the firing's `sub_step_coord`,
    /// the (sub-)step size `dt`, and the host's borrowed real-grid topology `grid` (D-048#4 / OQ-2).
    ///
    /// Public so the flux-channel host (D-021) can build the per-firing `StepCtx` to pass to
    /// [`EngineSet::proposed_fluxes`] when sizing `dt` for admissibility (e.g. the macro-start firing
    /// uses `sub_step_coord = SLOW_TIER_SENTINEL` and the candidate macro `dt`). The host lends the
    /// SAME `&grid` it built once from `header.grid`; the borrow keeps the returned `StepCtx` `Copy`.
    #[must_use]
    pub fn step_ctx(self, grid: &Grid, sub_step_coord: u32, dt: f64) -> StepCtx<'_> {
        StepCtx {
            seed: self.seed,
            draw_schema_version: self.draw_schema_version,
            macro_tick: self.macro_tick,
            sub_step_coord,
            dt,
            grid,
        }
    }
}

/// The transfer-mediated reservoir handle an engine uses to move conserved quantity between nutrient
/// cells of the `next` [`WorldState`] (ARCHITECTURE §3.7 `Reservoirs`).
///
/// Re-exported from `ages-world` (where it lives as a transfer-mediated view over `WorldState`'s
/// conserved arrays) so the frozen `advance` signature and `ages_engine::Reservoirs` are unchanged.
/// It has a PRIVATE constructor and is built solely inside [`ages_world::WorldState::with_reservoirs`]
/// (the host's only path to lend one), so an engine can neither fabricate nor inject a token. The only
/// mutation route is the paired-`transfer` `Reservoirs::transfer_cells` (D-011).
pub use ages_world::Reservoirs;

/// The rate tier of an engine — the canonical phase ordering within the macro-step (ARCHITECTURE
/// §3.7 `RateClass`). This is the SAME concept as the scheduler's [`ages_schedule::RateTier`]; it is
/// re-exported here (rather than redefined) so there is a SINGLE source of truth and the host can
/// drive the schedule's canonical nesting without a conversion seam (ARCHITECTURE §3.6 / §3.7).
pub use ages_schedule::RateTier as RateClass;

/// The conserved [`Invariant`] the P0 nutrient reservoir contributes to.
///
/// `WorldState::nutrient` is the "Per-cell available + buried-nutrient stocks" reservoir, which maps
/// onto the [`Invariant::Phosphorus`] arm in the conserved-invariant set (`ages_conserve::reservoir`).
/// We reuse that existing variant — we do NOT invent a new one — and check closure against it after
/// the committed macro transition.
pub const P0_NUTRIENT_INVARIANT: Invariant = Invariant::Phosphorus;

/// An engine plugged into the host (ARCHITECTURE §3.7, frozen signature).
///
/// Each engine declares its number ([`Engine::ID`], `1..=12`) and rate tier ([`Engine::RATE`]). The
/// host fires engines in canonical order (by tier per the macro-step nesting, then ascending `ID`
/// within a tier) under read-old / write-new: [`Engine::advance`] reads the committed `prev` by `&`
/// and writes the disjoint `next` by `&mut`, moving quantity ONLY through the [`Reservoirs`] handle
/// and emitting events into `evs`. Failures are returned VALUES ([`StepError`]), never panics.
pub trait Engine {
    /// The engine number (`1..=12`); also the canonical intra-tier ordering key.
    const ID: u8;
    /// The rate tier (Slow | Intermediate | Fast) — which macro-step phase this engine fires in.
    const RATE: RateClass;

    /// Advance one (sub-)step: read the committed `prev` by `&`, write the disjoint `next` by `&mut`,
    /// move conserved quantity ONLY through `arms` (the [`Reservoirs`] paired-`transfer` handle), and
    /// emit any events into `evs`.
    ///
    /// `ctx` (D-014) is the per-firing time-address coordinate: the engine builds a
    /// [`ages_numerics::DrawAddr`] from `ctx.seed` / `ctx.draw_schema_version` / `ctx.macro_tick` /
    /// `ctx.sub_step_coord` plus its own `engine_id` / `cell_index` / `purpose_tag`. The engine does
    /// NOT hold the seed; it reads it from `ctx`.
    ///
    /// # Errors
    ///
    /// Returns a [`StepError`] value to abort the step (failures-as-values, NF-7); the host
    /// propagates it up unchanged.
    fn advance(
        &self,
        ctx: &StepCtx<'_>,
        prev: &WorldState,
        next: &mut WorldState,
        arms: &mut Reservoirs,
        sched: &Schedule,
        evs: &mut Vec<Event>,
    ) -> Result<(), StepError>;

    /// Declare the conserved [`Flux`]es this engine PROPOSES to apply over the upcoming (sub-)step, as
    /// a PURE function of the COMMITTED `prev` [`WorldState`] + the per-firing [`StepCtx`] (the §3.7
    /// amendment — D-021).
    ///
    /// # Why a separate channel (additive, default-empty)
    ///
    /// The scheduler must size `dt` for admissibility (the rΔt ceiling, AC-P1-02a; the
    /// integrated-mortality positivity floor, AC-P1-02b) BEFORE `advance` runs — `advance` already
    /// COMMITS the move, so by then it is too late to shrink. `propose_fluxes` is therefore a
    /// read-only DECLARATION the host collects ([`EngineSet::proposed_fluxes`]) and feeds to
    /// [`ages_schedule::plan_step_with_fluxes`], which probes [`ages_conserve::admissible`] and shrinks
    /// the step. It mutates nothing, moves no quantity, and emits no events.
    ///
    /// # Additive / determinism
    ///
    /// The default returns an EMPTY `Vec`, so every existing engine is UNAFFECTED (they propose no
    /// flux and behave exactly as before — the amendment is purely additive). Climate (its stiff
    /// greenhouse growth term, AC-P1-02a) and Life (its integrated mortality, AC-P1-02b) override it.
    /// It MUST be a pure deterministic function of `prev` + `ctx` (no clock, no I/O, no
    /// nondeterministic iteration) so the collected flux set — and thus the planned `dt` — is
    /// byte-identical run-to-run (AC-P1-05).
    #[must_use]
    fn propose_fluxes(&self, prev: &WorldState, ctx: &StepCtx<'_>) -> Vec<Flux> {
        let _ = (prev, ctx);
        Vec::new()
    }
}

/// A type-erased, canonically-ordered engine in the host's registered set.
///
/// The host walks the registered engine set in canonical ascending-`ID` order, firing each whose
/// [`Engine::RATE`] matches the tier currently being driven. A boxed `dyn` adapter lets the host hold
/// a heterogeneous, fixed engine set without generics on [`step`].
struct EngineSlot {
    id: u8,
    rate: RateClass,
    #[allow(clippy::type_complexity)]
    advance: Box<
        dyn Fn(
            &StepCtx<'_>,
            &WorldState,
            &mut WorldState,
            &mut Reservoirs,
            &Schedule,
            &mut Vec<Event>,
        ) -> Result<(), StepError>,
    >,
    /// The engine's proposed-flux DECLARATION (D-021): a pure read-only fn of committed `prev` + the
    /// per-firing `ctx`. The host collects these in canonical ID order ([`EngineSet::proposed_fluxes`])
    /// and feeds them to the step policy so the scheduler sizes `dt` for admissibility BEFORE the
    /// `advance` commit. The default-empty trait method means non-overriding engines contribute none.
    #[allow(clippy::type_complexity)]
    propose_fluxes: Box<dyn Fn(&WorldState, &StepCtx<'_>) -> Vec<Flux>>,
}

impl EngineSlot {
    /// Adapt a concrete [`Engine`] into a type-erased, canonically-keyed slot.
    ///
    /// The engine is shared (via [`std::rc::Rc`]) between the `advance` and `propose_fluxes` closures
    /// so BOTH frozen-trait methods are reachable from the type-erased slot without requiring the
    /// engine to be `Clone`. The host is single-threaded (the kernel spawns no thread — `step` doc),
    /// so a non-atomic `Rc` is sufficient and adds no synchronization.
    fn of<E: Engine + 'static>(engine: E) -> Self {
        let engine = std::rc::Rc::new(engine);
        let advance_engine = std::rc::Rc::clone(&engine);
        Self {
            id: E::ID,
            rate: E::RATE,
            advance: Box::new(move |ctx, prev, next, arms, sched, evs| {
                advance_engine.advance(ctx, prev, next, arms, sched, evs)
            }),
            propose_fluxes: Box::new(move |prev, ctx| engine.propose_fluxes(prev, ctx)),
        }
    }
}

/// The host's registered engine set, held in canonical ascending-`ID` order (ARCHITECTURE §3.7).
///
/// Engines are registered with [`EngineSet::register`] and the set is kept sorted by `ID` so the
/// host's per-tier walk is canonical regardless of registration order. P0 ships an EMPTY default set
/// ([`step`]); the real placeholder engine (task P0-ENGINE-PLACEHOLDER) and unit-test fixtures
/// register engines and drive them through [`step_with`].
#[derive(Default)]
pub struct EngineSet {
    engines: Vec<EngineSlot>,
}

/// A returnable error from [`EngineSet::register`] (failures-as-values, NF-7 — never a panic).
///
/// Rejecting these at registration keeps the host's firing order a function of the IDs present only,
/// never of registration order (the determinism contract — ARCHITECTURE §3.6 / §3.7).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EngineSetError {
    /// `Engine::ID` fell outside the frozen `1..=12` engine-number range.
    IdOutOfRange {
        /// The offending out-of-range ID.
        id: u8,
    },
    /// An engine with this `ID` is already registered (duplicate IDs would fire in registration
    /// order — a determinism footgun).
    DuplicateId {
        /// The duplicated ID.
        id: u8,
    },
}

impl EngineSet {
    /// An empty engine set (no registered engines).
    #[must_use]
    pub fn new() -> Self {
        Self {
            engines: Vec::new(),
        }
    }

    /// Register a concrete [`Engine`], keeping the set in canonical ascending-`ID` order.
    ///
    /// # Contract: unique IDs in the frozen `1..=12` range
    ///
    /// `Engine::ID` is BOTH the engine number and the canonical intra-tier ordering key, so the host's
    /// firing order must depend ONLY on the IDs present — never on registration order. To make that a
    /// type-system-adjacent guarantee rather than a footgun, `register` rejects:
    /// - an `ID` outside the frozen `1..=12` range ([`EngineSetError::IdOutOfRange`]), and
    /// - a duplicate `ID` already in the set ([`EngineSetError::DuplicateId`]) — two engines with the
    ///   same `ID` would otherwise fire in registration order (a determinism footgun).
    ///
    /// On success returns the extended set (a small builder) kept sorted by `ID`. Total / no-panic
    /// (NF-7): a rejection is a returned [`EngineSetError`] value, never a panic.
    ///
    /// # Errors
    ///
    /// Returns [`EngineSetError::IdOutOfRange`] if `E::ID` is not in `1..=12`, or
    /// [`EngineSetError::DuplicateId`] if `E::ID` is already registered.
    pub fn register<E: Engine + 'static>(mut self, engine: E) -> Result<Self, EngineSetError> {
        let id = E::ID;
        if !(1..=12).contains(&id) {
            return Err(EngineSetError::IdOutOfRange { id });
        }
        if self.engines.iter().any(|e| e.id == id) {
            return Err(EngineSetError::DuplicateId { id });
        }
        self.engines.push(EngineSlot::of(engine));
        // Stable sort by ID — the canonical intra-tier ordering key (ARCHITECTURE §3.6). Determinism:
        // a total integer key, no address-dependence, no HashMap iteration.
        self.engines.sort_by_key(|e| e.id);
        Ok(self)
    }

    /// Collect every registered engine's PROPOSED [`Flux`]es (D-021), in canonical ascending-`ID`
    /// order, as a pure read-only function of the committed `prev` [`WorldState`] + the per-firing
    /// [`StepCtx`].
    ///
    /// This is the deterministic engine→scheduler proposed-flux out-channel: the host calls it BEFORE
    /// the `advance` commit and feeds the result to [`ages_schedule::plan_step_with_fluxes`], which
    /// probes [`ages_conserve::admissible`] and shrinks `dt` so a stiff growth term (AC-P1-02a) or an
    /// over-standing mortality outflow (AC-P1-02b) cannot overshoot.
    ///
    /// # Determinism (AC-P1-05)
    ///
    /// The set is kept sorted by `ID` ([`EngineSet::register`]), so the iteration order is the
    /// canonical ascending-`ID` order — a function of the IDs present ONLY, never of registration
    /// order, and never a `HashMap` traversal. Each engine's `propose_fluxes` is itself a pure fn of
    /// committed state. The concatenated flux `Vec` is therefore byte-identical run-to-run. The
    /// admissibility probe is order-independent anyway (it takes the worst ceiling / first negative
    /// projection), but the fixed order makes the channel deterministic regardless.
    #[must_use]
    pub fn proposed_fluxes(&self, prev: &WorldState, ctx: &StepCtx<'_>) -> Vec<Flux> {
        let mut fluxes = Vec::new();
        for slot in &self.engines {
            fluxes.extend((slot.propose_fluxes)(prev, ctx));
        }
        fluxes
    }

    /// Build a set directly from type-erased slots (test helper), canonically sorted.
    #[cfg(test)]
    fn from_slots(mut engines: Vec<EngineSlot>) -> Self {
        engines.sort_by_key(|e| e.id);
        Self { engines }
    }

    /// Fire every registered engine whose tier matches `tier`, in canonical ascending-`ID` order,
    /// under read-old / write-new. Propagates the first engine error as a value.
    ///
    /// `ctx` is the [`StepCtx`] the host built for THIS firing (the slow-tier-once firing carries
    /// `sub_step_coord = SLOW_TIER_SENTINEL`; a fine sub-step carries its own sim-time fraction).
    fn fire_tier(
        &self,
        ctx: &StepCtx<'_>,
        tier: RateClass,
        prev: &WorldState,
        next: &mut WorldState,
        sched: &Schedule,
        evs: &mut Vec<Event>,
    ) -> Result<(), StepError> {
        for slot in &self.engines {
            if slot.rate == tier {
                // Drive the engine THROUGH the scoped `with_reservoirs` accessor: it detaches `next`'s
                // conserved nutrient cells into a `Reservoirs` handle for the duration (so the engine
                // gets a non-aliasing `(&mut WorldState, &mut Reservoirs)` pair) and re-attaches the
                // SAME cells on every return path — on success AND on error — so `next` is never left
                // with an empty reservoir. This is the ONLY path that hands an engine a `Reservoirs`,
                // so the only route to move quantity is the paired-`transfer` `arms.transfer_cells`.
                let result = next.with_reservoirs(|next, arms| {
                    (slot.advance)(ctx, prev, next, arms, sched, evs)
                });
                result?;
            }
        }
        Ok(())
    }
}

/// The pure deterministic step kernel (ARCHITECTURE §3.7, frozen signature) — convenience entry that
/// drives the EMPTY P0 engine set. See `step_with` for the version that drives a registered
/// engine set (used by the placeholder-engine task and by unit tests).
///
/// Reads the committed `prev` by `&`, walks the schedule's canonical macro-step nesting under
/// read-old / write-new, and runs the per-transition conservation closure check on the committed
/// transition. Pure: no I/O, no clock, no threads.
///
/// # Errors
///
/// Returns the [`StepError`] an engine returned, or [`StepError::ConservationResidual`] if the
/// committed transition's nutrient closure exceeded tolerance (NEVER clamped).
pub fn step(prev: &WorldState, schedule: &Schedule) -> Result<(WorldState, Vec<Event>), StepError> {
    // The empty P0 engine set fires NO engine, so no `StepCtx` is ever built/consumed — the run
    // coordinate is irrelevant to behavior here. We pass the documented run-origin default
    // (`seed = 0`, `draw_schema_version = 0`, `macro_tick = 0`); a real run uses `step_with` with the
    // `RunCtx` built from the Header (`RunCtx::from_header`). This keeps `step`'s frozen signature.
    step_with(prev, schedule, &EngineSet::new(), RUN_CTX_DEFAULT)
}

/// The documented run-origin default [`RunCtx`] used by the empty-set [`step`] entry (it fires no
/// engine, so the value is never observed). A real run threads `RunCtx::from_header` through
/// [`step_with`].
const RUN_CTX_DEFAULT: RunCtx = RunCtx {
    seed: 0,
    draw_schema_version: 0,
    macro_tick: 0,
};

/// The pure deterministic step kernel driving a registered [`EngineSet`] (ARCHITECTURE §3.7).
///
/// This is the host's core: it drives the registered set through the canonical macro-step walk +
/// closure check. The public [`step`] is the empty-set entry; the placeholder-engine task and the
/// unit-test fixtures drive real engines through this identical path.
///
/// # Errors
///
/// Returns the [`StepError`] an engine returned, or [`StepError::ConservationResidual`] if the
/// committed transition's nutrient closure exceeded tolerance (NEVER clamped).
pub fn step_with(
    prev: &WorldState,
    schedule: &Schedule,
    engines: &EngineSet,
    run: RunCtx,
) -> Result<(WorldState, Vec<Event>), StepError> {
    // Build the real-grid topology from the committed world's cell count and lend it to the firing
    // chain (D-048#4 / OQ-2). The neighbor topology is a pure function of `n_cells` ALONE (radius
    // never changes adjacency — `ages_grid` `neighbor_order_is_stable_per_cell`), so a fixture grid
    // built here with the default unit radius yields the IDENTICAL neighbor sequences a host would get
    // from `header.grid`. This keeps `step_with`'s frozen 4-arg signature — the ~150 in-crate /
    // feasibility call sites are UNCHANGED — while the influence flux still advances over the real
    // 2-D adjacency. A host that already holds a precise `Grid` (the CLI) calls `step_with_grid`.
    let grid = Grid::new(prev.n_cells, 1.0);
    step_with_grid(prev, schedule, engines, run, &grid)
}

/// The pure deterministic step kernel driving a registered [`EngineSet`] over an EXPLICIT real-grid
/// topology (D-048#4 / OQ-2). The host (the CLI) builds the [`Grid`] ONCE per run from `header.grid`
/// and lends `&grid` so the influence flux advances over the real 2-D neighbor adjacency (F-M5-3).
///
/// [`step_with`] is the convenience entry that builds the grid from `prev.n_cells` (the neighbor
/// topology is radius-independent, so the two agree); this is the entry a host with a precise grid
/// uses to avoid rebuilding it per macro-step.
///
/// # Errors
///
/// Returns the [`StepError`] an engine returned, or [`StepError::ConservationResidual`] if the
/// committed transition's nutrient closure exceeded tolerance (NEVER clamped).
pub fn step_with_grid(
    prev: &WorldState,
    schedule: &Schedule,
    engines: &EngineSet,
    run: RunCtx,
    grid: &Grid,
) -> Result<(WorldState, Vec<Event>), StepError> {
    let plan = MacroStepPlan::new(schedule.n_sub);
    let mut evs: Vec<Event> = Vec::new();

    // Capture the conserved arm magnitudes BEFORE the committed transition, PER invariant (D-015):
    // P0 carries nutrient (Phosphorus) + lineage population (Population); Wave-1+ arms extend
    // `WorldState::conserved_arm_magnitudes` and the host's per-invariant check generalizes for free.
    let before: Vec<(Invariant, Vec<f64>)> = prev.conserved_arm_magnitudes();

    // read-old / write-new: the running committed intermediate state. Each (sub-)step reads this by
    // `&` and writes a fresh clone; on success the clone replaces it as the new committed state.
    let mut committed = prev.clone();

    // Slow tier fires ONCE at macro-step start, in canonical ascending-ID order. Its `StepCtx`
    // carries the slow-tier sentinel coordinate (D-014 / Mi1: the once-per-macro firing is addressed
    // by `SLOW_TIER_SENTINEL`, distinct from every fine sub-step fraction).
    {
        let mut next = committed.clone();
        let ctx = run.step_ctx(grid, SLOW_TIER_SENTINEL, schedule.dt_macro);
        engines.fire_tier(
            &ctx,
            RateTier::Slow,
            &committed,
            &mut next,
            schedule,
            &mut evs,
        )?;
        committed = next;
    }

    // Then `n_sub` fine sub-steps: each fires Intermediate then Fast, reading the previous committed
    // intermediate state and writing a fresh one (read-old / write-new recurses into the sub-steps).
    // Each sub-step's `StepCtx` carries ITS sim-time fraction coordinate (`sub.sub_step_coord`).
    for sub in &plan.sub_steps {
        drive_sub_step(sub, &mut committed, schedule, engines, run, grid, &mut evs)?;
    }

    // The committed `next` is now the macro-step transition (the final sub-step). Run the read-only
    // conservation closure check PER registered invariant (D-015): BEFORE from `prev`, AFTER from
    // `committed`. A residual past tolerance on ANY invariant FAILS the run (NEVER clamped). The
    // invariant order is the deterministic `conserved_arm_magnitudes` order; the AFTER magnitudes are
    // matched to the BEFORE ones by invariant (the per-invariant arrays are positionally aligned).
    let after: Vec<(Invariant, Vec<f64>)> = committed.conserved_arm_magnitudes();
    for (inv, before_arms) in &before {
        // Find the AFTER magnitudes for this invariant (positional/keyed match; both come from the
        // same `conserved_arm_magnitudes` shape, so the lookup is total).
        let after_arms = after
            .iter()
            .find(|(i, _)| i == inv)
            .map_or(&[][..], |(_, a)| a.as_slice());
        // The closure tolerance's log2 depth must reflect the ELEMENT COUNT actually summed for THIS
        // invariant's arm, not the grid `n_cells`: the Phosphorus arm is length `n_cells` (so it equals
        // the grid count), but the Population arm is length `n_cells * K`. Pass the arm length so ε_tol
        // is correctly scaled per invariant (canonical_sum's tree shape already keys on `arms.len()`).
        let tol_basis = before_arms.len();
        assert_closure(*inv, before_arms, after_arms, tol_basis)
            .map_err(closure_residual_to_step_error)?;
    }

    Ok((committed, evs))
}

/// Drive a single fine sub-step: fire each tier phase (Intermediate then Fast) in order, under
/// read-old / write-new. `committed` is the previous committed intermediate state on entry and the
/// new committed intermediate state on success.
fn drive_sub_step(
    sub: &SubStepPlan,
    committed: &mut WorldState,
    schedule: &Schedule,
    engines: &EngineSet,
    run: RunCtx,
    grid: &Grid,
    evs: &mut Vec<Event>,
) -> Result<(), StepError> {
    // Every tier firing in this fine sub-step is addressed by the sub-step's sim-time fraction; the
    // host's real-grid topology rides into every `StepCtx` (D-048#4).
    let ctx = run.step_ctx(grid, sub.sub_step_coord, schedule.dt_macro);
    for phase in &sub.phases {
        let mut next = committed.clone();
        engines.fire_tier(&ctx, phase.tier, committed, &mut next, schedule, evs)?;
        *committed = next;
    }
    Ok(())
}

/// Map a conserve-layer [`ClosureResidual`] onto the world-layer [`StepError::ConservationResidual`]
/// (the frozen kernel error — ARCHITECTURE §3.8). A residual is a VALUE, never a clamp.
fn closure_residual_to_step_error(r: ClosureResidual) -> StepError {
    StepError::ConservationResidual {
        inv: r.inv,
        residual: r.residual,
        tol: r.tol,
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp, clippy::expect_used)]
mod tests {
    use super::*;
    use ages_conserve::Stock;
    use ages_schedule::EpochClass;
    use ages_world::CellTransferError;
    use std::cell::RefCell;
    use std::rc::Rc;

    fn schedule(n_sub: u32) -> Schedule {
        Schedule {
            dt_macro: 1.0,
            n_sub,
            epoch: EpochClass::SterileQuiescent,
        }
    }

    fn world(n_cells: usize) -> WorldState {
        WorldState::with_dims(n_cells, 0)
    }

    /// A fixed run coordinate for the in-crate step tests (the fixtures ignore `ctx`, so the exact
    /// values are immaterial — they just satisfy the `step_with` signature, D-014).
    const TEST_RUN: RunCtx = RunCtx {
        seed: 0x0123_4567_89ab_cdef,
        draw_schema_version: 1,
        macro_tick: 0,
    };

    // --- A no-op fixture engine: touches nothing, emits nothing. Closure trivially holds. ---
    struct NoOp;
    impl Engine for NoOp {
        const ID: u8 = 1;
        const RATE: RateClass = RateClass::Fast;
        fn advance(
            &self,
            _ctx: &StepCtx<'_>,
            _prev: &WorldState,
            _next: &mut WorldState,
            _arms: &mut Reservoirs,
            _sched: &Schedule,
            _evs: &mut Vec<Event>,
        ) -> Result<(), StepError> {
            Ok(())
        }
    }

    // --- A paired-transfer fixture engine: moves quantity 0 -> 1 through the Reservoirs handle, so
    //     it conserves (a closed paired flux). It emits a Diagnostic so events are non-empty. ---
    struct PairedMover;
    impl Engine for PairedMover {
        const ID: u8 = 2;
        const RATE: RateClass = RateClass::Fast;
        fn advance(
            &self,
            _ctx: &StepCtx<'_>,
            _prev: &WorldState,
            _next: &mut WorldState,
            arms: &mut Reservoirs,
            _sched: &Schedule,
            evs: &mut Vec<Event>,
        ) -> Result<(), StepError> {
            // Only move if there are at least 2 cells; otherwise it's a no-op (total).
            if arms.n_cells() >= 2 {
                // A paired move conserves the pair regardless of magnitude.
                let _ = arms.transfer_cells(0, 1, 0.25);
            }
            evs.push(Event::Diagnostic(ages_world::Diagnostic { code: 7 }));
            Ok(())
        }
    }

    // --- Recording fixture engines: append their tier to a shared log when they fire, so a test can
    //     capture the host's firing order. Distinct zero-sized types carry the const ID / RATE. ---
    macro_rules! recorder_engine {
        ($name:ident, $id:expr, $rate:expr) => {
            struct $name {
                log: Rc<RefCell<Vec<RateClass>>>,
            }
            impl Engine for $name {
                const ID: u8 = $id;
                const RATE: RateClass = $rate;
                fn advance(
                    &self,
                    _ctx: &StepCtx<'_>,
                    _prev: &WorldState,
                    _next: &mut WorldState,
                    _arms: &mut Reservoirs,
                    _sched: &Schedule,
                    _evs: &mut Vec<Event>,
                ) -> Result<(), StepError> {
                    self.log.borrow_mut().push(Self::RATE);
                    Ok(())
                }
            }
        };
    }
    recorder_engine!(RecSlow, 3, RateClass::Slow);
    recorder_engine!(RecInter, 5, RateClass::Intermediate);
    recorder_engine!(RecFast, 7, RateClass::Fast);

    // --- An engine that returns an error: the host must propagate it unchanged. ---
    struct Failing;
    impl Engine for Failing {
        const ID: u8 = 4;
        const RATE: RateClass = RateClass::Intermediate;
        fn advance(
            &self,
            _ctx: &StepCtx<'_>,
            _prev: &WorldState,
            _next: &mut WorldState,
            _arms: &mut Reservoirs,
            _sched: &Schedule,
            _evs: &mut Vec<Event>,
        ) -> Result<(), StepError> {
            Err(StepError::AdmissibilityExhausted {
                arm: ages_conserve::ArmId::reservoir(Invariant::Phosphorus, 0),
            })
        }
    }

    #[test]
    fn step_on_empty_set_is_pure_and_conserves() {
        // The empty P0 engine set: step is a no-op transition that trivially conserves.
        let prev = world(8);
        let (next, evs) = step(&prev, &schedule(1)).expect("empty step conserves");
        assert_eq!(next, prev);
        assert!(evs.is_empty());
    }

    #[test]
    fn step_is_deterministic_byte_identical_on_repeat() {
        // AC-P0-01 in-crate proxy: step run twice on the same prev+Schedule yields structurally
        // identical (WorldState, Vec<Event>).
        let prev = world(6);
        let set = || EngineSet::from_slots(vec![EngineSlot::of(PairedMover), EngineSlot::of(NoOp)]);
        let sched = schedule(4);
        let a = step_with(&prev, &sched, &set(), TEST_RUN).expect("a");
        let b = step_with(&prev, &sched, &set(), TEST_RUN).expect("b");
        assert_eq!(a.0, b.0, "world states must be byte-identical");
        assert_eq!(a.1, b.1, "event vectors must be byte-identical");
    }

    #[test]
    fn paired_transfer_conserves_and_moves_quantity() {
        // (d) D-011 positive: the paired transfer moves quantity and the closure check passes.
        let mut prev = world(2);
        // Seed cell 0 with quantity via a paired transfer from cell 1 (which goes negative —
        // positivity is upstream), routed through the scoped `with_reservoirs` accessor (the only
        // mutation path). This constructs a scenario where a move is observable.
        prev.with_reservoirs(|_next, arms| arms.transfer_cells(1, 0, 10.0))
            .expect("seed move conserves");
        let before_sum: f64 = prev.nutrient().iter().map(Stock::value).sum();
        let prev_cell0 = prev.nutrient()[0].value();

        let set = EngineSet::from_slots(vec![EngineSlot::of(PairedMover)]);
        let (next, evs) = step_with(&prev, &schedule(1), &set, TEST_RUN).expect("conserves");
        let after_sum: f64 = next.nutrient().iter().map(Stock::value).sum();
        // The global nutrient sum is conserved (paired flux), and the engine did move quantity.
        assert_eq!(before_sum, after_sum);
        assert_ne!(next.nutrient()[0].value(), prev_cell0);
        // The engine emitted its Diagnostic on the single fine sub-step.
        assert_eq!(evs.len(), 1);
    }

    #[test]
    fn firing_order_matches_macro_step_plan() {
        // (b) the host's firing order matches MacroStepPlan::firing_order(): Slow once, then per
        // sub-step Intermediate then Fast, in canonical ascending-ID order within each tier.
        let log: Rc<RefCell<Vec<RateClass>>> = Rc::new(RefCell::new(Vec::new()));
        let set = EngineSet::from_slots(vec![
            EngineSlot::of(RecFast { log: log.clone() }),
            EngineSlot::of(RecInter { log: log.clone() }),
            EngineSlot::of(RecSlow { log: log.clone() }),
        ]);
        let sched = schedule(2);
        let _ = step_with(&world(4), &sched, &set, TEST_RUN).expect("recording step conserves");

        let observed: Vec<RateClass> = log.borrow().clone();
        let expected = MacroStepPlan::new(sched.n_sub).firing_order();
        assert_eq!(observed, expected, "host firing order must match the plan");
    }

    #[test]
    fn engine_error_aborts_the_step_unchanged() {
        // An engine returning Err aborts the step with that exact value (failures-as-values).
        let set = EngineSet::from_slots(vec![EngineSlot::of(Failing)]);
        let err = step_with(&world(4), &schedule(1), &set, TEST_RUN).expect_err("must abort");
        assert_eq!(
            err,
            StepError::AdmissibilityExhausted {
                arm: ages_conserve::ArmId::reservoir(Invariant::Phosphorus, 0),
            }
        );
    }

    #[test]
    fn closure_check_wiring_maps_residual_to_step_error() {
        // (c) The closure-check wiring: a non-closing before/after maps onto
        // StepError::ConservationResidual. Because the type system makes an off-book move impossible
        // through Reservoirs (good!), we unit-test the wiring directly by constructing before/after
        // arm vectors with an injected unpaired delta, exactly as `step` calls it.
        let before = [100.0_f64, 25.0];
        let after = [100.5_f64, 25.0]; // unpaired +0.5, well past tolerance
        let mapped = assert_closure(P0_NUTRIENT_INVARIANT, &before, &after, 10_242)
            .map_err(closure_residual_to_step_error)
            .expect_err("must be a residual");
        assert!(matches!(
            mapped,
            StepError::ConservationResidual {
                inv: Invariant::Phosphorus,
                ..
            }
        ));
        if let StepError::ConservationResidual { residual, tol, .. } = mapped {
            assert!((residual - 0.5).abs() < 1e-9);
            assert!(tol < residual.abs());
        }
    }

    #[test]
    fn closure_check_passes_through_a_clean_paired_step() {
        // The end-to-end closure check passes when every move is paired (PairedMover conserves).
        let prev = world(3);
        let set = EngineSet::from_slots(vec![EngineSlot::of(PairedMover)]);
        let res = step_with(&prev, &schedule(3), &set, TEST_RUN);
        assert!(
            res.is_ok(),
            "a fully-paired step must pass closure: {res:?}"
        );
    }

    #[test]
    fn n_sub_zero_clamps_to_one_via_the_plan() {
        // step delegates n_sub handling to MacroStepPlan, which clamps 0 -> 1 (total, no panic).
        let prev = world(2);
        let (next, _evs) = step(&prev, &schedule(0)).expect("clamped to one sub-step");
        assert_eq!(next, prev);
    }

    #[test]
    fn reservoirs_view_exposes_read_and_n_cells() {
        // The Reservoirs handle's read accessors agree with the wrapped world (observed through the
        // scoped `with_reservoirs` accessor — the only path to obtain a handle).
        let mut ws = world(5);
        ws.with_reservoirs(|_next, arms| {
            assert_eq!(arms.n_cells(), 5);
            assert_eq!(arms.nutrient().len(), 5);
        });
    }

    #[test]
    fn reservoirs_transfer_cells_is_total_on_bad_indices() {
        // The Reservoirs mutator is total: out-of-range and self-transfer return values, never panic.
        let mut ws = world(2);
        ws.with_reservoirs(|_next, arms| {
            assert!(matches!(
                arms.transfer_cells(0, 0, 1.0),
                Err(CellTransferError::SelfTransfer { .. })
            ));
            assert!(matches!(
                arms.transfer_cells(0, 9, 1.0),
                Err(CellTransferError::IndexOutOfRange { .. })
            ));
            // A valid paired move conserves the pair.
            let before: f64 = arms.nutrient().iter().map(Stock::value).sum();
            arms.transfer_cells(0, 1, 0.0).expect("zero paired move");
            let after: f64 = arms.nutrient().iter().map(Stock::value).sum();
            assert_eq!(before, after);
        });
    }

    // --- Mi1 fixtures: engines that collide on ID / sit outside the frozen 1..=12 range. ---
    struct IdOne;
    impl Engine for IdOne {
        const ID: u8 = 1;
        const RATE: RateClass = RateClass::Fast;
        fn advance(
            &self,
            _ctx: &StepCtx<'_>,
            _prev: &WorldState,
            _next: &mut WorldState,
            _arms: &mut Reservoirs,
            _sched: &Schedule,
            _evs: &mut Vec<Event>,
        ) -> Result<(), StepError> {
            Ok(())
        }
    }
    struct AlsoIdOne;
    impl Engine for AlsoIdOne {
        const ID: u8 = 1; // collides with IdOne
        const RATE: RateClass = RateClass::Slow;
        fn advance(
            &self,
            _ctx: &StepCtx<'_>,
            _prev: &WorldState,
            _next: &mut WorldState,
            _arms: &mut Reservoirs,
            _sched: &Schedule,
            _evs: &mut Vec<Event>,
        ) -> Result<(), StepError> {
            Ok(())
        }
    }
    struct IdZero;
    impl Engine for IdZero {
        const ID: u8 = 0; // below the frozen 1..=12 range
        const RATE: RateClass = RateClass::Fast;
        fn advance(
            &self,
            _ctx: &StepCtx<'_>,
            _prev: &WorldState,
            _next: &mut WorldState,
            _arms: &mut Reservoirs,
            _sched: &Schedule,
            _evs: &mut Vec<Event>,
        ) -> Result<(), StepError> {
            Ok(())
        }
    }
    struct IdThirteen;
    impl Engine for IdThirteen {
        const ID: u8 = 13; // above the frozen 1..=12 range
        const RATE: RateClass = RateClass::Fast;
        fn advance(
            &self,
            _ctx: &StepCtx<'_>,
            _prev: &WorldState,
            _next: &mut WorldState,
            _arms: &mut Reservoirs,
            _sched: &Schedule,
            _evs: &mut Vec<Event>,
        ) -> Result<(), StepError> {
            Ok(())
        }
    }

    #[test]
    fn register_accepts_distinct_in_range_ids_and_sorts() {
        // Mi1: distinct, in-range IDs register, and the set is kept canonically sorted by ID
        // regardless of registration order (PairedMover ID 2 registered before NoOp ID 1).
        // `.expect` needs only `EngineSetError: Debug` (the Err type), not `EngineSet: Debug`.
        let after_first = EngineSet::new()
            .register(PairedMover)
            .expect("id 2 in range"); // ID 2
        let valid = after_first.register(NoOp).expect("id 1 in range"); // ID 1
        let ids: Vec<u8> = valid.engines.iter().map(|e| e.id).collect();
        assert_eq!(ids, vec![1, 2], "set is kept canonically sorted by ID");
    }

    #[test]
    fn register_rejects_duplicate_id() {
        // Mi1: a second engine with an already-registered ID is rejected as a value (no panic).
        let first = EngineSet::new().register(IdOne).expect("first id 1 ok");
        let err = first.register(AlsoIdOne);
        assert!(matches!(err, Err(EngineSetError::DuplicateId { id: 1 })));
    }

    #[test]
    fn register_rejects_id_below_range() {
        // Mi1: an ID below the frozen 1..=12 range is rejected as a value.
        let err = EngineSet::new().register(IdZero);
        assert!(matches!(err, Err(EngineSetError::IdOutOfRange { id: 0 })));
    }

    #[test]
    fn register_rejects_id_above_range() {
        // Mi1: an ID above the frozen 1..=12 range is rejected as a value.
        let err = EngineSet::new().register(IdThirteen);
        assert!(matches!(err, Err(EngineSetError::IdOutOfRange { id: 13 })));
    }

    #[test]
    fn p0_invariant_is_phosphorus() {
        // The P0 nutrient reservoir maps onto the existing Phosphorus invariant (no new variant).
        assert_eq!(P0_NUTRIENT_INVARIANT, Invariant::Phosphorus);
    }
}
