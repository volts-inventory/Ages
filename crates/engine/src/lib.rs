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

use ages_conserve::{assert_closure, ClosureResidual, Invariant, Stock};
use ages_schedule::{MacroStepPlan, RateTier, Schedule, SubStepPlan};
use ages_world::{Event, StepError, WorldState};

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
    /// # Errors
    ///
    /// Returns a [`StepError`] value to abort the step (failures-as-values, NF-7); the host
    /// propagates it up unchanged.
    fn advance(
        &self,
        prev: &WorldState,
        next: &mut WorldState,
        arms: &mut Reservoirs,
        sched: &Schedule,
        evs: &mut Vec<Event>,
    ) -> Result<(), StepError>;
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
            &WorldState,
            &mut WorldState,
            &mut Reservoirs,
            &Schedule,
            &mut Vec<Event>,
        ) -> Result<(), StepError>,
    >,
}

impl EngineSlot {
    /// Adapt a concrete [`Engine`] into a type-erased, canonically-keyed slot.
    fn of<E: Engine + 'static>(engine: E) -> Self {
        Self {
            id: E::ID,
            rate: E::RATE,
            advance: Box::new(move |prev, next, arms, sched, evs| {
                engine.advance(prev, next, arms, sched, evs)
            }),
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

    /// Build a set directly from type-erased slots (test helper), canonically sorted.
    #[cfg(test)]
    fn from_slots(mut engines: Vec<EngineSlot>) -> Self {
        engines.sort_by_key(|e| e.id);
        Self { engines }
    }

    /// Fire every registered engine whose tier matches `tier`, in canonical ascending-`ID` order,
    /// under read-old / write-new. Propagates the first engine error as a value.
    fn fire_tier(
        &self,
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
                let result =
                    next.with_reservoirs(|next, arms| (slot.advance)(prev, next, arms, sched, evs));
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
    step_with(prev, schedule, &EngineSet::new())
}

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
) -> Result<(WorldState, Vec<Event>), StepError> {
    let plan = MacroStepPlan::new(schedule.n_sub);
    let mut evs: Vec<Event> = Vec::new();

    // Capture the conserved nutrient arm magnitudes BEFORE the committed transition (from `prev`).
    let before: Vec<f64> = arm_magnitudes(prev);

    // read-old / write-new: the running committed intermediate state. Each (sub-)step reads this by
    // `&` and writes a fresh clone; on success the clone replaces it as the new committed state.
    let mut committed = prev.clone();

    // Slow tier fires ONCE at macro-step start, in canonical ascending-ID order.
    {
        let mut next = committed.clone();
        engines.fire_tier(RateTier::Slow, &committed, &mut next, schedule, &mut evs)?;
        committed = next;
    }

    // Then `n_sub` fine sub-steps: each fires Intermediate then Fast, reading the previous committed
    // intermediate state and writing a fresh one (read-old / write-new recurses into the sub-steps).
    for sub in &plan.sub_steps {
        drive_sub_step(sub, &mut committed, schedule, engines, &mut evs)?;
    }

    // The committed `next` is now the macro-step transition (the final sub-step). Run the read-only
    // conservation closure check on the nutrient reservoir: BEFORE from `prev`, AFTER from `committed`.
    let after: Vec<f64> = arm_magnitudes(&committed);
    let n_cells = committed.n_cells;
    assert_closure(P0_NUTRIENT_INVARIANT, &before, &after, n_cells)
        .map_err(closure_residual_to_step_error)?;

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
    evs: &mut Vec<Event>,
) -> Result<(), StepError> {
    for phase in &sub.phases {
        let mut next = committed.clone();
        engines.fire_tier(phase.tier, committed, &mut next, schedule, evs)?;
        *committed = next;
    }
    Ok(())
}

/// The conserved nutrient arm magnitudes of a world: the per-cell reservoir values (read-only).
fn arm_magnitudes(ws: &WorldState) -> Vec<f64> {
    ws.nutrient().iter().map(Stock::value).collect()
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

    // --- A no-op fixture engine: touches nothing, emits nothing. Closure trivially holds. ---
    struct NoOp;
    impl Engine for NoOp {
        const ID: u8 = 1;
        const RATE: RateClass = RateClass::Fast;
        fn advance(
            &self,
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
        let a = step_with(&prev, &sched, &set()).expect("a");
        let b = step_with(&prev, &sched, &set()).expect("b");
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
        let (next, evs) = step_with(&prev, &schedule(1), &set).expect("conserves");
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
        let _ = step_with(&world(4), &sched, &set).expect("recording step conserves");

        let observed: Vec<RateClass> = log.borrow().clone();
        let expected = MacroStepPlan::new(sched.n_sub).firing_order();
        assert_eq!(observed, expected, "host firing order must match the plan");
    }

    #[test]
    fn engine_error_aborts_the_step_unchanged() {
        // An engine returning Err aborts the step with that exact value (failures-as-values).
        let set = EngineSet::from_slots(vec![EngineSlot::of(Failing)]);
        let err = step_with(&world(4), &schedule(1), &set).expect_err("must abort");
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
        let res = step_with(&prev, &schedule(3), &set);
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
