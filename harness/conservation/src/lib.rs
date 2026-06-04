//! `ages-harness-conservation` — the P0 conservation-closure + positivity-admissibility harness
//! (AC-P0-02, plus the AC-P1-02 SEED).
//!
//! Built entirely from the PUBLIC kernel / conserve / schedule / numerics APIs (it modifies none of
//! them) — it is reusable synthetic-arm builders plus the assertions that consume them. Two arms:
//!
//! 1. **AC-P0-02 — closure tolerance PASSES on the placeholder's paired fluxes.** The placeholder
//!    engine ([`ages_engines::engine_set`]) is driven through the real kernel
//!    ([`ages_engine::step_with`]), which runs the conservation closure check INTERNALLY and returns
//!    [`Ok`] only when the committed transition closes (residual ≤ `ε_tol`). On top of that in-kernel
//!    check this harness re-derives the property at the harness boundary — the global nutrient sum is
//!    unchanged before/after, asserted via [`ages_conserve::assert_closure`] against
//!    [`ages_numerics::epsilon_tolerance`] (the SAME bound the kernel uses). The **integer path is
//!    EXACT** ([`ages_conserve::assert_closure_int`] ⇒ exact equality) on a synthetic integer
//!    reservoir. The passing f64 assertion is made **load-bearing** by a paired UNPAIRED-mutation
//!    arm: a deliberately non-conserving synthetic mutation (a credit with no matching debit) FAILS
//!    closure — so the passing case cannot be a vacuous tautology.
//!
//! 2. **AC-P1-02 SEED — positivity drives a step-shrink, never a negative arm.** A synthetic
//!    committed-arm + proposed-flux scenario whose base `dt` would drive an arm negative is shown to
//!    make [`ages_conserve::admissible`] report [`ages_conserve::Admissibility::WouldGoNegative`] (and
//!    a logistic growth term report `RDtCeilingExceeded`); a SHRUNK `dt` is then admissible and keeps
//!    the arm non-negative. On the public [`ages_schedule::plan_step`] side we assert the policy never
//!    proposes a sub-floor step (it FLOORS at [`ages_constants::ConstantsTable::step_floor`]).
//!
//! ## P0-proven vs P1-seeded (honest scope — DECISIONS D-001, D-012)
//!
//! P0-PROVEN here: AC-P0-02 (placeholder paired-flux f64 closure PASSES through the real kernel;
//! integer path EXACT; the unpaired mutation FAILS, so the pass is load-bearing).
//!
//! P1-SEEDED ONLY (explicitly NOT claimed here): the full AC-P1-02 family — the integrated-mortality
//! depletion-plan LANDING on the exact zero-boundary, and the end-to-end near-depletion run. This
//! harness proves only that the admissibility PREDICATE drives a shrink rather than a negative arm,
//! and that `plan_step` floors; it does NOT claim the exact-landing API (a tracked D-012 follow-up:
//! `plan_step`'s `WouldGoNegative` shrink halves conservatively rather than landing exactly on zero).
//! The P0 public `plan_step` reads the world's nutrient arms but proposes no engine fluxes yet, so
//! the SHRINK itself is driven through the public [`ages_conserve::admissible`] predicate directly
//! (the predicate `plan_step`'s private ceiling consumes), per the task's documented seam.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use ages_conserve::{ArmId, Invariant, Stock};
use ages_engine::{step_with, EngineSet, RunCtx};
use ages_engines::{engine_set, full_life_set};
use ages_schedule::{EpochClass, Schedule};
use ages_world::WorldState;

// --------------------------------------------------------------------------------------------
// FULL lower-half engine-set (engines 1..5 = Star/Interior/Climate/Geology-deep+surface/Life)
// drivers for the P1-RANGE-CONSERVE acceptance arms (AC-P1-01..04). These reuse the SAME public
// `full_life_set()` the engine crate's own tests assemble (Star+Interior+Climate+GeoDeep+
// GeoSurface+Life, in canonical ID order) and the SAME D-022 hand-seeds documented in
// `crates/engines/src/life.rs`. The harness drives the REAL engines end-to-end — never a stub.
// --------------------------------------------------------------------------------------------

/// The D-022 QUIESCENT hand-seed (documented in `crates/engines/src/life.rs`'s
/// `d022_full_set_quiescent_span_is_reachable_for_a_meaningful_fraction`): on the standard quiescent
/// biosphere world the FULL lower-half set stays catastrophe-free for the whole documented span. Used
/// by the AC-P1-01 closure arm and the AC-P1-04 endogeneity arm.
pub const QUIESCENT_HAND_SEED: u64 = 0x78dd_e6e5_fd29_f054;

/// A documented quiescent-span length (consecutive catastrophe-free committed macro steps) the
/// full-set arms drive — matches the engine crate's `QUIESCENT_SPAN_N`.
pub const QUIESCENT_SPAN_N: u64 = 24;

/// `LIVE_SLOT` / `SEED_SLOT` lineage indices (must match the Life engine's frozen layout, where
/// `LIVE_SLOT = 0`, `SEED_SLOT = 1`). The standing live cohort is slot 0; the reproduction reservoir
/// births draw from is slot 1.
pub const LIVE_SLOT: usize = 0;
/// The reproduction reservoir slot (uninstantiated capacity births draw from).
pub const SEED_SLOT: usize = 1;

/// Assemble the FULL lower-half engine set (Star 1, Interior 2, Climate 3, Geology-deep 4,
/// Geology-surface 5, Life 6 in canonical ID order) via the engine crate's public `full_life_set`.
///
/// # Errors
///
/// Returns the [`String`]-rendered [`ages_engine::EngineSetError`] if assembly fails (it cannot — IDs
/// 1..=6 are in-range and distinct — but surfaced as a value, NF-7).
pub fn full_set() -> Result<EngineSet, String> {
    full_life_set().map_err(|e| format!("full lower-half engine set failed to register: {e:?}"))
}

/// The standard QUIESCENT, catastrophe-free biosphere hand-seed world (reproduced from the engine
/// crate's `quiescent_biosphere`): clement Temperate climate, warm + low-radiation cells, a small
/// starter live cohort + a large reproduction reservoir so the boom is reachable. NO catastrophe flag.
#[must_use]
pub fn quiescent_biosphere(n_cells: usize) -> WorldState {
    let mut ws = WorldState::with_dims(n_cells, 0);
    ws.climate_mode = ages_world::ClimateMode::Temperate;
    for c in 0..n_cells {
        ws.surface_temp[c] = 1.5;
        ws.radiation_dose[c] = 0.1;
        ws.seed_lineage_population(c, LIVE_SLOT, 0.2);
        ws.seed_lineage_population(c, SEED_SLOT, 1000.0);
    }
    ws
}

/// A schedule at `n_sub` fine sub-steps on a biospheric-quiescent epoch (the full-set quiescent
/// driver). `dt_macro = 1.0` is the base step.
#[must_use]
pub fn quiescent_schedule(n_sub: u32) -> Schedule {
    Schedule {
        dt_macro: 1.0,
        n_sub,
        epoch: EpochClass::BiosphericQuiescent,
    }
}

/// The total standing LIVE population across all cells (the boom-bust trajectory observable).
#[must_use]
pub fn standing_population(ws: &WorldState) -> f64 {
    ws.lineage_population()
        .iter()
        .map(|arena| arena.get(LIVE_SLOT).map_or(0.0, Stock::value))
        .sum()
}

/// The total Population across ALL slots/cells (the conserved Population quantity — must be invariant).
#[must_use]
pub fn population_total(ws: &WorldState) -> f64 {
    ws.lineage_population()
        .iter()
        .flat_map(|arena| arena.iter().map(Stock::value))
        .sum()
}

/// Sum of one named global invariant's arm magnitudes (a `Σ arms` over the named reservoir), read from
/// the world's `conserved_arm_magnitudes`. Used by AC-P1-01 to INDEPENDENTLY confirm a couple of
/// invariants close before/after a transition (non-vacuous: the host's `assert_closure` Ok is the
/// closure proof; this is the second, harness-owned witness).
#[must_use]
pub fn invariant_sum(ws: &WorldState, inv: Invariant) -> f64 {
    ws.conserved_arm_magnitudes()
        .iter()
        .find(|(i, _)| *i == inv)
        .map_or(0.0, |(_, arms)| arms.iter().sum())
}

// --------------------------------------------------------------------------------------------
// Reusable helpers (the synthetic-scenario builders the assertions consume).
// --------------------------------------------------------------------------------------------

/// The conserved invariant the kernel checks on a committed nutrient transition (the P0 closure
/// invariant). Naming it here keeps the harness assertions self-documenting.
#[must_use]
pub fn nutrient_invariant() -> Invariant {
    Invariant::Phosphorus
}

/// A reservoir-arm handle on the given invariant at `index` (a tiny constructor for builders).
#[must_use]
pub fn reservoir_arm(invariant: Invariant, index: u32) -> ArmId {
    ArmId::reservoir(invariant, index)
}

/// Build a fresh `n_cells`-cell, civ-free world (the genesis world the placeholder steps).
#[must_use]
pub fn genesis_world(n_cells: usize) -> WorldState {
    WorldState::with_dims(n_cells, 0)
}

/// A sterile-quiescent schedule with `n_sub` fine sub-steps and the base macro-Δt — the minimal
/// driver for [`run_placeholder_step`].
#[must_use]
pub fn unit_schedule(n_sub: u32) -> Schedule {
    Schedule {
        dt_macro: 1.0,
        n_sub,
        epoch: EpochClass::SterileQuiescent,
    }
}

/// The global sum of a world's nutrient reservoir arms (the conserved quantity AC-P0-02 tracks).
#[must_use]
pub fn nutrient_sum(ws: &WorldState) -> f64 {
    ws.nutrient().iter().map(Stock::value).sum()
}

/// The nutrient arm magnitudes of a world (the slice the closure check reads).
#[must_use]
pub fn nutrient_arms(ws: &WorldState) -> Vec<f64> {
    ws.nutrient().iter().map(Stock::value).collect()
}

/// Drive the **placeholder engine** through the REAL kernel ([`ages_engine::step_with`]) on a fresh
/// `n_cells`-cell world. The kernel runs the in-kernel closure check internally, so an [`Ok`] return
/// already means the committed transition closed (residual ≤ `ε_tol`). Returns the (prev, next) pair so
/// the harness can re-derive closure at its own boundary.
///
/// # Errors
///
/// Returns the [`String`]-rendered failure if the placeholder set fails to register or the kernel
/// step returns a [`ages_world::StepError`] (e.g. a non-conserving residual) — surfaced as a value,
/// never a panic (NF-7).
pub fn run_placeholder_step(
    n_cells: usize,
    seed: u64,
    draw_schema_version: u16,
) -> Result<(WorldState, WorldState), String> {
    let prev = genesis_world(n_cells);
    let set =
        engine_set().map_err(|e| format!("placeholder engine set failed to register: {e:?}"))?;
    // The host supplies the run coordinate (seed/draw-schema) via RunCtx (D-014); the engine no
    // longer holds the seed. The macro tick is 0 (a single committed transition for this harness).
    let run = RunCtx {
        seed,
        draw_schema_version,
        macro_tick: 0,
    };
    let (next, _evs) = step_with(&prev, &unit_schedule(1), &set, run)
        .map_err(|e| format!("kernel step_with returned a failure value: {e:?}"))?;
    Ok((prev, next))
}

/// A synthetic PAIRED arm vector: a debit on one cell exactly matched by a credit on another, so the
/// global sum is unchanged. Returns the `after` magnitude slice for [`assert_closure`].
///
/// This mirrors what the placeholder's paired flux does, but as a pure value the harness fully
/// controls — the conserving baseline the unpaired arm is contrasted against.
#[must_use]
pub fn paired_mutation(before: &[f64], src: usize, dst: usize, amount: f64) -> Vec<f64> {
    let mut after = before.to_vec();
    if let Some(s) = after.get_mut(src) {
        *s -= amount;
    }
    if let Some(d) = after.get_mut(dst) {
        *d += amount;
    }
    after
}

/// A synthetic UNPAIRED (non-conserving) arm vector: a credit on one cell with NO matching debit, so
/// the global sum CHANGES by `amount`. This is the deliberately-off-book mutation the load-bearing
/// failure assertion uses — it must FAIL closure.
#[must_use]
pub fn unpaired_mutation(before: &[f64], dst: usize, amount: f64) -> Vec<f64> {
    let mut after = before.to_vec();
    if let Some(d) = after.get_mut(dst) {
        *d += amount;
    }
    after
}

/// A synthetic integer reservoir `after` slice under a PAIRED exact move: an `i64` quantum count
/// moved from `src` to `dst`. The exact integer sum is unchanged.
#[must_use]
pub fn paired_int_mutation(before: &[i64], src: usize, dst: usize, count: i64) -> Vec<i64> {
    let mut after = before.to_vec();
    if let Some(s) = after.get_mut(src) {
        *s -= count;
    }
    if let Some(d) = after.get_mut(dst) {
        *d += count;
    }
    after
}

// --------------------------------------------------------------------------------------------
// Tests — the load-bearing assertions.
// --------------------------------------------------------------------------------------------

#[cfg(test)]
#[allow(clippy::float_cmp, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use ages_conserve::{
        admissible, assert_closure, assert_closure_int, transfer, transfer_int, Admissibility,
        Flux, StockInt,
    };
    use ages_constants::ConstantsTable;
    use ages_numerics::epsilon_tolerance;
    use ages_schedule::{plan_step, R_DT_CEILING};

    const TEST_SEED: u64 = 0x0123_4567_89ab_cdef;
    const TEST_DSV: u16 = 1;

    // =====================================================================================
    // ARM 1 — AC-P0-02: closure PASSES on the placeholder's paired fluxes.
    // =====================================================================================

    #[test]
    fn ac_p0_02_placeholder_paired_flux_closes_through_the_real_kernel() {
        // The placeholder is driven through the REAL kernel `step_with`, which runs the in-kernel
        // closure check. An Ok return ALREADY means the committed transition closed (residual <=
        // ε_tol) — the kernel returns StepError::ConservationResidual otherwise. We additionally
        // re-derive the property at the harness boundary: the committed nutrient transition closes
        // under `assert_closure` against the SAME ε_tol bound the kernel uses.
        let (prev, next) =
            run_placeholder_step(8, TEST_SEED, TEST_DSV).expect("placeholder step must close");

        let before = nutrient_arms(&prev);
        let after = nutrient_arms(&next);
        // NON-VACUOUS: `assert_closure` returns Err past tolerance — so an Ok here is a real check,
        // not a no-op. (The unpaired arm below proves the same `assert_closure` can FAIL.)
        let closed = assert_closure(nutrient_invariant(), &before, &after, prev.n_cells);
        assert!(
            closed.is_ok(),
            "placeholder paired flux must close at the harness boundary: {closed:?}"
        );

        // And the global sum is genuinely conserved bit-for-bit (the paired move cancels).
        assert_eq!(
            nutrient_sum(&prev),
            nutrient_sum(&next),
            "paired flux must conserve the global nutrient sum"
        );
    }

    #[test]
    fn ac_p0_02_a_deliberately_unpaired_mutation_fails_closure() {
        // LOAD-BEARING NON-VACUOUSNESS: the same `assert_closure` used above MUST be able to FAIL.
        // We build a synthetic arm vector (NOT by breaking the engine's encapsulation) where a credit
        // has no matching debit, so the global sum changes by `bump`. The closure check must reject
        // it — otherwise the passing assertion above would be a tautology.
        let before = vec![3.0_f64, 5.0, 7.0, 11.0, 13.0, 17.0, 19.0, 23.0];
        let n_cells = before.len();

        // A paired move conserves: that is the control (it MUST pass).
        let paired = paired_mutation(&before, 0, 1, 2.5);
        assert!(
            assert_closure(nutrient_invariant(), &before, &paired, n_cells).is_ok(),
            "the paired control must close"
        );

        // An unpaired move (bump well above ε_tol) must FAIL closure.
        let bump = 1.0_f64; // |residual| = 1.0; ε_tol ~ 2.2e-16 * log2(8) * Σ|arms| ~ 6e-15.
        let tol = epsilon_tolerance(&before, n_cells);
        assert!(
            bump > tol,
            "the off-book bump must exceed ε_tol to be a genuine violation (tol={tol})"
        );
        let unpaired = unpaired_mutation(&before, 2, bump);
        let result = assert_closure(nutrient_invariant(), &before, &unpaired, n_cells);
        assert!(
            result.is_err(),
            "an unpaired (non-conserving) mutation MUST fail closure — proving the pass is real"
        );
        if let Err(r) = result {
            assert_eq!(
                r.residual, bump,
                "the reported residual is the off-book amount"
            );
            assert!(
                r.residual.abs() > r.tol,
                "the residual must exceed the tolerance it violated"
            );
        }
    }

    #[test]
    fn ac_p0_02_integer_path_is_exact() {
        // The integer path closes to EXACT equality (ε_tol == 0) on a synthetic integer reservoir.
        let before = [1_000_i64, 250, 0, 9_999, 42];
        // A paired exact move conserves the exact integer sum.
        let after = paired_int_mutation(&before, 3, 2, 1_234);
        assert!(
            assert_closure_int(nutrient_invariant(), &before, &after).is_ok(),
            "a paired integer move must close exactly"
        );

        // NON-VACUOUS: an off-by-one integer mutation FAILS exact closure (no tolerance to hide in).
        let mut off_by_one = before.to_vec();
        off_by_one[0] += 1; // unpaired +1 quantum
        let result = assert_closure_int(nutrient_invariant(), &before, &off_by_one);
        assert!(
            result.is_err(),
            "a single off-book quantum MUST fail EXACT integer closure"
        );
        if let Err(r) = result {
            assert_eq!(r.tol, 0.0, "integer closure tolerance is exactly zero");
            assert_eq!(r.residual, 1.0, "the exact integer residual is +1");
        }
    }

    #[test]
    fn ac_p0_02_integer_transfer_primitive_conserves_exactly() {
        // End-to-end: the integer transfer primitive itself produces an exactly-closing pair.
        let mut from = StockInt::genesis(10_000);
        let mut to = StockInt::genesis(5);
        let before = [from.value(), to.value()];
        let r = transfer_int(&mut from, &mut to, 3_333);
        assert!(
            r.is_ok(),
            "a non-negative within-range integer move succeeds"
        );
        let after = [from.value(), to.value()];
        assert!(
            assert_closure_int(nutrient_invariant(), &before, &after).is_ok(),
            "the integer transfer primitive must close exactly"
        );
    }

    #[test]
    fn ac_p0_02_f64_transfer_primitive_conserves_within_tolerance() {
        // The f64 transfer primitive produces a paired move whose closure holds to ε_tol.
        let mut from = Stock::genesis(100.0);
        let mut to = Stock::genesis(0.0);
        let before = [from.value(), to.value()];
        let r = transfer(&mut from, &mut to, 37.5);
        assert!(r.is_ok(), "a finite non-negative f64 move succeeds");
        let after = [from.value(), to.value()];
        assert!(
            assert_closure(nutrient_invariant(), &before, &after, 2).is_ok(),
            "the f64 transfer primitive must close within ε_tol"
        );
    }

    #[test]
    fn ac_p0_02_placeholder_step_is_reproducible() {
        // Determinism guard: the placeholder step is byte-identical on repeat (no clock/global-mut).
        let a = run_placeholder_step(6, TEST_SEED, TEST_DSV).expect("a");
        let b = run_placeholder_step(6, TEST_SEED, TEST_DSV).expect("b");
        for (x, y) in a.1.nutrient().iter().zip(b.1.nutrient()) {
            assert_eq!(
                x.value().to_bits(),
                y.value().to_bits(),
                "committed nutrient cells must be bit-identical on repeat"
            );
        }
    }

    // =====================================================================================
    // ARM 2 — AC-P1-02 SEED: positivity drives a step-shrink, never a negative arm.
    // =====================================================================================

    #[test]
    fn ac_p1_02_seed_base_dt_would_go_negative_then_a_shrunk_dt_is_admissible() {
        // SEED of AC-P1-02b: an arm at 10 with an outflow rate -100 over the base dt=1 would land at
        // -90. The admissibility predicate (the one `plan_step`'s private ceiling consumes) must
        // report WouldGoNegative — i.e. it demands a SHRINK rather than letting the arm go negative.
        let arms = [10.0_f64];
        let flux = [Flux::additive(
            reservoir_arm(Invariant::Population, 0),
            -100.0,
        )];

        let base = admissible(&arms, &flux, 1.0, R_DT_CEILING);
        match base {
            Admissibility::WouldGoNegative { arm, projected } => {
                assert_eq!(arm, reservoir_arm(Invariant::Population, 0));
                assert_eq!(projected, -90.0, "the base step would drive the arm to -90");
            }
            other => panic!("base dt must be inadmissible (would go negative), got {other:?}"),
        }

        // A shrunk dt = 0.05 ⇒ integrated -5, arm lands at 5 >= 0 ⇒ admissible. The shrink — NOT a
        // clamp — is what keeps the arm non-negative.
        let shrunk = admissible(&arms, &flux, 0.05, R_DT_CEILING);
        assert!(
            shrunk.is_admissible(),
            "after the shrink the arm stays non-negative: {shrunk:?}"
        );

        // NON-VACUOUS boundary: the largest admissible dt here lands the arm at EXACTLY 0 (dt=0.1);
        // any larger dt is rejected. This shows the predicate distinguishes pass/fail, not a constant.
        assert!(
            admissible(&arms, &flux, 0.1, R_DT_CEILING).is_admissible(),
            "landing exactly on 0 is admissible"
        );
        assert!(
            !admissible(&arms, &flux, 0.100_000_1, R_DT_CEILING).is_admissible(),
            "a hair past the zero-landing dt is inadmissible — the predicate is a real boundary"
        );
    }

    #[test]
    fn ac_p1_02_seed_logistic_growth_trips_the_r_dt_ceiling() {
        // SEED of AC-P1-02a: a logistic growth term with relative_rate = 2.0 at dt=1 gives
        // r·dt = 2.0 > R_DT_CEILING (0.5). The predicate reports RDtCeilingExceeded ⇒ shrink.
        let arms = [1_000.0_f64];
        let flux = [Flux::growth(
            reservoir_arm(Invariant::Population, 0),
            1.0,
            2.0,
        )];

        match admissible(&arms, &flux, 1.0, R_DT_CEILING) {
            Admissibility::RDtCeilingExceeded { r_dt, ceiling } => {
                assert_eq!(r_dt, 2.0);
                assert_eq!(ceiling, R_DT_CEILING);
            }
            other => panic!("base dt must trip the rΔt ceiling, got {other:?}"),
        }

        // Shrinking so r·dt <= ceiling (dt <= 0.5/2.0 = 0.25) is admissible.
        assert!(
            admissible(&arms, &flux, 0.25, R_DT_CEILING).is_admissible(),
            "r·dt at the ceiling is admissible"
        );
        assert!(
            !admissible(&arms, &flux, 0.26, R_DT_CEILING).is_admissible(),
            "r·dt above the ceiling is still inadmissible — the ceiling is load-bearing"
        );
    }

    #[test]
    fn ac_p1_02_seed_plan_step_never_proposes_a_sub_floor_step() {
        // The public `plan_step` reads the world's nutrient arms but (in P0) proposes no engine
        // fluxes, so on a constructed world it returns the base step; the property we CAN assert
        // through the public API is that the policy floors — it never proposes a dt below the
        // configured step_floor (the step-floor is where the host takes the declared depletion/
        // boundary action instead of shrinking further, per AC-P1-02c). We assert across all epochs.
        let c = ConstantsTable::provisional();
        let floor = c.step_floor;
        let prev = genesis_world(8);
        for epoch in EpochClass::INDEX_ORDER {
            let sched = plan_step(&prev, epoch, &c);
            assert!(
                sched.dt_macro >= floor,
                "plan_step must never propose a sub-floor dt (epoch {epoch:?}, dt={}, floor={floor})",
                sched.dt_macro
            );
            assert!(
                sched.dt_macro.is_finite() && sched.dt_macro > 0.0,
                "the proposed dt is finite and positive"
            );
        }
    }

    #[test]
    fn ac_p1_02_seed_admissible_is_pure_and_does_not_mutate_arms() {
        // NF-7 / purity guard: the predicate is read-only — probing it does not change the arms, so
        // the scheduler can shrink-and-re-probe freely. (The actual move happens later via transfer.)
        let arms = [10.0_f64, 20.0, 30.0];
        let flux = [Flux::additive(
            reservoir_arm(Invariant::Population, 0),
            -100.0,
        )];
        let snapshot = arms;
        let _ = admissible(&arms, &flux, 1.0, R_DT_CEILING);
        assert_eq!(arms, snapshot, "admissible must not mutate the arm slice");
    }
}
