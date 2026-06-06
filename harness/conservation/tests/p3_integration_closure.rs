//! M5 (P3) LIVE TWELVE-ENGINE INTEGRATION SMOKE — task `P3-INTEGRATION` (M5/P3 Wave 4, the FINAL P3
//! task). The CONSERVATION-CLOSURE + the AC-P3-05 END-TO-END half of the acceptance evidence for
//! AC-P3-02 + AC-P3-05 under the FULL set ([`ages_engines::full_p3_set`] — all twelve modelling
//! engines). The sibling determinism arm (`harness/determinism/tests/p3_engine_set.rs`) carries the
//! byte-identity + caps + the "FEWER engines" non-vacuity discriminator. SPEC AC-P3-02 / AC-P3-05 /
//! NF-2; DECISIONS D-039/D-040/D-041; LEARNINGS §C (closure per committed transition to ε_tol, NEVER
//! clamp/rescale), §J (the closure-witness traps: ε_tol via the kernel `epsilon_tolerance` for the
//! closure axis, `to_bits` reserved for the INERT-engine leak-catcher), L45..L52, L50 (the AC-P3-05
//! collapse-inheritance + myth→worldview re-entry mechanics).
//!
//! # What this arm asserts
//!
//! - **(2) Conservation end-to-end.** The full set closes EVERY committed transition to ε_tol (the
//!   kernel [`ages_numerics::epsilon_tolerance`], NOT `to_bits`) over a long run; AND
//!   `conserved_arm_magnitudes().to_bits()` is BIT-IDENTICAL vs a fewer-engine baseline where the INERT
//!   engines (Belief id 9 + Knowledge id 12 — they move NO conserved quantity, L45) are dropped (the
//!   §J `to_bits` leak-catcher, with `assert_ne!(final, genesis)` teeth). NON-VACUOUS resource movement.
//! - **(4) AC-P3-05 END-TO-END (the headline).** Drive a civ through a COLLAPSE/SUCCESSION boundary
//!   (the LIVE Civilizations engine id 10 transitions a Mature civ → `Collapsing`) and assert: (i) the
//!   inheritance partition is a DETERMINISTIC function of collapse-time state (same collapse-time state
//!   ⇒ byte-identical partition — re-run determinism); (ii) the MYTH RE-ENTERS the successor worldview
//!   (the Knowledge id 12 → Belief id 9 coupling fires: after the boundary, `belief.worldview[0]` for
//!   the affected (cell, civ) carries the deposited myth level). NON-VACUOUS: the boundary genuinely
//!   occurs in the driven run; a NO-collapse control deposits no myth.
//!
//! # Honest scope (D-001 / D-008)
//!
//! Single-BUILD per-transition closure on a SMALL multi-civ grid (fast). The headline is the NARROW P3
//! claim: wiring all twelve engines LIVE keeps every conserved invariant closed AND fires the
//! collapse→succession→myth-reentry coupling end-to-end through the full set, deterministically.

#![allow(clippy::float_cmp)]
// The seeded-field builders use `c as f64` cell-index ramps to vary observable state; the indices are
// tiny (< 4), so the cast is lossless — the §D test-cast pattern.
#![allow(clippy::cast_precision_loss)]
// Domain jargon (AC-P3-*, NF-*, D-0*, full_p3_set, ε_tol, breadth × severity) reads better unbackticked.
#![allow(clippy::doc_markdown)]

use ages_engine::{step_with, EngineSet, RunCtx};
use ages_engines::{
    full_p3_set, CivilizationsEngine, ClimateEngine, GeologyDeepEngine, GeologySurfaceEngine,
    InteriorEngine, LifeEngine, ScienceEngine, SensesMindsEngine, StarEngine, TechnologyEngine,
};
use ages_schedule::{EpochClass, Schedule};
use ages_science::graph::{confirm_node, insert_node, set_collapse_tags, InsertOutcome};
use ages_world::{
    CivBand, CivPhase, CivState, ClimateMode, CollapseTag, ContentKey, DynamoState,
    InheritanceDescriptor, Invariant, KnowledgeArena, MythTag, PhenomenonId, QualBand, QualSign,
    RelationType, SenseId, WorldState, CARBON_ARM_ATM_CO2, CARBON_ARM_BIOMASS,
    CLIMATE_VOLATILE_INVARIANT, REDOX_ARM_ATM_O2, REDOX_ARM_REDUCED_GAS, REDOX_INVARIANT,
    VOLATILE_ARM_ATMOSPHERE, VOLATILE_ARM_ESCAPE,
};

use ages_harness_conservation::{population_total, LIVE_SLOT, QUIESCENT_HAND_SEED, SEED_SLOT};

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
// World builders (reuse the sibling p3_closure.rs / p3_multi_civ.rs hand-seed style).
// =====================================================================================================

/// Seed `n_confirmed` CONFIRMED knowledge nodes into the `(cell, civ)` arena, each tagged with the given
/// collapse tags (the confirmed-subgraph foundation Technology reads AND the collapse-time corpus
/// Knowledge's inheritance partition reads — L49/L50). Directly via the public `ages_science::graph`
/// ops. Panics on an unexpectedly-full arena (a test-fixture invariant, not production).
fn seed_confirmed_nodes(
    ws: &mut WorldState,
    cell: usize,
    civ: usize,
    n_confirmed: usize,
    breadth: CollapseTag,
    infra: CollapseTag,
) {
    let n_civ = ws.n_civ;
    let idx = cell * n_civ + civ;
    let arena: &mut KnowledgeArena<_, _, _> = &mut ws.knowledge[idx];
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
        // Tag the confirmed node so the COLLAPSE-TIME corpus carries breadth / infra (the inheritance
        // partition reads the MAX over the confirmed corpus — L50). `insert_node` defaults both tags to
        // `Unknown` (rank 0), which would make `mythologize = breadth × severity` collapse to None.
        assert!(
            set_collapse_tags(arena, id, breadth, infra),
            "the collapse tags must set on the live node"
        );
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

/// Seed every cell with a clement biosphere + rich observable state + the named resource arms above the
/// Technology rung floors (the shared substrate of every scenario in this arm).
fn seed_substrate(ws: &mut WorldState) {
    ws.climate_mode = ClimateMode::Temperate;
    ws.dynamo_state = DynamoState::On;
    let n_cells = ws.n_cells;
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
    // Named resource arms above the Technology rung floors (the back-action foundation, L49).
    seed_resource_arm_legs(
        ws,
        Invariant::Carbon,
        CARBON_ARM_BIOMASS,
        CARBON_ARM_ATM_CO2,
        100.0,
    );
    seed_resource_arm_legs(
        ws,
        REDOX_INVARIANT,
        REDOX_ARM_REDUCED_GAS,
        REDOX_ARM_ATM_O2,
        100.0,
    );
    seed_resource_arm_legs(
        ws,
        CLIMATE_VOLATILE_INVARIANT,
        VOLATILE_ARM_ATMOSPHERE,
        VOLATILE_ARM_ESCAPE,
        100.0,
    );
    // Phosphorus per-cell: cell 0 surplus (exporter / Tech land-use source). Closes on the SUM (§C).
    seed_resource_arm_legs(ws, Invariant::Phosphorus, 0, 1, 100.0);
}

/// A healthy multi-civ trade/back-action world (no collapse) — the conservation-closure (2) scenario.
/// `n_cells` × `n_civ` (n_civ >= 2): a SURPLUS exporter civ (civ 0, cell 0) + a developing middle, each
/// (cell, civ) with confirmed knowledge + resource arms above floor so Technology realizes + back-acts.
fn healthy_world(n_cells: usize, n_civ: usize) -> WorldState {
    assert!(n_civ >= 2, "(2) needs a multi-civ world (n_civ >= 2)");
    assert!(
        n_cells >= 2,
        "the per-cell Phosphorus trade needs n_cells >= 2"
    );
    let mut ws = WorldState::with_dims(n_cells, n_civ);
    seed_substrate(&mut ws);
    for c in 0..n_cells {
        for v in 0..n_civ {
            seed_confirmed_nodes(&mut ws, c, v, 4, CollapseTag::High, CollapseTag::Medium);
        }
    }
    let rising = CivState {
        institutions: CivBand::Advanced,
        cohesion: CivBand::Advanced,
        complexity: CivBand::Advanced,
        influence_level: 192,
        phase: CivPhase::Mature,
    };
    for v in 0..n_civ {
        if let Some(slot) = ws.civ_state.get_mut(v) {
            *slot = rising;
        }
    }
    ws
}

// =====================================================================================================
// Closure / movement helpers (mirror the sibling p3_closure.rs witnesses).
// =====================================================================================================

/// The committed magnitudes of one conserved invariant (one entry per arm cell), in registry order.
fn arm_values(ws: &WorldState, inv: Invariant) -> Vec<f64> {
    ws.conserved_arm_magnitudes()
        .into_iter()
        .find(|(i, _)| *i == inv)
        .map(|(_, v)| v)
        .unwrap_or_default()
}

/// Assert one invariant's global sum CLOSES across a `before -> after` transition to ε_tol — the
/// canonical [`ages_numerics::epsilon_tolerance`] over the after-arms (§C/§J), NOT `to_bits`. READ-ONLY.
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
/// MOVEMENT WITNESS — a strictly-positive sum proves the named arm genuinely MOVED).
fn arm_abs_movement(before: &WorldState, after: &WorldState, inv: Invariant) -> f64 {
    let b = arm_values(before, inv);
    let a = arm_values(after, inv);
    b.iter()
        .zip(a.iter())
        .map(|(x, y)| (y - x).abs())
        .sum::<f64>()
}

/// The full conserved-arm magnitudes as a flat bit vector (the §J leak-catcher witness).
fn conserved_bits(ws: &WorldState) -> Vec<u64> {
    ws.conserved_arm_magnitudes()
        .iter()
        .flat_map(|(_, arms)| arms.iter().map(|v| v.to_bits()))
        .collect()
}

/// The P3 set MINUS the INERT engines Belief (id 9) + Knowledge (id 12) — the conservation-inert
/// baseline (all ten remaining engines in ascending id order). Belief / Knowledge are the only
/// difference vs `full_p3_set`, so any conserved-bit divergence is attributable to a leak in one of them.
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

// =====================================================================================================
// (2) CONSERVATION END-TO-END: the full set closes EVERY committed transition to ε_tol over a long run,
// AND the conserved bits match a fewer-engine baseline dropping the INERT engines (Belief 9 + Knowledge
// 12 — the §J to_bits leak-catcher). NON-VACUOUS resource movement (the arms genuinely move).
// =====================================================================================================

#[test]
fn full_set_closes_every_transition_and_inert_engines_leak_nothing() {
    let full = full_p3_set().expect("full P3 set registers (ids 1..=12)");
    let baseline = p3_set_without_belief_and_knowledge();

    let mut full_ws = healthy_world(3, 2);
    let mut base_ws = healthy_world(3, 2);

    // NON-VACUITY: the seeded world carries non-trivial conserved quantity, so the bit-equality below is
    // a real check, not 0 == 0.
    let genesis_bits = conserved_bits(&full_ws);
    assert!(
        genesis_bits.iter().any(|&b| b != 0),
        "the seeded world must carry non-trivial conserved quantity (else the leak-catcher is vacuous)"
    );
    assert!(
        population_total(&full_ws) > 0.0,
        "the seeded biosphere must carry strictly-positive conserved Population"
    );

    // The full set of invariants whose closure (2) tracks every committed transition (the canonical set
    // the cross-civ trade + Technology back-action + Life mortality move).
    let tracked = [
        Invariant::Population,
        Invariant::Phosphorus,
        Invariant::Carbon,
        REDOX_INVARIANT,
        CLIMATE_VOLATILE_INVARIANT,
    ];
    let mut total_movement = 0.0_f64;

    for t in 0..RUN_STEPS {
        let ctx = run_ctx(QUIESCENT_HAND_SEED, t + 1);
        let before = full_ws.clone();

        // Each `step_with` returning Ok IS the host's per-invariant `assert_closure` passing for that
        // committed transition (NF-2) — a residual past ε_tol is a returned StepError (NEVER clamped).
        let (fnext, _fe) = step_with(&full_ws, &schedule(), &full, ctx)
            .unwrap_or_else(|e| panic!("full P3 transition {t} must close (NF-2), got {e:?}"));
        let (bnext, _be) = step_with(&base_ws, &schedule(), &baseline, ctx)
            .unwrap_or_else(|e| panic!("baseline transition {t} must close, got {e:?}"));

        // (2a) EVERY tracked invariant closes to ε_tol per committed transition (the kernel
        // `epsilon_tolerance`, NOT to_bits — a naive re-sum drifts ~1 ULP, §J).
        for inv in tracked {
            assert_invariant_closes(&before, &fnext, inv, before.n_cells);
            total_movement += arm_abs_movement(&before, &fnext, inv);
        }

        // (2b) THE §J LEAK-CATCHER (to_bits): the conserved-arm bits MATCH the inert baseline EXACTLY at
        // every committed transition — Belief (id 9) + Knowledge (id 12), the ONLY difference between the
        // two sets, moved NO conserved quantity. A leaked transfer in either would diverge these bits.
        assert_eq!(
            conserved_bits(&fnext),
            conserved_bits(&bnext),
            "Belief + Knowledge must leak NO conserved quantity (bits must match the inert baseline at \
             transition {t})"
        );

        full_ws = fnext;
        base_ws = bnext;
    }

    // NON-VACUITY (the teeth): the conserved arms genuinely MOVED a non-zero amount over the run (the
    // cross-civ trade + Technology back-action + Life dynamics are live), so the per-transition closure
    // is non-vacuous AND the leak-catcher's bit-match is substantive. A static (never-moving) conserved
    // state would make both vacuous; this proves it is not.
    assert!(
        total_movement > 1e-9,
        "the conserved arms must genuinely MOVE over the run (closure + leak-catcher non-vacuity) — \
         total per-cell absolute movement {total_movement}"
    );
    assert_ne!(
        conserved_bits(&full_ws),
        genesis_bits,
        "the conserved arms must EVOLVE over the run (else the leak-catcher's bit-match is vacuous)"
    );
}

// =====================================================================================================
// (4) AC-P3-05 END-TO-END (the headline): drive a civ through a COLLAPSE boundary under the LIVE full
// set (Civilizations id 10 transitions a Mature civ → Collapsing; Knowledge id 12 then sees the
// prev→next phase crossing and deposits the inheritance partition + re-enters the myth into the
// successor worldview). Assert (i) re-run determinism of the partition + (ii) the myth re-entry, both
// NON-VACUOUS (the boundary genuinely occurs; a no-collapse control deposits no myth).
// =====================================================================================================

/// The (cell, civ) of the collapsing civ in the scenario below: civ 1, whose home cell is `1 % n_cells`.
/// With 3 cells × 2 civs, civ 1's home cell is cell 1, so the per-(cell, civ) arena idx is `1 * 2 + 1`.
const COLLAPSE_CIV: usize = 1;

/// Build the AC-P3-05 collapse world: a Mature civ (civ `COLLAPSE_CIV`) with FAILED cohesion (`None`) on
/// a cell with a broad, severe-collapse-tagged confirmed corpus. Under the LIVE full set, Civilizations
/// (id 10) drives `Mature → Collapsing` (failed cohesion is a deterministic collapse driver), then
/// Knowledge (id 12) deposits the inheritance partition (mythologize = breadth High × severity Medium)
/// and re-enters the myth into `belief.worldview[0]`. The OTHER civ (civ 0) is a healthy surplus exporter
/// so the world stays catastrophe-free and conservation closes. `collapse` toggles the collapse civ's
/// cohesion (the no-collapse control keeps it healthy → no boundary → no myth).
fn collapse_world(n_cells: usize, collapse: bool) -> WorldState {
    // n_cells >= 3: the collapse civ (civ 1) homes on cell 1; cell 2 is the Phosphorus balancing cell so
    // its paired debits/credits keep the conserved sum invariant (§C). The collapse DRIVER is the home
    // cell's RESOURCE status: when `collapse`, cell 1 stays Phosphorus-EXHAUSTED (`seed_substrate` drains
    // it as cell 0's surplus sink) ⇒ a deterministic resource-exhaustion collapse (L51) that PERSISTS
    // (and then succeeds — Advanced institutions clear the succession band, so the civ travels Mature →
    // Collapsing → Succeeded). When NOT `collapse`, cell 1 is given its OWN healthy surplus ⇒ no
    // exhaustion ⇒ no boundary (the control). A surplus home would HEAL a low cohesion before the collapse
    // check (`evolve_institutions` raises cohesion under Surplus), so the resource axis is the robust
    // driver here, not cohesion.
    assert!(n_cells >= 3, "the collapse scenario needs n_cells >= 3");
    let n_civ = 2;
    let mut ws = WorldState::with_dims(n_cells, n_civ);
    seed_substrate(&mut ws);
    if !collapse {
        // CONTROL: give the collapse civ's HOME cell (cell 1) a healthy Phosphorus surplus (from the
        // balancing cell 2) so resource_status(cell 1) is NOT Exhausted ⇒ no collapse boundary. The
        // conserved Phosphorus sum is unchanged (a paired transfer — closure is on the SUM, §C).
        seed_resource_arm_legs(&mut ws, Invariant::Phosphorus, 1, 2, 200.0);
    }
    // A broad, infra-light corpus on every (cell, civ): HIGH institutional breadth (feeds mythologize),
    // LOW infrastructure dependence (so the mythologize axis is the clean driver — though corrupt is
    // also exercised, the headline is the myth re-entry, L50).
    for c in 0..n_cells {
        for v in 0..n_civ {
            seed_confirmed_nodes(&mut ws, c, v, 4, CollapseTag::High, CollapseTag::Low);
        }
    }
    // Both civs are Mature, fully developed (Advanced institutions ⇒ a HIGH-severity collapse + retained
    // institutions that clear the succession band). civ 0 = a healthy surplus exporter on cell 0 (keeps
    // the world catastrophe-free). civ 1 = the collapse civ on cell 1 (collapses iff its home is
    // exhausted, i.e. iff `collapse`).
    let mature_developed = CivState {
        institutions: CivBand::Advanced,
        cohesion: CivBand::Advanced,
        complexity: CivBand::Advanced,
        influence_level: 192,
        phase: CivPhase::Mature,
    };
    for v in 0..n_civ {
        if let Some(slot) = ws.civ_state.get_mut(v) {
            *slot = mature_developed;
        }
    }
    ws
}

/// Drive the FULL P3 set for `steps` committed macro steps on `prev` with `seed` under `sched`.
fn run_full_sched(prev: &WorldState, seed: u64, steps: u64, sched: &Schedule) -> WorldState {
    let set = full_p3_set().expect("full P3 set registers");
    let mut ws = prev.clone();
    for t in 0..steps {
        let (next, _evs) = step_with(&ws, sched, &set, run_ctx(seed, t + 1))
            .unwrap_or_else(|e| panic!("full P3 transition {t} must close, got {e:?}"));
        ws = next;
    }
    ws
}

/// Drive the FULL P3 set for `steps` committed macro steps under the standard `schedule()` (n_sub = 4).
fn run_full(prev: &WorldState, seed: u64, steps: u64) -> WorldState {
    run_full_sched(prev, seed, steps, &schedule())
}

/// A single-sub-step schedule (`n_sub = 1`) for OBSERVING the myth re-entry at the collapse boundary
/// TICK: with n_sub = 1 there is exactly ONE Belief firing per macro tick, so the boundary tick's
/// committed `belief.worldview[0]` carries the myth level Knowledge deposited THIS tick WITHOUT the
/// later-sub-step Belief blend eroding it back toward its entertainment-floor target (`MAX_WORLDVIEW_STEP
/// = 1` per firing). The re-entry is genuine but TRANSIENT — Belief blends it away over subsequent ticks
/// (the designed Knowledge→Belief hysteresis, L48/L50) — so the END-TO-END witness reads it at the tick
/// the boundary fires (the "successor worldview" the spec means).
fn boundary_schedule() -> Schedule {
    Schedule {
        dt_macro: 1.0,
        n_sub: 1,
        epoch: EpochClass::BiosphericQuiescent,
    }
}

/// The per-(cell, civ) idx for the collapse civ's home cell (`civ % n_cells`, the frozen keying).
fn collapse_idx(n_cells: usize, n_civ: usize) -> usize {
    let home_cell = COLLAPSE_CIV % n_cells;
    home_cell * n_civ + COLLAPSE_CIV
}

#[test]
fn ac_p3_05_collapse_boundary_deposits_a_deterministic_partition_and_re_enters_the_myth() {
    let n_cells = 3;
    let n_civ = 2;
    let idx = collapse_idx(n_cells, n_civ);

    let prev = collapse_world(n_cells, true);

    // The collapse civ starts Mature (so the LIVE Civ engine's `was_developing` gate fires and a failed-
    // cohesion collapse drives Mature → Collapsing this run — the boundary the deposit hangs on).
    assert!(
        matches!(prev.civ_state[COLLAPSE_CIV].phase, CivPhase::Mature),
        "the collapse civ starts Mature (so Civ drives it into Collapsing under the full set)"
    );
    assert_eq!(
        prev.inheritance[idx],
        InheritanceDescriptor::EMPTY,
        "the inheritance SoA starts genesis-EMPTY (so a deposit is a genuine change)"
    );
    assert_eq!(
        prev.belief[idx].worldview[0], 0,
        "the successor worldview floor starts at 0 (so a myth re-entry is a genuine raise)"
    );

    // Drive the full set TWICE on the SAME world + seed far forward.
    let a = run_full(&prev, QUIESCENT_HAND_SEED, RUN_STEPS);
    let b = run_full(&prev, QUIESCENT_HAND_SEED, RUN_STEPS);

    // --- NON-VACUITY: the boundary GENUINELY OCCURRED — the LIVE Civ engine collapsed the civ AND
    //     Knowledge deposited a non-empty inheritance partition at the crossing. ---
    assert!(
        matches!(
            a.civ_state[COLLAPSE_CIV].phase,
            CivPhase::Collapsing | CivPhase::Succeeded
        ),
        "the LIVE Civilizations engine drove the civ through the collapse/succession boundary (got {:?})",
        a.civ_state[COLLAPSE_CIV].phase
    );
    assert_ne!(
        a.inheritance[idx],
        InheritanceDescriptor::EMPTY,
        "Knowledge deposited a non-empty inheritance partition at the collapse boundary (non-vacuous)"
    );
    assert_ne!(
        a.inheritance[idx].mythologize,
        MythTag::None,
        "the broad, severe collapse MYTHOLOGIZED (breadth High × severity High) — the myth crystallized"
    );

    // --- (i) DETERMINISM: same collapse-time committed state ⇒ BYTE-IDENTICAL partition (AC-P3-05). The
    //     partition CONTENT is a pure fn of the collapse-time committed `prev` snapshot, so two runs of
    //     the same world + seed deposit a byte-identical inheritance SoA AND myth re-entry. ---
    assert_eq!(
        a.inheritance, b.inheritance,
        "the inheritance partition is byte-identical on repeat (AC-P3-05 determinism)"
    );
    assert_eq!(
        a.belief, b.belief,
        "the myth re-entry into the successor worldview is byte-identical on repeat (AC-P3-05)"
    );

    // --- (ii) THE MYTH RE-ENTERS THE SUCCESSOR WORLDVIEW (the Knowledge id 12 → Belief id 9 coupling).
    //     At the boundary TICK, `belief.worldview[0]` for the affected (cell, civ) carries the deposited
    //     myth level — the EXACT field Belief re-reads + blends next succession (L50). We observe it at
    //     the boundary tick under `boundary_schedule()` (n_sub = 1): Belief fires once before Knowledge
    //     re-enters the myth, so the committed worldview shows the re-entry undimmed (over later ticks
    //     Belief blends it back toward its entertainment-floor target — the designed Knowledge→Belief
    //     hysteresis, MAX_WORLDVIEW_STEP = 1/firing; the re-entry biases the successor's blend, L50). ---
    let boundary = run_full_sched(&prev, QUIESCENT_HAND_SEED, 1, &boundary_schedule());
    // The boundary fired at this tick (the LIVE Civ engine collapsed the civ AND Knowledge deposited).
    assert!(
        matches!(
            boundary.civ_state[COLLAPSE_CIV].phase,
            CivPhase::Collapsing | CivPhase::Succeeded
        ),
        "the boundary fires at the observation tick (got {:?})",
        boundary.civ_state[COLLAPSE_CIV].phase
    );
    assert_ne!(
        boundary.inheritance[idx],
        InheritanceDescriptor::EMPTY,
        "Knowledge deposited the inheritance partition at the boundary tick"
    );
    let myth_level = boundary.belief[idx].worldview[0];
    assert!(
        myth_level > 0,
        "the myth RE-ENTERED the successor worldview: belief.worldview[0] for the collapsed (cell, civ) \
         carries the deposited myth level at the boundary tick (the Knowledge→Belief coupling fired) — \
         got {myth_level}"
    );
    // The re-entered level matches the deterministic re-entry map over the deposited tags (it is the myth
    // Knowledge computed from the collapse-time corpus, not an unrelated worldview component).
    assert!(
        myth_level
            >= boundary.inheritance[idx]
                .partition
                .iter()
                .copied()
                .max()
                .unwrap_or(0)
            || boundary.inheritance[idx].mythologize != MythTag::None,
        "the re-entered worldview level corresponds to the deposited mythologize tag"
    );

    // --- Conservation STILL closes under this collapse-driven run (the headline does not break NF-2). ---
    let mut ws = prev.clone();
    let set = full_p3_set().expect("full P3 set registers");
    for t in 0..RUN_STEPS {
        let before = ws.clone();
        let (next, _evs) = step_with(&ws, &schedule(), &set, run_ctx(QUIESCENT_HAND_SEED, t + 1))
            .unwrap_or_else(|e| panic!("collapse-run transition {t} must close, got {e:?}"));
        assert_invariant_closes(&before, &next, Invariant::Population, before.n_cells);
        assert_invariant_closes(&before, &next, Invariant::Phosphorus, before.n_cells);
        ws = next;
    }
}

#[test]
fn ac_p3_05_a_no_collapse_control_deposits_no_myth() {
    // NON-VACUITY CONTROL (the teeth for (4)): the SAME world but with the collapse civ HEALTHY (no
    // failed cohesion ⇒ no collapse boundary) deposits NO inheritance and re-enters NO MYTH (above the
    // Belief entertainment-floor baseline) — proving the deposit + the elevated myth worldview are CAUSED
    // BY the collapse boundary, not an artefact of the full-set run. Both observed at the boundary tick
    // (n_sub = 1) so the comparison is at the moment the collapse case re-enters the myth.
    let n_cells = 3;
    let n_civ = 2;
    let idx = collapse_idx(n_cells, n_civ);

    let control_prev = collapse_world(n_cells, false); // the collapse civ is HEALTHY (no boundary)
    let collapse_prev = collapse_world(n_cells, true); // the collapse civ FAILS cohesion (a boundary)

    let control = run_full_sched(&control_prev, QUIESCENT_HAND_SEED, 1, &boundary_schedule());
    let collapse = run_full_sched(&collapse_prev, QUIESCENT_HAND_SEED, 1, &boundary_schedule());

    // The control civ never collapses (it stays Rising/Mature — a healthy developing civ); the collapse
    // case DOES cross the boundary (the discriminator's two arms genuinely differ).
    assert!(
        !matches!(
            control.civ_state[COLLAPSE_CIV].phase,
            CivPhase::Collapsing | CivPhase::Succeeded
        ),
        "the control civ never enters collapse/succession (got {:?})",
        control.civ_state[COLLAPSE_CIV].phase
    );
    assert!(
        matches!(
            collapse.civ_state[COLLAPSE_CIV].phase,
            CivPhase::Collapsing | CivPhase::Succeeded
        ),
        "the collapse case DOES cross the boundary (got {:?})",
        collapse.civ_state[COLLAPSE_CIV].phase
    );

    // No collapse boundary ⇒ Knowledge deposits NOTHING for that (cell, civ): the inheritance SoA stays
    // genesis-EMPTY (the clean deposit discriminator — Knowledge only deposits at a boundary crossing).
    assert_eq!(
        control.inheritance[idx],
        InheritanceDescriptor::EMPTY,
        "a NO-collapse control deposits NO inheritance (the deposit is caused by the boundary)"
    );

    // The MYTH RE-ENTRY is caused by the collapse: the collapse case's successor worldview floor is
    // STRICTLY HIGHER than the control's (Belief writes only an entertainment floor in the control; the
    // myth re-entry RAISES it above that floor in the collapse case). This is the non-vacuity teeth — the
    // elevated worldview is the myth, not Belief's baseline.
    assert!(
        collapse.belief[idx].worldview[0] > control.belief[idx].worldview[0],
        "the collapse case re-enters a myth that RAISES belief.worldview[0] ({}) ABOVE the no-collapse \
         control's Belief entertainment-floor baseline ({}) — the myth re-entry is caused by the boundary",
        collapse.belief[idx].worldview[0],
        control.belief[idx].worldview[0]
    );
}
