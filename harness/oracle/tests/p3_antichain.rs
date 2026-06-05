//! The **road-incomparability antichain ENSEMBLE oracle** (M5/P3 Wave 3, BACKLOG `P3-ANTICHAIN-ORACLE`,
//! grading **AC-P3-03** + **AC-P3-04** / OQ-3).
//!
//! Two complementary halves, in the LEARNINGS §E harness standard (every positive claim paired with a
//! non-vacuity counterexample):
//!
//! 1. **PLANTED-set non-vacuity** — prove the [`ages_harness_oracle::antichain`] GRADER has TEETH: it
//!    REJECTS (a) a dominated set (one ⊇ another), (b) a subset-pair, and (c) a single-cluster
//!    degenerate (all sets identical / comparable) at the realistic `k_floor` — so a later GREEN on the
//!    real ensemble is meaningful, not a vacuous always-accept.
//! 2. **REAL ensemble** — drive a MULTI-SEED ensemble of full-P3 runs (`ages_engines::full_p3_set`,
//!    `ages_engine::step_with`) over worlds with DIFFERENT technological FOUNDATION MENUS (varied seed +
//!    seeded resource arms ⇒ different foundations present), EXTRACT each world's realized-rung SET (the
//!    UNION over its trajectory — its road footprint; see the F-M5W3 lesson on why a single-step bitset
//!    de-realizes under deep-time back-action depletion), and assert the discovered sets clear the
//!    AC-P3-04 antichain property: pairwise NON-DOMINANCE / NON-SUBSET + ≥ `k_floor` incomparable
//!    clusters, with `k_floor` read SYMBOLICALLY from the provisional census constant (OQ-3 — NEVER a
//!    hardcoded number). AC-P3-03 is asserted at the ensemble level: a world LACKING a foundation takes a
//!    DIFFERENT road (its realized set is NOT a late copy / subset of a foundation-rich road — no
//!    universal catch-up).
//!
//! Determinism (NF-1): every world is a pure function of its seed + foundation menu; the grader is pure.
// Domain jargon (AC-P3-*, OQ-3, NF-*, ⊆, k_floor, antichain, full-P3) floods `doc_markdown` in this
// doc-heavy harness test (LEARNINGS §D — each integration-test file is its own crate root).
#![allow(clippy::doc_markdown)]
// Test assertions use exact integer/bitset compares + `expect` on the (cannot-fail) engine-set
// registration and the (asserted-closing) `step_with` results.
#![allow(clippy::expect_used)]

use ages_constants::ConstantsTable;
use ages_engine::{step_with, RunCtx};
use ages_engines::full_p3_set;
use ages_harness_oracle::antichain::{
    dominates, grade_antichain, incomparable, incomparable_cluster_count, is_antichain, is_subset,
    CapSet,
};
use ages_schedule::{EpochClass, Schedule};
use ages_world::{
    ContentKey, Invariant, PhenomenonId, QualBand, QualSign, RelationType, SenseId, WorldState,
    CARBON_ARM_BIOMASS, CARBON_ARM_CRUST, CLIMATE_VOLATILE_INVARIANT, REDOX_ARM_REDUCED_GAS,
    REDOX_INVARIANT, VOLATILE_ARM_ATMOSPHERE,
};

/// The provisional constants table — the SYMBOLIC source of `k_floor` (OQ-3: read it, never hardcode).
fn table() -> ConstantsTable {
    ConstantsTable::provisional()
}

/// The SYMBOLIC antichain-cluster floor `k_floor(N_foundations)` — read from the provisional census
/// constant (OQ-3). We grade the PROPERTY `clusters >= k_floor` against WHATEVER this placeholder
/// carries; we NEVER embed the literal value.
fn k_floor() -> u32 {
    table().caps.k_floor
}

/// A standard biospheric-quiescent macro step (the same shape the Technology engine's own AC-P3-03
/// tests drive). One fine sub-step is enough — Technology realizes capability per firing.
fn schedule() -> Schedule {
    Schedule {
        dt_macro: 1.0,
        n_sub: 1,
        epoch: EpochClass::BiosphericQuiescent,
    }
}

/// A deterministic run context (seed + tick); the draw-schema version is the provisional table's.
fn run_ctx(seed: u64, tick: u64) -> RunCtx {
    RunCtx {
        seed,
        draw_schema_version: table().draw_schema_version,
        macro_tick: tick,
    }
}

// ===================================================================================================
// The technological FOUNDATION MENU — the per-world differentiator (AC-P3-03 / AC-P3-04)
// ===================================================================================================

/// One named technological-resource FOUNDATION. Each gates exactly ONE Technology capability rung
/// (Carbon → rung 0, Redox → rung 1, Volatile → rung 2, Phosphorus → rung 3 — verified by the real
/// engine in [`menu_to_rung_mapping_is_one_to_one_via_the_real_engine`]). A world's foundation MENU is
/// a subset of these; the realized-rung SET is the menu's rung image (where subgraph + manipulator also
/// coincide — held constant across the ensemble so the MENU is the only differentiator).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Foundation {
    Carbon,
    Redox,
    Volatile,
    Phosphorus,
}

/// Seed one resource FOUNDATION arm above its rung floor via a paired `transfer_arm` (offsetting two
/// cells of the SAME invariant — closure checks the SUM, §C; the source cell ends positive). Each arm
/// is the one the Technology engine's resource-coincidence reads + its back-action draws on.
fn seed_foundation(ws: &mut WorldState, f: Foundation) {
    ws.with_reservoirs(|_n, arms| {
        let _ = match f {
            // Carbon land-use: seed biomass from the crust cell (a closed Carbon loop — recirculates).
            Foundation::Carbon => arms.transfer_arm(
                Invariant::Carbon,
                CARBON_ARM_CRUST,
                CARBON_ARM_BIOMASS,
                100.0,
            ),
            // Redox combustion: seed the reduced-gas magnitude from the atm-O2 cell (the signed ledger).
            Foundation::Redox => {
                arms.transfer_arm(REDOX_INVARIANT, 0, REDOX_ARM_REDUCED_GAS, 100.0)
            }
            // Volatile draw-down: seed the atmosphere cell from a companion Volatile cell.
            Foundation::Volatile => arms.transfer_arm(
                CLIMATE_VOLATILE_INVARIANT,
                1,
                VOLATILE_ARM_ATMOSPHERE,
                100.0,
            ),
            // Phosphorus intensive land-use: seed available nutrient (cell 0) from buried (cell 1).
            Foundation::Phosphorus => arms.transfer_arm(Invariant::Phosphorus, 1, 0, 100.0),
        };
    });
}

/// Build a knowledge-rich, manipulator-rich world over `n_cells × 1` whose ONLY differentiator is its
/// resource foundation MENU. EVERY (cell, civ) gets four confirmed knowledge nodes (the subgraph
/// foundation for every rung) + a strong manipulator (the manipulator foundation for every rung), so a
/// rung realizes IFF its resource foundation is in the menu (the AC-P3-03 coincidence reduces to the
/// menu — the clean per-rung resource gate). Two cells so the per-cell Phosphorus rung is seedable.
fn world_with_menu(menu: &[Foundation]) -> WorldState {
    let n_cells = 2usize;
    let mut ws = WorldState::with_dims(n_cells, 1);
    for c in 0..n_cells {
        ws.manipulator_capability[c] = 0.9; // the manipulator foundation, present for EVERY rung
        let idx = c * ws.n_civ;
        let arena = &mut ws.knowledge[idx];
        // Four confirmed knowledge nodes (distinct content keys) — the subgraph foundation for every
        // rung (the deepest rung needs four). A deterministic insert + confirm via the public graph ops.
        for k in 0..4u16 {
            let key = ContentKey {
                sense: SenseId(k),
                phenomenon: PhenomenonId(100 + k),
                relation: RelationType::Periodic,
            };
            if let ages_science::graph::InsertOutcome::Inserted(id) =
                ages_science::graph::insert_node(arena, key, QualBand::Strong, QualSign::Positive)
            {
                assert!(
                    ages_science::graph::confirm_node(arena, id),
                    "the seeded knowledge node confirms"
                );
            }
        }
    }
    for &f in menu {
        seed_foundation(&mut ws, f);
    }
    ws
}

/// Drive a world (built from `menu`) through the FULL P3 engine set for `steps` macro steps and return
/// its **realized-rung SET** as a [`CapSet`] — the UNION of the per-step `tech_capability[0]` bitsets
/// over the trajectory (the road's FOOTPRINT). The union (not the final bitset) is the robust realized
/// set: under deep time the conservative back-action DRAWS DOWN the gating resource arms, so a per-step
/// bitset DE-REALIZES a rung once its arm dips below the floor (the "re-derived each step, never
/// latched" AC-P3-03 property — exactly what makes a missing foundation a different road). The union
/// captures every rung the road ever realized, which is what "the world's realized-rung set" means.
fn realized_rung_set(menu: &[Foundation], seed: u64, steps: u64) -> CapSet {
    let ws = world_with_menu(menu);
    let set =
        full_p3_set().expect("the full P3 engine set registers (ids 1..=12 distinct, in range)");
    let mut cur = ws;
    let mut union = [0u64; 1];
    for t in 0..steps {
        let (next, _evs) = step_with(&cur, &schedule(), &set, run_ctx(seed, t + 1))
            .expect("the full P3 step closes (every conserved move is a paired transfer)");
        for (u, w) in union.iter_mut().zip(next.tech_capability[0].bits.iter()) {
            *u |= *w;
        }
        cur = next;
    }
    CapSet::from_words(&union)
}

/// The standard ensemble trajectory length — long enough that the back-action depletion de-realizes
/// per-step rungs (so the union semantics is load-bearing, not vacuous) yet cheap.
const ENSEMBLE_STEPS: u64 = 10;

// ===================================================================================================
// PART 1 — PLANTED-set non-vacuity: prove the grader has TEETH (it REJECTS each degenerate)
// ===================================================================================================

#[test]
fn planted_dominated_set_is_not_an_antichain() {
    // (a) A DOMINATED set: {0,1,2} ⊇ {0,2}. The richer set DOMINATES the poorer — they are COMPARABLE,
    // so the ensemble is NOT pairwise-incomparable and NOT a road-incomparability antichain. The grader
    // must REJECT it (teeth: a "more advanced version of the other" road is not an incomparable road).
    let rich = CapSet::from_bits(&[0, 1, 2]);
    let poor = CapSet::from_bits(&[0, 2]);
    assert!(
        dominates(&rich, &poor),
        "the richer road dominates the poorer"
    );
    assert!(
        !incomparable(&rich, &poor),
        "a dominated pair is COMPARABLE"
    );
    let report = grade_antichain(&[rich, poor], k_floor());
    assert!(
        !report.pairwise_incomparable,
        "the grader catches the dominance (pairwise-incomparable is FALSE)"
    );
    assert!(
        !report.is_antichain(),
        "a dominated set is NOT an antichain (grader has teeth)"
    );
}

#[test]
fn planted_subset_pair_fails() {
    // (b) A SUBSET-pair: {1} ⊆ {1,3}. Even though one road is "smaller", a subset pair is COMPARABLE —
    // the smaller road is just an earlier point on the larger road, not an INCOMPARABLE different road.
    // The grader must REJECT (the non-subset bar).
    let small = CapSet::from_bits(&[1]);
    let large = CapSet::from_bits(&[1, 3]);
    assert!(is_subset(&small, &large), "{{1}} ⊆ {{1,3}}");
    let report = grade_antichain(&[small, large], k_floor());
    assert!(
        !report.pairwise_incomparable,
        "the grader catches the subset relation"
    );
    assert!(!is_antichain(
        &[CapSet::from_bits(&[1]), CapSet::from_bits(&[1, 3])],
        k_floor()
    ));
}

#[test]
fn planted_single_cluster_degenerate_fails_the_cluster_floor() {
    // (c) A single-CLUSTER degenerate: a comparable CHAIN {0} ⊆ {0,1} ⊆ {0,1,2} (every set comparable to
    // its neighbours) collapses into ONE incomparable cluster — it fails the ≥ k_floor clusters bar (for
    // the realistic k_floor >= 2). Also the all-IDENTICAL case (one distinct set ⇒ one cluster) fails.
    assert!(
        k_floor() >= 2,
        "the provisional k_floor is realistic (>= 2) — the single-cluster bar is binding"
    );
    let chain = vec![
        CapSet::from_bits(&[0]),
        CapSet::from_bits(&[0, 1]),
        CapSet::from_bits(&[0, 1, 2]),
    ];
    assert_eq!(
        incomparable_cluster_count(&chain),
        1,
        "a fully-comparable chain is ONE incomparable cluster"
    );
    let report = grade_antichain(&chain, k_floor());
    assert!(
        !report.clears_cluster_floor,
        "a single cluster does NOT clear the >= k_floor bar"
    );
    assert!(
        !report.is_antichain(),
        "the single-cluster degenerate is rejected"
    );

    // All-IDENTICAL roads collapse to ONE distinct set ⇒ one cluster ⇒ fails the floor.
    let identical = vec![
        CapSet::from_bits(&[0, 2]),
        CapSet::from_bits(&[0, 2]),
        CapSet::from_bits(&[0, 2]),
    ];
    assert_eq!(incomparable_cluster_count(&identical), 1);
    assert!(
        !is_antichain(&identical, k_floor()),
        "all-identical roads are a single cluster — not an antichain"
    );
}

#[test]
fn planted_genuine_antichain_is_accepted_positive_control() {
    // POSITIVE control: a genuine planted antichain {0,2} / {1,3} / {0,1} / {2,3} — pairwise
    // incomparable (no two share a subset relation) ⇒ four clusters ≥ k_floor. The grader ACCEPTS it,
    // so its rejections above are discriminating, not a blanket "reject everything".
    let sets = vec![
        CapSet::from_bits(&[0, 2]),
        CapSet::from_bits(&[1, 3]),
        CapSet::from_bits(&[0, 1]),
        CapSet::from_bits(&[2, 3]),
    ];
    let report = grade_antichain(&sets, k_floor());
    assert!(
        report.pairwise_incomparable,
        "the planted set is pairwise incomparable"
    );
    assert_eq!(
        report.cluster_count, 4,
        "four pairwise-incomparable roads ⇒ four clusters"
    );
    assert!(
        report.is_antichain(),
        "a genuine antichain clears the property (grader is not blanket-reject)"
    );
}

// ===================================================================================================
// PART 2 — the REAL ensemble: full-P3 runs over different foundation menus clear AC-P3-04
// ===================================================================================================

#[test]
fn menu_to_rung_mapping_is_one_to_one_via_the_real_engine() {
    // Ground the ensemble: each single-foundation menu realizes EXACTLY its one rung through the REAL
    // full-P3 engine (Carbon→0, Redox→1, Volatile→2, Phosphorus→3). This is the AC-P3-03 per-rung
    // resource-coincidence, observed on the live engine set — it is what makes the foundation MENU the
    // clean differentiator the ensemble varies.
    let cases = [
        (Foundation::Carbon, 0usize),
        (Foundation::Redox, 1),
        (Foundation::Volatile, 2),
        (Foundation::Phosphorus, 3),
    ];
    for (f, bit) in cases {
        let set = realized_rung_set(&[f], 0x5EED_0001, ENSEMBLE_STEPS);
        assert_eq!(
            set,
            CapSet::from_bits(&[bit]),
            "menu {{{f:?}}} realizes exactly rung {bit}"
        );
    }
}

#[test]
fn real_ensemble_of_foundation_menus_clears_the_antichain_property() {
    // The CORE AC-P3-04 result: a MULTI-SEED ensemble of full-P3 runs over worlds with DIFFERENT
    // foundation MENUS realizes terminal-capability sets that clear the road-incomparability antichain
    // property — pairwise NON-DOMINANCE / NON-SUBSET + ≥ k_floor incomparable clusters (k_floor read
    // SYMBOLICALLY). Each world varies BOTH its seed and its foundation menu, so the ensemble is genuinely
    // multi-seed over different technological foundations (not the same world re-run).
    let ensemble: Vec<CapSet> = vec![
        // Each (menu, seed) realizes an INCOMPARABLE road: {0,2}, {1,3}, {0,1}, {2,3} — no two share a
        // subset relation, so they cluster into FOUR pairwise-incomparable roads.
        realized_rung_set(
            &[Foundation::Carbon, Foundation::Volatile],
            0x0A11_CE01,
            ENSEMBLE_STEPS,
        ),
        realized_rung_set(
            &[Foundation::Redox, Foundation::Phosphorus],
            0x0B0B_0002,
            ENSEMBLE_STEPS,
        ),
        realized_rung_set(
            &[Foundation::Carbon, Foundation::Redox],
            0x0C0F_FEE3,
            ENSEMBLE_STEPS,
        ),
        realized_rung_set(
            &[Foundation::Volatile, Foundation::Phosphorus],
            0x0D00_D004,
            ENSEMBLE_STEPS,
        ),
    ];

    // Non-vacuity: every discovered road realized a NON-EMPTY, multi-rung set (the engine genuinely
    // realized capability — the antichain is over real roads, not empty placeholders).
    for set in &ensemble {
        assert!(!set.is_empty(), "each discovered road realized capability");
        assert_eq!(
            set.count(),
            2,
            "each foundation pair realized exactly two rungs"
        );
    }

    let report = grade_antichain(&ensemble, k_floor());
    // (i) pairwise NON-DOMINANCE / NON-SUBSET — the road-incomparability core.
    assert!(
        report.pairwise_incomparable,
        "AC-P3-04: the discovered terminal sets are pairwise incomparable (no road dominates): {report:?}"
    );
    // (ii) ≥ k_floor incomparable CLUSTERS, with k_floor read SYMBOLICALLY (OQ-3) — never hardcoded.
    assert!(
        report.cluster_count >= k_floor() as usize,
        "AC-P3-04: {} incomparable clusters >= symbolic k_floor {} (N_foundations {})",
        report.cluster_count,
        k_floor(),
        table().caps.n_foundations
    );
    // The realized ensemble clears the FULL property.
    assert!(
        report.is_antichain(),
        "AC-P3-04: the real full-P3 ensemble achieves the antichain property: {report:?}"
    );
    // Concretely: the four foundation-pair roads are four distinct, pairwise-incomparable clusters —
    // genuinely ACHIEVABLE by the real engine, well clear of the symbolic floor.
    assert_eq!(report.distinct_sets, 4, "four distinct discovered roads");
    assert_eq!(
        report.cluster_count, 4,
        "four pairwise-incomparable clusters"
    );
}

#[test]
fn real_ensemble_is_deterministic_re_run_yields_identical_sets() {
    // NF-1: re-driving a foundation menu through the full P3 set yields the BYTE-IDENTICAL realized-rung
    // set (the whole ensemble is reproducible — a pure function of seed + menu).
    let once = realized_rung_set(
        &[Foundation::Carbon, Foundation::Volatile],
        0x0000_F00D,
        ENSEMBLE_STEPS,
    );
    let twice = realized_rung_set(
        &[Foundation::Carbon, Foundation::Volatile],
        0x0000_F00D,
        ENSEMBLE_STEPS,
    );
    assert_eq!(
        once, twice,
        "NF-1: the real ensemble is deterministic (re-run = identical set)"
    );
}

// ===================================================================================================
// PART 3 — AC-P3-03 at the ensemble level: a world LACKING a foundation takes a DIFFERENT road
// ===================================================================================================

#[test]
fn ac_p3_03_a_world_lacking_a_foundation_takes_a_different_road_not_a_late_copy() {
    // AC-P3-03 (ensemble level): a world LACKING the Redox + Phosphorus foundations takes a DIFFERENT
    // road than a world LACKING the Carbon + Volatile foundations — its realized set is NOT a late copy
    // / subset of the other road (no universal catch-up). Concretely the Carbon/Volatile-foundation road
    // {0,2} and the Redox/Phosphorus-foundation road {1,3} are INCOMPARABLE: NEITHER realizes the
    // other's exclusive rungs, even driven the SAME number of steps — a missing foundation is a fork in
    // the road, not a slower walk down the same one.
    let cv_road = realized_rung_set(
        &[Foundation::Carbon, Foundation::Volatile],
        0x01AC_E001,
        ENSEMBLE_STEPS,
    );
    let rp_road = realized_rung_set(
        &[Foundation::Redox, Foundation::Phosphorus],
        0x01AC_E002,
        ENSEMBLE_STEPS,
    );
    // The two roads are incomparable — neither is a (late) subset/copy of the other.
    assert!(
        incomparable(&cv_road, &rp_road),
        "AC-P3-03: a world lacking Redox+Phosphorus takes a DIFFERENT road, not a late copy of the \
         Carbon+Volatile road (incomparable: {cv_road:?} vs {rp_road:?})"
    );
    assert!(
        !is_subset(&cv_road, &rp_road) && !is_subset(&rp_road, &cv_road),
        "AC-P3-03: neither road is a subset of the other (no universal catch-up)"
    );

    // SHARPER no-catch-up: the Carbon+Volatile road NEVER realizes a Redox- or Phosphorus-bound rung
    // (bits 1, 3) — the rungs the FOUNDATION-RICH (R+P) road owns. Lacking the foundation, the bit is
    // re-derived from the CURRENT foundations every step and never latched, so it stays clear.
    assert!(
        !cv_road.has_any(&[1, 3]),
        "AC-P3-03: lacking Redox+Phosphorus, the road never realizes rung 1 or 3 (no catch-up-late)"
    );
    assert!(
        !rp_road.has_any(&[0, 2]),
        "AC-P3-03: lacking Carbon+Volatile, the road never realizes rung 0 or 2 (no catch-up-late)"
    );

    // NON-VACUITY: the no-catch-up claim is real, not vacuous — a world WITH the Redox+Phosphorus
    // foundations DOES realize rungs 1 and 3 (so it is the missing FOUNDATION, not an absolute ceiling,
    // that keeps the C+V road off rungs 1/3).
    assert!(
        rp_road.has_any(&[1, 3]),
        "AC-P3-03 non-vacuity: with the Redox+Phosphorus foundations, rungs 1/3 ARE realized"
    );
}
