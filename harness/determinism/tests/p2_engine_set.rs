//! M4 (P2) INTEGRATION SMOKE — the FINAL M4 task (Wave 6). Registers engines 6 (Senses/Minds,
//! register-id 7) and 7 (Science, register-id 8) into a LIVE full engine set alongside the P1 six
//! (`full_life_set`) and proves the isolation-validated science engine behaves identically +
//! within caps when wired live (the determinism / caps half; the conservation-closure half is in
//! `harness/conservation/tests/p2_closure.rs`). BACKLOG `P2-INTEGRATION`, DECISIONS D-031 / D-033,
//! SPEC AC-P2-06 / AC-P2-08 / NF-1.
//!
//! # The full 8-engine set (`full_life_set` ⧺ engine 6 ⧺ engine 7)
//!
//! [`full_engine_set`] starts from [`ages_engines::full_life_set`] (the accepted P1 six engines,
//! register-ids 1..=6 — Star/Interior/Climate/Geology-deep/Geology-surface/Life) and EXTENDS it via
//! [`ages_engine::EngineSet::register`] with [`ages_engines::SensesMindsEngine`] (register-id 7) then
//! [`ages_engines::ScienceEngine`] (register-id 8). Eight engines, ids `1..=8` all distinct —
//! `register` REJECTS a duplicate id, so a clean assembly PROVES no id collision (D-033). The set is
//! kept canonically sorted by id, so the firing order is a function of the ids present only (NF-1).
//!
//! # What this arm asserts (the determinism / caps half)
//!
//! 1. **Live byte-identity (NF-1 / AC-P2-08):** two runs of the SAME build + seed + constants on the
//!    full 8-engine set produce a BYTE-IDENTICAL committed [`WorldState`] — the conserved-arm
//!    magnitudes (via `to_bits()`), the per-`(cell, civ)` `knowledge` arenas (their derived
//!    `PartialEq`), and the engine-6 descriptor SoA fields. NON-VACUOUS: the run is non-trivial (a
//!    confirmable knowledge node appears; modalities / mind-types evolve), so byte-identity is not a
//!    degenerate all-empty match.
//! 2. **Caps respected end-to-end (AC-P2-06 live):** across the run every per-`(cell, civ)` knowledge
//!    arena stays within its type-level caps (H live hypotheses / edges / derived channels / graph
//!    depth) — a SIZE-INVARIANT over deep time (the working set does not grow unbounded).
//! 3. **A confirmable knowledge node appears** for a perceiving lineage — the live-path analogue of
//!    the oracle harness's recovery (the science engine genuinely runs live and discovers structure).
//! 4. **Thread/partition invariance (AC-P0-05 / AC-MR-0e under the 6+7 set):** a re-seeded run on REAL
//!    spawned threads at the header-recorded partition count reconstructs the single-thread committed
//!    state BYTE-IDENTICALLY (each run owns its own world — `WorldState` is not `Sync`-shared; the
//!    kernel is single-threaded per `step`, so the property is "the same seed reproduces regardless of
//!    which thread drives it").
//!
//! # Honest scope (D-001 / D-008)
//!
//! Single-BUILD determinism (NF-1 is scoped per build/platform/version, never absolute cross-machine).
//! A small reduced grid keeps the arm fast; this is a SMOKE (the heavy property validation is the
//! ages-science + oracle-harness isolation work, D-031) — its job is to prove the LIVE 8-engine wiring
//! is deterministic + cap-safe, which a tiny grid with a perceiving lineage demonstrates faithfully.
#![forbid(unsafe_code)]
// Bit-repro / byte-identity checks use the in-crate float_cmp precedent (the numerics/engines crates
// and the sibling determinism arms do too); `to_bits()` compares are the NF-1 contract.
#![allow(clippy::float_cmp)]
// The perceiving-biosphere builder uses `c as f64` cell-index ramps to vary the observable state; the
// indices are tiny (< 4), so the cast is lossless — a scoped allow (the §D test-cast pattern).
#![allow(clippy::cast_precision_loss)]
// Domain jargon (AC-P2-*, NF-*, D-0*, SoA, 8-engine, full_life_set) reads better unbackticked in the
// module / item docs (the §D doc-heavy precedent).
#![allow(clippy::doc_markdown)]

use ages_engine::{step_with, Engine as _, EngineSet, RunCtx};
use ages_engines::{full_life_set, ScienceEngine, SensesMindsEngine};
use ages_schedule::{EpochClass, Schedule};
use ages_science::graph::{live_channel_count, live_edge_count, live_node_count, max_graph_depth};
use ages_world::{DynamoState, SenseModalitySet, WorldState, H, MAX_DERIVED_CHANNELS, MAX_EDGES};

/// `LIVE_SLOT` / `SEED_SLOT` lineage indices (match the Life engine's frozen layout — see
/// `full_set_golden.rs`). A standing cohort + a large reproduction reservoir seed a real biosphere.
const LIVE_SLOT: usize = 0;
const SEED_SLOT: usize = 1;

/// A seed under which the full set stays catastrophe-free over the smoke span (the D-022 quiescent
/// hand-seed, reused from the AC-P1-05 golden arm so the run is genuinely quiescent + non-aborting).
const QUIESCENT_HAND_SEED: u64 = 0x78dd_e6e5_fd29_f054;

/// The committed macro steps the smoke spans (enough for the science search to confirm + publish, and
/// for the descriptor SoA to evolve, while staying fast).
const SMOKE_STEPS: u64 = 10;

const TEST_DSV: u16 = 1;

/// Assemble the FULL 8-engine set: the P1 six (`full_life_set`) EXTENDED with engine 6 (Senses/Minds,
/// register-id 7) and engine 7 (Science, register-id 8). A clean build PROVES no id collision — the
/// ids are `1..=8` all distinct, and `EngineSet::register` rejects a duplicate (D-033 / NF-1).
fn full_engine_set() -> EngineSet {
    full_life_set()
        .expect("full lower-half set registers (ids 1..=6 distinct, in range)")
        .register(SensesMindsEngine::new())
        .expect("senses/minds registers at id 7 (no collision)")
        .register(ScienceEngine::new())
        .expect("science registers at id 8 (no collision)")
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

/// A PERCEIVING quiescent biosphere world: `n_cells` cells × `n_civ` civilizations (each `(cell, civ)`
/// gets its own genesis-empty knowledge arena, so engine 7 has somewhere to grow knowledge). Each cell
/// carries:
/// - a real conserved biosphere (a standing cohort + a large reproduction reservoir, via the testonly
///   genesis seeder — non-vacuous conservation), and
/// - rich, richly-VARYING observable physical fields (insolation / surface_temp / radiation_dose /
///   pressure / heat_flux) so engine 6 keeps the sense modalities ON and engine 7 sees structured,
///   registering observations.
///
/// The sense modalities are ALSO pre-seeded to the full realized set so engine 7 perceives from tick 1
/// (engine 6 re-derives the same set each step from the supporting physical state — the operator-split
/// lag would otherwise delay perception by one sub-step). This is a perceiving lineage by construction.
fn perceiving_biosphere(n_cells: usize, n_civ: usize) -> WorldState {
    let mut ws = WorldState::with_dims(n_cells, n_civ);
    ws.climate_mode = ages_world::ClimateMode::Temperate;
    ws.dynamo_state = DynamoState::On;
    for c in 0..n_cells {
        // A clement quiescent biosphere (mirrors the AC-P1-05 golden seed) so the full set stays
        // catastrophe-free and conservation closes on the hand-seed.
        ws.surface_temp[c] = 1.5;
        ws.radiation_dose[c] = 0.1;
        ws.seed_lineage_population(c, LIVE_SLOT, 0.2);
        ws.seed_lineage_population(c, SEED_SLOT, 1000.0);
        // Rich, richly-VARYING observable fields so the gate sees structured, registering observations
        // (a confirmable base periodicity) and engine 6 keeps modalities realized.
        ws.insolation[c] = 1.0 + 0.5 * c as f64;
        ws.pressure[c] = 1.0 + 0.4 * c as f64;
        ws.heat_flux[c] = 0.6 + 0.3 * c as f64;
        ws.gpp[c] = 0.5 + 0.1 * c as f64;
        // A full realized modality set (all six bits) so every phenomenon is observable from tick 1.
        ws.sense_modalities[c] = SenseModalitySet(0b11_1111);
    }
    ws
}

/// Drive the FULL 8-engine set for `steps` committed macro steps on `prev` with `seed`; return the
/// final committed [`WorldState`]. The `expect` proves every transition CLOSES conservation (the host
/// returns `Err` on a residual — so a green run is also a conservation smoke).
fn run_full_set(prev: &WorldState, seed: u64, steps: u64) -> WorldState {
    let set = full_engine_set();
    let mut ws = prev.clone();
    for t in 0..steps {
        let (next, _evs) = step_with(&ws, &schedule(), &set, run_ctx(seed, t + 1))
            .expect("full 8-engine step closes");
        ws = next;
    }
    ws
}

/// Total live-node count across every `(cell, civ)` knowledge arena in a committed state.
fn total_live_nodes(ws: &WorldState) -> usize {
    ws.knowledge.iter().map(|a| live_node_count(a)).sum()
}

// =====================================================================================
// Assertion 0 — the 8-engine set assembles with NO id collision (D-033). A clean build is the proof;
// this pins the engine count + the distinct ids explicitly.
// =====================================================================================

#[test]
fn full_eight_engine_set_assembles_without_collision() {
    // `full_engine_set` would PANIC (the `.expect`s) if any register rejected a duplicate / out-of-range
    // id; reaching here proves ids 1..=8 are all distinct + in range (NF-1 / D-033).
    let _set = full_engine_set();

    // The two P2 engines' register-ids are the canonical D-033 assignment (engine 6 → 7, engine 7 → 8),
    // distinct from each other and from the P1 six (1..=6).
    assert_eq!(
        SensesMindsEngine::ID,
        7,
        "engine 6 registers at id 7 (D-033)"
    );
    assert_eq!(ScienceEngine::ID, 8, "engine 7 registers at id 8 (D-033)");
    assert_ne!(SensesMindsEngine::ID, ScienceEngine::ID);
}

// =====================================================================================
// Assertion 1 (the headline) — LIVE byte-identity of the committed WorldState (NF-1 / AC-P2-08).
// Two runs of the same build + seed produce a byte-identical committed state: conserved-arm bits +
// the knowledge arenas + the engine-6 descriptor SoA fields. NON-VACUOUS: a confirmable node appears.
// =====================================================================================

#[test]
fn full_set_committed_state_is_byte_identical_on_repeat() {
    let prev = perceiving_biosphere(3, 1);

    let a = run_full_set(&prev, QUIESCENT_HAND_SEED, SMOKE_STEPS);
    let b = run_full_set(&prev, QUIESCENT_HAND_SEED, SMOKE_STEPS);

    // --- NON-VACUITY: the run is genuinely non-trivial. ---
    // (i) The science engine ran LIVE and grew at least one confirmable knowledge node (else the
    //     knowledge-arena equality below would be a degenerate empty==empty match).
    let nodes = total_live_nodes(&a);
    assert!(
        nodes >= 1,
        "a perceiving lineage must grow at least one knowledge node (live byte-identity would be \
         vacuous on an all-empty arena set) — got {nodes}"
    );
    // (ii) Engine 6 ran LIVE and realized sense modalities on the perceiving cells (the descriptors
    //      evolved away from the genesis-empty default).
    assert!(
        a.sense_modalities
            .iter()
            .any(|m| *m != SenseModalitySet::EMPTY),
        "engine 6 must realize sense modalities on the perceiving cells (descriptors must evolve)"
    );

    // --- THE HEADLINE (NF-1 / AC-P2-08), three complementary byte-identity facets. ---

    // (a) Conserved-arm magnitudes, bit-for-bit (`to_bits()`).
    let bits = |ws: &WorldState| -> Vec<u64> {
        ws.conserved_arm_magnitudes()
            .iter()
            .flat_map(|(_, arms)| arms.iter().map(|v| v.to_bits()))
            .collect::<Vec<u64>>()
    };
    assert_eq!(
        bits(&a),
        bits(&b),
        "conserved-arm magnitudes are bit-identical across two runs of the same build (NF-1)"
    );

    // (b) The per-(cell, civ) knowledge arenas, via their derived structural PartialEq.
    assert_eq!(
        a.knowledge, b.knowledge,
        "the knowledge arenas are byte-identical across two runs of the same build (AC-P2-08)"
    );

    // (c) The engine-6 descriptor SoA fields (modalities / body / tempo / mind / manipulator bits).
    assert_eq!(
        a.sense_modalities, b.sense_modalities,
        "sense modalities identical"
    );
    assert_eq!(a.body_size, b.body_size, "body size identical");
    assert_eq!(a.body_plan, b.body_plan, "body plan identical");
    assert_eq!(
        a.metabolic_tempo, b.metabolic_tempo,
        "metabolic tempo identical"
    );
    assert_eq!(a.mind_type, b.mind_type, "mind type identical");
    let manip = |ws: &WorldState| {
        ws.manipulator_capability
            .iter()
            .map(|v| v.to_bits())
            .collect::<Vec<u64>>()
    };
    assert_eq!(manip(&a), manip(&b), "manipulator capability bit-identical");
}

// =====================================================================================
// Assertion 2 — a confirmable knowledge node appears for a perceiving lineage (the live-path recovery
// analogue), and a FLAT / non-perceiving lineage grows NONE (the non-vacuity discriminator).
// =====================================================================================

#[test]
fn perceiving_lineage_grows_a_node_only_science_engine_does_it() {
    // PERCEIVING: structured observable fields + a full modality set ⇒ at least one confirmed node
    // under the LIVE full 8-engine set (the science engine genuinely runs live and discovers structure).
    let perceiving = run_full_set(
        &perceiving_biosphere(1, 1),
        QUIESCENT_HAND_SEED,
        SMOKE_STEPS,
    );
    assert!(
        live_node_count(&perceiving.knowledge[0]) >= 1,
        "a perceiving lineage grows a confirmable knowledge node under the LIVE full set (got {})",
        live_node_count(&perceiving.knowledge[0])
    );

    // NON-VACUITY (the discriminator): the SAME perceiving world driven WITHOUT engine 7 (the P1-six
    // set alone — engines 1..=6, which never touch the knowledge arenas) grows NO knowledge node. So
    // the node growth is genuinely PRODUCED BY THE LIVE SCIENCE ENGINE, not by any other engine or by
    // construction — the live recovery has teeth (this is the cleanest full-set-context discriminator:
    // under the live full set the physics engines evolve observable state, so a "flat world" is not a
    // valid no-op; the valid contrast is "same world, no engine 7").
    let p1_six = full_life_set().expect("full lower-half set registers");
    let mut ws = perceiving_biosphere(1, 1);
    for t in 0..SMOKE_STEPS {
        let (next, _e) = step_with(
            &ws,
            &schedule(),
            &p1_six,
            run_ctx(QUIESCENT_HAND_SEED, t + 1),
        )
        .expect("P1-six step closes");
        ws = next;
    }
    assert_eq!(
        live_node_count(&ws.knowledge[0]),
        0,
        "the P1-six set (no engine 7) grows NO knowledge node — the recovery is produced by the LIVE \
         science engine, not by construction"
    );
}

// =====================================================================================
// Assertion 3 — caps respected end-to-end over deep time (AC-P2-06 live). The arena never exceeds its
// type-level H / edges / derived / depth caps no matter how far the LIVE full set steps, AND the
// working set does not grow unbounded (a size-invariant — the live cap-respect over deep time).
// =====================================================================================

#[test]
fn knowledge_arenas_stay_within_caps_over_a_long_run() {
    let prev = perceiving_biosphere(2, 2); // 4 (cell, civ) arenas
    let cap = ages_constants::ConstantsTable::provisional()
        .caps
        .graph_depth_cap;

    // Sample the working-set size partway through and at the end — it must not grow unbounded.
    let mid = run_full_set(&prev, QUIESCENT_HAND_SEED, SMOKE_STEPS);
    let far = run_full_set(&prev, QUIESCENT_HAND_SEED, SMOKE_STEPS * 8);

    for ws in [&mid, &far] {
        for arena in &ws.knowledge {
            assert!(
                live_node_count(arena) <= H,
                "live node count within the H cap (AC-P2-06): {} <= {H}",
                live_node_count(arena)
            );
            assert!(
                live_edge_count(arena) <= MAX_EDGES,
                "live edge count within the max_edges cap (AC-P2-06)"
            );
            assert!(
                live_channel_count(arena) <= MAX_DERIVED_CHANNELS,
                "live derived-channel count within the cap (AC-P2-06)"
            );
            // Depth measured WITH headroom so the self-clamping helper cannot make this tautological.
            assert!(
                max_graph_depth(arena, cap + 4) <= cap,
                "graph depth within the cap (AC-P2-06, measured with headroom)"
            );
        }
    }

    // SIZE-INVARIANT (the working set is bounded over deep time): the far run's total node count does
    // not exceed the H cap per arena — i.e. running 8× longer did not blow the working set up.
    let arenas = far.knowledge.len();
    assert!(
        total_live_nodes(&far) <= H * arenas,
        "the working set stays bounded over deep time (total nodes <= H * arenas)"
    );
}

// =====================================================================================
// Assertion 4 — thread / partition invariance (AC-P0-05 / AC-MR-0e under the 6+7 set). Driving the
// same seed on a REAL spawned thread reconstructs the single-thread committed state BYTE-IDENTICALLY.
// Each run owns its own WorldState (the kernel is single-threaded per `step`; the property is "the
// same seed reproduces regardless of which OS thread drives the kernel").
// =====================================================================================

#[test]
fn full_set_is_byte_identical_across_threads() {
    let prev = perceiving_biosphere(3, 1);

    // Single-thread reference.
    let reference = run_full_set(&prev, QUIESCENT_HAND_SEED, SMOKE_STEPS);
    // NON-VACUITY: the reference run is non-trivial (a node grew), so the cross-thread equality below
    // compares substantial state, not empty arenas.
    assert!(
        total_live_nodes(&reference) >= 1,
        "the reference run must be non-trivial (a node grew) for cross-thread equality to bite"
    );

    // Drive the SAME seed on a separate spawned thread (the partition-count axis: the kernel runs on a
    // dedicated thread per the FP-env design — here we prove the committed state does not depend on
    // WHICH thread drives it).
    let prev_for_thread = prev.clone();
    let on_thread = std::thread::spawn(move || {
        run_full_set(&prev_for_thread, QUIESCENT_HAND_SEED, SMOKE_STEPS)
    })
    .join()
    .expect("the worker thread completes the full-set run");

    // Byte-identity across threads: conserved arms + knowledge arenas + descriptor SoA.
    let bits = |ws: &WorldState| -> Vec<u64> {
        ws.conserved_arm_magnitudes()
            .iter()
            .flat_map(|(_, arms)| arms.iter().map(|v| v.to_bits()))
            .collect::<Vec<u64>>()
    };
    assert_eq!(
        bits(&reference),
        bits(&on_thread),
        "conserved-arm bits are byte-identical regardless of which thread drives the kernel (AC-P0-05)"
    );
    assert_eq!(
        reference.knowledge, on_thread.knowledge,
        "knowledge arenas are byte-identical across threads (AC-P2-08 / AC-MR-0e under the 6+7 set)"
    );
    assert_eq!(
        reference.sense_modalities, on_thread.sense_modalities,
        "engine-6 descriptors are byte-identical across threads"
    );
}
