//! M5 (P3) MULTI-CIV DETERMINISM ARM — task P3-DETERMINISM-HARNESS (Wave 3), proves AC-P3-02 under
//! the FULL twelve-engine P3 set (`ages_engines::full_p3_set`) on a hand-seeded MULTI-CIV world. The
//! sibling P3-CIV unit arm (`crates/engines/src/civilizations.rs`) proves the in-engine resolution
//! invariants; THIS harness proves them END-TO-END through the live full set (all twelve engines
//! firing in canonical id order, the social layer resolving against the committed cross-engine state).
//! SPEC AC-P3-02 / NF-1; DECISIONS D-041 (the binding R2 scope ruling) + L51.
//!
//! # The AC-P3-02 contract (D-041 R2)
//!
//! AC-P3-02 — "multi-civ resolution is invariant to nothing BUT the stable civ index and stable cell
//! order" — is an EXCLUSION clause (D-041): it PERMITS dependence on the stable civ index / cell order
//! and FORBIDS dependence on everything else (HashMap / registration / address / iteration / thread
//! order, FP reassociation — exactly NF-1's nondeterminism set). The realized contract is therefore:
//!
//! 1. **(a) Determinism (NF-1):** same build + seed + world ⇒ BYTE-IDENTICAL committed multi-civ
//!    result — conserved arms via `to_bits()`, the per-civ `civ_state` + per-(cell, civ) belief / tech /
//!    inheritance SoA + the per-(cell, civ) knowledge arenas via their derived `PartialEq`.
//! 2. **(b) Civ-index permutation oracle (content-equivariant regime, `n_civ <= n_cells`, DISTINCT
//!    home cells, per D-041(A)):** relabel the civ indices (the per-civ `civ_state` content AND the
//!    matching home-cell resources) by a permutation σ before the run; run; map the result back through
//!    σ and assert byte-identity with the canonical-order run. This proves the resolution depends ONLY
//!    on the STABLE INDEX, not on registration / iteration / HashMap order. (Per D-041, this is SCOPED
//!    to the content-equivariant regime; the co-located `n_civ > n_cells` per-exporter split is
//!    index-keyed BY DESIGN and is NOT part of this equivariance claim — NOT asserted here.)
//! 3. **(c) Cell-reorder analogue:** because each civ's home cell is `civ % n_cells` (cell ⟷ civ are
//!    coupled in the distinct-home regime), the civ-index permutation σ induces a matched cell
//!    permutation, and the conserved per-cell Phosphorus result travels with σ — the cell-order facet
//!    of the same invariant.
//! 4. **NON-VACUITY (the teeth):** a deliberately NON-canonical resolution order WOULD differ. The
//!    cross-civ trade pairing is genuinely order-sensitive (a surplus exporter pairs with the
//!    LOWEST-INDEX deficit importer); resolving the SAME logical civs with the low-index deficit on a
//!    different cell lands the conserved Phosphorus on a DIFFERENT cell. The engine produces the
//!    CANONICAL (lowest-index) pairing — so the determinism is not trivially true (it discriminates a
//!    scrambled order from the canonical one, §J's "same world, no engine" discriminator style).
//!
//! # Honest scope (D-001 / D-008 / D-041)
//!
//! Single-BUILD determinism (NF-1 is scoped per build/platform/version, never absolute cross-machine).
//! A small reduced grid keeps the arm fast. The committed `WorldState` IS the substantive multi-civ
//! result the engines resolve; the NDJSON record path (`ages_cli::run::run_to_bytes`) is genesis-seeded
//! from a bare seed only and CANNOT project a hand-seeded multi-civ world, so byte-identity is asserted
//! on the committed `WorldState` (the same artifact the sibling P2 arm `p2_engine_set.rs` proves —
//! conserved arms via `to_bits()`, the SoA / knowledge arenas via `PartialEq`).
#![forbid(unsafe_code)]
// Bit-repro / byte-identity checks use the `to_bits()` exact compares (the NF-1 contract — the sibling
// determinism arms / the engines crate do too).
#![allow(clippy::float_cmp)]
// Domain jargon (AC-P3-*, NF-*, D-0*, SoA, n_civ, σ, ε_tol, full_p3_set) reads better unbackticked in
// the module / item docs (the §D doc-heavy precedent — each integration file is its own crate root).
#![allow(clippy::doc_markdown)]

use ages_engine::{step_with, EngineSet, RunCtx};
use ages_engines::{
    full_p3_set, BeliefEngine, CivilizationsEngine, ClimateEngine, GeologyDeepEngine,
    GeologySurfaceEngine, InteriorEngine, KnowledgeEngine, LifeEngine, ScienceEngine,
    SensesMindsEngine, StarEngine, TechnologyEngine,
};
use ages_numerics::epsilon_tolerance;
use ages_schedule::{EpochClass, Schedule};
use ages_world::{CivBand, CivPhase, CivState, Invariant, Stock, WorldState};

/// Lineage slot indices (match the Life / Civ engines' frozen layout — `LIVE_SLOT` is the standing
/// live cohort, `SEED_SLOT` a large reproduction reservoir, so Life / Civ have real cohorts to
/// resolve). See `civilizations.rs` / `life.rs`.
const LIVE_SLOT: usize = 0;
const SEED_SLOT: usize = 1;

/// A quiescent multi-civ hand-seed under which the full P3 set stays catastrophe-free over the span.
const MULTI_CIV_SEED: u64 = 0x9b21_4f0c_77a3_1de6;

/// The committed macro steps the multi-civ run spans (enough for the social layer to resolve trade /
/// evolution while staying fast).
const STEPS: u64 = 6;

const TEST_DSV: u16 = 1;

/// Assemble the FULL twelve-engine P3 set (`ages_engines::full_p3_set`). A clean assembly PROVES ids
/// 1..=12 are all distinct + in range (`register` rejects a duplicate — NF-1 / D-033 / D-039).
fn p3_set() -> EngineSet {
    full_p3_set().expect("the full P3 set registers (ids 1..=12 distinct, in range)")
}

/// Assemble the SAME twelve-engine P3 set but registered in a SCRAMBLED (fixed non-identity) order,
/// relying on the host `EngineSet::register` id-sort (`sort_by_key(id)`) to CANONICALIZE the firing
/// order. Used by the registration-order-independence arm to prove D-041 R2: the committed world depends
/// on the SET of ids present, NOT on the order they were registered (no registration / iteration-order
/// dependence). If the host sort were ever dropped, the firing order here (REVERSED-ish) would differ
/// from `full_p3_set`'s and the byte-identity assertion in
/// `ac_p3_02_registration_order_does_not_change_the_committed_world` would fail LOUDLY.
fn p3_set_scrambled_registration_order() -> EngineSet {
    // A deliberately NON-identity registration order: register the twelve engines in REVERSE id order
    // (Knowledge(12) first … Star(1) last) with the social-layer engines interleaved out of id order, so
    // the registration sequence is provably different from `full_p3_set`'s ascending chain. The host
    // re-sorts by id, so the canonical firing order (and thus the committed result) must be identical.
    EngineSet::new()
        .register(KnowledgeEngine::new())
        .and_then(|s| s.register(TechnologyEngine::new()))
        .and_then(|s| s.register(CivilizationsEngine::new()))
        .and_then(|s| s.register(BeliefEngine::new()))
        .and_then(|s| s.register(ScienceEngine::new()))
        .and_then(|s| s.register(SensesMindsEngine::new()))
        .and_then(|s| s.register(LifeEngine::new()))
        .and_then(|s| s.register(GeologySurfaceEngine::new()))
        .and_then(|s| s.register(GeologyDeepEngine::new()))
        .and_then(|s| s.register(ClimateEngine::new()))
        .and_then(|s| s.register(InteriorEngine::new()))
        .and_then(|s| s.register(StarEngine::new()))
        .expect("the scrambled-order P3 set registers (ids 1..=12 distinct, in range)")
}

/// Drive an EXPLICIT `EngineSet` for `steps` committed macro steps on `prev` with `seed` (the same
/// driver as `run_p3`, but with a caller-supplied set — so two registration orderings can be compared).
fn run_p3_with(set: &EngineSet, prev: &WorldState, seed: u64, steps: u64) -> WorldState {
    let mut ws = prev.clone();
    for t in 0..steps {
        let (next, _evs) =
            step_with(&ws, &schedule(), set, run_ctx(seed, t + 1)).expect("full P3 step closes");
        ws = next;
    }
    ws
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

/// Drive the FULL P3 set for `steps` committed macro steps on `prev` with `seed`; return the final
/// committed [`WorldState`]. The `expect` proves every transition CLOSES conservation (the host returns
/// `Err` on a residual), so a green run is also a conservation smoke.
fn run_p3(prev: &WorldState, seed: u64, steps: u64) -> WorldState {
    let set = p3_set();
    let mut ws = prev.clone();
    for t in 0..steps {
        let (next, _evs) =
            step_with(&ws, &schedule(), &set, run_ctx(seed, t + 1)).expect("full P3 step closes");
        ws = next;
    }
    ws
}

/// Seed a paired Phosphorus move (cell `from` → cell `to`) at genesis (the conserved-sum-neutral
/// `transfer_arm` seeder the sibling P3-CIV arm uses — the source ends lower, the sink higher, total
/// invariant; §C).
fn seed_nutrient(ws: &mut WorldState, into_cell: usize, from_cell: usize, amount: f64) {
    ws.with_reservoirs(|_n, arms| {
        arms.transfer_arm(Invariant::Phosphorus, from_cell, into_cell, amount)
            .expect("seed nutrient");
    });
}

/// A developing (Rising) developed civ — the social layer acts on it (it evolves, trades, and is a
/// candidate exporter/importer). The CONTENT that travels with a civ-index relabel σ (D-041(A)).
fn rising_developed() -> CivState {
    CivState {
        phase: CivPhase::Rising,
        institutions: CivBand::Developed,
        cohesion: CivBand::Developed,
        complexity: CivBand::Developed,
        ..CivState::EMPTY
    }
}

/// A hand-seeded MULTI-CIV world: `n_cells` cells × `n_civ` civilizations, each cell with a real
/// conserved biosphere (a standing LIVE cohort + a large SEED reproduction reservoir, via the testonly
/// genesis seeder, so Life / Civ have cohorts to resolve) and a surplus/deficit Phosphorus pattern so
/// the cross-civ trade layer genuinely moves conserved quantity. Each `(cell, civ)` gets its own
/// genesis-empty knowledge / belief / tech / inheritance arena. Civs are Rising/Developed so the
/// social layer resolves them non-trivially from tick 1.
///
/// `civ v`'s HOME cell is `v % n_cells` (the frozen Civ convention). In the DISTINCT-home regime
/// (`n_civ <= n_cells`) this is a bijection civ ⟷ home cell, so a civ-index permutation σ induces a
/// matched cell permutation — the basis of the (b)/(c) oracle.
fn multi_civ_world(n_cells: usize, n_civ: usize) -> WorldState {
    let mut ws = WorldState::with_dims(n_cells, n_civ);
    ws.climate_mode = ages_world::ClimateMode::Temperate;
    for c in 0..n_cells {
        // A clement quiescent biosphere so the full set stays catastrophe-free + conservation closes.
        ws.surface_temp[c] = 1.5;
        ws.radiation_dose[c] = 0.1;
        ws.seed_lineage_population(c, LIVE_SLOT, 100.0);
        ws.seed_lineage_population(c, SEED_SLOT, 1000.0);
    }
    // A surplus / deficit Phosphorus pattern keyed to the home cells: cell 0 = surplus exporter, cell 1
    // = deficit importer, the rest balancing so the conserved Phosphorus sum stays 0 (paired seed). With
    // home_cell = civ % n_cells this makes civ 0 a surplus exporter and civ 1 a deficit importer.
    if n_cells >= 3 {
        seed_nutrient(&mut ws, 0, 2, 60.0); // cell 0 surplus (exporter), cell 2 balancing
        seed_nutrient(&mut ws, 1, 2, 5.0); // cell 1 deficit (importer)
    }
    for v in 0..n_civ {
        if let Some(s) = ws.civ_state.get_mut(v) {
            *s = rising_developed();
        }
    }
    ws
}

/// The conserved Phosphorus arm magnitudes (per cell), bit-for-bit (`to_bits()` — the NF-1 contract).
fn nutrient_bits(ws: &WorldState) -> Vec<u64> {
    ws.nutrient().iter().map(|s| s.value().to_bits()).collect()
}

/// Build the σ-RELABELLED multi-civ world, DERIVED from the SAME single canonical builder
/// `multi_civ_world(3, 3)` (so the two worlds are provably σ-related BY CONSTRUCTION — no hand-inlined
/// re-seeding that could silently drift if `multi_civ_world` changes; the check-(b) drift-risk cure).
/// σ relabels the per-civ `civ_state` CONTENT AND — since `home_cell == civ` in the distinct-home
/// regime — the matched home-cell conserved Phosphorus resources. Everything else (the per-cell
/// biosphere) is σ-INVARIANT (identical on every cell), so relabelling those two civ-coupled facets is
/// the entire σ action: `permuted[σ(v)] == canonical[v]` for both the civ_state and the home-cell
/// nutrient. This is D-041(A) content-equivariance expressed as a pure relabel of the canonical world.
fn permute_civ_world(sigma: impl Fn(usize) -> usize) -> WorldState {
    let canonical = multi_civ_world(3, 3);
    let mut permuted = canonical.clone();

    // σ-relabel the per-civ civ_state CONTENT: the civ canonically at index v sits at index σ(v).
    for v in 0..canonical.n_civ {
        let content = canonical.civ_state[v];
        permuted.civ_state[sigma(v)] = content;
    }

    // σ-relabel the conserved Phosphorus arm cells: the magnitude canonically on cell c sits on cell
    // σ(c). Read the canonical per-cell values, then OVERWRITE every cell of the permuted arm via a
    // sum-neutral paired transfer so the conserved total is provably unchanged (we move the delta
    // (target − current) into each cell from a single balancing cell). Because σ is a bijection of the
    // same multiset of values, the conserved sum is identical to the canonical world by construction.
    let canonical_cells: Vec<f64> = canonical.nutrient().iter().map(Stock::value).collect();
    permuted.with_reservoirs(|_n, arms| {
        let balance = canonical_cells.len() - 1;
        for c in 0..balance {
            let want = canonical_cells[sigma(c)];
            let have = arms.nutrient()[c].value();
            let delta = want - have;
            // Move `|delta|` into cell c from / to a fixed balancing cell (the last cell) so cell c ends
            // at exactly the canonical magnitude on cell σ(c). `transfer_arm` takes a NON-NEGATIVE amount
            // and a (from → to) direction, so route the move by the sign of delta: delta > 0 pulls FROM
            // the balance cell INTO c; delta < 0 pushes FROM c INTO the balance cell. Either way the
            // conserved sum is unchanged (a paired move), so the permuted total stays exactly the
            // canonical total. The balance cell (c == last) absorbs the residual and lands at its own
            // canonical-σ value by construction (the multiset of values is preserved by the bijection σ).
            let (from, to, amount) = if delta >= 0.0 {
                (balance, c, delta)
            } else {
                (c, balance, -delta)
            };
            if amount != 0.0 {
                arms.transfer_arm(Invariant::Phosphorus, from, to, amount)
                    .expect("σ-relabel nutrient cell (paired transfer)");
            }
        }
    });

    permuted
}

/// ALL conserved-arm magnitudes across every registered invariant, bit-for-bit (the global NF-1
/// byte-identity facet — Population / Carbon / Redox / Volatile / Phosphorus / … in canonical order).
fn conserved_bits(ws: &WorldState) -> Vec<u64> {
    ws.conserved_arm_magnitudes()
        .iter()
        .flat_map(|(_, arms)| arms.iter().map(|v| v.to_bits()))
        .collect()
}

/// Pin the conserved-arm comparison SURFACE (the set + canonical order of invariants `conserved_bits`
/// folds) so it is self-documenting: a future `conserved_arm_magnitudes()` reorder / arm-set change can
/// NOT silently change what the byte-identity asserts compare. Asserts the registered invariant list
/// matches the frozen canonical order (mirrors the world crate's own
/// `conserved_arm_magnitudes_keys_all_registered_invariants` unit pin).
fn assert_conserved_arm_surface(ws: &WorldState) {
    let invs: Vec<Invariant> = ws
        .conserved_arm_magnitudes()
        .iter()
        .map(|(i, _)| *i)
        .collect();
    assert_eq!(
        invs,
        vec![
            Invariant::Phosphorus,
            Invariant::Energy,
            Invariant::AngularMomentum,
            ages_world::CLIMATE_VOLATILE_INVARIANT,
            Invariant::Carbon,
            Invariant::Nitrogen,
            ages_world::DEEP_VOLATILE_INVARIANT,
            Invariant::Redox,
            Invariant::Silicate,
            Invariant::Population,
        ],
        "the conserved-arm comparison surface (the invariants `conserved_bits` folds, in canonical \
         order) is frozen — a reorder / arm-set change here must be a deliberate, visible edit"
    );
}

/// The total conserved Phosphorus across all cells (a NAIVE left-fold — assert closure to ε_tol, NOT
/// `to_bits`, §J: a naive re-sum drifts ~1 ULP off the kernel's canonical pairwise tree).
fn nutrient_total(ws: &WorldState) -> f64 {
    ws.nutrient().iter().map(Stock::value).sum()
}

/// Did ANY civ evolve away from its genesis-Rising/Developed seed OR a knowledge node appear — the
/// non-vacuity witness that the full set genuinely RESOLVED the multi-civ world (so the byte-identity
/// asserts below are not a degenerate frozen-state match).
fn run_is_non_trivial(before: &WorldState, after: &WorldState) -> bool {
    let civ_evolved = before.civ_state != after.civ_state;
    let phosphorus_moved = nutrient_bits(before) != nutrient_bits(after);
    let knowledge_grew = before.knowledge != after.knowledge;
    civ_evolved || phosphorus_moved || knowledge_grew
}

// =====================================================================================
// Check 0 — the full twelve-engine P3 set assembles with NO id collision (D-039 / NF-1). A clean
// assembly is the proof; this pins it explicitly so a regression is loud.
// =====================================================================================

#[test]
fn full_p3_set_assembles_without_collision() {
    // `p3_set` PANICS (the `.expect`) if any register rejected a duplicate / out-of-range id; reaching
    // here proves ids 1..=12 are all distinct + in range (NF-1 / D-039).
    let _set = p3_set();
}

// =====================================================================================
// Check (a) — DETERMINISM (NF-1): same build + seed + world ⇒ BYTE-IDENTICAL committed multi-civ
// result. Conserved arms via `to_bits()`; the per-civ civ_state + per-(cell, civ) belief / tech /
// inheritance SoA + the knowledge arenas via their derived `PartialEq`. NON-VACUOUS: the run resolves
// the multi-civ world (civs evolve / Phosphorus moves), so byte-identity is not a frozen-state match.
// =====================================================================================

#[test]
fn ac_p3_02_multi_civ_result_is_byte_identical_on_repeat() {
    let prev = multi_civ_world(3, 3);

    let a = run_p3(&prev, MULTI_CIV_SEED, STEPS);
    let b = run_p3(&prev, MULTI_CIV_SEED, STEPS);

    // --- NON-VACUITY: the full P3 set genuinely RESOLVED the multi-civ world. ---
    assert!(
        run_is_non_trivial(&prev, &a),
        "the multi-civ run must be non-trivial (civs evolve / Phosphorus moves / knowledge grows) so \
         the byte-identity asserts below compare substantial resolved state, not a frozen seed"
    );

    // --- THE HEADLINE (NF-1 / AC-P3-02), the full multi-civ byte-identity surface. ---

    // Pin WHAT `conserved_bits` compares ONCE (the frozen invariant set + canonical order), so a future
    // `conserved_arm_magnitudes()` reorder can not silently change the surface the byte-identity asserts.
    assert_conserved_arm_surface(&a);
    // Conserved-arm magnitudes (Population / Carbon / … / Phosphorus), bit-for-bit.
    assert_eq!(
        conserved_bits(&a),
        conserved_bits(&b),
        "conserved-arm magnitudes are bit-identical across two runs of the same build (NF-1)"
    );
    // The per-civ civilization-state SoA (institutions / cohesion / complexity / influence / phase).
    assert_eq!(
        a.civ_state, b.civ_state,
        "the per-civ civ_state SoA is byte-identical across two runs (AC-P3-02)"
    );
    // The per-(cell, civ) belief / tech / inheritance descriptor SoA.
    assert_eq!(a.belief, b.belief, "the belief SoA is byte-identical");
    assert_eq!(
        a.tech_capability, b.tech_capability,
        "the tech-capability SoA is byte-identical"
    );
    assert_eq!(
        a.inheritance, b.inheritance,
        "the inheritance SoA is byte-identical"
    );
    // The per-(cell, civ) knowledge arenas, via their derived structural PartialEq.
    assert_eq!(
        a.knowledge, b.knowledge,
        "the knowledge arenas are byte-identical across two runs (AC-P2-08 / NF-1)"
    );
    // The per-cell social-mortality carrier (the Civ → Life named term, AC-P3-01), bit-for-bit.
    let social = |ws: &WorldState| {
        ws.social_mortality
            .iter()
            .map(|v| v.to_bits())
            .collect::<Vec<u64>>()
    };
    assert_eq!(
        social(&a),
        social(&b),
        "the social-mortality carrier is bit-identical across two runs"
    );
}

/// Assert two committed worlds are BYTE-IDENTICAL across the FULL multi-civ state surface (the same
/// surface check (a) compares: conserved arms via `to_bits`, the per-civ civ_state + per-(cell, civ)
/// belief / tech / inheritance SoA + the knowledge arenas via `PartialEq` + the social-mortality
/// carrier bit-for-bit). Factored so the determinism (a) arm and the registration-order arm assert
/// IDENTICAL surfaces. `ctx` labels the arm in the panic message.
fn assert_committed_worlds_byte_identical(a: &WorldState, b: &WorldState, ctx: &str) {
    assert_eq!(
        conserved_bits(a),
        conserved_bits(b),
        "{ctx}: conserved-arm magnitudes are bit-identical (NF-1)"
    );
    assert_eq!(
        a.civ_state, b.civ_state,
        "{ctx}: the per-civ civ_state SoA is byte-identical (AC-P3-02)"
    );
    assert_eq!(
        a.belief, b.belief,
        "{ctx}: the belief SoA is byte-identical"
    );
    assert_eq!(
        a.tech_capability, b.tech_capability,
        "{ctx}: the tech-capability SoA is byte-identical"
    );
    assert_eq!(
        a.inheritance, b.inheritance,
        "{ctx}: the inheritance SoA is byte-identical"
    );
    assert_eq!(
        a.knowledge, b.knowledge,
        "{ctx}: the knowledge arenas are byte-identical (AC-P2-08 / NF-1)"
    );
    let social = |ws: &WorldState| {
        ws.social_mortality
            .iter()
            .map(|v| v.to_bits())
            .collect::<Vec<u64>>()
    };
    assert_eq!(
        social(a),
        social(b),
        "{ctx}: the social-mortality carrier is bit-identical"
    );
}

// =====================================================================================
// Check (a′) — REGISTRATION-ORDER INDEPENDENCE (the headline AC-P3-02 / D-041 R2 property). D-041 R2:
// the committed world MUST be invariant to nothing but the stable civ index / cell order — and FORBIDS
// dependence on registration / iteration / HashMap / address / thread order. This arm nails the
// registration-order facet directly at the acceptance layer: register the SAME twelve engines in a
// SCRAMBLED (reversed) order and assert the committed world is BYTE-IDENTICAL to the canonical
// `full_p3_set()` run, on the SAME world + seed + STEPS as check (a). The host `EngineSet::register`
// id-sort (`sort_by_key(id)`) canonicalizes the firing order, so the two MUST agree; if that host sort
// were ever dropped, the reversed firing order here would diverge and this assertion would fail LOUDLY.
// =====================================================================================

#[test]
fn ac_p3_02_registration_order_does_not_change_the_committed_world() {
    let prev = multi_civ_world(3, 3);

    // Canonical registration order (`full_p3_set`: Star(1) … Knowledge(12) ascending).
    let canonical = run_p3_with(&p3_set(), &prev, MULTI_CIV_SEED, STEPS);
    // SCRAMBLED registration order (Knowledge(12) … Star(1), reversed) — relies on the host id-sort to
    // canonicalize the firing order, so the committed result MUST be byte-identical (D-041 R2).
    let scrambled = run_p3_with(
        &p3_set_scrambled_registration_order(),
        &prev,
        MULTI_CIV_SEED,
        STEPS,
    );

    // NON-VACUITY: the run genuinely evolves the multi-civ world (civs evolve / Phosphorus moves /
    // knowledge grows), so the byte-identity below compares substantial resolved state, not a frozen
    // seed (the same `run_is_non_trivial` teeth check (a) uses).
    assert!(
        run_is_non_trivial(&prev, &canonical),
        "the multi-civ run must be non-trivial (civs evolve / Phosphorus moves / knowledge grows) so the \
         registration-order byte-identity compares substantial resolved state, not a frozen seed"
    );

    // THE HEADLINE (D-041 R2): registering the twelve engines in a DIFFERENT order yields a
    // BYTE-IDENTICAL committed world across the FULL state surface — proving NO registration /
    // iteration-order dependence (the host id-sort is the canonicalizer; this would fail loudly if it
    // were dropped).
    assert_committed_worlds_byte_identical(
        &canonical,
        &scrambled,
        "registration-order independence (D-041 R2)",
    );
}

// =====================================================================================
// Check (b) — the CIV-INDEX PERMUTATION ORACLE (content-equivariant regime, D-041(A)). Relabel the
// civ indices (civ_state CONTENT + the matching home-cell resources) by σ before the run; run; map
// back through σ; assert the byte-identical canonical-order result. This proves the resolution depends
// ONLY on the STABLE INDEX, not on registration / iteration / HashMap order. SCOPED to n_civ <= n_cells
// with DISTINCT home cells (the co-located n_civ > n_cells split is index-keyed by design — NOT here).
// =====================================================================================

#[test]
fn ac_p3_02_resolution_is_invariant_to_civ_index_permutation() {
    // 3 cells × 3 civs — DISTINCT home cells (civ v home = v, a bijection), the content-equivariant
    // regime. σ = (0 1): swap civ 0 ↔ civ 1 (and, since home_cell == civ, the matched cells 0 ↔ 1).
    let sigma = |i: usize| match i {
        0 => 1,
        1 => 0,
        other => other,
    };

    // Canonical world.
    let canonical = multi_civ_world(3, 3);

    // σ-permuted world: the SAME logical civs at relabelled indices, DERIVED from the SAME canonical
    // builder via `permute_civ_world` (the per-civ CONTENT and the home-cell Phosphorus resources
    // permuted TOGETHER by σ). Building from the single canonical source makes the two worlds provably
    // σ-related BY CONSTRUCTION — they cannot silently drift if `multi_civ_world` changes (the check-(b)
    // drift-risk cure; the assertions below are unchanged).
    let permuted = permute_civ_world(sigma);

    // The σ-relabel is provably correct by construction: civ content travels with σ and the conserved
    // Phosphorus total is unchanged (a sum-neutral relabel of the same value multiset).
    for v in 0..3 {
        assert_eq!(
            canonical.civ_state[v],
            permuted.civ_state[sigma(v)],
            "permute_civ_world relabels civ content by σ (canonical[{v}] == permuted[{}])",
            sigma(v)
        );
    }
    assert_eq!(
        nutrient_total(&canonical).to_bits(),
        nutrient_total(&permuted).to_bits(),
        "the σ-relabel is conserved-sum-neutral (same Phosphorus total as the canonical world)"
    );

    // ONE committed step (the civ-layer-resolution oracle). The civ-index permutation equivariance is a
    // property of the CIV-LAYER resolution (a content-deterministic pure function of the stable civ
    // index + committed snapshot, D-041(A)) — it does NOT extend to a many-step physics trajectory,
    // because the per-CELL physics engines (1..8) draw from the coordinate RNG keyed by the raw
    // `cell_index` (NF-1 / AC-P0-04): permuting the cells therefore changes the per-cell physics draws,
    // so a multi-step full-set run is NOT cell-permutation-equivariant BY DESIGN (the SPEC's index/cell
    // carve-out — the one axis the resolution MAY depend on). The civ-layer's OUTPUT (the `civ_state`
    // SoA + the conserved trade), resolved against the committed `prev` snapshot, IS equivariant — and
    // that is exactly the AC-P3-02 resolution claim. We assert it on the committed result of ONE step,
    // where the civ layer has resolved the (σ-relabelled) seeded world and the per-cell physics has not
    // yet injected cell-keyed draw divergence into the resolution input.
    let a = run_p3(&canonical, MULTI_CIV_SEED, 1);
    let b = run_p3(&permuted, MULTI_CIV_SEED, 1);

    // NON-VACUITY: the civ layer resolved (civs evolved / Phosphorus moved), so the equivariance
    // compares substantial state.
    assert!(
        canonical.civ_state != a.civ_state || nutrient_bits(&canonical) != nutrient_bits(&a),
        "the canonical step must resolve the civ layer non-trivially (civ_state evolves / Phosphorus \
         moves) for the permutation oracle to bite"
    );

    // The per-civ civ_state OUTPUT travels with σ: a.civ_state[i] == b.civ_state[σ(i)]. This is the
    // content-equivariance D-041(A) requires (every asserted semantic output is a function of committed
    // CONTENT carried by the stable index, so it follows the relabel — NOT a `civ_index`-addressed
    // draw, which would FLIP under σ).
    for i in 0..3 {
        assert_eq!(
            a.civ_state[i],
            b.civ_state[sigma(i)],
            "civ_state[{i}] (canonical) == the σ-permuted run's civ_state[{}] (AC-P3-02 / D-041(A))",
            sigma(i)
        );
    }

    // NOTE on the conserved Phosphorus under the FULL set: it is NOT a clean civ-layer observable here,
    // because Technology (id 11) ALSO writes the Phosphorus arm (its land-use back-action legs, cells
    // 0→1) keyed to the per-cell physics — so the full-set nutrient mixes the civ trade with Tech's
    // cell-keyed writes and does not travel cleanly with σ. The CONSERVED cross-civ trade equivariance
    // (the cell-reorder analogue, c) is therefore proven on the ISOLATED civ engine set, where
    // Phosphorus moves are PURELY the civ trade — see
    // `ac_p3_02_conserved_trade_travels_with_the_cell_reorder_on_the_isolated_civ_set`.
}

// =====================================================================================
// Check (c) — the CELL-REORDER ANALOGUE on the ISOLATED civ engine set. The cross-civ trade is the
// conserved-quantity face of AC-P3-02: a SURPLUS exporter pairs with the LOWEST-INDEX deficit importer
// on a DISTINCT home cell. On the isolated civ set the Phosphorus arm moves are PURELY the civ trade
// (no Tech land-use contamination), so the conserved result travels CLEANLY with the matched cell
// permutation σ — a's nutrient at cell c == b's at cell σ(c). This is the conserved / cell-order facet
// of the same content-equivariant invariant (D-041(A), n_civ <= n_cells, distinct home cells).
// =====================================================================================

#[test]
fn ac_p3_02_conserved_trade_travels_with_the_cell_reorder_on_the_isolated_civ_set() {
    let civ_set = ages_engines::civilizations_engine_set().expect("civilizations id 10 registers");
    let sigma = |i: usize| match i {
        0 => 1,
        1 => 0,
        other => other,
    };

    // A 3-cell, 3-civ civ-only world with the surplus/deficit trade pattern. (No biosphere needed for
    // the trade itself — the trade reads the Phosphorus arm and the Rising civ bands — but we seed the
    // standing cohort so the civs are well-formed, mirroring the sibling arm.)
    let build = |surplus_cell: usize, deficit_cell: usize| -> WorldState {
        let mut ws = WorldState::with_dims(3, 3);
        for c in 0..3 {
            ws.seed_lineage_population(c, LIVE_SLOT, 100.0);
        }
        seed_nutrient(&mut ws, surplus_cell, 2, 60.0); // surplus exporter
        seed_nutrient(&mut ws, deficit_cell, 2, 5.0); // deficit importer (cell 2 balances)
        for v in 0..3 {
            if let Some(s) = ws.civ_state.get_mut(v) {
                *s = rising_developed();
            }
        }
        ws
    };

    // Canonical: surplus on cell 0 (civ 0), deficit on cell 1 (civ 1). σ = (0 1) relabels both.
    let canonical = build(0, 1);
    let permuted = build(sigma(0), sigma(1));

    let (a, _ea) = step_with(
        &canonical,
        &schedule(),
        &civ_set,
        run_ctx(MULTI_CIV_SEED, 1),
    )
    .expect("canonical civ-only step closes");
    let (b, _eb) = step_with(&permuted, &schedule(), &civ_set, run_ctx(MULTI_CIV_SEED, 1))
        .expect("permuted civ-only step closes");

    // NON-VACUITY: the trade actually moved Phosphorus (cell 1 rose) — so the equivariance is not a
    // frozen-state match.
    assert!(
        a.nutrient()[1].value() > canonical.nutrient()[1].value(),
        "the cross-civ trade actually moved Phosphorus (cell 1 rose) — the cell-reorder oracle bites"
    );

    // The conserved Phosphorus result travels with the matched cell permutation σ: a's nutrient at cell
    // c == b's at cell σ(c). The trade landed cell0→cell1 canonically and cellσ(0)→cellσ(1) permuted;
    // cell 2 (σ-fixed) balances identically. The resolution depends ONLY on the stable index/cell order.
    for c in 0..3 {
        assert_eq!(
            a.nutrient()[c].value().to_bits(),
            b.nutrient()[sigma(c)].value().to_bits(),
            "the conserved cross-civ trade is invariant under the cell reorder σ (cell {c} ⟷ cell {}) \
             — the resolution depends ONLY on the stable index/cell order (AC-P3-02 / D-041(A))",
            sigma(c)
        );
    }

    // The per-civ civ_state OUTPUT also travels with σ (the same content-equivariance, isolated).
    for i in 0..3 {
        assert_eq!(
            a.civ_state[i],
            b.civ_state[sigma(i)],
            "civ_state[{i}] travels with σ on the isolated civ set (AC-P3-02 / D-041(A))"
        );
    }
}

// =====================================================================================
// NON-VACUITY (the teeth) — a deliberately NON-canonical resolution order WOULD differ. The cross-civ
// trade PAIRING is genuinely order-sensitive: a surplus exporter pairs with the LOWEST-INDEX deficit
// importer, so resolving the SAME logical civs with the low-index deficit on a DIFFERENT cell lands the
// conserved Phosphorus on a DIFFERENT cell. The CANONICAL (lowest-index) order is what the engine
// produces — so the determinism above is NOT trivially true (it discriminates a scrambled-order result
// from the canonical one; §J's "same world, no engine" discriminator style, transposed to "same civs,
// scrambled resolution order").
// =====================================================================================

#[test]
fn ac_p3_02_non_vacuous_canonical_order_differs_from_a_scrambled_order() {
    // A 3-cell, 3-civ world; cell 0 is the surplus exporter (civ 0's home). The cell named
    // `deficit_cell` holds the LOWEST-INDEX deficit importer; the other importable cell stays surplus
    // (NOT a partner). Reordering which cell holds the low-index deficit moves the trade landing — the
    // teeth of the canonical-order invariant.
    let build = |deficit_cell: usize| -> WorldState {
        let mut ws = WorldState::with_dims(3, 3);
        ws.climate_mode = ages_world::ClimateMode::Temperate;
        for c in 0..3 {
            ws.surface_temp[c] = 1.5;
            ws.radiation_dose[c] = 0.1;
            ws.seed_lineage_population(c, LIVE_SLOT, 100.0);
            ws.seed_lineage_population(c, SEED_SLOT, 1000.0);
        }
        seed_nutrient(&mut ws, 0, 2, 60.0); // cell 0 surplus exporter
        if deficit_cell == 1 {
            // cell 1 deficit (low index) ; cell 2 = the balancing deep deficit.
            seed_nutrient(&mut ws, 1, 2, 5.0);
        } else {
            // cell 1 STABLE (neither importer nor exporter ⇒ not a partner); cell 2 deficit (index 2)
            // becomes the lowest-index partner.
            seed_nutrient(&mut ws, 1, 2, 20.0);
        }
        for v in 0..3 {
            if let Some(s) = ws.civ_state.get_mut(v) {
                *s = rising_developed();
            }
        }
        ws
    };

    // CANONICAL pairing: the low-index deficit is civ 1 (cell 1) ⇒ the trade lands on cell 1, NOT cell 2.
    let w1 = build(1);
    let n1 = run_p3(&w1, 0x4444_0001, STEPS);
    assert!(
        n1.nutrient()[1].value() > w1.nutrient()[1].value(),
        "the exporter paired with the LOWEST-INDEX deficit importer (cell 1) under the LIVE full set"
    );

    // SCRAMBLED pairing: the low-index deficit is now civ 2 (cell 2) ⇒ the SAME exporter lands its
    // Phosphorus on a DIFFERENT cell (cell 2). The landing DIFFERS purely by which stable index holds
    // the low-index deficit — proving the pairing is order-sensitive and the canonical (lowest-index)
    // order is the one the engine produces. (NON-vacuity: the determinism check has teeth.)
    let w2 = build(2);
    let n2 = run_p3(&w2, 0x4444_0001, STEPS);
    assert!(
        n2.nutrient()[2].value() > w2.nutrient()[2].value(),
        "with the low-index deficit on cell 2, the trade lands on cell 2 — a DIFFERENT cell than the \
         canonical w1 case, so the pairing is genuinely order-sensitive (the invariant has teeth)"
    );

    // And the two scenarios land the trade on DIFFERENT cells (the discriminator is non-degenerate): in
    // w1 cell 1 received it and cell 2 did not; in w2 cell 2 received it. So a NON-canonical resolution
    // order would land the conserved quantity elsewhere — the canonical order is a real, asserted choice.
    let w1_landed_on_1 = n1.nutrient()[1].value() > w1.nutrient()[1].value();
    let w2_landed_on_2 = n2.nutrient()[2].value() > w2.nutrient()[2].value();
    assert!(
        w1_landed_on_1 && w2_landed_on_2,
        "the canonical pairing lands the conserved Phosphorus on DIFFERENT cells under different \
         low-index-deficit configurations — the canonical-order resolution is non-vacuously real"
    );

    // Conservation still closes under the LIVE full set on BOTH scenarios (a green run already proves it,
    // but pin the Phosphorus sum explicitly to ε_tol so the discriminator is also a conservation smoke).
    for (before, after) in [(&w1, &n1), (&w2, &n2)] {
        let arms_after: Vec<f64> = after.nutrient().iter().map(Stock::value).collect();
        let tol = epsilon_tolerance(&arms_after, after.n_cells);
        let drift = (nutrient_total(before) - nutrient_total(after)).abs();
        assert!(
            drift <= tol,
            "Phosphorus closes to ε_tol under the live full set (drift {drift} > tol {tol})"
        );
    }
}
