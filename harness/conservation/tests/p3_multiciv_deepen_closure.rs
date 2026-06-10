//! M5-DEEPEN (P3-DEEPEN) MULTI-CIV CONSERVATION-CLOSURE ARM — task `P3D-HARNESS-MULTICIV` (Wave 3,
//! finding F-M5-8). The standing conservation arms (`p3_closure.rs`, `p3_integration_closure.rs`)
//! prove the ORIGINAL P3 social-layer closure (AC-P3-01 social deaths, cross-civ trade, Tech
//! back-action, the Belief+Knowledge leak-catcher). This DEDICATED deepen arm drives a hand-seeded
//! MULTI-CIV (`n_civ >= 2`) full-P3 world FAR ENOUGH that the DEEPENED mechanics (L57/L60/L61) actually
//! FIRE — a civ COLLAPSES (writing `collapse` scalars + a displacement move), the cross-civ KNOWLEDGE
//! trade copies confirmed nodes, the influence FLUX advances a frontier — and asserts conservation
//! closes THROUGH those events. SPEC AC-P3-01 + NF-2; DECISIONS D-040 / D-044 (influence is
//! NON-conserved, NO new arm, `conserved_arm_magnitudes()` byte-identical) / D-041; LEARNINGS §C / §J
//! (the two closure-witness traps — ε_tol re-sum vs `to_bits` bit-identity for inert engines) / §K /
//! L51 / L52 / L60 / L61.
//!
//! The four claims (all on the LIVE twelve-engine [`ages_engines::full_p3_set`]):
//!
//! - **(a) The full P3 set CLOSES every committed transition to ε_tol** on the multi-civ world,
//!   THROUGH the deepened events — Population + Phosphorus + Carbon + Redox + Volatile each close per
//!   committed transition (the kernel `epsilon_tolerance`, NOT `to_bits`; §C/§J), over a span that
//!   includes a civ collapse + displacement + cross-civ trade + influence advance.
//! - **(b) The DEEPENED non-conserved layers leak NOTHING — `conserved_arm_magnitudes()` BIT-IDENTICAL
//!   vs a fewer-engine baseline (D-044, the §J `to_bits` axis).** The deepened influence FIELD is
//!   NON-conserved (D-044: no new `Invariant`, no new arm — still the 9 P0/P1 arms); the cross-civ
//!   KNOWLEDGE trade COPIES nodes (non-conserved); Belief's deepened dogmatism / disposition move no
//!   conserved quantity. Dropping the conservation-inert deepening engines (Belief id 9 + Knowledge id
//!   12) must therefore leave the conserved arms BIT-IDENTICAL at every committed transition. This is
//!   the DISTINCT `to_bits` leak-catcher (a leaked transfer in either would diverge the bits).
//! - **(c) The social-mortality + collapse-DISPLACEMENT moves stay the no-private-ledger AC-P3-01
//!   route.** Population is moved ONLY via the paired `transfer_population` route (LIVE → DEATH social
//!   deaths; LIVE → LIVE collapse displacement is a redistribution, never a death) — the global
//!   Population sum closes to ε_tol through the collapse, with NO off-book ledger.
//!
//! # Honest scope (D-001 / D-008)
//!
//! Single-BUILD per-transition closure on a SMALL multi-civ grid (fast). The headline is the NARROW
//! deepen claim: wiring the DEEPENED social-layer engines LIVE on a multi-civ world that drives the
//! deepened mechanics (collapse / trade / influence) keeps every conserved invariant closed and leaks
//! nothing off-book.

#![allow(clippy::float_cmp)]
// The seeded-field builders use `c as f64` cell-index ramps; the indices are tiny (< 4), so the cast is
// lossless — the §D test-cast pattern.
#![allow(clippy::cast_precision_loss)]
// Domain jargon (AC-P3-*, NF-*, D-0*, full_p3_set, ε_tol, dogmatism, F-M5-*) reads better unbackticked.
#![allow(clippy::doc_markdown)]

use ages_engine::{step_with, EngineSet, RunCtx};
use ages_engines::{
    full_p3_set, CivilizationsEngine, ClimateEngine, GeologyDeepEngine, GeologySurfaceEngine,
    InteriorEngine, LifeEngine, ScienceEngine, SensesMindsEngine, StarEngine, TechnologyEngine,
};
use ages_schedule::{EpochClass, Schedule};
use ages_science::graph::{confirm_node, insert_node, InsertOutcome};
use ages_world::{
    CivBand, CivPhase, CivState, ClimateMode, CollapseScalar, ContentKey, DynamoState, Invariant,
    KnowledgeArena, PhenomenonId, QualBand, QualSign, RelationType, SenseId, Stock, WorldState,
    CARBON_ARM_ATM_CO2, CARBON_ARM_BIOMASS, CLIMATE_VOLATILE_INVARIANT, REDOX_ARM_ATM_O2,
    REDOX_ARM_REDUCED_GAS, REDOX_INVARIANT, STANDING_RELATIONS_NEUTRAL, VOLATILE_ARM_ATMOSPHERE,
    VOLATILE_ARM_ESCAPE,
};

use ages_harness_conservation::{population_total, LIVE_SLOT, QUIESCENT_HAND_SEED, SEED_SLOT};

/// The terminal DEATH lineage slot (`K - 1`) — the SOLE death sink endogenous + social deaths land in.
const DEATH_SLOT: usize = ages_world::K - 1;

/// The committed macro steps the run spans — long enough that the collapse civ travels Mature →
/// Collapsing → Succeeded (writing `collapse` scalars + a displacement move) AND the cross-civ trade /
/// influence flux fire repeatedly (closure is checked EVERY committed transition).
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
// The multi-civ DEEPEN world: a collapse civ (resource-exhausted home ⇒ a deterministic collapse that
// writes `collapse` scalars + displaces population), a surplus exporter (drives the cross-civ trade +
// the cross-civ knowledge copy), and confirmed knowledge + a strong manipulator + resource arms above
// the Technology rung floors on every (cell, civ) so Technology realizes capability and back-acts.
// =====================================================================================================

/// Seed `n_confirmed` CONFIRMED knowledge nodes into the `(cell, civ)` arena (distinct content keys),
/// via the public `ages_science::graph` ops (the confirmed-subgraph foundation Technology reads AND the
/// corpus the cross-civ knowledge trade copies — L49/L60/L61). Panics on an unexpectedly-full arena (a
/// test-fixture invariant, not production).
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
/// `transfer_arm` (offsetting two arms — closure is on the SUM, §C/L49).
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

/// Build the multi-civ DEEPEN world (`n_cells >= 3` cells, `n_civ >= 2` civs).
///
/// The collapse civ (civ 1, home cell 1) sits on a Phosphorus-EXHAUSTED home cell (cell 0 drains it as
/// its surplus sink; cell 2 balances so the conserved sum is invariant — §C) ⇒ a deterministic
/// resource-exhaustion collapse (L51/L55) that persists then succeeds. So the DEEPENED collapse scalars
/// AND the collapse displacement move FIRE, while civ 0 (surplus exporter on cell 0) drives the
/// cross-civ trade + the cross-civ knowledge copy. Every (cell, civ) carries confirmed knowledge + a
/// strong manipulator + resource arms above floor so Technology realizes capability + back-acts.
fn deepen_world(n_cells: usize, n_civ: usize) -> WorldState {
    assert!(
        n_civ >= 2,
        "the deepen arm needs a multi-civ world (n_civ >= 2)"
    );
    assert!(
        n_cells >= 3,
        "the collapse + trade scenario needs n_cells >= 3"
    );
    let mut ws = WorldState::with_dims(n_cells, n_civ);
    ws.climate_mode = ClimateMode::Temperate;
    ws.dynamo_state = DynamoState::On;

    for c in 0..n_cells {
        ws.surface_temp[c] = 1.5;
        ws.radiation_dose[c] = 0.1;
        ws.seed_lineage_population(c, LIVE_SLOT, 100.0);
        ws.seed_lineage_population(c, SEED_SLOT, 1000.0);
        ws.insolation[c] = 1.0 + 0.5 * c as f64;
        ws.pressure[c] = 1.0 + 0.4 * c as f64;
        ws.heat_flux[c] = 0.6 + 0.3 * c as f64;
        ws.gpp[c] = 0.5 + 0.1 * c as f64;
        ws.manipulator_capability[c] = 0.9;
    }

    // Confirmed knowledge on every (cell, civ) — the Technology subgraph foundation + the corpus the
    // cross-civ knowledge trade copies.
    for c in 0..n_cells {
        for v in 0..n_civ {
            seed_confirmed_nodes(&mut ws, c, v, 4);
        }
    }

    // Named resource arms above the Technology rung floors (the back-action foundation, L49).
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
    // Phosphorus per-cell: cell 0 = surplus EXPORTER (drains cell 1 as its sink ⇒ cell 1 EXHAUSTED, the
    // collapse driver for civ 1's home; closes on the SUM, §C).
    seed_resource_arm_legs(&mut ws, Invariant::Phosphorus, 0, 1, 60.0);

    // The HETEROGENEOUS civ menu (stable civ index). Every civ Mature/Advanced (so the collapse civ
    // travels Collapsing → Succeeded; institutions clear the succession band). civ 1 = the collapse civ.
    let mature_developed = CivState {
        institutions: CivBand::Advanced,
        cohesion: CivBand::Advanced,
        complexity: CivBand::Advanced,
        influence_level: 192,
        phase: CivPhase::Mature,
        ..CivState::EMPTY
    };
    for v in 0..n_civ {
        if let Some(slot) = ws.civ_state.get_mut(v) {
            *slot = mature_developed;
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

/// Assert one invariant's global sum CLOSES across a `before -> after` transition to ε_tol — the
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

/// The total per-cell absolute movement of one invariant's arms across a transition (the non-vacuity
/// MOVEMENT witness — a strictly-positive run total proves the arm genuinely MOVED, so a closure check
/// is not silently passing on an inert engine).
fn arm_abs_movement(before: &WorldState, after: &WorldState, inv: Invariant) -> f64 {
    let b = arm_values(before, inv);
    let a = arm_values(after, inv);
    b.iter()
        .zip(a.iter())
        .map(|(x, y)| (y - x).abs())
        .sum::<f64>()
}

/// The full conserved-arm magnitudes as a flat bit vector (the §J `to_bits` leak-catcher witness).
fn conserved_bits(ws: &WorldState) -> Vec<u64> {
    ws.conserved_arm_magnitudes()
        .iter()
        .flat_map(|(_, arms)| arms.iter().map(|v| v.to_bits()))
        .collect()
}

/// The cumulative deaths held in the terminal DEATH sink (slot `K - 1`) summed over all cells.
fn death_sink_total(ws: &WorldState) -> f64 {
    ws.lineage_population()
        .iter()
        .map(|arena| arena.get(DEATH_SLOT).map_or(0.0, Stock::value))
        .sum()
}

// =====================================================================================================
// (a) The full P3 set CLOSES every committed transition to ε_tol THROUGH the deepened events.
// =====================================================================================================

#[test]
fn full_p3_set_closes_every_transition_through_the_deepened_events() {
    let set = full_p3_set().expect("full P3 set registers (ids 1..=12)");
    let prev = deepen_world(3, 3);

    // NON-VACUITY: the world carries strictly-positive conserved Population (a real biosphere), so closure
    // is not 0 == 0.
    let pop0 = population_total(&prev);
    assert!(pop0 > 0.0, "the seeded biosphere must carry conserved Population (else closure is vacuous) — got {pop0}");

    let mut ws = prev.clone();
    let mut phosphorus_movement = 0.0_f64;
    let mut resource_movement = 0.0_f64;
    let mut collapse_fired = false;
    let mut influence_advanced = false;
    let mut standing_moved = false;

    for t in 0..RUN_STEPS {
        let before = ws.clone();
        // Each `step_with` Ok IS the host's per-invariant `assert_closure` passing for that committed
        // transition (NF-2) — a residual past ε_tol is a returned StepError (NEVER clamped).
        let (next, _evs) = step_with(&ws, &schedule(), &set, run_ctx(QUIESCENT_HAND_SEED, t + 1))
            .unwrap_or_else(|e| {
                panic!("full P3 transition {t} must CLOSE conservation (NF-2), got {e:?}")
            });

        // INDEPENDENT per-transition closure on every conserved invariant the deepened events touch,
        // to ε_tol via the kernel `epsilon_tolerance` (NOT to_bits — a naive re-sum drifts ~1 ULP, §J).
        for inv in [
            Invariant::Population,
            Invariant::Phosphorus,
            Invariant::Carbon,
            REDOX_INVARIANT,
            CLIMATE_VOLATILE_INVARIANT,
        ] {
            assert_invariant_closes(&before, &next, inv, before.n_cells);
        }
        phosphorus_movement += arm_abs_movement(&before, &next, Invariant::Phosphorus);
        for inv in [
            Invariant::Carbon,
            REDOX_INVARIANT,
            CLIMATE_VOLATILE_INVARIANT,
        ] {
            resource_movement += arm_abs_movement(&before, &next, inv);
        }

        // Track that the DEEPENED mechanics actually FIRED across the run (so the closure above is
        // proven THROUGH the deepened events — the F-M5-8 headline).
        if next.collapse.iter().any(|c| *c != CollapseScalar::EMPTY) {
            collapse_fired = true;
        }
        if before.influence != next.influence {
            influence_advanced = true;
        }
        if next
            .standing_relations
            .iter()
            .any(|&s| s != STANDING_RELATIONS_NEUTRAL)
        {
            standing_moved = true;
        }
        ws = next;
    }

    // NON-VACUITY (the teeth): the conserved arms genuinely MOVED over the run, so the per-transition
    // closure is not passing trivially (0 ≤ tol) on an inert resource layer.
    assert!(
        phosphorus_movement > 1e-9,
        "the cross-civ trade must MOVE Phosphorus over the run (got {phosphorus_movement})"
    );
    assert!(
        resource_movement > 1e-9,
        "the Tech back-action must MOVE the resource arms over the run (got {resource_movement})"
    );

    // NON-VACUITY (the deepen headline): closure was proven THROUGH a genuine civ collapse + influence
    // advance — the deepened mechanics fired, so the closure assertions are not on a quiescent world.
    assert!(collapse_fired, "the collapse civ must write a non-EMPTY collapse scalar over the run (the deepened collapse mechanic FIRED — closure proven through it)");
    assert!(influence_advanced || standing_moved, "the deepened influence flux / standing-relations accumulator must advance over the run (the deepened social layer is live)");
}

// =====================================================================================================
// (b) The DEEPENED non-conserved layers leak NOTHING — `conserved_arm_magnitudes()` BIT-IDENTICAL vs a
// fewer-engine baseline (D-044, the §J `to_bits` axis, DISTINCT from the ε_tol closure in (a)).
//
// The deepened influence FIELD is NON-conserved (D-044: NO new Invariant, NO new arm — still the 9
// P0/P1 arms); Belief's deepened dogmatism / disposition + Knowledge's inheritance / myth re-entry move
// NO conserved quantity; the cross-civ KNOWLEDGE trade COPIES nodes (non-conserved). So dropping the
// conservation-INERT deepening engines (Belief id 9 + Knowledge id 12 — the ONLY conserved-inert ones;
// Civ id 10 owns trade/displacement, Tech id 11 owns back-action) must leave the conserved arms
// BIT-IDENTICAL at every committed transition. A leaked transfer in either would diverge the bits.
// =====================================================================================================

/// The P3 set MINUS Belief (id 9) + Knowledge (id 12) — the conservation-inert baseline. All ten
/// remaining engines in ascending id order; Belief / Knowledge are the only difference vs `full_p3_set`,
/// so any conserved-bit divergence is attributable to a leak in one of them (incl. their DEEPEN writes).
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
fn the_deepened_belief_and_knowledge_leak_no_conserved_quantity() {
    let full = full_p3_set().expect("full P3 set registers");
    let baseline = p3_set_without_belief_and_knowledge();

    let mut full_ws = deepen_world(3, 3);
    let mut base_ws = deepen_world(3, 3);

    // NON-VACUITY: the seeded world carries non-trivial conserved quantity (so the bit-equality is real).
    let genesis_bits = conserved_bits(&full_ws);
    assert!(
        genesis_bits.iter().any(|&b| b != 0),
        "the seeded world must carry non-trivial conserved quantity (else the equality is vacuous)"
    );

    let mut full_influence_advanced = false;
    let mut full_dogmatism_advanced = false;

    for t in 0..RUN_STEPS {
        let ctx = run_ctx(QUIESCENT_HAND_SEED, t + 1);
        let before_full = full_ws.clone();
        let (fnext, _fe) = step_with(&full_ws, &schedule(), &full, ctx)
            .unwrap_or_else(|e| panic!("full P3 step {t} closes, got {e:?}"));
        let (bnext, _be) = step_with(&base_ws, &schedule(), &baseline, ctx)
            .unwrap_or_else(|e| panic!("baseline step {t} closes, got {e:?}"));

        // THE CLAIM (the §J to_bits leak-catcher, D-044): the conserved-arm bits match EXACTLY at every
        // committed transition — Belief (id 9) + Knowledge (id 12), the ONLY difference, moved NO
        // conserved quantity (incl. their DEEPENED writes: dogmatism / disposition / inheritance / myth
        // re-entry). DISTINCT from the ε_tol closure in (a).
        assert_eq!(
            conserved_bits(&fnext),
            conserved_bits(&bnext),
            "the deepened Belief + Knowledge must leak NO conserved quantity (conserved bits must match \
             the inert baseline at transition {t})"
        );

        // Track that the deepened NON-conserved Belief writes genuinely fired in the FULL run (so the
        // bit-match above is a substantive claim — Belief is doing deepened work, just not conserved work).
        if before_full.influence != fnext.influence {
            full_influence_advanced = true;
        }
        if before_full.dogmatism_accumulator != fnext.dogmatism_accumulator {
            full_dogmatism_advanced = true;
        }

        full_ws = fnext;
        base_ws = bnext;
    }

    // TEETH: the conserved arms genuinely EVOLVE over the run (Star / Geology / Life / Civ / Tech move
    // real conserved quantity), so the per-transition bit-MATCH is substantive — a leaked transfer in the
    // deepened Belief / Knowledge WOULD perturb these evolving bits and be caught.
    assert_ne!(
        conserved_bits(&full_ws),
        genesis_bits,
        "the conserved arms must EVOLVE over the run (else the leak-catcher's bit-match is vacuous)"
    );
    // And the deepened NON-conserved layers genuinely DID work in the full run (so "leak nothing" is a
    // claim about an ACTIVE engine, not a dormant one): the influence field advanced and/or the dogmatism
    // accumulator moved — deepened activity that left the conserved arms bit-identical.
    assert!(
        full_influence_advanced || full_dogmatism_advanced,
        "the deepened social layer must be ACTIVE in the full run (influence advanced / dogmatism moved) \
         — so the conserved-bit-identity is a claim about a working engine that leaks nothing"
    );
}

// =====================================================================================================
// (c) The social-mortality + collapse-DISPLACEMENT moves stay the no-private-ledger AC-P3-01 route:
// Population is moved ONLY via the paired `transfer_population` (LIVE → DEATH social deaths; LIVE → LIVE
// collapse displacement is a redistribution, never a death). The global Population sum closes to ε_tol
// THROUGH the collapse, with NO off-book ledger.
// =====================================================================================================

#[test]
fn population_closes_through_collapse_displacement_with_no_off_book_ledger() {
    let set = full_p3_set().expect("full P3 set registers");
    let prev = deepen_world(3, 3);

    // NON-VACUITY: there IS a collapse civ (the deepened collapse + displacement driver).
    assert!(
        prev.civ_state
            .iter()
            .any(|c| matches!(c.phase, CivPhase::Mature)),
        "the scenario must contain a Mature civ that can collapse + displace"
    );

    let mut ws = prev.clone();
    let mut max_pop_drift = 0.0_f64;
    let mut collapse_fired = false;
    let mut live_redistributed = false;

    for t in 0..RUN_STEPS {
        let before = ws.clone();
        let before_live: Vec<f64> = before
            .lineage_population()
            .iter()
            .map(|arena| arena.get(LIVE_SLOT).map_or(0.0, Stock::value))
            .collect();

        let (next, _evs) = step_with(&ws, &schedule(), &set, run_ctx(QUIESCENT_HAND_SEED, t + 1))
            .unwrap_or_else(|e| panic!("collapse-run transition {t} must close, got {e:?}"));

        // Population closes to ε_tol every committed transition — through the collapse, the displacement
        // (LIVE → LIVE redistribution), and the social-mortality (LIVE → DEATH) moves. The kernel
        // `epsilon_tolerance`, NOT to_bits (the paired moves can drift ~1 ULP in the re-sum, §J).
        assert_invariant_closes(&before, &next, Invariant::Population, before.n_cells);
        max_pop_drift =
            max_pop_drift.max((population_total(&before) - population_total(&next)).abs());

        if next.collapse.iter().any(|c| *c != CollapseScalar::EMPTY) {
            collapse_fired = true;
        }
        // Detect the LIVE → LIVE displacement: the collapse civ's home-cell LIVE cohort fell while another
        // cell's LIVE cohort rose (a redistribution within the conserved Population pool). We confirm a
        // cell's LIVE cohort grew relative to itself (displacement INTO a refuge cell) — a redistribution
        // signature, never a death. (Endogenous Life dynamics also move LIVE, so this is a soft witness;
        // the hard guarantee is the ε_tol closure + the no-off-book route — Population only moves via
        // `transfer_population`.)
        let after_live: Vec<f64> = next
            .lineage_population()
            .iter()
            .map(|arena| arena.get(LIVE_SLOT).map_or(0.0, Stock::value))
            .collect();
        if after_live
            .iter()
            .zip(before_live.iter())
            .any(|(a, b)| *a > *b)
        {
            live_redistributed = true;
        }
        ws = next;
    }

    // The conserved Population total is preserved every transition to a generous re-sum tolerance (the
    // bit-exact per-transition closure is the kernel's `assert_closure`, proven by every Ok above).
    assert!(
        max_pop_drift <= 1e-6,
        "the conserved Population total is preserved every transition through the collapse (max naive \
         re-sum drift {max_pop_drift})"
    );

    // NON-VACUITY: the collapse genuinely fired (so the closure is proven THROUGH the deepened collapse +
    // displacement), and Population was redistributed within the pool (the displacement / endogenous
    // dynamics are live) — yet the conserved total never moved off-book.
    assert!(collapse_fired, "the collapse civ must collapse over the run (the displacement move is driven by the collapse)");
    assert!(live_redistributed, "the LIVE cohort must be redistributed within the conserved pool over the run (a live displacement / demographic signature)");

    // And deaths accumulate in the ONE terminal DEATH sink (no second ledger — endogenous + social deaths
    // share the single sink, AC-P3-01).
    assert!(
        death_sink_total(&ws) > death_sink_total(&prev),
        "deaths (endogenous + social) accumulate in the ONE terminal DEATH sink — no off-book ledger"
    );
}

// =====================================================================================================
// Check 0 — the full + baseline sets assemble with NO id collision (D-039 / NF-1).
// =====================================================================================================

#[test]
fn the_full_and_baseline_sets_assemble_without_collision() {
    let _full = full_p3_set().expect("the full P3 set registers (ids 1..=12)");
    let _baseline = p3_set_without_belief_and_knowledge();
}
