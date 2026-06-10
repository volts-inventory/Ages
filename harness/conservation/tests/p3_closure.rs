//! M5 (P3) CONSERVATION-CLOSURE harness arm — the P3 social-layer half of NF-2 / AC-P3-01.
//! BACKLOG `P3-CONSERVE-HARNESS` (M5/P3 Wave 3), SPEC AC-P3-01 + NF-2, DECISIONS D-039/D-040/D-041,
//! LEARNINGS §C (closure per committed transition to `ε_tol`, NEVER clamp/rescale), §J (the
//! closure-witness traps: assert closure via the kernel `epsilon_tolerance`, NOT a naive `to_bits`
//! re-sum which drifts ~1 ULP; but DO assert `conserved_arm_magnitudes().to_bits()` MATCH between the
//! full set and a baseline to catch a LEAKED off-book transfer), L45..L51.
//!
//! Drives the FULL P3 engine set ([`ages_engines::full_p3_set`] — all twelve modelling engines) on a
//! hand-seeded MULTI-CIV world (`n_civ >= 2`, a testonly-seeded biosphere) and proves the P3 social
//! layer keeps conservation CLOSED:
//!
//! - **(a) AC-P3-01 — Population closes with social deaths as NAMED TERMS ONLY.** Civilizations (id 10)
//!   produces social deaths (collapse / failing cohesion ⇒ a non-zero per-cell `social_mortality`
//!   carrier); Life (id 6) folds them into its SINGLE `mortality` field + the one terminal DEATH sink
//!   via the SOLE named route [`ages_engines::integrate_social_mortality_term`]. The Population
//!   global-sum CLOSES to `ε_tol` PER COMMITTED TRANSITION (the kernel `epsilon_tolerance`, NOT
//!   `to_bits`) across the whole run, and the structural NO-PRIVATE-LEDGER guarantee is exercised: the
//!   `social_mortality` carrier itself moves ZERO Population (it is a plain `f64` term), and the named
//!   route only REDISTRIBUTES Population intra-pool (LIVE → DEATH), closing to `ε_tol`.
//! - **(b) Cross-civ trade flux closes** (Phosphorus, the paired `transfer_arm` exporter → importer).
//! - **(c) Technology back-action closes** its resource arms (Carbon / Redox / Volatile / Phosphorus).
//! - **(d) The LEAKED-TRANSFER regression catcher (§J).** Belief (id 9) + Knowledge (id 12) move NO
//!   conserved quantity (L45) — so dropping them from the set must leave `conserved_arm_magnitudes()`
//!   BIT-IDENTICAL. A leaked transfer in either would change the bits. This is the `to_bits` axis that
//!   catches an off-book move — DISTINCT from the `ε_tol` closure checks above.
//!
//! # Honest scope (D-001 / D-008)
//!
//! Single-BUILD per-transition closure on a SMALL multi-civ grid (fast). The headline is the NARROW
//! P3 claim: wiring the four social-layer engines LIVE keeps every conserved invariant closed and
//! routes social deaths through Life's one mortality field with no off-book Population move.

#![allow(clippy::float_cmp)]
// The seeded-field builders use `c as f64` cell-index ramps to vary observable state; the indices are
// tiny (< 4), so the cast is lossless — the §D test-cast pattern.
#![allow(clippy::cast_precision_loss)]
// Domain jargon (AC-P3-*, NF-*, D-0*, full_p3_set, ε_tol) reads better unbackticked in the docs.
#![allow(clippy::doc_markdown)]

use ages_engine::{step_with, EngineSet, RunCtx};
use ages_engines::{
    full_p3_set, integrate_social_mortality_term, CivilizationsEngine, ClimateEngine,
    GeologyDeepEngine, GeologySurfaceEngine, InteriorEngine, LifeEngine, ScienceEngine,
    SensesMindsEngine, StarEngine, TechnologyEngine,
};
use ages_schedule::{EpochClass, Schedule};
use ages_science::graph::{confirm_node, insert_node, InsertOutcome};
use ages_world::{
    CivBand, CivPhase, CivState, ClimateMode, ContentKey, DynamoState, Invariant, KnowledgeArena,
    PhenomenonId, QualBand, QualSign, RelationType, SenseId, Stock, WorldState, CARBON_ARM_ATM_CO2,
    CARBON_ARM_BIOMASS, CLIMATE_VOLATILE_INVARIANT, REDOX_ARM_ATM_O2, REDOX_ARM_REDUCED_GAS,
    REDOX_INVARIANT, VOLATILE_ARM_ATMOSPHERE, VOLATILE_ARM_ESCAPE,
};

use ages_harness_conservation::{population_total, LIVE_SLOT, QUIESCENT_HAND_SEED, SEED_SLOT};

/// The terminal DEATH lineage slot (`K - 1`) — the SOLE death sink endogenous + social deaths land in
/// (mirror Life / Civ's frozen layout, D-018).
const DEATH_SLOT: usize = ages_world::K - 1;

/// The committed macro steps the run spans (a substantial multi-step run; closure is checked EVERY
/// committed transition, so a span of several ticks exercises the per-transition closure repeatedly).
const RUN_STEPS: u64 = 8;

const TEST_DSV: u16 = 1;

/// The full schedule (Fast tier fires per sub-step; `n_sub = 4` exercises sub-step composition).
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

// =====================================================================================================
// The multi-civ social-death world.
//
// A `n_cells` × `n_civ` (n_civ >= 2) world carrying a REAL seeded biosphere (so Population closure is
// non-vacuous) AND a HETEROGENEOUS civ menu so the P3 social layer is genuinely exercised:
//   * a SURPLUS exporter civ on a resource-rich home cell (drives the cross-civ Phosphorus trade, (b)),
//   * a DEFICIT importer civ on a resource-poor home cell,
//   * a COLLAPSING / low-cohesion civ (maximal cohesion stress ⇒ a non-zero per-cell social-death rate,
//     so Civ writes a non-zero `social_mortality` carrier that Life folds into its one mortality field
//     + the DEATH sink — the AC-P3-01 social deaths, (a)).
// Every (cell, civ) carries confirmed knowledge nodes + a strong manipulator + resource arms above the
// Technology rung floors, so Technology realizes capability and drives its conservative back-action on
// the named resource arms (Carbon / Redox / Volatile / Phosphorus) — the (c) closure target. The
// climate is clement (Temperate, dynamo on) so the full set stays catastrophe-free and closure holds.
// =====================================================================================================

/// Seed `n_confirmed` CONFIRMED knowledge nodes into the `(cell, civ)` arena (distinct content keys),
/// directly via the public `ages_science::graph` ops (the confirmed-subgraph foundation Technology
/// reads — L49). Panics on an unexpectedly-full arena (a test-fixture invariant, not production).
fn seed_confirmed_nodes(ws: &mut WorldState, cell: usize, civ: usize, n_confirmed: usize) {
    let n_civ = ws.n_civ;
    let idx = cell * n_civ + civ;
    let arena: &mut KnowledgeArena<_, _, _> = std::sync::Arc::make_mut(&mut ws.knowledge[idx]);
    for k in 0..n_confirmed {
        let key = ContentKey {
            sense: SenseId(u16::try_from(k).unwrap_or(0)),
            phenomenon: PhenomenonId(u16::try_from(100 + k).unwrap_or(0)),
            relation: RelationType::Periodic,
        };
        let InsertOutcome::Inserted(id) =
            insert_node(arena, key, QualBand::Strong, QualSign::Positive)
        else {
            panic!("expected an empty arena slot for a confirmed node");
        };
        assert!(confirm_node(arena, id), "the inserted node must confirm");
    }
}

/// Seed a named resource arm so its SOURCE balance clears the Technology rung floor, via a paired
/// `transfer_arm` (offsetting two arms — closure is on the SUM, not per-arm sign, §C/L49): move
/// `amount` from the named SINK into the named SOURCE so the source ends positive (the sink goes
/// negative, which is FINE — the conserved sum is unchanged, so seeding never breaks closure).
fn seed_resource_arm_legs(
    ws: &mut WorldState,
    inv: Invariant,
    source: usize,
    sink: usize,
    amount: f64,
) {
    ws.with_reservoirs(|_n, arms| {
        arms.transfer_arm(inv, sink, source, amount)
            .expect("seed resource arm (paired transfer)");
    });
}

/// Build the multi-civ social-death world (`n_cells` cells, `n_civ` civs).
fn social_death_world(n_cells: usize, n_civ: usize) -> WorldState {
    assert!(n_civ >= 2, "AC-P3-01 needs a multi-civ world (n_civ >= 2)");
    assert!(
        n_cells >= 2,
        "the per-cell Phosphorus trade/back-action needs n_cells >= 2"
    );
    let mut ws = WorldState::with_dims(n_cells, n_civ);
    ws.climate_mode = ClimateMode::Temperate;
    ws.dynamo_state = DynamoState::On;

    // A REAL seeded biosphere on every cell (non-zero conserved Population ⇒ closure is non-vacuous),
    // plus clement observable state so the full set stays catastrophe-free on the hand-seed.
    for c in 0..n_cells {
        ws.surface_temp[c] = 1.5;
        ws.radiation_dose[c] = 0.1;
        ws.seed_lineage_population(c, LIVE_SLOT, 50.0);
        ws.seed_lineage_population(c, SEED_SLOT, 1000.0);
        ws.insolation[c] = 1.0 + 0.5 * c as f64;
        ws.pressure[c] = 1.0 + 0.4 * c as f64;
        ws.heat_flux[c] = 0.6 + 0.3 * c as f64;
        ws.gpp[c] = 0.5 + 0.1 * c as f64;
        ws.manipulator_capability[c] = 0.9;
    }

    // Confirmed knowledge on every (cell, civ) — the Technology subgraph foundation.
    for c in 0..n_cells {
        for v in 0..n_civ {
            seed_confirmed_nodes(&mut ws, c, v, 4);
        }
    }

    // Named resource arms above the Technology rung floors (the back-action foundation). Carbon / Redox
    // / Volatile have named buried sub-arms; Phosphorus is per-cell (its land-use legs are nutrient
    // cells 0 -> 1 — already a >= 2-cell world). Seed each via a paired (sum-neutral) transfer.
    seed_resource_arm_legs(
        &mut ws,
        Invariant::Carbon,
        CARBON_ARM_BIOMASS,
        CARBON_ARM_ATM_CO2,
        100.0,
    );
    seed_resource_arm_legs(
        &mut ws,
        REDOX_INVARIANT,
        REDOX_ARM_REDUCED_GAS,
        REDOX_ARM_ATM_O2,
        100.0,
    );
    seed_resource_arm_legs(
        &mut ws,
        CLIMATE_VOLATILE_INVARIANT,
        VOLATILE_ARM_ATMOSPHERE,
        VOLATILE_ARM_ESCAPE,
        100.0,
    );
    // Phosphorus per-cell: give cell 0 a healthy surplus (the trade exporter / Tech land-use source).
    seed_resource_arm_legs(&mut ws, Invariant::Phosphorus, 0, 1, 100.0);

    // The HETEROGENEOUS civ menu (per-civ `civ_state`, stable civ index). civ 0 = a healthy SURPLUS
    // exporter; civ 1 = a COLLAPSING low-cohesion civ (the social-death driver). Any further civs are a
    // mature middle.
    let surplus_civ = CivState {
        institutions: CivBand::Advanced,
        cohesion: CivBand::Advanced,
        complexity: CivBand::Advanced,
        influence_level: 192,
        phase: CivPhase::Mature,
        ..CivState::EMPTY
    };
    let collapsing_civ = CivState {
        institutions: CivBand::Nascent,
        cohesion: CivBand::None,
        complexity: CivBand::Nascent,
        influence_level: 16,
        phase: CivPhase::Collapsing,
        ..CivState::EMPTY
    };
    for v in 0..n_civ {
        if let Some(slot) = ws.civ_state.get_mut(v) {
            *slot = if v % 2 == 0 {
                surplus_civ
            } else {
                collapsing_civ
            };
        }
    }
    ws
}

/// The committed magnitudes of one conserved invariant (one entry per arm cell), in registry order.
fn arm_values(ws: &WorldState, inv: Invariant) -> Vec<f64> {
    ws.conserved_arm_magnitudes()
        .into_iter()
        .find(|(i, _)| *i == inv)
        .map(|(_, v)| v)
        .unwrap_or_default()
}

/// Assert one invariant's global sum CLOSES across a `before -> after` transition to `ε_tol` — the
/// canonical [`ages_numerics::epsilon_tolerance`] over the after-arms (§C/§J), NOT `to_bits` (a naive
/// re-sum drifts ~1 ULP; a signed arm set still carries a non-zero tolerance). READ-ONLY.
fn assert_invariant_closes(
    before: &WorldState,
    after: &WorldState,
    inv: Invariant,
    n_cells: usize,
) {
    let before_v = arm_values(before, inv);
    let after_v = arm_values(after, inv);
    let tol = ages_numerics::epsilon_tolerance(&after_v, n_cells);
    let drift = (before_v.iter().sum::<f64>() - after_v.iter().sum::<f64>()).abs();
    assert!(
        drift <= tol,
        "{inv:?} global sum must close to ε_tol across the transition (drift {drift} > tol {tol})"
    );
}

/// The total per-cell absolute movement of one invariant's arms across a `before -> after` transition:
/// `Σ_c |after_c − before_c|`. Accumulated across a run, a strictly-positive sum is the NON-VACUITY
/// MOVEMENT WITNESS — it proves the named arm genuinely MOVED (so a closure-to-ε_tol assertion is not
/// silently passing green on a future inert-engine regression where the arm never changes). Mirrors the
/// `assert_ne!(final, genesis)` teeth in (d) and the death-sink growth witness in (a).
fn arm_abs_movement(before: &WorldState, after: &WorldState, inv: Invariant) -> f64 {
    let b = arm_values(before, inv);
    let a = arm_values(after, inv);
    b.iter()
        .zip(a.iter())
        .map(|(x, y)| (y - x).abs())
        .sum::<f64>()
}

/// The cumulative deaths held in the terminal DEATH sink (slot `K - 1`) summed over all cells — both
/// endogenous and social deaths land here (the ONE sink, AC-P3-01). A growth witness for (a).
fn death_sink_total(ws: &WorldState) -> f64 {
    ws.lineage_population()
        .iter()
        .map(|arena| arena.get(DEATH_SLOT).map_or(0.0, Stock::value))
        .sum()
}

/// The total realized `mortality` field (endogenous + social — Life's ONE mortality field, AC-P3-01)
/// across all cells. Non-zero ⇒ deaths are being recorded in the single named field.
fn mortality_field_total(ws: &WorldState) -> f64 {
    ws.mortality.iter().copied().sum()
}

/// The per-cell `social_mortality` named-term carrier total (a plain `f64` term — moves NO conserved
/// quantity itself; Life folds it into the mortality field + the conserved sink).
fn social_carrier_total(ws: &WorldState) -> f64 {
    ws.social_mortality.iter().copied().sum()
}

// =====================================================================================================
// (a) AC-P3-01 — Population closes with social deaths as NAMED TERMS ONLY, every committed transition.
// =====================================================================================================

#[test]
fn ac_p3_01_population_closes_with_social_deaths_as_named_terms_only() {
    let set = full_p3_set().expect("full P3 set registers (ids 1..=12)");
    let prev = social_death_world(3, 2);

    // NON-VACUITY: the world genuinely carries conserved Population (a real biosphere) — closure is not
    // 0 == 0.
    let pop0 = population_total(&prev);
    assert!(
        pop0 > 0.0,
        "the seeded biosphere must carry strictly-positive conserved Population (else (a) is vacuous) — got {pop0}"
    );
    // NON-VACUITY: there IS a collapsing civ ⇒ Civ will write a non-zero social-mortality carrier (the
    // social-death driver). A bare baseline run (no collapse) would record no social deaths.
    assert!(
        prev.civ_state
            .iter()
            .any(|c| matches!(c.phase, CivPhase::Collapsing)),
        "the scenario must contain a collapsing civ to drive social deaths"
    );

    let mut ws = prev.clone();
    let mut max_pop_drift = 0.0_f64;
    let mut saw_social_carrier = false;

    for t in 0..RUN_STEPS {
        let before = ws.clone();
        // Each `step_with` returning Ok IS the host's per-invariant `assert_closure` passing for that
        // committed transition (NF-2) — a residual past ε_tol is a returned StepError (NEVER clamped),
        // failing the `unwrap_or_else`.
        let (next, _evs) = step_with(&ws, &schedule(), &set, run_ctx(QUIESCENT_HAND_SEED, t + 1))
            .unwrap_or_else(|e| {
                panic!(
                    "full P3 transition {t} must CLOSE conservation (NF-2 / AC-P3-01), got {e:?}"
                )
            });

        // INDEPENDENT Population closure witness, to ε_tol via the kernel `epsilon_tolerance` (NOT
        // to_bits — a naive re-sum drifts ~1 ULP as births/deaths reshuffle slots, §J). This is the
        // PER-COMMITTED-TRANSITION closure check the brief demands.
        assert_invariant_closes(&before, &next, Invariant::Population, before.n_cells);

        let before_pop = population_total(&before);
        let after_pop = population_total(&next);
        max_pop_drift = max_pop_drift.max((before_pop - after_pop).abs());

        // Civ writes the social-mortality carrier this step (a non-zero term once the collapsing civ's
        // cohort is standing). The carrier is the OBSERVABLE named term; it moves NO conserved quantity
        // itself (it is a plain f64 — see the structural test below).
        if social_carrier_total(&next) > 0.0 {
            saw_social_carrier = true;
        }
        ws = next;
    }

    // The Population total is preserved end-to-end to a generous re-sum tolerance (the BIT-exact
    // per-transition closure is the kernel's `assert_closure`, proven by every `step_with` Ok above;
    // the per-transition ε_tol check is `assert_invariant_closes`). `max_pop_drift` is the largest
    // naive-re-sum drift over the run — it must be tiny (re-association round-off only, NOT a leak).
    assert!(
        max_pop_drift <= 1e-6,
        "the conserved Population total is preserved every transition (max naive-re-sum drift {max_pop_drift})"
    );

    // (a) is NON-VACUOUS: social deaths were genuinely produced and recorded in Life's ONE mortality
    // field, and accumulated in the ONE DEATH sink.
    assert!(
        saw_social_carrier,
        "the collapsing civ must produce a non-zero social-mortality named term over the run"
    );
    assert!(
        mortality_field_total(&ws) > 0.0,
        "social (+ endogenous) deaths must be recorded in Life's ONE `mortality` field (AC-P3-01)"
    );
    assert!(
        death_sink_total(&ws) > death_sink_total(&prev),
        "deaths (endogenous + social) must accumulate in the ONE terminal DEATH sink — no second ledger"
    );
}

#[test]
fn ac_p3_01_social_carrier_moves_no_population_and_the_named_route_only_redistributes() {
    // The STRUCTURAL NO-PRIVATE-LEDGER guarantee (the heart of AC-P3-01): social deaths enter Population
    // ONLY through Life's single mortality field — i.e. ONLY through the one named route
    // `integrate_social_mortality_term` (a paired LIVE -> DEATH `transfer_population`). Here we exercise
    // that, Life-side, on a hand-built world WITHOUT editing any engine: the carrier is a plain f64 that
    // moves NO conserved quantity, and the named route only REDISTRIBUTES Population intra-pool (closes
    // to ε_tol — the global sum is unchanged; only the LIVE / DEATH slots reshuffle).
    let mut ws = social_death_world(2, 2);

    // 1. Writing the social-mortality carrier (a plain f64 term) moves ZERO conserved Population. Snapshot
    //    the conserved bits, write a carrier on every cell, and assert the conserved arms are
    //    BIT-IDENTICAL (the carrier cannot move conserved quantity — it has no Stock, no transfer).
    let bits_before: Vec<u64> = conserved_bits(&ws);
    for cell in 0..ws.n_cells {
        ws.social_mortality[cell] = 3.0;
    }
    assert_eq!(
        bits_before,
        conserved_bits(&ws),
        "writing the social_mortality carrier (a plain f64 term) must move NO conserved Population"
    );

    // 2. The SOLE named route then REDISTRIBUTES Population intra-pool (LIVE -> DEATH), closing to ε_tol.
    let before = ws.clone();
    let mut total_moved = 0.0_f64;
    for cell in 0..ws.n_cells {
        let term = ws.social_mortality[cell];
        total_moved += integrate_social_mortality_term(&mut ws, cell, term);
    }
    assert!(
        total_moved > 0.0,
        "the named route must realize a strictly-positive social-death move (non-vacuous)"
    );
    // Population global sum CLOSES to ε_tol (the named route is a PAIRED transfer — it only moves
    // quantity LIVE -> DEATH within the pool; the total is unchanged, §C). Asserted via the kernel
    // `epsilon_tolerance`, NEVER to_bits (a paired f64 move can drift ~1 ULP in the re-sum, §J).
    assert_invariant_closes(&before, &ws, Invariant::Population, before.n_cells);

    // And the move landed in the DEATH sink (the one sink), not off-book.
    let sink_delta = death_sink_total(&ws) - death_sink_total(&before);
    let tol = ages_numerics::epsilon_tolerance(&[total_moved], before.n_cells.max(1));
    assert!(
        (sink_delta - total_moved).abs() <= tol.max(1e-9),
        "the realized social deaths must land in the ONE DEATH sink (delta {sink_delta} vs moved {total_moved})"
    );
}

// =====================================================================================================
// (b) Cross-civ trade flux closes (Phosphorus, to ε_tol) every committed transition.
// =====================================================================================================

#[test]
fn cross_civ_trade_flux_closes_phosphorus() {
    let set = full_p3_set().expect("full P3 set registers");
    let mut ws = social_death_world(3, 2);

    // NON-VACUITY: the surplus exporter (civ 0, home cell 0) is seeded above the surplus threshold, and a
    // deficit civ exists ⇒ a cross-civ Phosphorus trade flux genuinely moves.
    assert!(
        ws.nutrient().first().map_or(0.0, Stock::value) > 0.0,
        "the exporter home cell must hold Phosphorus surplus (else trade is vacuous)"
    );

    let mut phosphorus_movement = 0.0_f64;
    for t in 0..RUN_STEPS {
        let before = ws.clone();
        let (next, _evs) = step_with(&ws, &schedule(), &set, run_ctx(QUIESCENT_HAND_SEED, t + 1))
            .unwrap_or_else(|e| panic!("transition {t} must close, got {e:?}"));
        // The cross-civ trade rides the EXISTING Phosphorus arm via a paired exporter -> importer
        // `transfer_arm` (both legs from one amount binding), so the Phosphorus global sum CLOSES to
        // ε_tol every committed transition (§C/L51).
        assert_invariant_closes(&before, &next, Invariant::Phosphorus, before.n_cells);
        // MOVEMENT WITNESS (non-vacuity teeth): accumulate the per-cell absolute Phosphorus movement, so
        // the closure check above cannot pass green if the trade went inert.
        phosphorus_movement += arm_abs_movement(&before, &next, Invariant::Phosphorus);
        ws = next;
    }

    // The Phosphorus arm genuinely MOVED a non-zero amount over the run (the cross-civ trade is live), so
    // the per-transition closure is non-vacuous — it would catch a leak in a REAL flux, not certify an
    // inert engine. A future regression that made the trade inert would drop this to ~0 and fail here.
    assert!(
        phosphorus_movement > 1e-9,
        "the cross-civ trade must genuinely MOVE Phosphorus over the run (closure non-vacuity) — total \
         per-cell absolute movement {phosphorus_movement} must exceed the threshold"
    );
}

// =====================================================================================================
// (c) Technology back-action closes its resource arms (Carbon / Redox / Volatile / Phosphorus, ε_tol).
// =====================================================================================================

#[test]
fn technology_back_action_closes_its_resource_arms() {
    let set = full_p3_set().expect("full P3 set registers");
    let mut ws = social_death_world(3, 2);

    // NON-VACUITY: every (cell, civ) has the three Technology foundations (confirmed subgraph + a strong
    // manipulator + resource arms above floor), so Technology realizes capability and drives its
    // conservative back-action on the named resource arms.
    assert!(
        ages_engines::TechnologyEngine::back_action_arm_balances(&ws)
            .iter()
            .any(|&b| b > 0.0)
            || ws.manipulator_capability[0] >= 0.6,
        "the world must support Technology back-action (foundations present)"
    );

    let mut total_resource_movement = 0.0_f64;
    for t in 0..RUN_STEPS {
        let before = ws.clone();
        let (next, _evs) = step_with(&ws, &schedule(), &set, run_ctx(QUIESCENT_HAND_SEED, t + 1))
            .unwrap_or_else(|e| panic!("transition {t} must close, got {e:?}"));
        // Each back-action leg is a paired `transfer_arm` (source -> sink, one amount binding), so EVERY
        // resource invariant Technology owns CLOSES to ε_tol per committed transition (§C/L49). These arms
        // are also written by Geology-surface / Climate — D-040 single-writer-PER-PROCESS, distinct paired
        // fluxes — and the host's per-invariant closure holds regardless (the closure below confirms it).
        for inv in [
            Invariant::Carbon,
            REDOX_INVARIANT,
            CLIMATE_VOLATILE_INVARIANT,
            Invariant::Phosphorus,
        ] {
            assert_invariant_closes(&before, &next, inv, before.n_cells);
            total_resource_movement += arm_abs_movement(&before, &next, inv);
        }
        ws = next;
    }
    // NON-VACUITY (the teeth — F-RR-1): the resource arms must ACTUALLY MOVE across the run, else the
    // closure checks above pass trivially (0 ≤ tol) and a future regression that made the back-action
    // (or the whole resource layer) inert would still go GREEN. A strictly-positive accumulated
    // `Σ_t Σ_inv Σ_cell |after − before|` proves the conserved resource arms are live under the full set.
    assert!(
        total_resource_movement > 1e-9,
        "the resource arms (Carbon/Redox/Volatile/Phosphorus) must move a non-zero amount across the \
         run — a fully-inert resource layer would pass closure vacuously (got {total_resource_movement})"
    );
}

// =====================================================================================================
// (d) The LEAKED-TRANSFER regression catcher (§J): Belief (id 9) + Knowledge (id 12) move NO conserved
// quantity, so dropping them must leave `conserved_arm_magnitudes().to_bits()` BIT-IDENTICAL. A leaked
// transfer in either would diverge the bits. This is the to_bits axis (DISTINCT from the ε_tol closure
// checks) that catches an off-book move.
// =====================================================================================================

/// The full conserved-arm magnitudes as a flat bit vector (the §J leak-catcher witness).
fn conserved_bits(ws: &WorldState) -> Vec<u64> {
    ws.conserved_arm_magnitudes()
        .iter()
        .flat_map(|(_, arms)| arms.iter().map(|v| v.to_bits()))
        .collect()
}

/// The P3 set MINUS Belief (id 9) and Knowledge (id 12) — the conservation-inert baseline. All ten
/// remaining engines registered in ascending id order; Belief / Knowledge are the only difference vs
/// `full_p3_set`, so any conserved-bit divergence is attributable to a leak in one of them.
fn p3_set_without_belief_and_knowledge() -> EngineSet {
    EngineSet::new()
        .register(StarEngine::new())
        .and_then(|s| s.register(InteriorEngine::new()))
        .and_then(|s| s.register(ClimateEngine::new()))
        .and_then(|s| s.register(GeologyDeepEngine::new()))
        .and_then(|s| s.register(GeologySurfaceEngine::new()))
        .and_then(|s| s.register(LifeEngine::new()))
        .and_then(|s| s.register(SensesMindsEngine::new()))
        .and_then(|s| s.register(ScienceEngine::new()))
        .and_then(|s| s.register(CivilizationsEngine::new()))
        .and_then(|s| s.register(TechnologyEngine::new()))
        .expect("the 10-engine inert baseline registers (ids 1..=8, 10, 11)")
}

#[test]
fn belief_and_knowledge_leak_no_conserved_quantity() {
    let full = full_p3_set().expect("full P3 set registers");
    let baseline = p3_set_without_belief_and_knowledge();

    let mut full_ws = social_death_world(3, 2);
    let mut base_ws = social_death_world(3, 2);

    // NON-VACUITY: the seeded world carries non-trivial conserved quantity, so the bit-equality below is
    // a real check, not 0 == 0.
    let genesis_bits = conserved_bits(&full_ws);
    assert!(
        genesis_bits.iter().any(|&b| b != 0),
        "the seeded world must carry non-trivial conserved quantity (else the equality is vacuous)"
    );

    for t in 0..RUN_STEPS {
        let ctx = run_ctx(QUIESCENT_HAND_SEED, t + 1);
        let (fnext, _fe) = step_with(&full_ws, &schedule(), &full, ctx)
            .unwrap_or_else(|e| panic!("full P3 step {t} closes, got {e:?}"));
        let (bnext, _be) = step_with(&base_ws, &schedule(), &baseline, ctx)
            .unwrap_or_else(|e| panic!("baseline step {t} closes, got {e:?}"));

        // THE CLAIM: the conserved-arm bits match EXACTLY at every committed transition — Belief (id 9)
        // + Knowledge (id 12), the ONLY difference between the two sets, moved NO conserved quantity (a
        // leaked transfer in either would diverge these bits). This is the §J to_bits leak-catcher,
        // DISTINCT from the ε_tol closure checks in (a)-(c).
        assert_eq!(
            conserved_bits(&fnext),
            conserved_bits(&bnext),
            "Belief + Knowledge must leak NO conserved quantity (conserved bits must match the inert \
             baseline at transition {t})"
        );

        full_ws = fnext;
        base_ws = bnext;
    }

    // TEETH: the conserved arms genuinely EVOLVE over the run (Star / Geology / Life / Tech move real
    // conserved quantity every step), so the per-transition bit-MATCH above is a substantive claim —
    // a leaked transfer in Belief / Knowledge WOULD perturb these evolving bits and be caught. A static
    // (never-moving) conserved state would make the equality vacuous; this proves it is not.
    assert_ne!(
        conserved_bits(&full_ws),
        genesis_bits,
        "the conserved arms must EVOLVE over the run (else the leak-catcher's bit-match is vacuous)"
    );
}
