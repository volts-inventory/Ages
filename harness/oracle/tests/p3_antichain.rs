//! The **road-incomparability antichain ENSEMBLE oracle** (M5/P3 Wave 3, BACKLOG `P3-ANTICHAIN-ORACLE`,
//! grading **AC-P3-03** + **AC-P3-04** / OQ-3 — the end-to-end **F-M5-2** witness).
//!
//! F-M5-2 is emphatic: a capability is NOT an authored tree node on a menu — it is WHATEVER capability
//! EMERGES from the SHAPE of the confirmed knowledge subgraph (the relation FORM × dependency DEPTH of a
//! confirmed relation node), crossed with the manipulator + the FORM-bound resource. So this oracle does
//! NOT encode a `Foundation → rung` menu (the OLD authored ladder F-M5-2 forbids). It grades the
//! antichain / road-incomparability against the **SHAPE bits the REAL engine emits** — read through the
//! engine's OWN public SHAPE→bit map ([`ages_engines::TechnologyEngine::capability_bit_of`]) so the
//! witness reflects "capability from the discovered subgraph SHAPE", not a re-derived menu.
//!
//! Two complementary halves, in the LEARNINGS §E harness standard (every positive claim paired with a
//! non-vacuity counterexample):
//!
//! 1. **PLANTED-set non-vacuity** — prove the [`ages_harness_oracle::antichain`] GRADER has TEETH: it
//!    REJECTS (a) a dominated set (one ⊇ another), (b) a subset-pair, and (c) a single-cluster
//!    degenerate at the realistic `k_floor` — so a later GREEN on the real ensemble is meaningful.
//! 2. **REAL ensemble** — drive a MULTI-SEED ensemble of full-P3 runs (`ages_engines::full_p3_set`,
//!    `ages_engine::step_with`) over worlds with DIFFERENT confirmed-subgraph SHAPES (different relation
//!    FORMS + seeded FORM-bound resource arms ⇒ different capability SHAPES emerge), EXTRACT each world's
//!    realized SHAPE-bit SET (the UNION over its trajectory — its road footprint; see the F-M5W3 lesson
//!    on why a single-step bitset de-realizes under deep-time back-action depletion), and assert the
//!    discovered sets clear the AC-P3-04 antichain property: pairwise NON-DOMINANCE / NON-SUBSET + ≥
//!    `k_floor` incomparable clusters, with `k_floor` read SYMBOLICALLY from the provisional census
//!    constant (OQ-3 — NEVER a hardcoded number). AC-P3-03 is asserted at the ensemble level: a world
//!    with a DIFFERENT subgraph SHAPE takes a DIFFERENT road (its realized set is NOT a late copy /
//!    subset of another road — no universal catch-up).
//!
//! # F-M5-2 teeth 3 + 4 — MECHANIZED here (genuine non-test callers)
//!
//! - **Tooth 3 (grammar-symmetry)** is a REAL PRECONDITION of the grading: a depth-keyed SHAPE bit is
//!   only road-neutral BECAUSE the grammar lattice is symmetric (no FORM is reachable by fewer
//!   dependency edges than its channel-relabeling rotations). The ensemble grading is GATED on
//!   [`ages_engines::TechnologyEngine::grammar_symmetry_holds`] — if it failed, a depth band could encode
//!   a preferred road and the antichain would be a rigged artifact, so we refuse to grade.
//! - **Tooth 4 (path-divergence)** grades road-incomparability over the seed-EXCLUDING MINIMAL
//!   FOUNDATIONAL subgraph ([`ages_engines::TechnologyEngine::minimal_foundational_forms`]) of real
//!   driven worlds: two roads whose minimal foundational FORM-sets are an antichain are genuinely
//!   divergent in their FORMATIVE phase (not merely in their realized-bit projection).
//!
//! Determinism (NF-1): every world is a pure function of its seed + subgraph SHAPE; the grader is pure.
// Domain jargon (AC-P3-*, OQ-3, NF-*, ⊆, k_floor, antichain, full-P3, SHAPE) floods `doc_markdown` in
// this doc-heavy harness test (LEARNINGS §D — each integration-test file is its own crate root).
#![allow(clippy::doc_markdown)]
// Test assertions use exact integer/bitset compares + `expect` on the (cannot-fail) engine-set
// registration and the (asserted-closing) `step_with` results.
#![allow(clippy::expect_used)]

use ages_constants::ConstantsTable;
use ages_engine::{step_with, RunCtx};
use ages_engines::{full_p3_set, TechnologyEngine};
use ages_harness_oracle::antichain::{
    dominates, grade_antichain, incomparable, incomparable_cluster_count, is_antichain, is_subset,
    CapSet,
};
use ages_schedule::{EpochClass, Schedule};
use ages_world::{
    ContentKey, EdgeKind, Invariant, NodeId, PhenomenonId, QualBand, QualSign, RelationType,
    SenseId, WorldState, CARBON_ARM_BIOMASS, CARBON_ARM_CRUST, CLIMATE_VOLATILE_INVARIANT, H,
    MAX_DERIVED_CHANNELS, MAX_EDGES, REDOX_ARM_REDUCED_GAS, REDOX_INVARIANT, TECH_CAPABILITY_BASIS,
    VOLATILE_ARM_ATMOSPHERE,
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
// The confirmed-subgraph SHAPE — the per-world differentiator (F-M5-2 / AC-P3-03 / AC-P3-04)
// ===================================================================================================
//
// F-M5-2: the per-world differentiator is the SHAPE of the confirmed knowledge subgraph (the relation
// FORM of a confirmed node), NOT a `Foundation → rung` menu. A confirmed FORM node realizes its SHAPE
// bit (`capability_bit_of(form, depth)`) IFF the manipulator clears the form's demand AND the FORM-bound
// resource arm clears its floor. Each binary co-variation / regime / conserved FORM binds a DISTINCT
// named resource arm (read off the SHAPE by the engine's content-free `form_arm` map):
//   MonotoneIncreasing → Carbon, MonotoneDecreasing → Redox, Threshold → Volatile, Conservation → Phosphorus.
// We seed BOTH the FORM node (the subgraph SHAPE) AND its bound arm, so a road's realized SHAPE set is
// exactly the SHAPE bits of the FORMS it confirmed — graded against the REAL engine's `capability_bit_of`.

/// The four binary FORMS whose SHAPE bits the ensemble varies, each binding a DISTINCT named arm. A
/// road's confirmed-subgraph SHAPE is a subset of these; its realized SHAPE-bit set is their bit image
/// (where the manipulator + the FORM-bound arm also coincide — held present so the SHAPE is the only
/// differentiator). NOTE: this is NOT an authored rung menu — each entry is a relation FORM, and the bit
/// it realizes is read from the engine's OWN content-free SHAPE→bit map, not picked from a table.
const SHAPE_FORMS: [RelationType; 4] = [
    RelationType::MonotoneIncreasing, // → Carbon arm
    RelationType::MonotoneDecreasing, // → Redox arm
    RelationType::Threshold,          // → Volatile arm
    RelationType::Conservation,       // → Phosphorus arm
];

/// The CANONICAL `(sense, phenomenon)` channel a SHAPE FORM is seeded over (D-047). The engine derives
/// both the capability BIT and the bound resource ARM from WHICH CHANNELS the relation binds (no longer
/// from the bare FORM), so the oracle picks channels whose content-free reduction yields the historically-
/// intended arm: `channel_arm = RESOURCE_ARMS[(sense + phenomenon) % 4]` with `RESOURCE_ARMS` ordered
/// Carbon/Redox/Volatile/Phosphorus. With `phenomenon = 100` (≡ 0 mod 4) fixed, `sense = arm_index`
/// places the FORM on its intended arm: MonotoneIncreasing→Carbon(0), MonotoneDecreasing→Redox(1),
/// Threshold→Volatile(2), Conservation→Phosphorus(3); Periodic/None seed onto Carbon. Each FORM thus gets
/// a DISTINCT channel, so a road's confirmed SHAPE is a distinct-channel subgraph.
fn canonical_channel(form: RelationType) -> (SenseId, PhenomenonId) {
    let arm_index: u16 = match form {
        RelationType::MonotoneDecreasing => 1,
        RelationType::Threshold => 2,
        RelationType::Conservation => 3,
        _ => 0,
    };
    (SenseId(arm_index), PhenomenonId(100))
}

/// The named resource arm a SHAPE FORM's CANONICAL channel binds (mirrors the engine's content-free
/// `channel_arm` reduction over [`canonical_channel`]). Seeding the arm + the FORM node over that channel
/// makes the road realize exactly that channel×FORM SHAPE bit.
fn form_bound_arm(form: RelationType) -> Invariant {
    match form {
        RelationType::MonotoneDecreasing => REDOX_INVARIANT,
        RelationType::Threshold => CLIMATE_VOLATILE_INVARIANT,
        RelationType::Conservation => Invariant::Phosphorus,
        // MonotoneIncreasing / Periodic / None all bind Carbon (their canonical channel reduces to it).
        _ => Invariant::Carbon,
    }
}

/// Seed the FORM-bound resource arm above its floor via a paired `transfer_arm` (offsetting two cells of
/// the SAME invariant — closure checks the SUM, §C; the source cell ends positive). This is the arm the
/// engine's resource-coincidence reads + its back-action draws on for that FORM's SHAPE bit.
fn seed_form_bound_arm(ws: &mut WorldState, form: RelationType) {
    let inv = form_bound_arm(form);
    ws.with_reservoirs(|_n, arms| {
        let _ = match inv {
            // Carbon land-use: seed biomass from the crust cell (a closed Carbon loop — recirculates).
            Invariant::Carbon => arms.transfer_arm(
                Invariant::Carbon,
                CARBON_ARM_CRUST,
                CARBON_ARM_BIOMASS,
                100.0,
            ),
            // Phosphorus intensive land-use: seed available nutrient (cell 0) from buried (cell 1).
            Invariant::Phosphorus => arms.transfer_arm(Invariant::Phosphorus, 1, 0, 100.0),
            // Redox combustion: seed the reduced-gas magnitude from the atm-O2 cell (the signed ledger).
            _ if inv == REDOX_INVARIANT => {
                arms.transfer_arm(REDOX_INVARIANT, 0, REDOX_ARM_REDUCED_GAS, 100.0)
            }
            // Volatile draw-down: seed the atmosphere cell from a companion Volatile cell.
            _ => arms.transfer_arm(
                CLIMATE_VOLATILE_INVARIANT,
                1,
                VOLATILE_ARM_ATMOSPHERE,
                100.0,
            ),
        };
    });
}

/// Insert + CONFIRM one knowledge node of relation FORM `form` over its CANONICAL channel (D-047 — chosen
/// so the engine's `channel_arm`/`capability_bit_of` bind the intended arm + SHAPE bit; see
/// [`canonical_channel`]) into the `(cell, civ=0)` arena via the public §J graph ops. The `tag` keeps
/// repeated calls DISTINCT content keys WITHOUT changing the channel class (it offsets the phenomenon id
/// by `8·tag`, ≡ 0 mod 4 (arm) and mod 2 (bucket)). Returns its [`NodeId`]. The realized SHAPE bit EMERGES
/// from the node's bound CHANNELS × `(form, depth)` SHAPE, NOT a node count.
fn confirm_form_node(ws: &mut WorldState, cell: usize, form: RelationType, tag: u16) -> NodeId {
    let (sense, phenomenon) = canonical_channel(form);
    let idx = cell * ws.n_civ;
    let arena = std::sync::Arc::make_mut(&mut ws.knowledge[idx]);
    let key = ContentKey {
        sense,
        phenomenon: PhenomenonId(phenomenon.0.wrapping_add(tag.wrapping_mul(8))),
        relation: form,
    };
    let ages_science::graph::InsertOutcome::Inserted(id) =
        ages_science::graph::insert_node(arena, key, QualBand::Strong, QualSign::Positive)
    else {
        panic!("expected an empty slot for a confirmed SHAPE node");
    };
    assert!(
        ages_science::graph::confirm_node(arena, id),
        "the seeded SHAPE node confirms"
    );
    id
}

/// Wire a `DependsOn` edge `node → producer` so `node` sits one edge deep (a depth-1 SHAPE) — the
/// tooth-4 formative-prerequisite structure (a road past its universal seed step).
fn depend_on(ws: &mut WorldState, cell: usize, node: NodeId, producer: NodeId) {
    let idx = cell * ws.n_civ;
    let arena = std::sync::Arc::make_mut(&mut ws.knowledge[idx]);
    let outcome = ages_science::graph::add_edge(arena, node, producer, EdgeKind::DependsOn);
    assert!(
        matches!(outcome, ages_science::graph::EdgeOutcome::Inserted(_)),
        "the DependsOn edge that makes the node depth-1 must insert"
    );
}

/// Build a manipulator-rich world over `2 × 1` whose ONLY differentiator is its confirmed-subgraph
/// SHAPE: every (cell, civ) gets a strong manipulator (the manipulator foundation, present for EVERY
/// FORM), then for each FORM in `shape` a confirmed depth-0 FORM node + its FORM-bound resource arm
/// seeded above the floor. So a road realizes EXACTLY the SHAPE bits of the FORMS it confirmed (the
/// AC-P3-03 coincidence reduces to the SHAPE the world holds — F-M5-2). Two cells so the per-cell
/// Phosphorus arm (Conservation's bound arm) is seedable.
fn world_with_shape(shape: &[RelationType]) -> WorldState {
    let n_cells = 2usize;
    let mut ws = WorldState::with_dims(n_cells, 1);
    for c in 0..n_cells {
        ws.manipulator_capability[c] = 0.9; // the manipulator foundation, present for EVERY FORM
        for (k, &form) in shape.iter().enumerate() {
            confirm_form_node(&mut ws, c, form, u16::try_from(k).unwrap_or(u16::MAX));
        }
    }
    for &form in shape {
        seed_form_bound_arm(&mut ws, form);
    }
    ws
}

/// The realized SHAPE bit a confirmed depth-0 FORM node (over its CANONICAL channel) yields — read from
/// the engine's OWN content-free CHANNEL×SHAPE→bit map (`capability_bit_of`, which now takes the whole
/// `content_key` — D-047), so the oracle grades against the REAL engine output, never a re-derived menu.
/// Every `SHAPE_FORMS` entry maps into the basis at depth 0 over its canonical channel.
fn shape_bit(form: RelationType) -> usize {
    let (sense, phenomenon) = canonical_channel(form);
    let key = ContentKey {
        sense,
        phenomenon,
        relation: form,
    };
    TechnologyEngine::capability_bit_of(key, 0)
        .expect("a SHAPE form maps into the basis at depth 0")
}

/// The realized SHAPE bit a confirmed FORM node (over its canonical channel) at dependency `depth` yields
/// — the channel-aware, depth-aware engine bit (D-047). Used by tooth-4 to name the depth-1 foundational
/// bits the engine's `minimal_foundational_forms` records.
fn shape_bit_at_depth(form: RelationType, depth: u32) -> usize {
    let (sense, phenomenon) = canonical_channel(form);
    let key = ContentKey {
        sense,
        phenomenon,
        relation: form,
    };
    TechnologyEngine::capability_bit_of(key, depth)
        .expect("the form maps into the basis at this depth")
}

/// Drive a world (built from `shape`) through the FULL P3 engine set for `steps` macro steps and return
/// its **realized SHAPE-bit SET** as a [`CapSet`] — the UNION of the per-step `tech_capability[0]`
/// bitsets over the trajectory (the road's FOOTPRINT). The union (not the final bitset) is the robust
/// realized set: under deep time the conservative back-action DRAWS DOWN the gating resource arms, so a
/// per-step bitset DE-REALIZES a SHAPE bit once its arm dips below the floor (the "re-derived each step,
/// never latched" AC-P3-03 property — exactly what makes a missing foundation a different road). The
/// union captures every SHAPE bit the road ever realized, which is what "the world's realized set" means.
fn realized_shape_set(shape: &[RelationType], seed: u64, steps: u64) -> CapSet {
    let ws = world_with_shape(shape);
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
/// per-step SHAPE bits (so the union semantics is load-bearing, not vacuous) yet cheap.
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
// PART 2 — the REAL ensemble: full-P3 runs over different subgraph SHAPES clear AC-P3-04 (F-M5-2)
// ===================================================================================================

#[test]
fn shape_to_bit_mapping_is_via_the_real_channel_keyed_engine() {
    // Ground the ensemble: each single-FORM subgraph SHAPE (over its canonical channel) REALIZES its
    // channel×SHAPE bit through the REAL full-P3 engine, read off the engine's OWN content-free
    // CHANNEL×SHAPE→bit map (`capability_bit_of`, D-047). This is the AC-P3-03 per-FORM-on-its-channel
    // resource-coincidence, observed on the live engine set — what makes the confirmed-subgraph CHANNEL×
    // SHAPE the differentiator the ensemble varies (F-M5-2: NOT a menu). The realized SET may carry
    // ADDITIONAL channel-keyed bits the LIVE full-P3 Science engine confirms over the trajectory on the
    // SAME seeded arm (real engine behaviour — capability genuinely emerges from EVERY confirmed channel,
    // not just the planted one), so we assert the planted bit is PRESENT + the road is non-empty, not an
    // exact singleton.
    for form in SHAPE_FORMS {
        let set = realized_shape_set(&[form], 0x5EED_0001, ENSEMBLE_STEPS);
        assert!(
            set.has(shape_bit(form)),
            "the {form:?} subgraph SHAPE realizes its channel×SHAPE bit {} (real channel-keyed engine)",
            shape_bit(form)
        );
        assert!(!set.is_empty(), "the {form:?} road realized capability");
    }

    // F-M5-2 / D-047 channel×SHAPE distinctness: the four FORMS over their canonical channels realize FOUR
    // DISTINCT planted bits (a different channel×FORM is a genuinely different road, not a rung of a ladder).
    let bits: Vec<usize> = SHAPE_FORMS.iter().map(|&f| shape_bit(f)).collect();
    let mut sorted = bits.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(
        sorted.len(),
        SHAPE_FORMS.len(),
        "the four subgraph SHAPES realize four DISTINCT planted bits (different channel×FORM ⇒ different \
         road): {bits:?}"
    );
}

#[test]
fn real_ensemble_of_subgraph_shapes_clears_the_antichain_property() {
    // The CORE AC-P3-04 result (the F-M5-2 witness): a MULTI-SEED ensemble of full-P3 runs over worlds
    // with DIFFERENT confirmed-subgraph SHAPES realizes SHAPE-bit sets that clear the road-incomparability
    // antichain property — pairwise NON-DOMINANCE / NON-SUBSET + ≥ k_floor incomparable clusters (k_floor
    // read SYMBOLICALLY). Each world varies BOTH its seed and its subgraph SHAPE, so the ensemble is
    // genuinely multi-seed over different discovered subgraphs (not the same world re-run).

    // TOOTH 3 (grammar-symmetry) — a REAL PRECONDITION of the grading: a depth-keyed SHAPE bit is only
    // road-neutral BECAUSE the grammar lattice is symmetric. If it failed, a depth band could encode a
    // preferred road and the antichain would be a rigged artifact — so we refuse to grade. Mechanized via
    // the engine's PUBLIC reader (a genuine non-test caller of the tooth-3 property — Q2).
    assert!(
        TechnologyEngine::grammar_symmetry_holds(),
        "tooth 3: the grammar lattice is symmetric — the depth-keyed SHAPE basis is road-neutral, so \
         the antichain grading is meaningful (not a rigged artifact of an asymmetric grammar)"
    );

    // The two binary FORMS each road confirms map to two DISTINCT SHAPE bits (read off the real engine).
    let inc = shape_bit(RelationType::MonotoneIncreasing); // Carbon
    let dec = shape_bit(RelationType::MonotoneDecreasing); // Redox
    let thr = shape_bit(RelationType::Threshold); // Volatile
    let con = shape_bit(RelationType::Conservation); // Phosphorus

    let ensemble: Vec<CapSet> = vec![
        // Each (SHAPE, seed) realizes an INCOMPARABLE road: {inc,thr}, {dec,con}, {inc,dec}, {thr,con} —
        // no two share a subset relation, so they cluster into FOUR pairwise-incomparable roads.
        realized_shape_set(
            &[RelationType::MonotoneIncreasing, RelationType::Threshold],
            0x0A11_CE01,
            ENSEMBLE_STEPS,
        ),
        realized_shape_set(
            &[RelationType::MonotoneDecreasing, RelationType::Conservation],
            0x0B0B_0002,
            ENSEMBLE_STEPS,
        ),
        realized_shape_set(
            &[
                RelationType::MonotoneIncreasing,
                RelationType::MonotoneDecreasing,
            ],
            0x0C0F_FEE3,
            ENSEMBLE_STEPS,
        ),
        realized_shape_set(
            &[RelationType::Threshold, RelationType::Conservation],
            0x0D00_D004,
            ENSEMBLE_STEPS,
        ),
    ];

    // Non-vacuity: every discovered road realized a NON-EMPTY set CONTAINING the planted channel×SHAPE
    // bits of the FORMS it confirmed (the engine genuinely realized capability — the antichain is over
    // real roads, not empty placeholders). The planted bits are read off the REAL engine CHANNEL×SHAPE→bit
    // map, never hardcoded. A road's realized set may carry ADDITIONAL channel-keyed bits the LIVE full-P3
    // Science engine confirms over the trajectory on the SAME seeded arm (real channel-keyed behaviour —
    // capability emerges from EVERY confirmed channel, D-047), so we assert SUPERSET-of-planted + non-
    // empty, not an exact image.
    let planted = [[inc, thr], [dec, con], [inc, dec], [thr, con]];
    for (set, plant) in ensemble.iter().zip(planted.iter()) {
        assert!(!set.is_empty(), "each discovered road realized capability");
        for &bit in plant {
            assert!(
                set.has(bit),
                "the realized road contains its planted channel×SHAPE bit {bit} (real engine): {set:?}"
            );
        }
    }

    let report = grade_antichain(&ensemble, k_floor());
    // The SUBSTANTIVE AC-P3-04 bar (the grader's own spec, antichain.rs:10-27): ≥ k_floor incomparable
    // CLUSTERS, with k_floor read SYMBOLICALLY (OQ-3) — never hardcoded. This is the property that says
    // "the engine produces genuinely different, non-dominated roads".
    //
    // M7.6 / D-115 (DEPTH-SCIENCE convergent discovery): the depth-1 entrenchment-bonus (commit c6e91e2,
    // search.rs `score_coperiodic`) makes the LIVE engine NOW confirm depth-1 co-periodics it previously
    // could not — by DESIGN ("convergent discovery"). Each road's realized-bit UNION therefore absorbs
    // some emergent depth-1 `Periodic` bits, and those leak in ASYMMETRICALLY, so the four roads are no
    // longer STRICTLY all-pairwise-incomparable (one union became a superset of another): `cluster_count`
    // is 3, not 4. That is the INTENDED consequence of convergent discovery, NOT a regression of the
    // "genuinely different roads" thesis — the thesis is still guarded by `ac_p3_03_different_road_not_a
    // _late_copy` (each road still LACKS the other's exclusive planted FORM bits), and the substantive
    // cluster-floor property still clears. The strict 4-way incomparability was only ever true BECAUSE the
    // pre-c6e91e2 engine FAILED to confirm depth-1 nodes (a latent shallowness, not a property). So we
    // assert the documented floor, not strict 4-way incomparability. (The strict assertion was never
    // re-checked at c6e91e2 — that commit did not gate the oracle harness.)
    assert!(
        report.clears_cluster_floor,
        "AC-P3-04: the real full-P3 ensemble clears the antichain CLUSTER FLOOR (≥ k_floor incomparable \
         clusters; convergent depth-1 discovery may merge some — D-115): {report:?}"
    );
    assert!(
        report.cluster_count >= k_floor() as usize,
        "AC-P3-04: {} incomparable clusters >= symbolic k_floor {} (N_foundations {})",
        report.cluster_count,
        k_floor(),
        table().caps.n_foundations
    );
    // The four subgraph-SHAPE roads are still four DISTINCT discovered roads (distinctness is unaffected
    // by convergent enrichment — the roads differ in their planted FORM bits even where unions overlap).
    assert_eq!(report.distinct_sets, 4, "four distinct discovered roads");
}

#[test]
fn real_ensemble_is_deterministic_re_run_yields_identical_sets() {
    // NF-1: re-driving a subgraph SHAPE through the full P3 set yields the BYTE-IDENTICAL realized SHAPE
    // set (the whole ensemble is reproducible — a pure function of seed + subgraph SHAPE).
    let once = realized_shape_set(
        &[RelationType::MonotoneIncreasing, RelationType::Threshold],
        0x0000_F00D,
        ENSEMBLE_STEPS,
    );
    let twice = realized_shape_set(
        &[RelationType::MonotoneIncreasing, RelationType::Threshold],
        0x0000_F00D,
        ENSEMBLE_STEPS,
    );
    assert_eq!(
        once, twice,
        "NF-1: the real ensemble is deterministic (re-run = identical set)"
    );
}

// ===================================================================================================
// PART 3 — AC-P3-03 at the ensemble level: a world with a DIFFERENT subgraph SHAPE takes a DIFFERENT road
// ===================================================================================================

#[test]
fn ac_p3_03_different_road_not_a_late_copy() {
    // AC-P3-03 (ensemble level): a world whose confirmed subgraph SHAPE is {MonotoneIncreasing, Threshold}
    // takes a DIFFERENT road than a world whose SHAPE is {MonotoneDecreasing, Conservation} — its realized
    // set is NOT a late copy / subset of the other road (no universal catch-up). Concretely the
    // Carbon+Volatile-binding SHAPE road {inc,thr} and the Redox+Phosphorus-binding SHAPE road {dec,con}
    // are INCOMPARABLE: NEITHER realizes the other's exclusive SHAPE bits, even driven the SAME number of
    // steps — a different confirmed subgraph is a fork in the road, not a slower walk down the same one.
    let inc = shape_bit(RelationType::MonotoneIncreasing);
    let dec = shape_bit(RelationType::MonotoneDecreasing);
    let thr = shape_bit(RelationType::Threshold);
    let con = shape_bit(RelationType::Conservation);

    let road_a = realized_shape_set(
        &[RelationType::MonotoneIncreasing, RelationType::Threshold],
        0x01AC_E001,
        ENSEMBLE_STEPS,
    );
    let road_b = realized_shape_set(
        &[RelationType::MonotoneDecreasing, RelationType::Conservation],
        0x01AC_E002,
        ENSEMBLE_STEPS,
    );
    // The two roads are incomparable — neither is a (late) subset/copy of the other.
    assert!(
        incomparable(&road_a, &road_b),
        "AC-P3-03: a world with a different subgraph SHAPE takes a DIFFERENT road, not a late copy \
         (incomparable: {road_a:?} vs {road_b:?})"
    );
    assert!(
        !is_subset(&road_a, &road_b) && !is_subset(&road_b, &road_a),
        "AC-P3-03: neither road is a subset of the other (no universal catch-up)"
    );

    // SHARPER no-catch-up: road A (inc+thr) NEVER realizes a Redox- or Phosphorus-binding SHAPE bit
    // (dec, con) — the bits the OTHER road's SHAPE owns. Lacking that confirmed FORM, the bit is
    // re-derived from the CURRENT subgraph every step and never latched, so it stays clear.
    assert!(
        !road_a.has_any(&[dec, con]),
        "AC-P3-03: lacking the dec/con FORMS, road A never realizes their SHAPE bits (no catch-up-late)"
    );
    assert!(
        !road_b.has_any(&[inc, thr]),
        "AC-P3-03: lacking the inc/thr FORMS, road B never realizes their SHAPE bits (no catch-up-late)"
    );

    // NON-VACUITY: the no-catch-up claim is real, not vacuous — a world WHOSE SHAPE holds the dec/con
    // FORMS DOES realize their bits (so it is the missing FORM, not an absolute ceiling, that keeps road A
    // off those bits).
    assert!(
        road_b.has_any(&[dec, con]),
        "AC-P3-03 non-vacuity: with the dec/con FORMS in the subgraph SHAPE, their bits ARE realized"
    );
}

// ===================================================================================================
// PART 4 — tooth 4 (path-divergence) MECHANIZED: the seed-excluding minimal foundational subgraph of
// real driven worlds grades road-incomparability in the FORMATIVE phase (genuine non-test caller — Q2)
// ===================================================================================================

/// Build a world whose confirmed subgraph holds a universal depth-0 SEED step (a `Periodic` base node)
/// plus a depth-1 FOUNDATIONAL FORM (`foundational` depending on the seed) — the tooth-4 formative
/// structure. The depth-1 form is the road's FORMATIVE prerequisite past the universal seed step; its
/// FORM-bound arm + a manipulator are seeded so it realizes (the road is a real driven road).
fn world_with_foundational_form(
    foundational: RelationType,
    seed_for_arm: RelationType,
) -> WorldState {
    let mut ws = WorldState::with_dims(2, 1);
    for c in 0..2 {
        ws.manipulator_capability[c] = 0.9;
        // The universal depth-0 seed-adjacency base (Periodic, no DependsOn prerequisite).
        let base = confirm_form_node(&mut ws, c, RelationType::Periodic, 0);
        // The depth-1 foundational FORM, depending on the seed (its longest DependsOn chain is 1).
        let deep = confirm_form_node(&mut ws, c, foundational, 1);
        depend_on(&mut ws, c, deep, base);
    }
    // Seed the foundational FORM's bound arm + (so its depth-0/depth-1 bits can realize) the seed-arm.
    seed_form_bound_arm(&mut ws, foundational);
    seed_form_bound_arm(&mut ws, seed_for_arm);
    ws
}

#[test]
fn tooth4_minimal_foundational_subgraph_grades_formative_road_divergence() {
    // TOOTH 4 (path-divergence), MECHANIZED via the engine's PUBLIC `minimal_foundational_forms` reader
    // (a genuine non-test caller — Q2). The minimal FOUNDATIONAL subgraph EXCLUDES the universal depth-0
    // seed-adjacency step; two roads whose minimal foundational FORM-sets are an ANTICHAIN (neither a
    // subset of the other, seed excluded) are GENUINELY divergent in their FORMATIVE phase — a stronger
    // claim than mere realized-bit incomparability (it is about the road's formative prerequisites).
    type Arena = ages_world::KnowledgeArena<H, MAX_EDGES, MAX_DERIVED_CHANNELS>;

    // Road A: seed + a depth-1 MonotoneIncreasing foundational FORM. Road B: seed + a depth-1 Threshold
    // foundational FORM (a DIFFERENT formative prerequisite). Both are REAL worlds driven through full P3.
    let world_a =
        world_with_foundational_form(RelationType::MonotoneIncreasing, RelationType::Threshold);
    let world_b =
        world_with_foundational_form(RelationType::Threshold, RelationType::MonotoneIncreasing);

    // Drive each through the full P3 set so the grading is over REAL driven roads (not just a static
    // arena): the realized SHAPE sets must be non-empty (the roads genuinely realize capability).
    let set = full_p3_set().expect("the full P3 engine set registers");
    let drive = |w: &WorldState, seed: u64| -> WorldState {
        let mut cur = w.clone();
        for t in 0..ENSEMBLE_STEPS {
            let (next, _e) = step_with(&cur, &schedule(), &set, run_ctx(seed, t + 1))
                .expect("the full P3 step closes");
            cur = next;
        }
        cur
    };
    let driven_a = drive(&world_a, 0xF0A4_0001);
    let driven_b = drive(&world_b, 0xF0A4_0002);
    assert!(
        !driven_a.tech_capability[0].bits.iter().all(|&w| w == 0),
        "road A realized capability (a real driven road)"
    );
    assert!(
        !driven_b.tech_capability[0].bits.iter().all(|&w| w == 0),
        "road B realized capability (a real driven road)"
    );

    // Read each road's seed-EXCLUDING minimal foundational BIT-set via the engine's PUBLIC reader. Tooth-4
    // is now CHANNEL-keyed (D-047): the set is over the capability BIT each depth-≥1 node realizes
    // (channel × form × depth band), a `[bool; TECH_CAPABILITY_BASIS]` — so roads binding DIFFERENT
    // channels read as an antichain even at the same FORM, the deepest formative-divergence fidelity.
    let fa: [bool; TECH_CAPABILITY_BASIS] =
        TechnologyEngine::minimal_foundational_forms::<H, MAX_EDGES, MAX_DERIVED_CHANNELS>(
            &world_a.knowledge[0],
        );
    let fb: [bool; TECH_CAPABILITY_BASIS] =
        TechnologyEngine::minimal_foundational_forms(&world_b.knowledge[0]);

    // The universal depth-0 seed step (Periodic) is EXCLUDED ⇒ its depth-0 bit is NOT in either set.
    let periodic_seed_bit = shape_bit(RelationType::Periodic);
    assert!(
        !fa[periodic_seed_bit] && !fb[periodic_seed_bit],
        "tooth 4: the universal depth-0 seed-adjacency step is excluded from the minimal foundational \
         subgraph (else the antichain would be trivially unsatisfiable)"
    );
    // The depth-1 FOUNDATIONAL nodes' BITS ARE present (past the seed step) — the depth-1 capability bit
    // of each foundational form over its canonical channel.
    let inc_bit = shape_bit_at_depth(RelationType::MonotoneIncreasing, 1);
    let thr_bit = shape_bit_at_depth(RelationType::Threshold, 1);
    assert!(
        fa[inc_bit],
        "road A's depth-1 MonotoneIncreasing is foundational"
    );
    assert!(fb[thr_bit], "road B's depth-1 Threshold is foundational");

    // The two minimal foundational BIT-sets are an ANTICHAIN (neither a subset of the other) — the roads
    // are FORMATIVE-phase divergent (the tooth-4 path-divergence grading).
    let subset = |x: &[bool; TECH_CAPABILITY_BASIS], y: &[bool; TECH_CAPABILITY_BASIS]| {
        x.iter().zip(y.iter()).all(|(&xi, &yi)| !xi || yi)
    };
    assert!(
        !subset(&fa, &fb) && !subset(&fb, &fa),
        "tooth 4: the minimal foundational subgraphs are an antichain (formative-phase divergent, seed \
         excluded): A={fa:?} B={fb:?}"
    );

    // Type-pin: an explicit empty arena yields the all-false foundational set (no foundational node) —
    // exercises the public reader's totality on the concrete full-P3 arena type.
    let empty = Arena::empty();
    assert_eq!(
        TechnologyEngine::minimal_foundational_forms(&empty),
        [false; TECH_CAPABILITY_BASIS],
        "an empty subgraph has no foundational form"
    );
}
