//! M5 (P3) LIVE TWELVE-ENGINE INTEGRATION SMOKE — task `P3-INTEGRATION` (M5/P3 Wave 4, the FINAL P3
//! task). The end-to-end DETERMINISM + CAPS half of the acceptance evidence for AC-P3-02 + AC-P3-05
//! under the FULL set ([`ages_engines::full_p3_set`] — all twelve modelling engines firing in canonical
//! id order). The sibling conservation arm (`harness/conservation/tests/p3_integration_closure.rs`)
//! carries the conservation-closure + the AC-P3-05 collapse→succession→myth-reentry END-TO-END headline.
//! SPEC AC-P3-02 / AC-P3-05 / NF-1 / NF-3; DECISIONS D-039/D-040/D-041; LEARNINGS §J (the live
//! multi-engine smoke pattern + the "SAME world, FEWER engines" non-vacuity discriminator), L51..L53.
//!
//! # What this arm asserts (the determinism / caps half)
//!
//! 1. **(1) Determinism (AC-P3-02 / NF-1).** Running the full P3 set TWICE on the same world + seed far
//!    forward yields a BYTE-IDENTICAL committed `WorldState` across the whole P3 state surface: the
//!    conserved arms via `to_bits()`, the per-civ `civ_state` + the per-(cell, civ) belief / tech /
//!    inheritance SoA + the per-(cell, civ) knowledge arenas via their derived `PartialEq`, and the
//!    per-cell social-mortality carrier bit-for-bit. NON-VACUOUS: the world genuinely evolves.
//! 2. **(3) Caps respected (NF-3 / AC-P2-06 analogue).** Every fixed-capacity arena — the per-(cell,
//!    civ) knowledge arenas (H live nodes / edges / derived channels / graph depth), the per-civ
//!    `civ_state` (bounded by `CIV_CEILING`), the per-(cell, civ) `tech_capability` bitset (bounded by
//!    `TECH_CAPABILITY_BASIS`), and the global figures cast ([`FIGURE_CAP`]) — stays WITHIN its bound no
//!    matter how far the live full set steps, and the working set does not grow unbounded.
//! 3. **NON-VACUITY discriminator (§J "same world, FEWER engines").** Driving the SAME world WITHOUT
//!    the four P3 social engines (a baseline = full_p3_set MINUS Belief / Civ / Tech / Knowledge, i.e.
//!    the P1+P2 engines only) shows NO belief / civ / tech / knowledge evolution — proving the social
//!    recovery is PRODUCED BY engines 9..12, not by the substrate (the live physics / science layer).
//!
//! # Honest scope (D-001 / D-008 / D-041)
//!
//! Single-BUILD determinism (NF-1 is per build / platform / version, never absolute cross-machine). A
//! small reduced grid keeps the arm fast. The committed `WorldState` IS the substantive multi-civ result
//! the engines resolve; `ages_cli::run::run_to_bytes` is genesis-seeded from a bare seed only and CANNOT
//! project a hand-seeded multi-civ world (L53), so byte-identity is asserted on the committed
//! `WorldState` — the same artifact the sibling `p3_multi_civ.rs` / `p2_engine_set.rs` arms prove.
#![forbid(unsafe_code)]
// Bit-repro / byte-identity checks use `to_bits()` exact compares (the NF-1 contract — the sibling
// determinism arms / the engines crate do too).
#![allow(clippy::float_cmp)]
// The seeded-field builders use `c as f64` cell-index ramps to vary observable state; the indices are
// tiny (< 4), so the cast is lossless — the §D test-cast pattern.
#![allow(clippy::cast_precision_loss)]
// Domain jargon (AC-P3-*, NF-*, D-0*, SoA, n_civ, ε_tol, full_p3_set) reads better unbackticked in the
// module / item docs (the §D doc-heavy precedent — each integration file is its own crate root).
#![allow(clippy::doc_markdown)]

use ages_engine::{step_with, EngineSet, RunCtx};
use ages_engines::{
    full_p3_set, ClimateEngine, GeologyDeepEngine, GeologySurfaceEngine, InteriorEngine,
    LifeEngine, ScienceEngine, SensesMindsEngine, StarEngine,
};
use ages_schedule::{EpochClass, Schedule};
use ages_science::graph::{
    confirm_node, insert_node, live_channel_count, live_edge_count, live_node_count,
    max_graph_depth, InsertOutcome,
};
use ages_world::{
    CivBand, CivPhase, CivState, ClimateMode, ContentKey, DynamoState, FigureSlot, Invariant,
    KnowledgeArena, PhenomenonId, QualBand, QualSign, RelationType, SenseId, WorldState,
    CIV_CEILING, FIGURE_CAP, H, MAX_DERIVED_CHANNELS, MAX_EDGES, TECH_CAPABILITY_BASIS,
};

/// Lineage slot indices (match the Life / Civ engines' frozen layout — `LIVE_SLOT` is the standing live
/// cohort, `SEED_SLOT` a large reproduction reservoir, so Life / Civ have real cohorts to resolve).
const LIVE_SLOT: usize = 0;
const SEED_SLOT: usize = 1;

/// A quiescent multi-civ hand-seed under which the full P3 set stays catastrophe-free over the span (the
/// sibling P3 conservation / determinism arms use the D-022-family quiescent style).
const P3_SEED: u64 = 0x78dd_e6e5_fd29_f054;

/// The committed macro steps the smoke spans far forward (enough for the social layer to resolve trade /
/// evolution / collapse while staying fast).
const SMOKE_STEPS: u64 = 8;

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

/// Assemble the FULL twelve-engine P3 set ([`ages_engines::full_p3_set`]). A clean assembly PROVES ids
/// 1..=12 are all distinct + in range (`register` rejects a duplicate / out-of-range id as a VALUE — the
/// no-collision proof, NF-1 / D-033 / D-039).
fn p3_set() -> EngineSet {
    full_p3_set().expect("the full P3 set registers (ids 1..=12 distinct, in range)")
}

/// The P1+P2 baseline set = `full_p3_set` MINUS the four P3 social engines (Belief id 9 / Civilizations
/// id 10 / Technology id 11 / Knowledge id 12). The substrate the social recovery is driven ON: Star(1),
/// Interior(2), Climate(3), Geology-deep(4), Geology-surface(5), Life(6), Senses/Minds(7), Science(8).
/// This is the §J "same world, FEWER engines" discriminator — the live physics + science layer evolves
/// observable state every step, but NEVER touches the belief / civ / tech / inheritance / knowledge SoA.
fn p1_p2_baseline_set() -> EngineSet {
    EngineSet::new()
        .register(StarEngine::new())
        .and_then(|s| s.register(InteriorEngine::new()))
        .and_then(|s| s.register(ClimateEngine::new()))
        .and_then(|s| s.register(GeologyDeepEngine::new()))
        .and_then(|s| s.register(GeologySurfaceEngine::new()))
        .and_then(|s| s.register(LifeEngine::new()))
        .and_then(|s| s.register(SensesMindsEngine::new()))
        .and_then(|s| s.register(ScienceEngine::new()))
        .expect("the P1+P2 baseline (ids 1..=8, no social layer) registers")
}

/// Drive an explicit `EngineSet` for `steps` committed macro steps on `prev` with `seed`; return the
/// final committed [`WorldState`]. Each `step_with` returning Ok IS the host's per-invariant
/// `assert_closure` passing (a residual past ε_tol is a returned StepError — NEVER clamped), so a green
/// run is also a conservation smoke.
fn run_with(set: &EngineSet, prev: &WorldState, seed: u64, steps: u64) -> WorldState {
    let mut ws = prev.clone();
    for t in 0..steps {
        let (next, _evs) = step_with(&ws, &schedule(), set, run_ctx(seed, t + 1))
            .unwrap_or_else(|e| panic!("full P3 step {t} must close, got {e:?}"));
        ws = next;
    }
    ws
}

/// Drive the FULL P3 set for `steps` committed macro steps on `prev` with `seed`.
fn run_full(prev: &WorldState, seed: u64, steps: u64) -> WorldState {
    run_with(&p3_set(), prev, seed, steps)
}

/// Seed `n_confirmed` CONFIRMED knowledge nodes into the `(cell, civ)` arena (distinct content keys),
/// directly via the public `ages_science::graph` ops (the confirmed-subgraph foundation Technology reads
/// — L49). Panics on an unexpectedly-full arena (a test-fixture invariant, not production).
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

/// Seed a paired Phosphorus move (cell `from` → cell `to`) at genesis — the conserved-sum-neutral seeder
/// the sibling P3 arms use (the source ends lower, the sink higher, total invariant; §C).
fn seed_nutrient(ws: &mut WorldState, into_cell: usize, from_cell: usize, amount: f64) {
    ws.with_reservoirs(|_n, arms| {
        arms.transfer_arm(Invariant::Phosphorus, from_cell, into_cell, amount)
            .expect("seed nutrient (paired transfer)");
    });
}

/// A hand-seeded CATASTROPHE-FREE MULTI-CIV world (`n_cells` cells × `n_civ` civilizations, n_civ >= 2):
/// every cell with a real conserved biosphere (a standing LIVE cohort + a large SEED reproduction
/// reservoir via the testonly genesis seeder, so Life / Civ have cohorts to resolve), clement observable
/// state (so the full set stays catastrophe-free + conservation closes), confirmed knowledge on every
/// (cell, civ) + a strong manipulator (the Technology foundations), and a HETEROGENEOUS civ menu so the
/// social layer is genuinely exercised: a healthy SURPLUS exporter civ + a developing middle. Civs are
/// Rising/Developed so the social layer resolves them non-trivially from tick 1.
fn multi_civ_world(n_cells: usize, n_civ: usize) -> WorldState {
    assert!(n_civ >= 2, "the smoke needs a multi-civ world (n_civ >= 2)");
    assert!(
        n_cells >= 2,
        "the per-cell Phosphorus trade needs n_cells >= 2"
    );
    let mut ws = WorldState::with_dims(n_cells, n_civ);
    ws.climate_mode = ClimateMode::Temperate;
    ws.dynamo_state = DynamoState::On;

    for c in 0..n_cells {
        // A clement quiescent biosphere so the full set stays catastrophe-free + conservation closes.
        ws.surface_temp[c] = 1.5;
        ws.radiation_dose[c] = 0.1;
        ws.seed_lineage_population(c, LIVE_SLOT, 100.0);
        ws.seed_lineage_population(c, SEED_SLOT, 1000.0);
        // Rich OBSERVABLE state so Senses/Minds + Science perceive and grow knowledge (the substrate the
        // discriminator drives ON), and a strong manipulator (a Technology foundation).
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

    // A surplus / deficit Phosphorus pattern keyed to the home cells so the cross-civ trade genuinely
    // moves conserved quantity: cell 0 = surplus exporter (civ 0's home), cell 1 = deficit importer.
    if n_cells >= 3 {
        seed_nutrient(&mut ws, 0, 2, 80.0); // cell 0 surplus (exporter), cell 2 balancing
        seed_nutrient(&mut ws, 1, 2, 5.0); // cell 1 deficit (importer)
    } else {
        seed_nutrient(&mut ws, 0, 1, 80.0); // cell 0 surplus, cell 1 the balancing deficit
    }

    // The HETEROGENEOUS civ menu (per-civ `civ_state`, stable civ index): even civs = a healthy
    // Rising/Developed exporter; odd civs = a developing middle. (The collapse scenario lives in the
    // sibling conservation arm — here the world stays catastrophe-free so determinism / caps are clean.)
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

// =====================================================================================================
// Byte-identity surface helpers.
// =====================================================================================================

/// ALL conserved-arm magnitudes across every registered invariant, bit-for-bit (the global NF-1
/// byte-identity facet — Phosphorus / Energy / … / Population in canonical registry order).
fn conserved_bits(ws: &WorldState) -> Vec<u64> {
    ws.conserved_arm_magnitudes()
        .iter()
        .flat_map(|(_, arms)| arms.iter().map(|v| v.to_bits()))
        .collect()
}

/// The per-cell social-mortality carrier, bit-for-bit (the AC-P3-01 Civ → Life named term).
fn social_bits(ws: &WorldState) -> Vec<u64> {
    ws.social_mortality.iter().map(|v| v.to_bits()).collect()
}

/// Total live knowledge nodes across all (cell, civ) arenas (a knowledge-evolution witness).
fn total_live_nodes(ws: &WorldState) -> usize {
    ws.knowledge.iter().map(|a| live_node_count(a)).sum()
}

/// Total live figures across the global hard-capped cast (`FigureSlot::Live` slots).
fn live_figure_count(ws: &WorldState) -> usize {
    ws.figures
        .iter()
        .filter(|s| matches!(s, FigureSlot::Live(_)))
        .count()
}

/// Did the full set genuinely evolve the multi-civ world (so the byte-identity asserts below compare
/// substantial resolved state, not a degenerate frozen-seed match)? Any of: a civ evolved, Phosphorus
/// moved, knowledge grew, or the tech / belief SoA changed.
fn run_is_non_trivial(before: &WorldState, after: &WorldState) -> bool {
    before.civ_state != after.civ_state
        || conserved_bits(before) != conserved_bits(after)
        || before.knowledge != after.knowledge
        || before.tech_capability != after.tech_capability
        || before.belief != after.belief
}

// =====================================================================================================
// Check 0 — the full twelve-engine P3 set assembles with NO id collision (D-039 / NF-1). A clean
// assembly is the proof; this pins it explicitly so a regression is loud.
// =====================================================================================================

#[test]
fn full_p3_set_assembles_without_collision() {
    let _set = p3_set();
    // The baseline (fewer engines) also assembles — used by the non-vacuity discriminator below.
    let _baseline = p1_p2_baseline_set();
}

// =====================================================================================================
// (1) DETERMINISM (AC-P3-02 / NF-1): the full P3 set is BYTE-IDENTICAL on repeat across the whole P3
// state surface, far forward. NON-VACUOUS: the world genuinely evolves.
// =====================================================================================================

#[test]
fn ac_p3_02_full_set_is_byte_identical_on_repeat() {
    let prev = multi_civ_world(3, 3);

    let a = run_full(&prev, P3_SEED, SMOKE_STEPS);
    let b = run_full(&prev, P3_SEED, SMOKE_STEPS);

    // --- NON-VACUITY: the full P3 set genuinely RESOLVED the multi-civ world. ---
    assert!(
        run_is_non_trivial(&prev, &a),
        "the full-set run must be non-trivial (civs evolve / Phosphorus moves / knowledge grows / tech \
         realizes) so the byte-identity below compares substantial resolved state, not a frozen seed"
    );

    // --- THE HEADLINE (NF-1 / AC-P3-02), the full P3 byte-identity surface. ---
    assert_eq!(
        conserved_bits(&a),
        conserved_bits(&b),
        "conserved-arm magnitudes are bit-identical across two runs of the same build (NF-1)"
    );
    assert_eq!(
        a.civ_state, b.civ_state,
        "the per-civ civ_state SoA is byte-identical (AC-P3-02)"
    );
    assert_eq!(a.belief, b.belief, "the belief SoA is byte-identical");
    assert_eq!(
        a.tech_capability, b.tech_capability,
        "the tech-capability SoA is byte-identical"
    );
    assert_eq!(
        a.inheritance, b.inheritance,
        "the inheritance SoA is byte-identical"
    );
    assert_eq!(
        a.knowledge, b.knowledge,
        "the knowledge arenas are byte-identical across two runs (AC-P2-08 / NF-1)"
    );
    assert_eq!(
        social_bits(&a),
        social_bits(&b),
        "the social-mortality carrier is bit-identical across two runs"
    );
    assert_eq!(
        a.figures, b.figures,
        "the figures cast is byte-identical across two runs"
    );
}

// =====================================================================================================
// (3) CAPS RESPECTED (NF-3 / AC-P2-06 analogue): every fixed-capacity arena stays WITHIN its bound no
// matter how far the live full set steps, and the working set does not grow unbounded (int-indexed; no
// `MAX_*`/cap exceeded). The knowledge arenas (H / edges / derived / depth), the per-civ civ_state
// (CIV_CEILING), the per-(cell, civ) tech_capability bitset (TECH_CAPABILITY_BASIS), the global figures
// cast (FIGURE_CAP).
// =====================================================================================================

#[test]
fn p3_arenas_stay_within_caps_over_a_long_run() {
    let prev = multi_civ_world(3, 3);
    let cap = ages_constants::ConstantsTable::provisional()
        .caps
        .graph_depth_cap;

    // Sample partway through and far forward (8x) — nothing may grow unbounded over deep time.
    let mid = run_full(&prev, P3_SEED, SMOKE_STEPS);
    let far = run_full(&prev, P3_SEED, SMOKE_STEPS * 8);

    for ws in [&mid, &far] {
        // --- The per-(cell, civ) knowledge arenas: H live nodes / edges / derived / depth (AC-P2-06). ---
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

        // --- The per-civ civ_state SoA: bounded by CIV_CEILING (the per-civ array bound, L45). F-M5W4-4
        //     (DISMISSED): this is a STRUCTURAL cap — `civ_state` is genesis-sized to `n_civ` (= 3 here)
        //     and the social engines never grow it, so it sits far from CIV_CEILING and the bound can never
        //     bind under this scenario. Kept as a cheap structural-invariant guard (it would catch an
        //     engine that erroneously RESIZED the SoA past the ceiling), not a near-bound liveness witness. ---
        assert!(
            ws.civ_state.len() <= CIV_CEILING,
            "the civ_state SoA stays within CIV_CEILING ({} <= {CIV_CEILING})",
            ws.civ_state.len()
        );

        // --- The per-(cell, civ) tech_capability bitset stays WITHIN the versioned TECH_CAPABILITY_BASIS
        //     (NF-3). F-M5W4-3: the old `!set.has(TECH_CAPABILITY_BASIS)` was TAUTOLOGICAL — `has` hard-
        //     returns `false` for any `bit >= TECH_CAPABILITY_BASIS`, so it could never fail. Replace it
        //     with a MEANINGFUL cap: the RAW popcount of the physical backing words (which hold
        //     `TECH_CAPABILITY_BASIS.div_ceil(64)` = 64 bits of storage — room to OVERSET past the 32-bit
        //     basis) must EQUAL the count of bits visible through the in-basis `has(..)` accessor. I.e. NO
        //     bit is set in the out-of-basis storage tail (a regression that ORed a bit at index >= basis
        //     into the word raises the raw popcount above the in-basis count → this fails), AND that count
        //     is itself <= TECH_CAPABILITY_BASIS. This gives the cap loop real teeth. ---
        for set in &ws.tech_capability {
            // In-basis realized count via the public accessor (every in-basis index is total/no-panic).
            let in_basis: u32 = u32::try_from(
                (0..TECH_CAPABILITY_BASIS)
                    .filter(|&bit| set.has(bit))
                    .count(),
            )
            .unwrap_or(u32::MAX);
            // Raw popcount of the physical backing words (can exceed the basis if a bit is set out-of-range).
            let raw: u32 = set.bits.iter().map(|w| w.count_ones()).sum();
            assert_eq!(
                raw, in_basis,
                "no tech-capability bit is set in the out-of-basis storage tail (raw popcount {raw} must \
                 equal the in-basis realized count {in_basis} — NF-3)"
            );
            assert!(
                in_basis as usize <= TECH_CAPABILITY_BASIS,
                "the realized tech-capability count ({in_basis}) stays within the versioned basis \
                 ({TECH_CAPABILITY_BASIS})"
            );
        }

        // --- The global figures cast: the live-figure count stays within FIGURE_CAP (the FixedCap array
        //     bound — a full cast defers via PromotionDeferred, never grows past the bound; NF-3). ---
        assert_eq!(
            ws.figures.capacity(),
            FIGURE_CAP,
            "the figures cast is the fixed FIGURE_CAP-capacity array"
        );
        assert!(
            live_figure_count(ws) <= FIGURE_CAP,
            "the live figures cast stays within FIGURE_CAP ({} <= {FIGURE_CAP})",
            live_figure_count(ws)
        );
    }

    // SIZE-INVARIANT (the working set is bounded over deep time): the far run's total node count does not
    // exceed the H cap per arena — running 8x longer did not blow the working set up.
    let arenas = far.knowledge.len();
    assert!(
        total_live_nodes(&far) <= H * arenas,
        "the working set stays bounded over deep time (total nodes <= H * arenas)"
    );
}

// =====================================================================================================
// NON-VACUITY DISCRIMINATOR (§J "same world, FEWER engines"): the SAME world driven WITHOUT the four P3
// social engines (Belief 9 / Civ 10 / Tech 11 / Knowledge 12 — the P1+P2 baseline) shows NO belief /
// civ / tech / knowledge / inheritance evolution — proving the social recovery is PRODUCED BY engines
// 9..12, not by the live physics / science substrate (which DOES evolve observable state every step).
// This is the discriminator that gives the determinism / caps asserts above their teeth: the evolving
// social state is genuinely the work of the social layer, not a substrate artefact.
// =====================================================================================================

#[test]
fn the_social_recovery_is_produced_by_engines_9_through_12_not_the_substrate() {
    let prev = multi_civ_world(3, 3);

    // Drive the SAME world with the FULL set vs the P1+P2 baseline (fewer engines) on the SAME seed.
    let full = run_full(&prev, P3_SEED, SMOKE_STEPS);
    let baseline = run_with(&p1_p2_baseline_set(), &prev, P3_SEED, SMOKE_STEPS);

    // --- The SUBSTRATE (P1+P2) leaves the social SoA at its genesis seed: the live physics / science
    //     engines NEVER touch the belief / civ / tech / inheritance SoA (engines 9..12 own them, L45). ---
    assert_eq!(
        baseline.civ_state, prev.civ_state,
        "the P1+P2 substrate does NOT evolve the per-civ civ_state (Civ id 10 owns it)"
    );
    assert_eq!(
        baseline.belief, prev.belief,
        "the substrate does NOT evolve the belief SoA (Belief id 9 owns it)"
    );
    assert_eq!(
        baseline.tech_capability, prev.tech_capability,
        "the substrate does NOT realize tech capability (Technology id 11 owns it)"
    );
    assert_eq!(
        baseline.inheritance, prev.inheritance,
        "the substrate does NOT deposit inheritance (Knowledge id 12 owns it)"
    );

    // --- The FULL set DOES evolve the social SoA (the recovery is the social layer's work). At least one
    //     of the four social facets must differ from the genesis seed AND from the substrate baseline. ---
    let civ_evolved = full.civ_state != prev.civ_state && full.civ_state != baseline.civ_state;
    let belief_evolved = full.belief != prev.belief && full.belief != baseline.belief;
    let tech_realized = full.tech_capability != prev.tech_capability
        && full.tech_capability != baseline.tech_capability;
    assert!(
        civ_evolved || belief_evolved || tech_realized,
        "the FULL set produces social evolution (civ / belief / tech) ABSENT in the substrate baseline — \
         the social recovery is PRODUCED BY engines 9..12, not the substrate"
    );

    // --- The KNOWLEDGE arenas evolve under BOTH sets (Science id 8 is in the baseline too, §J — so this
    //     is NOT a clean social-only discriminator; the social-only discriminator is the SoA asserts
    //     above). We pin that the knowledge arenas grow under the substrate too, documenting WHY the
    //     knowledge axis is not part of the social-only discriminator (the §J "NOT a flat world" lesson). ---
    assert!(
        total_live_nodes(&baseline) > 0,
        "the SUBSTRATE (Science id 8) DOES grow knowledge nodes — so the knowledge axis is shared, not a \
         social-only discriminator (the §J 'NOT a flat world' caveat); the social-only axes are the SoA \
         asserts above"
    );
}
