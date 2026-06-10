//! M6 (P4) MILESTONE-HINGE SMOKE — task `P4-ENGINE-SET-ADVANCE` (D-036, the M6/P4 Wave 2 hinge).
//!
//! The production `ages run` path now drives the FULL twelve-engine chain ([`ages_engines::full_p3_set`])
//! AND populates each keyframe's render-state from the committed world via
//! [`ages_world::RenderState::from_committed`]. Two of the milestone ACs cannot be proven inside the
//! `ages-cli` crate without leaking the genesis-only biosphere seeder into the production firewall
//! (AC-P0-06: `cargo tree -p ages-cli -e features | grep testonly` MUST stay EMPTY): the production CLI
//! genesis-seeds from a bare seed only and CANNOT plant a biosphere, so a non-seeded `ages run` stays
//! sterile (its keyframes carry the empty `RenderState::default()` and grow no science — verified by
//! `crates/cli/src/render.rs`'s "dead" test). This harness arm (publish = false, `ages-world/testonly`
//! as a DEV-dependency — the same firewall-safe seeding pattern the sibling `p3_engine_set.rs` /
//! `p2_engine_set.rs` arms use) proves those two ACs on a SEEDED full-chain run:
//!
//! 1. **POPULATED KEYFRAMES (AC):** on a run whose committed world bears life / civ / science state, the
//!    LIVE [`RenderState::from_committed`] projection — the SAME call wired into the production keyframe
//!    emission (`crates/cli/src/run.rs`) — carries NON-EMPTY biosphere / civ / map fields in >= 1
//!    committed keyframe (not the genesis `RenderState::default()`).
//!
//! 2. **DEPTH>0 FULL-CHAIN SMOKE (critic-folded F-M4-1 production validation):** the LIVE full
//!    twelve-engine chain composes a science graph of depth >= 1 over a seeded multi-step run —
//!    `ages_science::graph::max_graph_depth(arena, cap) >= 1` for at least one `(cell, civ)`. This
//!    validates F-M4-1 (the L73 engine-7 reinjection that lets the live search climb depth>0) reaches
//!    PRODUCTION beyond the 32-step isolated witness, now under the FULL chain (the four P3 social
//!    engines firing alongside). Per L73/L254 the live search commits ONE node per step and the raw
//!    depth-0 frontier out-scores the co-periodic until exhausted (~28 steps on a 6-modality perceiving
//!    cell), so this MUST be a SEEDED multi-step run of sufficient length — a short run shows depth 0 and
//!    is a false red.
//!
//! # Honest scope (D-001 / D-008)
//!
//! Single-BUILD determinism (NF-1 is per build / platform / version). A small reduced grid keeps the arm
//! fast. The committed `WorldState` IS the artifact the production `run.rs` kernel projects each keyframe
//! from, so projecting it here exercises the exact production wire.
#![forbid(unsafe_code)]
// Bit / value exactness compares use the in-crate float_cmp precedent (the sibling determinism arms do).
#![allow(clippy::float_cmp)]
// The perceiving-biosphere builder uses `c as f64` cell-index ramps to vary observable state; the indices
// are tiny (< 4), so the cast is lossless — the §D test-cast pattern.
#![allow(clippy::cast_precision_loss)]
// Domain jargon (AC-P4-*, NF-*, D-0*, F-M4-1, full_p3_set, RenderState) reads better unbackticked in the
// module / item docs (the §D doc-heavy precedent — each integration file is its own crate root).
#![allow(clippy::doc_markdown)]

use ages_engine::{step_with, EngineSet, RunCtx};
use ages_engines::{
    full_p3_set, BeliefEngine, CivilizationsEngine, ClimateEngine, GeologyDeepEngine,
    GeologySurfaceEngine, InteriorEngine, KnowledgeEngine, LifeEngine, SensesMindsEngine,
    StarEngine, TechnologyEngine,
};
use ages_schedule::{EpochClass, Schedule};
use ages_science::graph::{live_node_count, max_graph_depth};
use ages_world::{
    CivBand, CivPhase, CivState, ClimateMode, DynamoState, RenderState, SenseModalitySet,
    WorldState,
};

/// Lineage slot indices (match the Life / Civ engines' frozen layout — `LIVE_SLOT` is the standing live
/// cohort, `SEED_SLOT` a large reproduction reservoir).
const LIVE_SLOT: usize = 0;
const SEED_SLOT: usize = 1;

/// A quiescent hand-seed under which the full chain stays catastrophe-free over the span (the D-022
/// family seed the sibling P3 / P2 determinism + conservation arms reuse).
const HINGE_SEED: u64 = 0x78dd_e6e5_fd29_f054;

/// The committed macro steps the depth>0 smoke spans. Per L73/L254 the live search commits ONE node per
/// step and the raw depth-0 frontier dominates the co-periodic until exhausted (~28 steps on a full
/// 6-modality perceiving cell), so the witness needs enough headroom to let the DependsOn edge wire
/// (depth → 1). A short run is a false red — this matches the 32-step isolated witness L73 documents.
const DEPTH_STEPS: u64 = 40;

const TEST_DSV: u16 = 1;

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

/// Assemble the FULL twelve-engine chain — the SAME set the production `ages run` kernel now builds
/// (`crates/cli/src/run.rs`, D-036). A clean assembly proves ids 1..=12 distinct + in range.
fn full_chain() -> EngineSet {
    full_p3_set().expect("the full twelve-engine chain registers (ids 1..=12 distinct, in range)")
}

/// The full chain MINUS the Science engine (id 8) — the §J "same world, FEWER engines" discriminator for
/// the depth>0 witness. Science (id 8) is the ONLY engine that grows the knowledge arenas, so without it
/// the graph stays empty (depth 0) no matter how the live physics evolves observable state. (Senses/Minds
/// id 7 stays in, so observable structure still forms — the contrast is purely "no science search".)
fn chain_without_science() -> EngineSet {
    EngineSet::new()
        .register(StarEngine::new())
        .and_then(|s| s.register(InteriorEngine::new()))
        .and_then(|s| s.register(ClimateEngine::new()))
        .and_then(|s| s.register(GeologyDeepEngine::new()))
        .and_then(|s| s.register(GeologySurfaceEngine::new()))
        .and_then(|s| s.register(LifeEngine::new()))
        .and_then(|s| s.register(SensesMindsEngine::new()))
        .and_then(|s| s.register(BeliefEngine::new()))
        .and_then(|s| s.register(CivilizationsEngine::new()))
        .and_then(|s| s.register(TechnologyEngine::new()))
        .and_then(|s| s.register(KnowledgeEngine::new()))
        .expect("the chain minus Science (id 8) registers")
}

/// A SEEDED PERCEIVING biosphere world (`n_cells` cells × `n_civ` civilizations): every cell with a real
/// conserved biosphere (a standing LIVE cohort + a large SEED reproduction reservoir via the testonly
/// genesis seeder), rich richly-VARYING observable physical fields + the FULL realized sense-modality set
/// (so Senses/Minds keeps modalities ON and Science perceives structured observations from tick 1 — the
/// F-M4-1 depth>0 precondition), a strong manipulator (a Technology foundation), and a healthy
/// Rising/Developed civ menu so the social layer (engines 9..12) resolves non-trivially.
fn perceiving_world(n_cells: usize, n_civ: usize) -> WorldState {
    let mut ws = WorldState::with_dims(n_cells, n_civ);
    ws.climate_mode = ClimateMode::Temperate;
    ws.dynamo_state = DynamoState::On;
    for c in 0..n_cells {
        ws.surface_temp[c] = 1.5;
        ws.radiation_dose[c] = 0.1;
        ws.seed_lineage_population(c, LIVE_SLOT, 100.0);
        ws.seed_lineage_population(c, SEED_SLOT, 1000.0);
        // Rich, richly-VARYING observable fields so Science sees structured, registering observations
        // (a confirmable base periodicity) and Senses/Minds keeps modalities realized.
        ws.insolation[c] = 1.0 + 0.5 * c as f64;
        ws.pressure[c] = 1.0 + 0.4 * c as f64;
        ws.heat_flux[c] = 0.6 + 0.3 * c as f64;
        ws.gpp[c] = 0.5 + 0.1 * c as f64;
        ws.manipulator_capability[c] = 0.9;
        // A full realized modality set (all six bits) so every phenomenon is observable from tick 1
        // (the operator-split lag would otherwise delay perception by a sub-step — see p2_engine_set.rs).
        ws.sense_modalities[c] = SenseModalitySet(0b11_1111);
    }
    let rising_developed = CivState {
        institutions: CivBand::Developed,
        cohesion: CivBand::Developed,
        complexity: CivBand::Developed,
        influence_level: 96,
        phase: CivPhase::Rising,
        ..CivState::EMPTY
    };
    for v in 0..n_civ {
        if let Some(slot) = ws.civ_state.get_mut(v) {
            *slot = rising_developed;
        }
    }
    ws
}

/// Drive `set` for `steps` committed macro steps on `prev` with `seed`, returning EVERY committed
/// `WorldState` (the per-step keyframe sources — the production kernel projects a keyframe from each
/// committed `next_world`). Each `step_with` returning Ok IS the host's per-invariant `assert_closure`
/// passing (a residual past ε_tol is a returned StepError — never clamped), so a green run is also a
/// conservation smoke.
fn run_committed(set: &EngineSet, prev: &WorldState, seed: u64, steps: u64) -> Vec<WorldState> {
    let mut ws = prev.clone();
    let mut committed = Vec::new();
    for t in 0..steps {
        let (next, _evs) = step_with(&ws, &schedule(), set, run_ctx(seed, t + 1))
            .unwrap_or_else(|e| panic!("step {t} must close conservation, got {e:?}"));
        committed.push(next.clone());
        ws = next;
    }
    committed
}

/// Drive the FULL chain (the production set) over `steps` committed macro steps.
fn run_chain_committed(prev: &WorldState, seed: u64, steps: u64) -> Vec<WorldState> {
    run_committed(&full_chain(), prev, seed, steps)
}

/// The max science-graph depth across every `(cell, civ)` knowledge arena (measured WITH headroom so the
/// self-clamping helper cannot make a depth>0 claim tautological).
fn max_chain_depth(ws: &WorldState, cap: u32) -> u32 {
    ws.knowledge
        .iter()
        .map(|arena| max_graph_depth(arena, cap + 4))
        .max()
        .unwrap_or(0)
}

// =====================================================================================================
// AC — POPULATED KEYFRAMES: the LIVE RenderState::from_committed projection (the production keyframe
// wire) carries NON-EMPTY biosphere / civ / map fields on a seeded full-chain run.
// =====================================================================================================

#[test]
fn full_chain_keyframes_carry_a_populated_render_state() {
    // A seeded perceiving world driven a handful of steps — the production kernel projects a keyframe
    // from each committed `next_world` via the SAME `RenderState::from_committed` call.
    let committed = run_chain_committed(&perceiving_world(3, 2), HINGE_SEED, 6);
    assert!(!committed.is_empty(), "the run produces committed states");

    // Project each committed world exactly as `crates/cli/src/run.rs` does at the keyframe emission.
    let frames: Vec<RenderState> = committed.iter().map(RenderState::from_committed).collect();

    // The genesis empty payload (what a NON-seeded production run would carry) for contrast.
    let empty = RenderState::default();

    // (1) >= 1 keyframe is NON-DEFAULT overall (the live projection is not the genesis empty payload).
    assert!(
        frames.iter().any(|rs| *rs != empty),
        "a seeded full-chain run must carry a NON-EMPTY RenderState in >= 1 keyframe (not the genesis \
         default) — the live from_committed projection"
    );

    // (2) The biosphere field is populated: the seeded cohorts surface as non-zero per-cell population
    //     (the conserved lineage balances projected as read-only f64 copies — the §C mirror).
    assert!(
        frames
            .iter()
            .any(|rs| rs.map.population.iter().any(|&p| p > 0.0)),
        "a seeded biosphere must surface non-zero per-cell population in the render map (biosphere field)"
    );
    assert!(
        frames.iter().any(|rs| rs
            .biosphere
            .iter()
            .any(|cell| cell.producer_biomass > 0.0 || cell.heterotroph_biomass > 0.0)),
        "the per-cell biosphere projection must carry non-zero trophic biomass"
    );

    // (3) The civ field is populated: the seeded Rising/Developed civ menu surfaces in the per-civ
    //     projection (n_civ civs, each with the seeded committed phase — not the dormant EMPTY default).
    let last = frames.last().expect("non-empty");
    assert_eq!(last.civs.len(), 2, "one CivRender per stable civ index");
    assert_eq!(last.global.n_civ, 2, "the global aggregate counts the civs");
    assert!(
        frames
            .iter()
            .any(|rs| rs.civs.iter().any(|c| c.state.phase != CivPhase::Dormant)),
        "the seeded civs must surface a non-dormant phase in the per-civ render projection (civ field)"
    );

    // (4) The map field is populated: the seeded per-cell physical fields surface (surface_temp ramp).
    assert!(
        frames
            .iter()
            .any(|rs| rs.map.surface_temp.iter().any(|&t| t != 0.0)),
        "the seeded per-cell physical state must surface in the render map (map field)"
    );
}

// =====================================================================================================
// AC — DEPTH>0 FULL-CHAIN SMOKE (F-M4-1 production validation): the LIVE full twelve-engine chain
// composes a science graph of depth >= 1 over a seeded multi-step run (the L73 reinjection reaches
// production under the FULL chain, beyond the 32-step isolated witness).
// =====================================================================================================

#[test]
fn full_chain_composes_science_depth_above_zero() {
    let cap = ages_constants::ConstantsTable::provisional()
        .caps
        .graph_depth_cap;

    // A single perceiving cell × civ, driven far enough for the raw depth-0 frontier to exhaust and the
    // co-periodic to win the commit (the DependsOn edge → depth 1). Per L73/L254 this is ~28 steps; the
    // DEPTH_STEPS headroom (40) gives margin under the FULL chain (the social engines fire alongside).
    let committed = run_chain_committed(&perceiving_world(1, 1), HINGE_SEED, DEPTH_STEPS);
    let final_world = committed.last().expect("the depth run is non-empty");

    let depth = max_chain_depth(final_world, cap);

    // The headline: the LIVE full chain reaches science depth >= 1 (F-M4-1 in production). If it does
    // NOT, this fails HONESTLY (per the AC: report it rather than weaken the assertion — a red here
    // would indicate the convergence-latency / admission concern the critic flagged surfaced under the
    // full chain). The measured depth is in the failure message for that diagnosis.
    assert!(
        depth >= 1,
        "the LIVE full twelve-engine chain must compose science depth >= 1 over a {DEPTH_STEPS}-step \
         seeded run (F-M4-1 reaches production) — measured max_graph_depth = {depth} (cap {cap}). A 0 \
         here indicates the depth>0 frontier did not converge within the run; see L73/L254."
    );

    // Within the cap (NF-3): the depth is bounded by the configured graph-depth cap (no runaway).
    assert!(
        depth <= cap,
        "the composed depth stays within the graph-depth cap (NF-3): {depth} <= {cap}"
    );
}

// =====================================================================================================
// NON-VACUITY DISCRIMINATOR — the §J "same world, FEWER engines" contrast (NOT a "flat world": under the
// live full chain the physics engines evolve observable structure every step, so a flat seed is not a
// valid no-op — p2_engine_set.rs / L276). The SAME perceiving world driven WITHOUT the Science engine
// (id 8, the ONLY engine that grows the knowledge arenas) grows ZERO knowledge nodes ⇒ ZERO depth. So
// the depth>0 above is genuinely PRODUCED by the LIVE science search, not by construction.
// =====================================================================================================

#[test]
fn the_depth_above_zero_is_produced_by_the_live_science_engine() {
    let cap = ages_constants::ConstantsTable::provisional()
        .caps
        .graph_depth_cap;
    let prev = perceiving_world(1, 1);

    // The SAME perceiving world, driven WITHOUT the Science engine (id 8). The physics + social engines
    // still fire (observable structure still forms), but no engine touches the knowledge arenas, so they
    // stay empty (zero nodes ⇒ depth 0) over the whole run.
    let no_science = run_committed(&chain_without_science(), &prev, HINGE_SEED, DEPTH_STEPS);
    let baseline = no_science.last().expect("non-empty");

    let live_nodes: usize = baseline.knowledge.iter().map(|a| live_node_count(a)).sum();
    assert_eq!(
        live_nodes, 0,
        "WITHOUT the Science engine (id 8) the knowledge arenas grow NO nodes (no other engine touches \
         them) — so the depth>0 witness is produced by the LIVE science search, not by construction"
    );
    assert_eq!(
        max_chain_depth(baseline, cap),
        0,
        "no knowledge nodes ⇒ no graph ⇒ depth 0 (the depth>0 witness has teeth — it is the science \
         search's work)"
    );
}
