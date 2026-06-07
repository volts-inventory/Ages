//! M5-DEEPEN (P3-DEEPEN) MULTI-CIV DETERMINISM ARM — task `P3D-HARNESS-MULTICIV` (Wave 3, finding
//! F-M5-8). The standing determinism arms (`p3_multi_civ.rs`, `p3_engine_set.rs`) predate the
//! M5-DEEPEN wave and assert byte-identity over the ORIGINAL P3 surface (conserved arms + `civ_state` +
//! belief / tech / inheritance / knowledge); none of them exercise the DEEPENED non-conserved SoA the
//! deepening engines now write (L57): the per-(cell, civ) `influence` field, the per-civ `collapse`
//! scalars, the per-civ-pair `standing_relations` matrix, the per-(cell, civ) `dogmatism_accumulator`,
//! and the `belief_disposition` + `survival_lift` driver bands. THIS arm closes that gap end-to-end
//! through the LIVE twelve-engine set ([`ages_engines::full_p3_set`]) on a hand-seeded MULTI-CIV
//! (`n_civ >= 2`) world driven far enough that the deepened mechanics actually FIRE — a civ collapses
//! (writing non-`EMPTY` `collapse` scalars), influence advances a frontier, standing-relations + the
//! dogmatism accumulator move off genesis-neutral. SPEC AC-P3-02 / NF-1; DECISIONS D-041 (the R2 scope
//! ruling) + D-044; LEARNINGS §K / L51 / L53 / L57 / L60 / L61 / L63.
//!
//! # The AC-P3-02 contract on the DEEPENED fields (D-041 R2)
//!
//! AC-P3-02 — "multi-civ resolution is invariant to nothing BUT the stable civ index and stable cell
//! order" — is an EXCLUSION clause (D-041 R2): it PERMITS dependence on the stable civ index / cell
//! order and FORBIDS dependence on everything else (HashMap / registration / address / iteration /
//! thread order, FP reassociation — NF-1's nondeterminism set). The realized contract on the deepened
//! state is therefore:
//!
//! 1. **(a) Determinism (NF-1):** same build + seed + world ⇒ BYTE-IDENTICAL committed deepened
//!    surface across repeat runs — `influence` (`[u8]`), `collapse` (the per-civ `CollapseScalar` with
//!    its `severity` / `survivor_fraction` / `final_population` bands + the ranked `[PressureKind; N]`
//!    vector), `dogmatism_accumulator` (`[u8]`), `standing_relations` (`[u8]`), and the
//!    `belief_disposition` + `survival_lift` driver bands — alongside the original P3 surface.
//! 2. **(b) Civ-index permutation oracle (content-equivariant regime, D-041(A), L53):** relabel the
//!    civ indices (the per-civ `civ_state` + `collapse` CONTENT and the matching home-cell resources)
//!    by σ before the run, run ONE committed step, map back through σ, and assert byte-identity with
//!    the canonical-order run. This proves the deepened civ-layer outputs depend ONLY on the STABLE
//!    INDEX, not on registration / iteration / HashMap order. Per L53 this is SCOPED to ONE committed
//!    step (a many-step full-set run injects cell-keyed physics-draw divergence into the resolution
//!    input — cell order is a permitted dependence axis, NOT equivariance), and to the civ-layer
//!    OUTPUT (`civ_state` + `collapse` content), the content-deterministic facets D-041(A) requires.
//! 3. **NON-VACUITY — the "same world, FEWER engines" discriminator (§J / L55):** dropping the four
//!    P3 social-layer engines (ids 9..12) from the set leaves the deepened social SoA at GENESIS (all
//!    `EMPTY` / neutral) — proving the deepened fields are genuinely WRITTEN by the social layer and the
//!    byte-identity asserts above are not a frozen-state match. This is the §J discriminator — "same
//!    world, FEWER engines" — NOT a flat world (the lower-half physics still evolves the conserved
//!    arms; only the social-layer SoA must stay at genesis).
//!
//! # Honest scope (D-001 / D-008 / D-041 / L53)
//!
//! Single-BUILD determinism (NF-1 is scoped per build/platform/version). A small reduced grid keeps the
//! arm fast. The committed `WorldState` IS the substantive deepened multi-civ result; the NDJSON record
//! path (`ages_cli::run::run_to_bytes`) is genesis-seeded from a bare seed only and CANNOT project a
//! hand-seeded multi-civ world, so byte-identity is asserted on the committed `WorldState` (the same
//! artifact the sibling `p3_multi_civ.rs` arm proves).
#![forbid(unsafe_code)]
// Bit-repro / byte-identity checks use `to_bits()` exact compares (the NF-1 contract — the sibling
// determinism arms do too).
#![allow(clippy::float_cmp)]
// Domain jargon (AC-P3-*, NF-*, D-0*, SoA, n_civ, σ, full_p3_set, dogmatism, F-M5-*) reads better
// unbackticked in the module / item docs (the §D doc-heavy precedent — each integration file is its
// own crate root).
#![allow(clippy::doc_markdown)]

use ages_engine::{step_with, EngineSet, RunCtx};
use ages_engines::{
    full_p3_set, ClimateEngine, GeologyDeepEngine, GeologySurfaceEngine, InteriorEngine,
    LifeEngine, ScienceEngine, SensesMindsEngine, StarEngine,
};
use ages_schedule::{EpochClass, Schedule};
use ages_world::{
    CivBand, CivPhase, CivState, ClimateMode, CollapseScalar, DriverBand, DynamoState, Invariant,
    SurvivalLift, WorldState, STANDING_RELATIONS_NEUTRAL,
};

/// Lineage slot indices (match the Life / Civ engines' frozen layout — `LIVE_SLOT` is the standing
/// live cohort, `SEED_SLOT` a large reproduction reservoir).
const LIVE_SLOT: usize = 0;
const SEED_SLOT: usize = 1;

/// A catastrophe-free multi-civ hand-seed under which the full P3 set stays closure-clean over the span.
const DEEPEN_SEED: u64 = 0x5c11_8b3d_42a9_07e1;

/// The committed macro steps the run spans — long enough that the collapse civ travels Mature →
/// Collapsing → Succeeded (writing `collapse` scalars) AND the leaky accumulators (influence / standing
/// / dogmatism) advance off genesis.
const STEPS: u64 = 8;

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

/// Seed a paired Phosphorus move (cell `from` → cell `to`) at genesis (the conserved-sum-neutral
/// `transfer_arm` seeder; the source ends lower, the sink higher, total invariant — §C).
fn seed_nutrient(ws: &mut WorldState, into_cell: usize, from_cell: usize, amount: f64) {
    ws.with_reservoirs(|_n, arms| {
        arms.transfer_arm(Invariant::Phosphorus, from_cell, into_cell, amount)
            .expect("seed nutrient (paired transfer)");
    });
}

/// A Mature, fully-developed civ (Advanced bands) — institutions clear the succession band, so a
/// resource-exhaustion collapse travels Mature → Collapsing → Succeeded (writing `collapse` scalars and
/// driving the deepened mechanics). Non-zero `influence_level` so the deepened influence field has a
/// non-trivial frontier to advance (Civ re-derives the coarse level from the field peak — L61).
fn mature_developed() -> CivState {
    CivState {
        institutions: CivBand::Advanced,
        cohesion: CivBand::Advanced,
        complexity: CivBand::Advanced,
        influence_level: 192,
        phase: CivPhase::Mature,
        ..CivState::EMPTY
    }
}

/// A hand-seeded MULTI-CIV deepen world: `n_cells` cells × `n_civ` civilizations (`n_civ >= 2`), each
/// cell carrying a real conserved biosphere (a standing LIVE cohort + a large SEED reservoir via the
/// testonly seeder), clement observable state (so the full set stays catastrophe-free), and a
/// surplus/deficit Phosphorus pattern keyed to the home cells so the cross-civ trade + collapse fire.
///
/// The collapse civ (civ 1, home cell 1) sits on a Phosphorus-EXHAUSTED home cell (cell 0 drains it as
/// its surplus sink) ⇒ a deterministic resource-exhaustion collapse (L51/L55) that persists then
/// succeeds — the mechanism the sibling `p3_integration_closure.rs` arm uses to FIRE the boundary. This
/// makes the deepened `collapse` scalars actually written and the standing-relations / dogmatism /
/// influence accumulators move off genesis.
///
/// `civ v`'s HOME cell is `v % n_cells` (the frozen Civ convention). In the DISTINCT-home regime
/// (`n_civ <= n_cells`) this is a bijection civ ⟷ home cell, so a civ-index permutation σ induces a
/// matched cell permutation — the basis of the (b) oracle.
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
        ws.insolation[c] = 1.0;
        ws.pressure[c] = 1.0;
        ws.heat_flux[c] = 0.6;
        ws.gpp[c] = 0.5;
        ws.manipulator_capability[c] = 0.9;
    }
    // Phosphorus: cell 0 = a healthy surplus EXPORTER (drains cell 1 as its sink ⇒ cell 1 EXHAUSTED, the
    // collapse driver for civ 1's home; cell 2 balances so the conserved sum is invariant — §C/L51).
    seed_nutrient(&mut ws, 0, 1, 60.0);
    // The HETEROGENEOUS civ menu (stable civ index). Every civ Mature/Advanced; civ 1 is the collapse
    // civ (its home cell 1 is Phosphorus-exhausted).
    for v in 0..n_civ {
        if let Some(s) = ws.civ_state.get_mut(v) {
            *s = mature_developed();
        }
    }
    ws
}

/// Drive an EXPLICIT `EngineSet` for `steps` committed macro steps on `prev` with `seed`. The `expect`
/// proves every transition CLOSES conservation (the host returns `Err` on a residual), so a green run is
/// also a conservation smoke.
fn run_with(set: &EngineSet, prev: &WorldState, seed: u64, steps: u64) -> WorldState {
    let mut ws = prev.clone();
    for t in 0..steps {
        let (next, _evs) = step_with(&ws, &schedule(), set, run_ctx(seed, t + 1))
            .unwrap_or_else(|e| panic!("deepen transition {t} must close, got {e:?}"));
        ws = next;
    }
    ws
}

/// Drive the FULL P3 set for `steps` committed macro steps on `prev` with `seed`.
fn run_full(prev: &WorldState, seed: u64, steps: u64) -> WorldState {
    let set = full_p3_set().expect("the full P3 set registers (ids 1..=12 distinct, in range)");
    run_with(&set, prev, seed, steps)
}

/// The P3 set MINUS the four social-layer engines (Belief 9 / Civilizations 10 / Technology 11 /
/// Knowledge 12) — the "FEWER engines" baseline (§J / L55). The lower-half physics (ids 1..8) still
/// evolves the conserved arms + the knowledge arenas, so this is NOT a flat world — but NONE of the
/// deepened social SoA writers are present, so the deepened fields must stay at GENESIS.
fn p3_set_lower_half() -> EngineSet {
    EngineSet::new()
        .register(StarEngine::new())
        .and_then(|s| s.register(InteriorEngine::new()))
        .and_then(|s| s.register(ClimateEngine::new()))
        .and_then(|s| s.register(GeologyDeepEngine::new()))
        .and_then(|s| s.register(GeologySurfaceEngine::new()))
        .and_then(|s| s.register(LifeEngine::new()))
        .and_then(|s| s.register(SensesMindsEngine::new()))
        .and_then(|s| s.register(ScienceEngine::new()))
        .expect("the lower-half set registers (ids 1..=8 distinct, in range)")
}

/// The deepened non-conserved SoA surface as one owned snapshot — the byte-identity surface this arm
/// OWNS (DISTINCT from the original P3 surface the sibling `p3_multi_civ.rs` covers): the three `u8` SoA
/// (`influence` / `dogmatism_accumulator` / `standing_relations`), the per-civ `CollapseScalar` vector,
/// and the two driver-band vectors (`belief_disposition` / `survival_lift`). A named alias keeps the
/// 6-tuple under the `type_complexity` lint (the §D test pattern).
type DeepenSurface = (
    Vec<u8>,
    Vec<u8>,
    Vec<u8>,
    Vec<CollapseScalar>,
    Vec<DriverBand>,
    Vec<SurvivalLift>,
);

/// Snapshot the deepened non-conserved SoA surface into an owned [`DeepenSurface`] (compared via the
/// elements' derived `PartialEq`).
fn deepen_surface(ws: &WorldState) -> DeepenSurface {
    (
        ws.influence.clone(),
        ws.dogmatism_accumulator.clone(),
        ws.standing_relations.clone(),
        ws.collapse.clone(),
        ws.belief_disposition.clone(),
        ws.survival_lift.clone(),
    )
}

/// Did the deepened mechanics actually FIRE — a civ collapsed (a non-`EMPTY` `collapse` scalar), the
/// influence field advanced a frontier off genesis-zero, the standing-relations matrix moved off
/// genesis-NEUTRAL, OR the dogmatism accumulator advanced? The non-vacuity witness that the byte-identity
/// asserts compare substantial resolved deepened state.
fn deepen_fired(before: &WorldState, after: &WorldState) -> bool {
    let collapse_written = after.collapse.iter().any(|c| *c != CollapseScalar::EMPTY);
    let influence_advanced = before.influence != after.influence;
    let standing_moved = after
        .standing_relations
        .iter()
        .any(|&s| s != STANDING_RELATIONS_NEUTRAL);
    let dogmatism_advanced = before.dogmatism_accumulator != after.dogmatism_accumulator;
    collapse_written || influence_advanced || standing_moved || dogmatism_advanced
}

/// Assert two committed worlds are BYTE-IDENTICAL across the DEEPENED SoA surface. `ctx` labels the arm.
fn assert_deepen_surface_identical(a: &WorldState, b: &WorldState, ctx: &str) {
    assert_eq!(
        a.influence, b.influence,
        "{ctx}: the influence field is byte-identical (NF-1/D-044)"
    );
    assert_eq!(
        a.dogmatism_accumulator, b.dogmatism_accumulator,
        "{ctx}: the dogmatism accumulator is byte-identical (NF-1)"
    );
    assert_eq!(
        a.standing_relations, b.standing_relations,
        "{ctx}: the standing-relations matrix is byte-identical (NF-1)"
    );
    assert_eq!(
        a.collapse, b.collapse,
        "{ctx}: the per-civ collapse scalars are byte-identical (NF-1)"
    );
    assert_eq!(
        a.belief_disposition, b.belief_disposition,
        "{ctx}: the belief-disposition driver bands are byte-identical (NF-1)"
    );
    assert_eq!(
        a.survival_lift, b.survival_lift,
        "{ctx}: the survival-lift driver bands are byte-identical (NF-1)"
    );
}

// =====================================================================================================
// Check (a) — DETERMINISM (NF-1) on the DEEPENED surface: same build + seed + world ⇒ BYTE-IDENTICAL
// committed deepened multi-civ state across repeat runs, INCLUDING the new influence field / collapse
// scalars / dogmatism accumulator / standing relations / belief-disposition + survival-lift drivers.
// NON-VACUOUS: the deepened mechanics genuinely FIRE (a civ collapses / influence advances), so the
// byte-identity below compares substantial resolved deepened state, not a frozen seed.
// =====================================================================================================

#[test]
fn ac_p3_02_deepened_multi_civ_surface_is_byte_identical_on_repeat() {
    let prev = deepen_world(3, 3);

    let a = run_full(&prev, DEEPEN_SEED, STEPS);
    let b = run_full(&prev, DEEPEN_SEED, STEPS);

    // NON-VACUITY: the deepened mechanics genuinely fired over the run.
    assert!(
        deepen_fired(&prev, &a),
        "the deepened mechanics must FIRE (a civ collapses / influence advances / standing moves / \
         dogmatism advances) so the byte-identity asserts compare substantial deepened state"
    );
    // Sharpest single witness: the collapse civ actually wrote a non-EMPTY collapse scalar.
    assert!(
        a.collapse.iter().any(|c| *c != CollapseScalar::EMPTY),
        "the collapse civ must write a non-EMPTY collapse scalar over the run (the deepened collapse \
         mechanic fired — F-M5-5)"
    );

    // THE HEADLINE (NF-1 / AC-P3-02): the deepened SoA surface is bit-for-bit identical across two runs.
    assert_deepen_surface_identical(&a, &b, "repeat-run determinism (NF-1)");
}

// =====================================================================================================
// Check (b) — the CIV-INDEX PERMUTATION ORACLE on the DEEPENED civ-layer outputs (content-equivariant
// regime, D-041(A) / L53). Relabel the per-civ civ_state + collapse CONTENT and the matching home-cell
// resources by σ; run ONE committed step; map back through σ; assert the deepened per-civ OUTPUTS
// (collapse scalars + civ_state) travel with σ. SCOPED to ONE step (a many-step full-set run injects
// cell-keyed physics-draw divergence — cell order is a permitted dependence axis, NOT equivariance,
// L53) and to the content-deterministic civ-layer outputs.
//
// The oracle ACTUALLY PERMUTES (σ = (0 1) is a genuine non-identity transposition); the assertion would
// FAIL if a civ-layer output depended on a `civ_index`-addressed draw rather than committed content
// (the F-M5W2b-C1 defect D-041(A) cured for collapse/succession).
// =====================================================================================================

#[test]
fn ac_p3_02_collapse_scalars_travel_with_the_civ_index_permutation() {
    // σ = (0 1): swap civ 0 ↔ civ 1 (and, since home_cell == civ in the distinct-home regime, the
    // matched cells 0 ↔ 1). A genuine non-identity transposition — the oracle truly permutes.
    let sigma = |i: usize| match i {
        0 => 1,
        1 => 0,
        other => other,
    };
    assert_ne!(
        sigma(0),
        0,
        "the permutation oracle must actually permute (σ is non-identity)"
    );

    // The collapse driver is the EXHAUSTED home cell. Build the canonical world (civ 1 collapses on the
    // exhausted cell 1) and the σ-permuted world (the SAME logical civs at relabelled indices: the
    // collapse civ is now at index 0 on the exhausted cell 0). Building both from the same helper keeps
    // them provably σ-related by construction.
    let build = |collapse_civ: usize, exhausted_cell: usize| -> WorldState {
        let mut ws = WorldState::with_dims(3, 3);
        ws.climate_mode = ClimateMode::Temperate;
        ws.dynamo_state = DynamoState::On;
        for c in 0..3 {
            ws.surface_temp[c] = 1.5;
            ws.radiation_dose[c] = 0.1;
            ws.seed_lineage_population(c, LIVE_SLOT, 100.0);
            ws.seed_lineage_population(c, SEED_SLOT, 1000.0);
            ws.manipulator_capability[c] = 0.9;
        }
        // Drain the collapse civ's home cell to Phosphorus-exhaustion (cell 2 balances). Every other
        // civ stays Mature/Advanced on a non-exhausted home.
        seed_nutrient(&mut ws, 2, exhausted_cell, 60.0);
        for v in 0..3 {
            if let Some(s) = ws.civ_state.get_mut(v) {
                *s = mature_developed();
            }
        }
        // The collapse civ is fully developed too (Advanced ⇒ travels Collapsing → Succeeded); its home
        // exhaustion is the only differentiator. (`collapse_civ` only documents which index that is.)
        let _ = collapse_civ;
        ws
    };

    let canonical = build(1, 1); // collapse civ at index 1, home cell 1 exhausted
    let permuted = build(0, 0); // collapse civ at index 0 (= σ(1)), home cell 0 (= σ(1)) exhausted

    // The two worlds are σ-related by construction: the civ_state content is identical on every index
    // (all Mature/Advanced), and the exhausted cell is at σ(1)=0 in `permuted` vs 1 in `canonical`.
    for v in 0..3 {
        assert_eq!(
            canonical.civ_state[v],
            permuted.civ_state[sigma(v)],
            "the σ-permuted world relabels civ content by σ (civ_state)"
        );
    }

    let a = run_full(&canonical, DEEPEN_SEED, 1);
    let b = run_full(&permuted, DEEPEN_SEED, 1);

    // NON-VACUITY: the collapse civ ACTUALLY collapsed this step (a non-EMPTY collapse scalar landed on
    // the collapse index in the canonical run), so the equivariance below compares substantial state.
    assert!(
        a.collapse[1] != CollapseScalar::EMPTY,
        "the canonical collapse civ (index 1) must write a non-EMPTY collapse scalar in one step — the \
         oracle bites"
    );

    // THE ORACLE (D-041(A) / L53), SCOPED to the CONTENT-DETERMINISTIC facets of the collapse scalar.
    // A collapse scalar's `severity` + ranked `pressures` vector are pure functions of the civ's
    // qualitative stress/resilience assessment (`assess` — the bands), NOT a `civ_index`-addressed draw,
    // so they FOLLOW the relabel: a.collapse[i].severity == b.collapse[σ(i)].severity (and likewise
    // pressures). (If they depended on a civ_index draw, the collapse civ at index 1 canonically vs index
    // 0 permuted would resolve DIFFERENTLY — this would FAIL; that is the F-M5W2b-C1 defect D-041(A)
    // cured.) The HONEST CELL-ORDER CARVE (D-041 R2 / L53): `final_population` + `survivor_fraction` read
    // the conserved Life reservoir at the civ's HOME CELL, and the per-cell physics (ids 1..8) is keyed by
    // the RAW cell_index (AC-P0-04) — so those two cell-coupled bands are NOT civ-index-equivariant BY
    // DESIGN (cell order is the one axis the resolution MAY depend on). We therefore assert equivariance
    // on the content-deterministic facets only, and document the carve rather than dodge it.
    for i in 0..3 {
        assert_eq!(
            a.collapse[i].severity,
            b.collapse[sigma(i)].severity,
            "collapse[{i}].severity (canonical) == the σ-permuted run's collapse[{}].severity \
             (content-deterministic, AC-P3-02 / D-041(A))",
            sigma(i)
        );
        assert_eq!(
            a.collapse[i].pressures,
            b.collapse[sigma(i)].pressures,
            "collapse[{i}].pressures (canonical) == the σ-permuted run's collapse[{}].pressures \
             (content-deterministic ranked vector, AC-P3-02 / D-041(A))",
            sigma(i)
        );
    }
    // The per-civ civ_state OUTPUT travels with σ — the same content-equivariance the sibling
    // `p3_multi_civ.rs` check (b) proves for the original surface, here re-proven through the DEEPENED
    // collapse path (the civ collapsed → succeeded this step). SCOPED to the CONTENT-DETERMINISTIC facets:
    // institutions / cohesion / complexity / influence_level / phase / founding_tick are pure functions of
    // the civ's qualitative content carried BY THE STABLE CIV INDEX (the founding tick is the committed
    // macro-tick, cell-independent), so they follow the relabel. The two CIV-RENDER-SCALARS bands
    // `surplus_reserve` (home-cell resource status) + `life_expectancy` (claimed-cell mortality) read
    // CELL-keyed committed state, and the per-cell physics (ids 1..8) is keyed by the RAW cell_index
    // (AC-P0-04) — so under σ (which permutes civ index AND home cell in the distinct-home regime) they
    // resolve over physically-distinct cells and are NOT civ-index-equivariant BY DESIGN (the D-041 R2 /
    // L64 cell-order carve, identical to `collapse.final_population` / `survivor_fraction` above). We assert
    // σ-equivariance on the content-deterministic facets and document the carve rather than dodge it; the
    // full-`CivState` same-seed BYTE-identity (the distinct NF-1 invariant) is proven separately by the
    // sibling `harness/determinism/tests/p3_multi_civ.rs`'s
    // `ac_p3_02_multi_civ_result_is_byte_identical_on_repeat`, which asserts `a.civ_state == b.civ_state`
    // over the full descriptor (this file's `ac_p3_02_deepened_multi_civ_surface_is_byte_identical_on_repeat`
    // covers only the deepened SoA surface — `DeepenSurface` does NOT include `civ_state`).
    for i in 0..3 {
        let (ca, cb) = (a.civ_state[i], b.civ_state[sigma(i)]);
        assert_eq!(
            ca.institutions, cb.institutions,
            "civ_state[{i}].institutions travels with σ (AC-P3-02 / D-041(A))"
        );
        assert_eq!(
            ca.cohesion, cb.cohesion,
            "civ_state[{i}].cohesion travels with σ"
        );
        assert_eq!(
            ca.complexity, cb.complexity,
            "civ_state[{i}].complexity travels with σ"
        );
        assert_eq!(
            ca.influence_level, cb.influence_level,
            "civ_state[{i}].influence_level travels with σ"
        );
        assert_eq!(ca.phase, cb.phase, "civ_state[{i}].phase travels with σ");
        assert_eq!(
            ca.founding_tick, cb.founding_tick,
            "civ_state[{i}].founding_tick (the committed macro-tick, cell-independent) travels with σ"
        );
    }
}

// =====================================================================================================
// NON-VACUITY — the "same world, FEWER engines" discriminator (§J / L55). Dropping the four P3 social-
// layer engines (ids 9..12) from the set leaves the deepened social SoA at GENESIS (all EMPTY/neutral)
// — proving the deepened fields are genuinely WRITTEN by the social layer (so the byte-identity asserts
// above are not a frozen-state match). This is "same world, FEWER engines" — NOT a flat world: the
// lower-half physics still evolves the conserved arms; only the deepened social SoA must stay at genesis.
// =====================================================================================================

#[test]
fn deepened_social_soa_stays_at_genesis_under_the_fewer_engine_baseline() {
    let prev = deepen_world(3, 3);
    let genesis = prev.clone();

    // FULL set: the deepened mechanics fire (the positive control).
    let full = run_full(&prev, DEEPEN_SEED, STEPS);
    assert!(
        deepen_fired(&genesis, &full),
        "under the FULL set the deepened mechanics must fire (the positive control)"
    );
    assert!(
        full.collapse.iter().any(|c| *c != CollapseScalar::EMPTY),
        "under the FULL set the collapse civ writes a non-EMPTY collapse scalar (positive control)"
    );

    // FEWER engines (ids 1..8): NONE of the deepened social-layer writers are present.
    let baseline = run_with(&p3_set_lower_half(), &prev, DEEPEN_SEED, STEPS);

    // NOT A FLAT WORLD: the lower-half physics genuinely evolved the conserved arms (so the discriminator
    // is the §J "same world, FEWER engines", not a degenerate frozen state).
    let conserved_bits = |ws: &WorldState| -> Vec<u64> {
        ws.conserved_arm_magnitudes()
            .iter()
            .flat_map(|(_, arms)| arms.iter().map(|v| v.to_bits()))
            .collect()
    };
    assert_ne!(
        conserved_bits(&baseline),
        conserved_bits(&genesis),
        "the FEWER-engine baseline must EVOLVE the conserved arms (it is NOT a flat world — §J)"
    );

    // THE DISCRIMINATOR: with the social-layer engines DROPPED, the deepened social SoA stays exactly at
    // GENESIS — every influence byte 0, every collapse scalar EMPTY, standing relations all NEUTRAL, the
    // dogmatism accumulator unchanged, the driver bands all EMPTY. This proves the social layer is what
    // WRITES the deepened fields (the full-set byte-identity above is a substantive, not vacuous, claim).
    assert_eq!(
        baseline.influence, genesis.influence,
        "FEWER engines: the influence field stays at genesis (no Civ engine to advance it)"
    );
    assert!(
        baseline.influence.iter().all(|&v| v == 0),
        "FEWER engines: the influence field is all-zero genesis"
    );
    assert_eq!(
        baseline.collapse, genesis.collapse,
        "FEWER engines: the collapse scalars stay EMPTY (no Civ engine to write them at collapse)"
    );
    assert!(
        baseline
            .collapse
            .iter()
            .all(|c| *c == CollapseScalar::EMPTY),
        "FEWER engines: every collapse scalar is EMPTY genesis"
    );
    assert_eq!(
        baseline.standing_relations, genesis.standing_relations,
        "FEWER engines: standing relations stay at genesis-NEUTRAL (no Civ engine to accumulate)"
    );
    assert!(
        baseline
            .standing_relations
            .iter()
            .all(|&s| s == STANDING_RELATIONS_NEUTRAL),
        "FEWER engines: standing relations are all genesis-NEUTRAL"
    );
    assert_eq!(
        baseline.dogmatism_accumulator, genesis.dogmatism_accumulator,
        "FEWER engines: the dogmatism accumulator stays at genesis (no Belief engine to advance it)"
    );
    assert_eq!(
        baseline.belief_disposition, genesis.belief_disposition,
        "FEWER engines: the belief-disposition driver bands stay EMPTY genesis (no Belief engine)"
    );
    assert!(
        baseline
            .belief_disposition
            .iter()
            .all(|&b| b == DriverBand::None),
        "FEWER engines: belief-disposition bands are all None genesis"
    );
    assert_eq!(
        baseline.survival_lift, genesis.survival_lift,
        "FEWER engines: the survival-lift driver bands stay EMPTY genesis (no Technology engine)"
    );
    assert!(
        baseline
            .survival_lift
            .iter()
            .all(|&s| s == SurvivalLift::EMPTY),
        "FEWER engines: survival-lift bands are all EMPTY genesis"
    );

    // And the FULL set DID move at least one of these off genesis (the differ-from-baseline teeth): the
    // deepened social SoA under the full set is NOT byte-identical to the fewer-engine baseline.
    let full_deepen = deepen_surface(&full);
    let base_deepen = deepen_surface(&baseline);
    assert_ne!(
        full_deepen, base_deepen,
        "the FULL set's deepened social SoA must DIFFER from the fewer-engine baseline (the social \
         layer genuinely wrote the deepened fields — the discriminator has teeth)"
    );
}

// =====================================================================================================
// Check 0 — the full twelve-engine P3 set assembles with NO id collision (D-039 / NF-1) AND the lower-
// half baseline assembles. A clean assembly is the proof; pinned explicitly so a regression is loud.
// =====================================================================================================

#[test]
fn the_full_and_fewer_engine_sets_assemble_without_collision() {
    let _full = full_p3_set().expect("the full P3 set registers (ids 1..=12 distinct, in range)");
    let _lower = p3_set_lower_half();
}
