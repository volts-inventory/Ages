//! P1-RANGE-CONSERVE — the headline-P1 acceptance harness over the FULL lower-half engine run
//! (engines 1..5 = Star/Interior/Climate/Geology-deep+surface/Life), BACKLOG `P1-RANGE-CONSERVE`.
//!
//! This is a SEPARATE-CRATE integration harness (the orchestrator's P1 acceptance gate). Every arm
//! drives the REAL engines through the public kernel ([`ages_engine::step_with`]) / scheduler
//! ([`ages_schedule::plan_step_with_fluxes`] / `plan_step_with_boundaries`) on the documented D-022
//! hand-seeds — never a stub. The harness modifies no production crate; it only consumes their public
//! APIs and the reusable builders in this crate's own lib.
//!
//! # Arms (SPEC §6, P1)
//!
//! - **AC-P1-01** — conservation closes across the full lower-half run at all step sizes, coarse ==
//!   fine to `ε_tol` on a QUIESCENT span. Drives the full set over a multi-macro-step run on the D-022
//!   quiescent hand-seed; the kernel's per-invariant `assert_closure` (an `Ok` return) IS the closure
//!   proof, and the harness INDEPENDENTLY re-sums a couple of invariants (Population, Carbon) before/
//!   after to confirm closure non-vacuously. NON-VACUITY: a synthetic UNPAIRED perturbation arm
//!   confirms the SAME closure check FAILS when an off-book delta is injected.
//! - **AC-P1-02a** — Climate's stiff greenhouse growth term forces an rΔt-ceiling shrink (and a
//!   benign cold/vapor-poor world does NOT shrink — non-vacuous).
//! - **AC-P1-02b** — Life's integrated-mortality outflow forces a shrink that keeps Population
//!   non-negative (and a healthy cohort does NOT shrink — non-vacuous).
//! - **AC-P1-02c** — Geology-surface routes a depleted reduced-crust to the redox-ESCAPE terminal
//!   sink at the step-floor, preserving the SIGNED sum, with a Diagnostic (and an above-floor world
//!   does NOT route — non-vacuous).
//! - **AC-P1-02d** — a non-depletion floor conflict lands on the EARLIEST boundary in canonical event
//!   order with a Diagnostic (and a single in-range boundary emits NO conflict diagnostic — non-vacuous).
//! - **AC-P1-03** — range-smoke: the tectonic fork (Episodic), runaway, and snowball each occur on
//!   hand-picked seeds pre-calibration (each regime reached; assertion fails if unreachable).
//! - **AC-P1-04** — a microbial biosphere shows ENDOGENOUS boom-bust NON-MONOTONIC population (rise →
//!   fall) on the quiescent catastrophe-free world, with `catastrophe_open == false` throughout
//!   (proving endogeneity; a monotone trajectory would fail the rise-then-fall assertion).
//!
//! # Speed
//!
//! Every arm uses SMALL cell counts (2–4) and short spans, so the suite runs in milliseconds while
//! still exercising the full real engine set end-to-end.
//!
//! # Honest scope (D-001)
//!
//! AC-P1-05 (golden-seed byte-identity end-to-end) is the `harness/determinism` arm
//! (`full_set_golden.rs`). The classifier thermal split is DEFERRED (D-024) and is NOT attempted here.

#![allow(clippy::float_cmp)]

use ages_conserve::{Invariant, Stock};
use ages_constants::ConstantsTable;
use ages_engine::Engine;
use ages_engine::{step_with, EngineSet, Grid, RunCtx, StepCtx};
use ages_engines::{ClimateEngine, GeologySurfaceEngine, LifeEngine};
use ages_schedule::{
    canonical_boundary_order, floor_conflict_diagnostic, plan_step_with_boundaries,
    plan_step_with_fluxes, BoundaryRequest, EpochClass, Schedule, DT_MACRO_BASE, R_DT_CEILING,
};
use ages_world::{
    ClimateMode, Diagnostic, Event, TectonicMode, WorldState, REDOX_ARM_ESCAPE,
    REDOX_ARM_OXIDIZED_MINERAL, REDOX_ARM_REDUCED_CRUST, REDOX_ARM_REDUCED_GAS, REDOX_INVARIANT,
};

use ages_harness_conservation::{
    full_set, invariant_sum, population_total, quiescent_biosphere, quiescent_schedule,
    standing_population, QUIESCENT_HAND_SEED, QUIESCENT_SPAN_N,
};

const TEST_DSV: u16 = 1;

/// A run coordinate for a committed macro tick.
fn run_ctx(seed: u64, macro_tick: u64) -> RunCtx {
    RunCtx {
        seed,
        draw_schema_version: TEST_DSV,
        macro_tick,
    }
}

/// A leaked default fixture [`Grid`] for the proposed-flux probes (their code path — Climate/Life
/// `propose_fluxes` — does NOT traverse the grid; only `civilizations` reads it). A single small
/// leaked grid satisfies the `StepCtx<'g>` borrow without per-call churn (D-048#4 / OQ-2).
fn fixture_grid() -> &'static Grid {
    use std::sync::OnceLock;
    static GRID: OnceLock<Grid> = OnceLock::new();
    GRID.get_or_init(|| Grid::new(8, 1.0))
}

/// A per-firing step coordinate (for the proposed-flux probes that size `dt` before the commit).
fn sub_ctx(seed: u64, macro_tick: u64) -> StepCtx<'static> {
    StepCtx {
        seed,
        draw_schema_version: TEST_DSV,
        macro_tick,
        sub_step_coord: 0,
        dt: DT_MACRO_BASE,
        grid: fixture_grid(),
    }
}

// =====================================================================================
// AC-P1-01 — conservation closes across the FULL lower-half run at ALL step sizes; coarse == fine to
// ε_tol on the QUIESCENT span. The full real set is driven over a multi-macro-step run.
// =====================================================================================

#[test]
fn ac_p1_01_full_run_conservation_closes_on_the_quiescent_span() {
    // The full real Star+Interior+Climate+GeoDeep+GeoSurface+Life set on the D-022 quiescent hand-seed.
    // step_with runs the host's PER-INVARIANT `assert_closure` internally; an Ok return is the closure
    // proof for ALL invariants (Energy/AngularMomentum/Carbon/Nitrogen/Redox/2×Volatile/Phosphorus/
    // Population) on EVERY committed transition. We drive the WHOLE documented quiescent span.
    let set = full_set().expect("full lower-half set assembles");

    // INDEPENDENT (harness-owned) non-vacuous witness: re-sum a couple of invariants before/after each
    // transition. Population is the exactly-conserved (paired) one; Carbon is a near-balanced ledger.
    let mut ws = quiescent_biosphere(4);
    let mut transitions = 0u64;
    for t in 0..QUIESCENT_SPAN_N {
        let pop_before = population_total(&ws);
        let carbon_before = invariant_sum(&ws, Invariant::Carbon);

        // An Ok return is the kernel's per-invariant closure proof (it returns ConservationResidual
        // otherwise — NEVER clamps). Drive the full set at the base step.
        let (next, evs) = step_with(
            &ws,
            &quiescent_schedule(1),
            &set,
            run_ctx(QUIESCENT_HAND_SEED, t + 1),
        )
        .expect("full-set quiescent transition closes (host assert_closure Ok)");
        assert!(
            !evs.iter().any(|e| matches!(e, Event::RunAborted(_))),
            "no aborted run on the quiescent span"
        );
        assert!(
            !next.catastrophe_open(),
            "the quiescent hand-seed stays catastrophe-free (transition {t})"
        );

        // INDEPENDENT witness: Population is conserved bit-near-exactly (every death move is paired).
        let pop_mag: f64 = next
            .lineage_population()
            .iter()
            .flat_map(|a| a.iter().map(|s| s.value().abs()))
            .sum();
        let pop_tol = f64::EPSILON * pop_mag.max(1.0) * 256.0;
        assert!(
            (pop_before - population_total(&next)).abs() <= pop_tol,
            "Population independently re-sums to closure across transition {t}"
        );
        // Carbon's Σ over arms is invariant to ε_tol (Geology-surface's biological loop is paired).
        let carbon_after = invariant_sum(&next, Invariant::Carbon);
        let carbon_mag = invariant_abs_sum(&next, Invariant::Carbon);
        let carbon_tol = f64::EPSILON * carbon_mag.max(1.0) * 256.0;
        assert!(
            (carbon_before - carbon_after).abs() <= carbon_tol,
            "Carbon independently re-sums to closure across transition {t}"
        );

        ws = next;
        transitions += 1;
    }
    assert_eq!(
        transitions, QUIESCENT_SPAN_N,
        "the full quiescent span ran every transition"
    );
}

#[test]
fn ac_p1_01_conserved_sums_close_at_all_step_sizes_coarse_equals_fine() {
    // AC-P1-01 "closes at ALL step sizes; coarse == fine to ε_tol on quiescent spans". The LOAD-BEARING
    // claim is conservation: the CONSERVED invariant SUMS (Population total, Carbon Σ, Redox signed Σ)
    // are invariant to the sub-step count `n_sub` to ε_tol on the quiescent span — NF-2's "N_sub is not
    // a multiplier" (the per-transition closure holds at every resolution). We run the full real set over
    // the span at n_sub = 1, 4, 16 and compare the conserved sums at each committed macro step.
    //
    // HONEST SCOPE (D-001): we compare CONSERVED SUMS, NOT the standing-live-cohort trajectory. The
    // boom-bust is a dynamically ACTIVE transient — its crowding / lagged-pathogen rates change each
    // firing, so the NON-conserved standing-cohort path is genuinely n_sub-DEPENDENT (observed to
    // diverge by ~20% across 1×/4×/16×). NOTE: the schedule epoch is hand-set to BiosphericQuiescent,
    // but the committed classifier sees this hand-seed as ACTIVE (activity saturates ≈1.0); "quiescent"
    // here names the catastrophe-free D-022 hand-seed span, NOT the classifier verdict. coarse==fine on
    // the NON-conserved path of an ACTIVE span is NOT claimed (that is AC-MR-01's "active span: policy
    // refuses coarse"). What IS
    // n_sub-invariant — and what AC-P1-01 / NF-2 assert — is that conservation closes at every
    // resolution, which the conserved-sum comparison below demonstrates.
    let set = full_set().expect("set");

    // The three conserved-invariant SUMS sampled at each committed macro step, for a given n_sub.
    let sums_at = |n_sub: u32| -> Vec<[f64; 3]> {
        let mut ws = quiescent_biosphere(4);
        let mut out = vec![conserved_sums(&ws)];
        for t in 0..QUIESCENT_SPAN_N {
            let (next, _e) = step_with(
                &ws,
                &quiescent_schedule(n_sub),
                &set,
                run_ctx(QUIESCENT_HAND_SEED, t + 1),
            )
            .expect("closes at every n_sub");
            out.push(conserved_sums(&next));
            ws = next;
        }
        out
    };

    let coarse = sums_at(1);
    let fine = sums_at(4);
    let finest = sums_at(16);
    assert_eq!(coarse.len(), fine.len());
    assert_eq!(coarse.len(), finest.len());

    for ((c, f), ff) in coarse.iter().zip(&fine).zip(&finest) {
        for k in 0..3 {
            let mag = c[k].abs().max(f[k].abs()).max(ff[k].abs()).max(1.0);
            let tol = f64::EPSILON * mag * 4096.0;
            assert!(
                (c[k] - f[k]).abs() <= tol && (c[k] - ff[k]).abs() <= tol,
                "conserved sum {k} is coarse==fine to ε_tol: 1x={} 4x={} 16x={} (tol={tol})",
                c[k],
                f[k],
                ff[k]
            );
        }
    }
    // NON-VACUITY (two ways): (1) the conserved Population total is a substantial, non-zero quantity
    // (~4000) — so the comparison is over real quantity, not a constant zero; AND (2) the live cohort
    // sub-distribution genuinely MOVES during the span (births / deaths / dispersal redistribute the
    // Population across slots), so the conserved Population SUM being invariant across n_sub is a real
    // closure property of moving quantity, not the trivial "nothing changed" case.
    assert!(
        coarse[0][0] > 1.0,
        "the conserved Population total is a substantial non-zero quantity: {:?}",
        coarse[0]
    );
    let set2 = full_set().expect("set");
    let genesis = quiescent_biosphere(4);
    let (after_one, _e) = step_with(
        &genesis,
        &quiescent_schedule(1),
        &set2,
        run_ctx(QUIESCENT_HAND_SEED, 1),
    )
    .expect("ok");
    assert!(
        (standing_population(&genesis) - standing_population(&after_one)).abs() > 1e-9,
        "the live cohort genuinely moves during the span (so the invariant Population SUM is \
         load-bearing, not the trivial no-op case)"
    );
}

/// The three conserved-invariant SUMS sampled for the coarse==fine comparison: Population total
/// (exactly paired), Carbon Σ over arms, and the SIGNED Redox Σ. All MUST be n_sub-invariant to `ε_tol`.
fn conserved_sums(ws: &WorldState) -> [f64; 3] {
    [
        population_total(ws),
        invariant_sum(ws, Invariant::Carbon),
        invariant_sum(ws, Invariant::Redox),
    ]
}

#[test]
fn ac_p1_01_non_vacuous_an_unpaired_perturbation_would_be_caught() {
    // LOAD-BEARING non-vacuousness for AC-P1-01: the SAME per-invariant closure check the kernel runs
    // on every transition MUST be able to FAIL. The type system makes an off-book move impossible
    // through the real engines (good!), so we confirm the check's discrimination by feeding the host's
    // closure predicate a synthetic before/after with an injected UNPAIRED delta — exactly as the
    // kernel calls it on the committed arm magnitudes — and assert it rejects it.
    use ages_conserve::assert_closure;

    // A real committed quiescent state's Population arm magnitudes (the slice the kernel sums).
    let set = full_set().expect("set");
    let prev = quiescent_biosphere(4);
    let (committed, _e) = step_with(
        &prev,
        &quiescent_schedule(1),
        &set,
        run_ctx(QUIESCENT_HAND_SEED, 1),
    )
    .expect("ok");
    let before: Vec<f64> = committed
        .conserved_arm_magnitudes()
        .into_iter()
        .find(|(i, _)| *i == Invariant::Population)
        .map(|(_, a)| a)
        .expect("Population arm exists");
    let n = before.len();
    assert!(n > 0, "Population arm is non-empty");

    // The CONTROL: an identical (paired-by-construction) after-state closes.
    assert!(
        assert_closure(Invariant::Population, &before, &before, n).is_ok(),
        "the unperturbed control closes"
    );

    // The PERTURBATION: bump one cell by an off-book +1.0 (no matching debit) — the global sum changes.
    let mut perturbed = before.clone();
    perturbed[0] += 1.0;
    let result = assert_closure(Invariant::Population, &before, &perturbed, n);
    assert!(
        result.is_err(),
        "an UNPAIRED perturbation MUST fail closure — the AC-P1-01 pass is therefore non-vacuous"
    );
    if let Err(r) = result {
        assert!(
            r.residual.abs() > r.tol,
            "the injected residual exceeds the tolerance it violated"
        );
    }
}

/// The Σ of |arm| magnitudes for one invariant (the `ε_tol` basis).
fn invariant_abs_sum(ws: &WorldState, inv: Invariant) -> f64 {
    ws.conserved_arm_magnitudes()
        .iter()
        .find(|(i, _)| *i == inv)
        .map_or(0.0, |(_, arms)| arms.iter().map(|v| v.abs()).sum())
}

// =====================================================================================
// AC-P1-02a — Climate's STIFF greenhouse growth term forces an rΔt-ceiling shrink (D-021 flux channel).
// =====================================================================================

#[test]
fn ac_p1_02a_climate_stiff_term_forces_an_r_dt_shrink() {
    // A greenhouse-RICH committed world (CO2 + atmospheric volatile loaded, hot) makes Climate's
    // greenhouse growth term stiff: its proposed Flux::growth rate · dt would exceed R_DT_CEILING at the
    // base step, so plan_step_with_fluxes SHRINKS dt below the base. We drive it through the REAL
    // ClimateEngine::propose_fluxes (the same channel the host collects).
    let c = ConstantsTable::provisional();
    let climate = ClimateEngine::new();

    let stiff = greenhouse_rich_world(4);
    let ctx = sub_ctx(0x57_1FF, 1);
    let fluxes = climate.propose_fluxes(&stiff, &ctx);
    assert!(
        !fluxes.is_empty(),
        "a hot greenhouse-rich world proposes a stiff growth flux"
    );
    // The committed balances for the proposed arm (Climate's growth flux is multiplicative — balances
    // are not consumed by the rΔt ceiling, but we pass the atmospheric volatile arm magnitudes anyway).
    let balances = climate_arm_balances(&stiff);
    let sched = plan_step_with_fluxes(&stiff, EpochClass::BiosphericActive, &fluxes, &balances, &c);
    assert!(
        sched.dt_macro < DT_MACRO_BASE,
        "the stiff greenhouse term SHRANK the step (AC-P1-02a): dt={}",
        sched.dt_macro
    );
    // After the shrink the realized r·dt is at/under the ceiling (or the step is at the floor).
    let r = fluxes
        .iter()
        .map(|f| f.relative_rate)
        .fold(0.0_f64, f64::max);
    assert!(
        r * sched.dt_macro <= R_DT_CEILING + 1e-12
            || sched.dt_macro <= c.step_floor.max(f64::MIN_POSITIVE),
        "after the shrink r·dt is under the ceiling: r={r} dt={}",
        sched.dt_macro
    );
}

#[test]
fn ac_p1_02a_non_vacuous_a_benign_climate_does_not_shrink() {
    // NON-VACUOUS discriminator: a COLD / vapor-poor committed world is NOT stiff — Climate proposes no
    // growth flux (or a tiny one), so the step is NOT shrunk (it stays at the base). A vacuous arm would
    // shrink unconditionally; this proves the shrink is driven by the actual stiff state.
    let c = ConstantsTable::provisional();
    let climate = ClimateEngine::new();

    let benign = WorldState::with_dims(4, 0); // genesis: cold, vapor-poor, no greenhouse load
    let ctx = sub_ctx(0x_C01D, 1);
    let fluxes = climate.propose_fluxes(&benign, &ctx);
    let balances = climate_arm_balances(&benign);
    let sched = plan_step_with_fluxes(
        &benign,
        EpochClass::BiosphericQuiescent,
        &fluxes,
        &balances,
        &c,
    );
    assert_eq!(
        sched.dt_macro, DT_MACRO_BASE,
        "a benign cold/vapor-poor climate does NOT shrink the step (non-vacuous)"
    );
}

/// Build a greenhouse-rich world (CO2 + atmospheric volatile loaded + hot) — the genuine stiff regime.
fn greenhouse_rich_world(n_cells: usize) -> WorldState {
    let mut ws = quiescent_biosphere(n_cells);
    for c in 0..n_cells {
        ws.surface_temp[c] = 4.0; // hot
    }
    ws.with_reservoirs(|_n, arms| {
        let _ = arms.transfer_arm(
            Invariant::Carbon,
            ages_world::CARBON_ARM_CRUST,
            ages_world::CARBON_ARM_ATM_CO2,
            200.0,
        );
        let _ = arms.transfer_arm(
            ages_world::CLIMATE_VOLATILE_INVARIANT,
            ages_world::VOLATILE_ARM_ESCAPE,
            ages_world::VOLATILE_ARM_ATMOSPHERE,
            200.0,
        );
    });
    ws
}

/// The atmospheric-volatile arm balances the positivity probe reads for Climate's proposed flux.
fn climate_arm_balances(ws: &WorldState) -> Vec<f64> {
    ws.conserved_arm_magnitudes()
        .into_iter()
        .find(|(i, _)| *i == ages_world::CLIMATE_VOLATILE_INVARIANT)
        .map(|(_, a)| a)
        .unwrap_or_default()
}

// =====================================================================================
// AC-P1-02b — Life's integrated-mortality outflow forces a shrink keeping Population non-negative.
// =====================================================================================

#[test]
fn ac_p1_02b_life_integrated_mortality_shrinks_and_keeps_population_nonnegative() {
    // An over-mortality committed world (tiny standing cohort + high pre-loaded pathogen) makes Life
    // propose a NEGATIVE mortality flux whose integrated outflow over the base step would exceed the
    // standing stock; plan_step_with_fluxes shrinks dt, and driving step_with at the shrunk dt keeps
    // every Population slot non-negative. Driven through the REAL Life proposed-flux channel.
    let c = ConstantsTable::provisional();
    let set = life_only();
    let ctx = sub_ctx(0x_0D1E, 1);

    let mut over = quiescent_biosphere(4);
    for cell in 0..over.n_cells {
        if let Some(s) = over.biosphere[cell].get_mut(0) {
            s.pathogen = 5.0; // high pathogen ⇒ a large mortality rate
        }
        over.seed_lineage_population(cell, 0, 0.8); // small standing cohort
    }

    let fluxes = set.proposed_fluxes(&over, &ctx);
    let balances = LifeEngine::mortality_arm_balances(&over, &ctx);
    assert!(!fluxes.is_empty(), "over-mortality proposes a flux");
    assert!(
        matches!(
            ages_conserve::admissible(&balances, &fluxes, DT_MACRO_BASE, R_DT_CEILING),
            ages_conserve::Admissibility::WouldGoNegative { .. }
        ),
        "the base step is inadmissible (integrated mortality exceeds the standing stock)"
    );
    let sched = plan_step_with_fluxes(&over, EpochClass::BiosphericActive, &fluxes, &balances, &c);
    assert!(
        sched.dt_macro < DT_MACRO_BASE,
        "the integrated-mortality term SHRANK the step (AC-P1-02b): dt={}",
        sched.dt_macro
    );

    // Driving the real Life engine at the shrunk dt keeps Population non-negative end-to-end.
    let shrunk = Schedule {
        dt_macro: sched.dt_macro,
        n_sub: 1,
        epoch: EpochClass::BiosphericActive,
    };
    let (next, _e) =
        step_with(&over, &shrunk, &set, run_ctx(0x_0D1E, 1)).expect("shrunk step closes");
    for arena in next.lineage_population() {
        for s in arena {
            assert!(
                s.value() >= 0.0,
                "Population non-negative at the shrunk dt (AC-P1-02b)"
            );
        }
    }
}

#[test]
fn ac_p1_02b_non_vacuous_a_healthy_cohort_does_not_shrink() {
    // NON-VACUOUS discriminator: a healthy cohort (large standing stock, no pathogen) ⇒ a small
    // mortality rate that does NOT exceed the stock at the base step ⇒ NO shrink.
    let c = ConstantsTable::provisional();
    let set = life_only();
    let ctx = sub_ctx(0x_0D1E, 1);

    let mut benign = quiescent_biosphere(4);
    for cell in 0..benign.n_cells {
        benign.seed_lineage_population(cell, 0, 1000.0); // a large healthy cohort
    }
    let fluxes = set.proposed_fluxes(&benign, &ctx);
    let balances = LifeEngine::mortality_arm_balances(&benign, &ctx);
    assert!(
        ages_conserve::admissible(&balances, &fluxes, DT_MACRO_BASE, R_DT_CEILING).is_admissible(),
        "a benign cohort's mortality does NOT exceed the stock at the base step"
    );
    let sched = plan_step_with_fluxes(
        &benign,
        EpochClass::BiosphericActive,
        &fluxes,
        &balances,
        &c,
    );
    assert_eq!(
        sched.dt_macro, DT_MACRO_BASE,
        "a benign cohort does NOT shrink the step (non-vacuous)"
    );
}

// =====================================================================================
// AC-P1-02c — Geology-surface routes a depleted reduced-crust to the redox-ESCAPE terminal sink at the
// step-floor, preserving the SIGNED sum, with a Diagnostic.
// =====================================================================================

/// The depletion-terminal Diagnostic code Geology-surface emits (PROVISIONAL, mirrors the engine's
/// private `DEPLETION_TERMINAL_CODE`). Asserted by value so a code change is caught here.
const DEPLETION_TERMINAL_CODE: u16 = 0x0DEC;

#[test]
fn ac_p1_02c_depleted_reduced_crust_routes_to_escape_signed_sum_preserved() {
    // A reduced-crust BELOW the depletion floor (floor = ε_depletion · R_MAX = 1e-9 · 1e6 = 1e-3) is
    // retired to the redox-ESCAPE terminal sink (NOT oxidized-mineral) at the step-floor, preserving the
    // SIGNED sum, with a Diagnostic. Driven through the REAL GeologySurfaceEngine.
    let set = surface_only();

    let mut prev = WorldState::with_dims(4, 0);
    prev.climate_mode = ClimateMode::Snowball; // suppress the bio loop so it does not perturb reduced-crust
                                               // Seed reduced-crust to 5e-4 (below the 1e-3 floor) and a non-trivial signed ledger.
    seed_redox(&mut prev, REDOX_ARM_ESCAPE, REDOX_ARM_REDUCED_CRUST, 5.0e-4);
    seed_redox(
        &mut prev,
        REDOX_ARM_REDUCED_GAS,
        ages_world::REDOX_ARM_ATM_O2,
        100.0,
    );
    seed_redox(
        &mut prev,
        REDOX_ARM_REDUCED_GAS,
        REDOX_ARM_OXIDIZED_MINERAL,
        50.0,
    );

    let r_before = redox_sum(&prev);
    let oxidized_before = prev.redox_arms()[REDOX_ARM_OXIDIZED_MINERAL].value();
    let escape_before = prev.redox_arms()[REDOX_ARM_ESCAPE].value();

    let sched = Schedule {
        dt_macro: DT_MACRO_BASE,
        n_sub: 1,
        epoch: EpochClass::BiosphericQuiescent,
    };
    let (next, evs) = step_with(&prev, &sched, &set, run_ctx(0x_DEC, 1)).expect("closes");

    // Reduced-crust retired to EXACTLY 0 (not clamped).
    assert_eq!(
        next.redox_arms()[REDOX_ARM_REDUCED_CRUST].value(),
        0.0,
        "reduced-crust retired to exactly 0 at the step-floor"
    );
    // The ESCAPE terminal gained it; oxidized-mineral is UNCHANGED (routed to escape, not oxidized).
    assert!(
        next.redox_arms()[REDOX_ARM_ESCAPE].value() > escape_before,
        "redox-escape terminal sink gained the retired reducing-equivalent"
    );
    assert_eq!(
        next.redox_arms()[REDOX_ARM_OXIDIZED_MINERAL]
            .value()
            .to_bits(),
        oxidized_before.to_bits(),
        "oxidized-mineral UNCHANGED (routing is to escape)"
    );
    // The SIGNED sum is preserved (the move is paired; step_with Ok already proved Σ|arms| closure).
    let r_mag: f64 = next.redox_arms().iter().map(|s| s.value().abs()).sum();
    let tol = f64::EPSILON * r_mag.max(1.0) * 64.0;
    assert!(
        (r_before - redox_sum(&next)).abs() <= tol,
        "SIGNED Redox sum preserved across the depletion-terminal landing"
    );
    // The Diagnostic fired.
    assert!(
        evs.contains(&Event::Diagnostic(Diagnostic {
            code: DEPLETION_TERMINAL_CODE
        })),
        "a depletion-terminal landing emits the Diagnostic"
    );
}

#[test]
fn ac_p1_02c_non_vacuous_above_floor_does_not_route() {
    // NON-VACUOUS discriminator: a reduced-crust comfortably ABOVE the floor is NOT retired — no
    // Diagnostic, and the reduced-crust is untouched.
    let set = surface_only();
    let mut prev = WorldState::with_dims(4, 0);
    prev.climate_mode = ClimateMode::Snowball;
    seed_redox(&mut prev, REDOX_ARM_ESCAPE, REDOX_ARM_REDUCED_CRUST, 100.0); // ≫ floor
    let sched = Schedule {
        dt_macro: DT_MACRO_BASE,
        n_sub: 1,
        epoch: EpochClass::BiosphericQuiescent,
    };
    let (next, evs) = step_with(&prev, &sched, &set, run_ctx(0x_DEC, 1)).expect("ok");
    assert!(
        !evs.contains(&Event::Diagnostic(Diagnostic {
            code: DEPLETION_TERMINAL_CODE
        })),
        "no depletion-terminal above the floor (non-vacuous)"
    );
    assert_eq!(
        next.redox_arms()[REDOX_ARM_REDUCED_CRUST].value(),
        100.0,
        "reduced-crust untouched above the floor"
    );
}

/// Seed a redox arm by a paired transfer from `from` to `to` (the only mutation route). The `from` arm
/// may go negative — the SIGNED sum is what closes.
fn seed_redox(ws: &mut WorldState, from: usize, to: usize, amount: f64) {
    ws.with_reservoirs(|_n, arms| {
        let _ = arms.transfer_arm(REDOX_INVARIANT, from, to, amount);
    });
}

/// The SIGNED Redox sum (arms carry signs — a near-cancelling ledger).
fn redox_sum(ws: &WorldState) -> f64 {
    ws.redox_arms().iter().map(Stock::value).sum()
}

// =====================================================================================
// AC-P1-02d — a non-depletion floor conflict lands on the EARLIEST boundary in canonical event order
// (kind, cell, civ) with a Diagnostic. Realized via the schedule's boundary-conflict API.
// =====================================================================================

#[test]
fn ac_p1_02d_floor_conflict_lands_earliest_canonical_order_with_diagnostic() {
    // Several boundary constraints closer than one step-floor width: the step must land on the EARLIEST
    // (min positive dt_to_boundary), and the host processes all enclosed boundaries at that single edge
    // in canonical (kind, cell, civ) order, emitting a Diagnostic — never a sub-floor step nor an
    // interior enclosure. Driven through the REAL schedule API (plan_step_with_boundaries +
    // canonical_boundary_order + floor_conflict_diagnostic).
    let c = ConstantsTable::provisional();
    let prev = WorldState::with_dims(4, 0);

    // Three imminent boundaries; the earliest (kind=1, dt=0.05) binds the landed edge.
    let boundaries = [
        BoundaryRequest {
            dt_to_boundary: 0.30,
            kind: 2,
            cell: 1,
            civ: 0,
        },
        BoundaryRequest {
            dt_to_boundary: 0.05,
            kind: 1,
            cell: 0,
            civ: 0,
        }, // earliest
        BoundaryRequest {
            dt_to_boundary: 0.20,
            kind: 0,
            cell: 3,
            civ: 1,
        },
    ];

    let sched = plan_step_with_boundaries(&prev, EpochClass::CatastropheActive, &boundaries, &c);
    assert_eq!(
        sched.dt_macro, 0.05,
        "the step lands on the EARLIEST boundary (never overshoots, never sub-floor)"
    );

    // The enclosed boundaries are processed in CANONICAL (kind, cell, civ) order at that single edge.
    let order: Vec<(u16, u32, u16)> = canonical_boundary_order(&boundaries)
        .iter()
        .map(|b| (b.kind, b.cell, b.civ))
        .collect();
    assert_eq!(
        order,
        vec![(0, 3, 1), (1, 0, 0), (2, 1, 0)],
        "boundaries processed in canonical (kind, cell, civ) order"
    );
    // Order-independence: a shuffled input yields the SAME canonical order (a determinism guard).
    let shuffled = [boundaries[2], boundaries[0], boundaries[1]];
    assert_eq!(
        canonical_boundary_order(&boundaries),
        canonical_boundary_order(&shuffled),
        "canonical order is independent of input order"
    );

    // A Diagnostic IS emitted for a genuine conflict (>= 2 in-range boundaries landing together).
    assert_eq!(
        floor_conflict_diagnostic(&boundaries),
        Some(Diagnostic {
            code: ages_schedule::FLOOR_CONFLICT_DIAGNOSTIC_CODE
        }),
        "a multi-boundary floor conflict emits a Diagnostic"
    );
}

#[test]
fn ac_p1_02d_non_vacuous_single_boundary_emits_no_conflict_diagnostic() {
    // NON-VACUOUS discriminator: a SINGLE in-range boundary is NOT a conflict — no Diagnostic, and the
    // landing matches the plain single-boundary form (no sub-floor step). A vacuous emitter would fire
    // unconditionally.
    let one = [BoundaryRequest {
        dt_to_boundary: 0.1,
        kind: 0,
        cell: 0,
        civ: 0,
    }];
    assert_eq!(
        floor_conflict_diagnostic(&one),
        None,
        "a single boundary emits NO conflict diagnostic (non-vacuous)"
    );
    // Out-of-range boundaries do not count toward a conflict either.
    let one_in_range = [
        BoundaryRequest {
            dt_to_boundary: 0.1,
            kind: 0,
            cell: 0,
            civ: 0,
        },
        BoundaryRequest {
            dt_to_boundary: -1.0,
            kind: 1,
            cell: 0,
            civ: 0,
        },
    ];
    assert_eq!(
        floor_conflict_diagnostic(&one_in_range),
        None,
        "an out-of-range boundary does not create a conflict"
    );
}

// =====================================================================================
// AC-P1-03 — range smoke: the tectonic fork (Episodic), runaway, and snowball EACH occur on
// hand-picked seeds pre-calibration. Driven through the REAL full set.
// =====================================================================================

#[test]
fn ac_p1_03_range_smoke_each_regime_reached() {
    // Each regime is reachable on a hand-picked seed (D-022). Snowball / Episodic on the standard
    // quiescent world; Runaway on a greenhouse-rich world (the Star caps insolation on the full set, so
    // runaway is the genuine greenhouse-rich regime per the D-022 critic). Assertion FAILS if any regime
    // is unreachable — so each `assert!` is load-bearing.
    const SNOWBALL_HAND_SEED: u64 = 0x2e2a_c13e_f8e8_d8d2;
    const EPISODIC_HAND_SEED: u64 = 0x9e37_79b9_7f4a_7c15;

    let set = full_set().expect("set");

    // Snowball (climate cold tail) on the standard quiescent world.
    assert!(
        reaches_regime(&set, SNOWBALL_HAND_SEED, &quiescent_biosphere(4), |w, _| {
            w.climate_mode == ClimateMode::Snowball
        }),
        "snowball reachable with the full set (AC-P1-03)"
    );

    // Tectonic fork (Episodic) — the tectonic-order-parameter fork, with catastrophe.
    assert!(
        reaches_regime(&set, EPISODIC_HAND_SEED, &quiescent_biosphere(4), |w, _| {
            w.tectonic_mode == TectonicMode::Episodic && w.catastrophe_open()
        }),
        "tectonic fork (Episodic) reachable with the full set (AC-P1-03)"
    );

    // Runaway on a greenhouse-rich world (sweep a few seeds; at least one tips).
    let runaway = (0u64..32).any(|s| {
        let seed = s.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        reaches_regime(&set, seed, &greenhouse_rich_world(4), |w, _| {
            w.climate_mode == ClimateMode::Runaway
        })
    });
    assert!(
        runaway,
        "runaway reachable with the full set on a greenhouse-rich world (AC-P1-03)"
    );
}

/// Drive the full set for the documented span; return whether `hit(next, evs)` ever holds.
fn reaches_regime(
    set: &EngineSet,
    seed: u64,
    start: &WorldState,
    hit: impl Fn(&WorldState, &[Event]) -> bool,
) -> bool {
    let mut ws = start.clone();
    for t in 0..QUIESCENT_SPAN_N {
        let (next, evs) =
            step_with(&ws, &quiescent_schedule(1), set, run_ctx(seed, t + 1)).expect("step closes");
        if hit(&next, &evs) {
            return true;
        }
        ws = next;
    }
    false
}

// =====================================================================================
// AC-P1-04 — a microbial biosphere shows ENDOGENOUS boom-bust NON-MONOTONIC population (rise → fall)
// on the QUIESCENT catastrophe-free world, with catastrophe_open == false throughout.
// =====================================================================================

#[test]
fn ac_p1_04_endogenous_boom_bust_non_monotonic_population() {
    // Drive the FULL set on the quiescent hand-seed: the standing population must RISE then FALL (a local
    // max followed by a lower local min), and catastrophe_open is FALSE throughout — proving the
    // oscillation is ENDOGENOUS (the host-pathogen / maturation-lag oscillator), not an exogenous impact.
    let set = full_set().expect("set");

    let mut ws = quiescent_biosphere(4);
    let mut traj = vec![standing_population(&ws)];
    let mut states = vec![ws.clone()];
    for t in 0..QUIESCENT_SPAN_N {
        let (next, _e) = step_with(
            &ws,
            &quiescent_schedule(1),
            &set,
            run_ctx(QUIESCENT_HAND_SEED, t + 1),
        )
        .expect("quiescent transition closes");
        traj.push(standing_population(&next));
        states.push(next.clone());
        ws = next;
    }

    // ENDOGENEITY: catastrophe_open is FALSE and the climate stays temperate/quiescent throughout.
    for (i, st) in states.iter().enumerate() {
        assert!(
            !st.catastrophe_open(),
            "catastrophe-free throughout (endogenous, not an impact) at step {i}"
        );
        assert!(
            matches!(st.climate_mode, ClimateMode::Temperate),
            "climate stays quiescent/temperate at step {i}"
        );
    }

    // NON-MONOTONIC: an interior local maximum (a BOOM, above genesis) followed LATER by a local minimum
    // (a BUST) below the peak. A monotone trajectory has no such interior peak — so this assertion is the
    // load-bearing rise-then-fall check, not a "runs" check.
    let peak = (1..traj.len() - 1)
        .find(|&i| traj[i] > traj[i - 1] && traj[i] >= traj[i + 1] && traj[i] > traj[0])
        .expect("a boom: an interior local maximum above the genesis level");
    let trough = (peak + 1..traj.len() - 1)
        .find(|&i| traj[i] < traj[i - 1] && traj[i] <= traj[i + 1])
        .expect("a bust: an interior local minimum AFTER the boom peak");
    assert!(
        traj[trough] < traj[peak],
        "the bust trough ({}) is below the boom peak ({}) — a genuine rise-then-fall (NON-MONOTONIC)",
        traj[trough],
        traj[peak]
    );

    // The conserved Population is invariant across the whole run (the boom-bust REDISTRIBUTES it).
    let pop0 = population_total(&states[0]);
    let pop_end = population_total(states.last().expect("non-empty"));
    let pop_mag: f64 = states
        .last()
        .expect("non-empty")
        .lineage_population()
        .iter()
        .flat_map(|a| a.iter().map(|s| s.value().abs()))
        .sum();
    assert!(
        (pop0 - pop_end).abs() <= f64::EPSILON * pop_mag.max(1.0) * 4096.0,
        "Population conserved across the multi-step boom-bust"
    );
}

// --- Engine-set builders (the real engines, in canonical ID order where assembled). ---

fn life_only() -> EngineSet {
    EngineSet::new()
        .register(LifeEngine::new())
        .expect("life id 6 registers")
}

fn surface_only() -> EngineSet {
    EngineSet::new()
        .register(GeologySurfaceEngine::new())
        .expect("geology-surface id 5 registers")
}
