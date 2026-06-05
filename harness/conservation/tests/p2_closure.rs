//! M4 (P2) INTEGRATION SMOKE — the conservation-closure half (the determinism / caps half is
//! `harness/determinism/tests/p2_engine_set.rs`). BACKLOG `P2-INTEGRATION`, DECISIONS D-031 / D-033,
//! SPEC NF-2 / AC-P2-06.
//!
//! Registers engines 6 (Senses/Minds, register-id 7) and 7 (Science, register-id 8) into a LIVE full
//! engine set alongside the P1 six (`full_life_set`) and proves CONSERVATION STILL CLOSES (NF-2):
//! engines 6 and 7 touch NO conserved stock (they write only the disjoint NON-conserved descriptor /
//! knowledge fields), so the existing P1 per-invariant closure (the host's per-transition
//! `assert_closure`) must remain GREEN every committed transition. A regression — engine 6 or 7
//! leaking a stock mutation — would FAIL the host's closure check (a returned [`StepError`]).
//!
//! # What each arm proves
//!
//! 1. **The full 8-engine set CLOSES every committed transition (NF-2).** `step_with` over the full
//!    set returns `Ok` for every macro step of a multi-step run (the host's per-invariant
//!    `assert_closure` is the closure proof — a residual past tolerance is a returned error, NEVER
//!    clamped). We additionally re-sum a couple of invariants (Population, Carbon, Energy) before vs
//!    after INDEPENDENTLY to confirm the conserved totals are preserved (a second, harness-owned
//!    witness). NON-VACUOUS: the world carries a REAL seeded biosphere (a non-zero standing cohort +
//!    a large reproduction reservoir), so the closure is a genuine check, not `0 == 0`.
//! 2. **Adding engines 6 + 7 does NOT perturb the conserved totals vs the P1-six set alone.** The full
//!    8-engine run's conserved-arm bits are byte-IDENTICAL to the P1-six run's on the same seed — so
//!    engines 6 + 7 demonstrably moved no quantity (the regression a leak would cause). NON-VACUOUS:
//!    the P1-six run itself moves real conserved quantity (the bits are non-trivial).
//!
//! # Honest scope (D-001 / D-008)
//!
//! Single-BUILD determinism + per-transition closure on a SMALL reduced grid (fast). The P1 closure
//! ACs (AC-P1-01 et al.) are the sibling `full_run_acceptance.rs` arm over the P1-six set; this arm's
//! job is the NARROW M4 claim: wiring engines 6 + 7 LIVE leaves that closure intact (they are
//! conservation-inert by construction — they never call `arms.transfer_*`).

#![allow(clippy::float_cmp)]
// The seeded-field builders use `c as f64` cell-index ramps to vary the observable state; the indices
// are tiny (< 4), so the cast is lossless — a scoped allow (the §D test-cast pattern).
#![allow(clippy::cast_precision_loss)]
// Domain jargon (AC-P2-*, NF-*, D-0*, full_life_set, 8-engine) reads better unbackticked in the docs.
#![allow(clippy::doc_markdown)]

use ages_engine::{step_with, EngineSet, RunCtx};
use ages_engines::{full_life_set, ScienceEngine, SensesMindsEngine};
use ages_schedule::{EpochClass, Schedule};
use ages_world::{DynamoState, Invariant, SenseModalitySet, WorldState};

use ages_harness_conservation::{invariant_sum, population_total, QUIESCENT_HAND_SEED};

/// `LIVE_SLOT` / `SEED_SLOT` lineage indices (match the Life engine's frozen layout).
const LIVE_SLOT: usize = 0;
const SEED_SLOT: usize = 1;

/// The committed macro steps the smoke spans (a substantial multi-step run; closure is checked every
/// transition, so a span of several ticks exercises the per-transition closure repeatedly).
const SMOKE_STEPS: u64 = 10;

const TEST_DSV: u16 = 1;

/// The full 8-engine set: the P1 six (`full_life_set`) EXTENDED with engine 6 (Senses/Minds, id 7) and
/// engine 7 (Science, id 8) via [`EngineSet::register`] (ids 1..=8 all distinct — a clean build proves
/// no collision, D-033).
fn full_engine_set() -> EngineSet {
    full_life_set()
        .expect("full lower-half set registers (ids 1..=6)")
        .register(SensesMindsEngine::new())
        .expect("senses/minds registers at id 7")
        .register(ScienceEngine::new())
        .expect("science registers at id 8")
}

/// The P1-SIX set alone (`full_life_set`) — the baseline the full 8-engine run must NOT perturb.
fn p1_six_set() -> EngineSet {
    full_life_set().expect("full lower-half set registers (ids 1..=6)")
}

fn schedule() -> Schedule {
    Schedule {
        dt_macro: 1.0,
        n_sub: 4,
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

/// A PERCEIVING quiescent biosphere: `n_cells` cells × `n_civ` civs (each `(cell, civ)` carries a
/// knowledge arena so engine 7 runs live), a REAL seeded biosphere (non-zero conserved Population so
/// closure is non-vacuous), a clement quiescent climate (so the full set stays catastrophe-free and
/// closure holds on the hand-seed), and rich observable + realized-modality state so engine 7 perceives.
fn perceiving_biosphere(n_cells: usize, n_civ: usize) -> WorldState {
    let mut ws = WorldState::with_dims(n_cells, n_civ);
    ws.climate_mode = ages_world::ClimateMode::Temperate;
    ws.dynamo_state = DynamoState::On;
    for c in 0..n_cells {
        ws.surface_temp[c] = 1.5;
        ws.radiation_dose[c] = 0.1;
        ws.seed_lineage_population(c, LIVE_SLOT, 0.2);
        ws.seed_lineage_population(c, SEED_SLOT, 1000.0);
        ws.insolation[c] = 1.0 + 0.5 * c as f64;
        ws.pressure[c] = 1.0 + 0.4 * c as f64;
        ws.heat_flux[c] = 0.6 + 0.3 * c as f64;
        ws.gpp[c] = 0.5 + 0.1 * c as f64;
        ws.sense_modalities[c] = SenseModalitySet(0b11_1111);
    }
    ws
}

// =====================================================================================
// Assertion 1 (the headline) — the full 8-engine set CLOSES conservation every committed transition
// (NF-2). step_with returns Ok across the whole run, and the conserved totals are independently
// preserved before vs after. NON-VACUOUS: the seeded biosphere carries real conserved quantity.
// =====================================================================================

#[test]
fn full_eight_engine_set_closes_conservation_every_transition() {
    let set = full_engine_set();
    let prev = perceiving_biosphere(3, 1);

    // NON-VACUITY: the world genuinely carries conserved quantity (a real biosphere), so the closure
    // below is a real check, not 0 == 0.
    let pop0 = population_total(&prev);
    assert!(
        pop0 > 0.0,
        "the seeded biosphere must carry a strictly-positive conserved Population (else closure is \
         vacuous) — got {pop0}"
    );

    // The conserved totals captured at genesis (the closure baseline).
    let pop_before = population_total(&prev);
    let carbon_before = invariant_sum(&prev, Invariant::Carbon);
    let energy_before = invariant_sum(&prev, Invariant::Energy);

    // Drive the full set across SMOKE_STEPS macro ticks. Each `step_with` returning Ok IS the host's
    // per-invariant `assert_closure` passing for that committed transition (NF-2) — a residual past
    // tolerance would be a returned StepError (NEVER clamped), failing the `expect`.
    let mut ws = prev.clone();
    for t in 0..SMOKE_STEPS {
        let (next, _evs) = step_with(&ws, &schedule(), &set, run_ctx(QUIESCENT_HAND_SEED, t + 1))
            .unwrap_or_else(|e| {
                panic!("full 8-engine transition {t} must close conservation (NF-2), got {e:?}")
            });
        ws = next;
    }

    // INDEPENDENT closure witnesses (the conserved totals are preserved end-to-end to ε_tol). Population
    // is a strictly-conserved pool (births/deaths are WITHIN-pool transfers — boom-bust lives in the
    // LIVE slot, the Σ-over-all-slots total is flat by construction, L/§H). Carbon / Energy are global
    // named reservoirs the geology/star engines move via paired transfers only. These re-sums use a
    // naive left-fold (NOT the kernel's canonical pairwise tree), so the preserved total may differ from
    // genesis by f64 re-association round-off (~1 ULP on a ~3000 total) — the closure is to ε_tol, NOT
    // bit-exact (the BIT-exact, per-transition closure is the kernel's `assert_closure`, the `expect`
    // above; assertion 2 carries the bit-exact "engines 6+7 leak nothing" claim separately).
    let pop_after = population_total(&ws);
    assert!(
        (pop_before - pop_after).abs() <= 1e-6,
        "the conserved Population total is preserved end-to-end (NF-2): {pop_before} -> {pop_after}"
    );

    let carbon_after = invariant_sum(&ws, Invariant::Carbon);
    let energy_after = invariant_sum(&ws, Invariant::Energy);
    // Carbon / Energy close to a generous absolute tolerance (the kernel already proved per-transition
    // closure to ε_tol; this is a coarse harness-owned sanity witness on the end-to-end totals).
    assert!(
        (carbon_before - carbon_after).abs() <= 1e-6,
        "Carbon total preserved end-to-end (NF-2): {carbon_before} -> {carbon_after}"
    );
    assert!(
        (energy_before - energy_after).abs() <= 1e-6,
        "Energy total preserved end-to-end (NF-2): {energy_before} -> {energy_after}"
    );
}

// =====================================================================================
// Assertion 2 — adding engines 6 + 7 does NOT perturb the conserved totals vs the P1-six set alone.
// The full 8-engine run's conserved-arm bits are byte-IDENTICAL to the P1-six run's on the same seed,
// so engines 6 + 7 demonstrably moved no conserved quantity (the regression a stock leak would cause).
// NON-VACUOUS: the P1-six run itself moves real conserved quantity (the bits are non-trivial).
// =====================================================================================

#[test]
fn engines_six_and_seven_leak_no_conserved_quantity() {
    // The full 8-engine run, on the n_civ>=1 perceiving world (engines 6+7 active).
    let full = full_engine_set();
    let mut full_ws = perceiving_biosphere(3, 1);

    // The P1-SIX run on the SAME physical/biosphere state but n_civ=0 (no knowledge arenas) — engines
    // 6 + 7 still register in the full set, but here we run ONLY the P1 six. The conserved arms are a
    // pure function of the physical/biosphere state + the P1 engines, so they must match the full run's
    // (engines 6 + 7 being conservation-inert). Build the P1-six baseline from the SAME seeded fields
    // with n_civ = 0 (the conserved arrays do not depend on n_civ).
    let six = p1_six_set();
    let mut six_ws = {
        let mut ws = WorldState::with_dims(3, 0);
        ws.climate_mode = ages_world::ClimateMode::Temperate;
        ws.dynamo_state = DynamoState::On;
        for c in 0..3 {
            ws.surface_temp[c] = 1.5;
            ws.radiation_dose[c] = 0.1;
            ws.seed_lineage_population(c, LIVE_SLOT, 0.2);
            ws.seed_lineage_population(c, SEED_SLOT, 1000.0);
            ws.insolation[c] = 1.0 + 0.5 * c as f64;
            ws.pressure[c] = 1.0 + 0.4 * c as f64;
            ws.heat_flux[c] = 0.6 + 0.3 * c as f64;
            ws.gpp[c] = 0.5 + 0.1 * c as f64;
        }
        ws
    };

    let bits = |ws: &WorldState| -> Vec<u64> {
        ws.conserved_arm_magnitudes()
            .iter()
            .flat_map(|(_, arms)| arms.iter().map(|v| v.to_bits()))
            .collect::<Vec<u64>>()
    };

    // NON-VACUITY: the P1-six baseline carries real conserved quantity (non-trivial bits).
    assert!(
        bits(&six_ws).iter().any(|&b| b != 0),
        "the seeded baseline must carry non-trivial conserved quantity (else the equality is vacuous)"
    );

    for t in 0..SMOKE_STEPS {
        let ctx = run_ctx(QUIESCENT_HAND_SEED, t + 1);
        let (fnext, _fe) =
            step_with(&full_ws, &schedule(), &full, ctx).expect("full 8-engine step closes");
        let (snext, _se) = step_with(&six_ws, &schedule(), &six, ctx).expect("P1-six step closes");

        // THE CLAIM: the conserved-arm bits match EXACTLY at every committed transition — engines 6 + 7
        // (the only difference between the two sets) moved NO conserved quantity (they are inert).
        assert_eq!(
            bits(&fnext),
            bits(&snext),
            "engines 6 + 7 must leak NO conserved quantity (conserved bits must match the P1-six run \
             at transition {t})"
        );

        full_ws = fnext;
        six_ws = snext;
    }
}
