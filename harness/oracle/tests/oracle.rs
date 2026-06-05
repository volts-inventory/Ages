//! The P2 known-law ORACLE harness assertions (M4/P2, DECISIONS D-031 / D-032).
//!
//! Drives the `ages-science` search PUBLIC API STANDALONE (no live engine set) over the synthetic
//! PLANTED-LAW worlds in `ages_harness_oracle` and asserts the AC-P2 family END-TO-END. EVERY positive
//! assertion is paired with a NON-VACUITY counterexample that WOULD fail (LEARNINGS §E — the harness
//! standard). We assert behavioural PROPERTIES (recovery / ordering / symmetry / dependency), never
//! bit-parity against an external prototype (the Rust kernel is the only baseline, §I). The whole run
//! is deterministic (NF-1): driving twice yields identical verdicts.
// Domain jargon (AC-P2-*, NF-*, co-periodic, D-032, A ⊕ B, lattice-symmetry, ...) floods
// `doc_markdown` in this doc-heavy harness test file; a file-scoped allow is cleaner than backticking
// every prose token (LEARNINGS §D — each integration-test file is its own crate root).
#![allow(clippy::doc_markdown)]
// Test assertions use exact integer/enum compares + expect on Options for the verdict readouts.
#![allow(clippy::expect_used)]

use ages_constants::ConstantsTable;
use ages_harness_oracle::{
    conserved_world, flat_channel, gated, periodicity_channel, periodicity_world, raw,
    threshold_world,
};
use ages_science::channel::Channel;
use ages_science::gate::observe;
use ages_science::grammar::assert_lattice_symmetry;
use ages_science::ordering::{candidate_order, CandidateKey, ChannelKey, MAX_OPERANDS};
use ages_science::search::{step, ObservedChannel, StepInput, StepOutcome};
use ages_world::{
    ContentKey, KnowledgeArena, NodeId, PhenomenonId, QualBand, QualSign, RelationType, SenseId,
};

/// The oracle's standard arena sizing for the standalone search: the provisional caps are large
/// (`H = 256`), so a small but realistic arena exercises the live-hypothesis cap / eviction path
/// without an unwieldy fixture.
type Arena = KnowledgeArena<8, 32, 8>;

/// The provisional constants table — the source of every cap + the draw-schema version.
fn table() -> ConstantsTable {
    ConstantsTable::provisional()
}

/// A deterministic step input over a planted world (a fixed seed / tick / cell coordinate).
fn input<'a>(channels: &'a [ObservedChannel], constants: &'a ConstantsTable) -> StepInput<'a> {
    StepInput {
        channels,
        constants,
        seed: 0xA1B2_C3D4_E5F6_0718,
        macro_tick: 7,
        cell_index: 3,
    }
}

/// Drive the search ONE step over a planted world on a fresh arena, returning the outcome.
fn drive_once(channels: &[ObservedChannel]) -> StepOutcome {
    let t = table();
    let mut arena = Arena::empty();
    step(&mut arena, &input(channels, &t), None)
}

// ===================================================================================================
// AC-P2-01 — recover the law's SHAPE, NOT before its dependencies exist (D-032)
// ===================================================================================================

#[test]
fn ac_p2_01_the_phase_channel_dependency_is_published_only_by_a_periodicity_node() {
    // AC-P2-01 / D-032: a wave/co-periodic form is structurally UNREACHABLE until a periodicity node
    // has PUBLISHED its phase channel — the derived phase channel is the co-periodic's PREREQUISITE.
    // This test drives the dependency's CREATION end-to-end through the public `step`: a structured
    // PERIODICITY channel confirms a base periodicity node that PUBLISHES a phase channel (the
    // prerequisite the D-032 co-periodic gate keys on); a FLAT channel does NOT — so the dependency is
    // created CONDITIONALLY, never unconditionally. The co-periodic's GENERATION gate then keys on
    // that active phase channel (proven pre/post at the graph level below).
    let t = table();

    // A structured periodicity channel → the search confirms a base periodicity node AND publishes a
    // phase channel (the co-periodic prerequisite). Observed via `step`'s public readouts.
    let periodic = vec![periodicity_channel(1, 1, None)];
    let mut arena = Arena::empty();
    let out = step(&mut arena, &input(&periodic, &t), None);
    assert!(
        out.published_channel,
        "AC-P2-01: a periodicity node publishes its phase channel (the co-periodic prerequisite)"
    );
    let producer = out.committed.expect("a confirmed base periodicity node");
    assert!(
        ages_science::graph::has_in_use_channel(&arena, producer),
        "AC-P2-01: the published phase channel is ACTIVE (the D-032 gate would see it)"
    );

    // NON-VACUITY (the counterexample that WOULD fail if a phase channel were published
    // unconditionally): a FLAT channel confirms NO node and so publishes NO phase channel — the
    // prerequisite is NOT created, so a co-periodic form remains structurally unreachable.
    let flat = vec![flat_channel(2, 2)];
    let mut flat_arena = Arena::empty();
    let out_flat = step(&mut flat_arena, &input(&flat, &t), None);
    assert!(
        !out_flat.published_channel,
        "AC-P2-01 non-vacuity: a flat channel publishes NO phase channel (dependency not created)"
    );
    assert_eq!(
        in_use_channel_count(&flat_arena),
        0,
        "AC-P2-01 non-vacuity: no active phase channel exists without a periodicity node"
    );

    // And the D-032 GENERATION gate is genuine at the graph level: a co-periodic candidate's producer
    // must publish an ACTIVE channel. Before publication the producer is NOT publishing (the gate is
    // closed); after publication it IS (the gate opens) — the structural pre/post the search keys on.
    let mut gate_arena = Arena::empty();
    let base = ages_science::graph::insert_node(
        &mut gate_arena,
        ContentKey {
            sense: SenseId(9),
            phenomenon: PhenomenonId(9),
            relation: RelationType::Periodic,
        },
        QualBand::Strong,
        QualSign::Positive,
    );
    let ages_science::graph::InsertOutcome::Inserted(base_id) = base else {
        panic!("the base periodicity node inserted");
    };
    assert!(
        !ages_science::graph::has_in_use_channel(&gate_arena, base_id),
        "AC-P2-01: the co-periodic generation gate is CLOSED before publication"
    );
    assert!(ages_science::graph::confirm_node(&mut gate_arena, base_id));
    assert!(matches!(
        ages_science::graph::publish_channel(&mut gate_arena, base_id),
        ages_science::graph::PublishOutcome::Published(_)
    ));
    assert!(
        ages_science::graph::has_in_use_channel(&gate_arena, base_id),
        "AC-P2-01: the co-periodic generation gate OPENS once the phase channel is published (D-032)"
    );
}

#[test]
fn ac_p2_01_the_depth_1_coperiodic_chain_assembles_onto_a_published_base() {
    // AC-P2-01 END-TO-END VIA `step` (DECISIONS D-035 — chain assembly is now a SEARCH capability, not
    // a graph-ops demo): step 1 over a RAW periodicity channel confirms a base periodicity node and
    // PUBLISHES its phase channel (the prerequisite), driven through `step`. A later `step`, feeding the
    // DERIVED phase channel (a DISTINCT published variable flagged derived from the producer), COMMITS
    // the depth-1 co-periodic AND wires the `DependsOn` edge onto the producer — the wave composes onto
    // the periodicity node ON MERIT (the co-periodic's JOINT phase-lock support clears base-occam). This
    // is a `step`-COMMITTED result, NOT hand-built graph ops.
    let t = table();
    let mut arena = Arena::empty();

    let chans1 = vec![periodicity_channel(1, 1, None)];
    let out1 = step(&mut arena, &input(&chans1, &t), None);
    let producer = out1
        .committed
        .expect("AC-P2-01: a base periodicity node confirmed via step");
    assert!(
        out1.published_channel,
        "AC-P2-01: the base periodicity node published a phase channel (the dependency)"
    );
    assert_eq!(
        ages_science::graph::dependency_depth(&arena, producer, t.caps.graph_depth_cap),
        0,
        "AC-P2-01: the base periodicity node is at dependency depth 0 (over a RAW channel)"
    );
    assert!(
        ages_science::graph::has_in_use_channel(&arena, producer),
        "AC-P2-01: the producer publishes an active phase channel (the co-periodic prerequisite)"
    );
    // Baseline: the producer has no dependent yet — the wave has not composed.
    assert!(
        !ages_science::graph::has_live_descendant(&arena, producer),
        "AC-P2-01 baseline: no co-periodic has composed onto the producer yet"
    );
    // Re-stepping the SAME raw channel does NOT re-commit the confirmed base (the D-035 (a) progress
    // fix) — the search advances instead of re-committing.
    let out1b = step(&mut arena, &input(&chans1, &t), out1.rotation_cursor);
    assert_eq!(
        ages_science::graph::live_node_count(&arena),
        1,
        "AC-P2-01 / D-035 (a): the confirmed base is NOT re-committed (progress holds)"
    );

    // A later `step` feeds the DERIVED phase channel — a DISTINCT channel (2,2) flagged as derived from
    // the producer. The co-periodic over it is generable + confirmable on its JOINT phase-lock merit;
    // `step` COMMITS it and wires the `DependsOn` edge onto the producer.
    let chans2 = vec![periodicity_channel(2, 2, Some((producer, 0)))];
    let out2 = step(&mut arena, &input(&chans2, &t), out1b.rotation_cursor);
    let coperiodic_id = out2
        .committed
        .expect("AC-P2-01: the depth-1 co-periodic COMMITTED via step (D-035)");
    assert_ne!(
        coperiodic_id, producer,
        "AC-P2-01: a NEW dependent node, distinct from the producer"
    );

    // The depth-1 chain assembled THROUGH `step`: the producer now has a live descendant (the
    // co-periodic) and the co-periodic's dependency depth is 1 (one edge onto the base periodicity node).
    assert!(
        ages_science::graph::has_live_descendant(&arena, producer),
        "AC-P2-01: the co-periodic composed onto the base periodicity node (a depth-1 chain via step)"
    );
    assert_eq!(
        ages_science::graph::dependency_depth(&arena, coperiodic_id, t.caps.graph_depth_cap),
        1,
        "AC-P2-01: the co-periodic sits one dependency edge deeper than the base periodicity node"
    );

    // NON-VACUITY: the edge wiring is NOT unconditional — an edge onto a NON-existent producer slot is
    // REJECTED (no dangling dependency), so the chain only assembles onto a real published producer.
    let dangling = ages_science::graph::add_edge(
        &mut arena,
        coperiodic_id,
        NodeId(7), // an empty slot — not a live node
        ages_world::EdgeKind::DependsOn,
    );
    assert_eq!(
        dangling,
        ages_science::graph::EdgeOutcome::InvalidEndpoint,
        "AC-P2-01 non-vacuity: a dependency onto a non-existent producer is rejected (no dangling chain)"
    );
}

// ===================================================================================================
// AC-P2-02 — the JOINT contingency-grid / derived-quantity recovers a law marginals miss
// ===================================================================================================

#[test]
fn ac_p2_02_conserved_law_recovered_by_the_derived_quantity_not_marginals() {
    // AC-P2-02: a CONSERVED / TRADE-OFF law (A ⊕ B ≡ const) is recovered by the joint derived-quantity
    // summary, NOT by marginals alone.
    let (conserved, control) = conserved_world();
    let conserved_summary = conserved.channel.summary();
    let control_summary = control.channel.summary();

    // NON-VACUITY: the marginals are byte-IDENTICAL — a marginal-only view CANNOT distinguish the
    // planted conserved pair from the independent control.
    assert_eq!(
        conserved_summary.marginal_a(),
        control_summary.marginal_a(),
        "AC-P2-02 non-vacuity: marginal A is identical (marginals cannot tell them apart)"
    );
    assert_eq!(
        conserved_summary.marginal_b(),
        control_summary.marginal_b(),
        "AC-P2-02 non-vacuity: marginal B is identical (marginals cannot tell them apart)"
    );

    // The JOINT summary CAN distinguish them: the conserved pair's DERIVED quantity concentrates in
    // ONE band; the independent control's spreads across several.
    let conserved_spread = occupied_bands(conserved_summary.derived());
    let control_spread = occupied_bands(control_summary.derived());
    assert_eq!(
        conserved_spread, 1,
        "AC-P2-02: the conserved sum lands in a single derived band (the law's signature)"
    );
    assert!(
        conserved_spread < control_spread,
        "AC-P2-02: the derived quantity distinguishes the conserved law ({conserved_spread}) from \
         the independent control ({control_spread}) — marginals cannot"
    );
    // And the contingency grids differ — the joint structure marginals miss.
    assert_ne!(
        conserved_summary.grid(),
        control_summary.grid(),
        "AC-P2-02: the contingency grid distinguishes joint structures marginals cannot"
    );
}

#[test]
fn ac_p2_02_threshold_gated_law_recovered_by_the_grid_not_marginals() {
    // AC-P2-02: a THRESHOLD / GATED (regime-switch) law is recovered by the joint contingency GRID,
    // NOT by marginals alone.
    let (gated_chan, control) = threshold_world();
    let gated_summary = gated_chan.channel.summary();
    let control_summary = control.channel.summary();

    // NON-VACUITY: identical marginals — a marginal-only view cannot tell the gated channel from the
    // (no-gate) control with the same marginal band occupancy.
    assert_eq!(
        gated_summary.marginal_a(),
        control_summary.marginal_a(),
        "AC-P2-02 non-vacuity: marginal A identical (marginals cannot distinguish the gate)"
    );
    assert_eq!(
        gated_summary.marginal_b(),
        control_summary.marginal_b(),
        "AC-P2-02 non-vacuity: marginal B identical (marginals cannot distinguish the gate)"
    );
    // The GRID distinguishes them (the gated step occupancy vs the control's pairing).
    assert_ne!(
        gated_summary.grid(),
        control_summary.grid(),
        "AC-P2-02: only the contingency grid recovers the gated/threshold relationship"
    );
}

// ===================================================================================================
// AC-P2-03 — stepping FAR forward keeps search cost bounded (flat per-step working set)
// ===================================================================================================

#[test]
fn ac_p2_03_far_forward_stepping_keeps_the_working_set_bounded() {
    // AC-P2-03: stepping a planted world FAR forward keeps search cost bounded — the working set
    // (candidate frontier + arena) does NOT grow with deep time.
    let t = table();
    let budget = t.caps.candidates_per_step as usize;
    let chans = periodicity_world(12);
    let mut arena = Arena::empty();
    let mut cursor = None;
    let mut max_frontier = 0usize;
    for tick in 0..2_000u64 {
        let inp = StepInput {
            channels: &chans,
            constants: &t,
            seed: 1,
            macro_tick: tick,
            cell_index: 0,
        };
        let out = step(&mut arena, &inp, cursor);
        cursor = out.rotation_cursor;
        max_frontier = max_frontier.max(out.frontier.len());
        // The arena never exceeds its H cap (the working set is bounded across deep time).
        assert!(
            ages_science::graph::live_node_count(&arena) <= 8,
            "AC-P2-03: live nodes stay within the H cap across deep time"
        );
    }
    assert!(
        max_frontier <= budget,
        "AC-P2-03: the frontier ({max_frontier}) stays bounded by candidates_per_step ({budget})"
    );
    // NON-VACUITY: the bound is BINDING, not vacuously zero — the frontier is genuinely non-trivial.
    assert!(
        max_frontier > 0,
        "AC-P2-03 non-vacuity: the frontier is non-empty (the bound is real, not vacuous)"
    );
}

// ===================================================================================================
// AC-P2-05 — anti-stall: a STRUCTURED channel always yields a confirmable node (passive path)
// ===================================================================================================

#[test]
fn ac_p2_05_structured_channel_confirms_via_passive_observation_no_manipulation() {
    // AC-P2-05: a STRUCTURED channel always yields a confirmable node — INCLUDING for a manipulator-
    // poor lineage, via the PASSIVE-observation path (no manipulation is modeled or required).
    let chans = vec![periodicity_channel(1, 1, None)];
    let out = drive_once(&chans);
    assert!(
        out.committed.is_some(),
        "AC-P2-05: a structured channel confirms a node from passive observation alone"
    );
    assert!(
        out.above_floor >= 1,
        "AC-P2-05: at least one above-floor (confirmable) candidate"
    );

    // NON-VACUITY: a FLAT / unstructured channel yields NO confirmable node — the anti-stall path
    // keys on genuine structure, not always-confirm.
    let flat = vec![flat_channel(2, 2)];
    let out_flat = drive_once(&flat);
    assert!(
        out_flat.committed.is_none(),
        "AC-P2-05 non-vacuity: a flat channel yields NO confirmable node (not always-confirm)"
    );
}

// ===================================================================================================
// AC-P2-07 — under SPARSE/degenerate data the engine can be WRONG (no ground-truth oracle)
// ===================================================================================================

#[test]
fn ac_p2_07_engine_confirms_an_unverifiable_form_under_sparse_data() {
    // AC-P2-07: under SPARSE / degenerate data the engine can be WRONG — it confirms a plausible-but-
    // unverifiable form. The test does NOT assert the form is "right" (the engine has no ground-truth
    // oracle — it reads only gated bands, anti-omniscience). The load-bearing claim is that it COMMITS
    // a non-verifiable form.
    //
    // Two structured-LOOKING channels whose true (unknown to the search) relation could be anything;
    // the search forms binary candidates and confirms SOME relation over them.
    let chans = vec![
        periodicity_channel(1, 1, None),
        periodicity_channel(2, 2, None),
    ];
    let out = drive_once(&chans);
    assert!(
        out.committed.is_some(),
        "AC-P2-07: the search confirms a form under sparse data — possibly WRONG"
    );
    let key = out.committed_key.expect("a committed form");
    // The confirmed form was a GENERATED candidate (a real frontier form it cannot verify is true),
    // not a hallucinated one — the fallibility is in CONFIRMING an unverifiable form.
    assert!(
        out.frontier.contains(&key),
        "AC-P2-07: the confirmed form was a generated candidate (it cannot know it is true)"
    );

    // NON-VACUITY: a FLAT channel under (even sparser) degenerate data confirms NOTHING — the
    // fallible commit keys on a generated candidate clearing the floor, not on always-committing.
    let flat = vec![flat_channel(9, 9)];
    let out_flat = drive_once(&flat);
    assert!(
        out_flat.committed.is_none(),
        "AC-P2-07 non-vacuity: degenerate (flat) data confirms nothing (not always-commit)"
    );
}

// ===================================================================================================
// AC-P2-09 — a DEEP dependency chain assembles under the live-hypothesis cap (foundations protected)
// ===================================================================================================

#[test]
fn ac_p2_09_deep_chain_assembles_under_the_cap_foundations_protected() {
    // AC-P2-09: a DEEP dependency chain assembles under the live-hypothesis cap — foundations are
    // PROTECTED, not thrashed. First (driving the public `step` over a planted periodicity world far
    // forward) the arena stays within the H cap and the dependency chain never exceeds graph_depth_cap
    // — the bounded-cost invariant under deep time. Then we assemble a genuine DEEP chain through the
    // public graph ops and prove eviction DISASSEMBLES it from the TOP (foundations last).
    let t = table();
    let chans = periodicity_world(10);
    let mut arena = Arena::empty();
    let mut cursor = None;
    let depth_cap = t.caps.graph_depth_cap;
    for tick in 0..300u64 {
        let inp = StepInput {
            channels: &chans,
            constants: &t,
            seed: 9,
            macro_tick: tick,
            cell_index: 0,
        };
        let out = step(&mut arena, &inp, cursor);
        cursor = out.rotation_cursor;
        assert!(
            ages_science::graph::live_node_count(&arena) <= 8,
            "AC-P2-09: the arena stays within the live-hypothesis cap H under deep time"
        );
        // The DependsOn chain never grows past graph_depth_cap (measured with HEADROOM so the assert
        // is NOT tautological — max_graph_depth self-clamps to its arg, which we set strictly larger).
        assert!(
            ages_science::graph::max_graph_depth(&arena, depth_cap.saturating_add(8)) <= depth_cap,
            "AC-P2-09: the dependency chain stays within graph_depth_cap (measured with headroom)"
        );
    }

    // A genuine DEEP dependency chain assembled through the public graph ops disassembles from the TOP
    // (the only leaf), foundations-last — the AC-P2-09 dependency-protected eviction. Plus a
    // non-vacuity counterexample proving a plain leaf IS evictable (the rule is not "never evict").
    assert_deep_chain_disassembles_from_the_top(depth_cap);
    assert_a_plain_leaf_is_evictable_but_a_foundation_is_not();
}

/// AC-P2-09 (deep chain): assemble a depth-4 `DependsOn` chain through the public graph ops
/// (`chain[4] -> ... -> chain[0]`, with `chain[0]` also publishing a phase channel — doubly a
/// foundation) and prove eviction disassembles it from the TOP (the only leaf), foundations-last.
fn assert_deep_chain_disassembles_from_the_top(depth_cap: u32) {
    let mut deep = KnowledgeArena::<6, 16, 4>::empty();
    let mut chain: Vec<NodeId> = Vec::new();
    for k in 0..=4u16 {
        let ages_science::graph::InsertOutcome::Inserted(id) = ages_science::graph::insert_node(
            &mut deep,
            ContentKey {
                sense: SenseId(k),
                phenomenon: PhenomenonId(k),
                relation: RelationType::Periodic,
            },
            QualBand::Strong,
            QualSign::Positive,
        ) else {
            panic!("the chain node inserted");
        };
        assert!(ages_science::graph::confirm_node(&mut deep, id));
        chain.push(id);
    }
    // chain[0] publishes a phase channel (a foundation by an in-use channel too).
    assert!(matches!(
        ages_science::graph::publish_channel(&mut deep, chain[0]),
        ages_science::graph::PublishOutcome::Published(_)
    ));
    // Wire chain[k+1] -> chain[k] DependsOn edges (the consumer depends on the producer below it).
    for k in 0..4usize {
        assert!(matches!(
            ages_science::graph::add_edge(
                &mut deep,
                chain[k + 1],
                chain[k],
                ages_world::EdgeKind::DependsOn,
            ),
            ages_science::graph::EdgeOutcome::Inserted(_)
        ));
    }
    // The chain genuinely has depth 4 (the foundation chain[0] sits at the base).
    assert_eq!(
        ages_science::graph::dependency_depth(&deep, chain[4], depth_cap),
        4,
        "AC-P2-09: a depth-4 dependency chain assembled under the cap"
    );

    // EVERY non-top node is a protected FOUNDATION (a live descendant); only the TOP (chain[4]) is a
    // leaf. Eviction must take the top, never a foundation — the chain disassembles foundations-last.
    for &id in &chain[..4] {
        assert!(
            !ages_science::graph::is_evictable(&deep, id),
            "AC-P2-09: every non-top chain node is a protected foundation (not evictable)"
        );
    }
    assert!(
        ages_science::graph::is_evictable(&deep, chain[4]),
        "AC-P2-09: the chain TOP is the only evictable leaf"
    );
    let victim = ages_science::graph::evict_one(&mut deep).expect("the leaf is evictable");
    assert_eq!(
        victim, chain[4],
        "AC-P2-09: eviction disassembles from the TOP (foundations protected, not thrashed)"
    );
    // chain[0] (doubly protected — a live descendant AND a published channel) is untouched.
    assert!(
        ages_science::graph::has_in_use_channel(&deep, chain[0]),
        "AC-P2-09: the doubly-protected foundation base survives eviction"
    );
}

/// AC-P2-09 NON-VACUITY: the foundation protection is REAL — a plain proposed leaf IS evictable while
/// a publishing foundation is NOT, so the rule is not a blanket "never evict anything".
fn assert_a_plain_leaf_is_evictable_but_a_foundation_is_not() {
    let mut tiny = KnowledgeArena::<2, 4, 4>::empty();
    let base = ages_science::graph::insert_node(
        &mut tiny,
        ContentKey {
            sense: SenseId(1),
            phenomenon: PhenomenonId(1),
            relation: RelationType::Periodic,
        },
        QualBand::Strong,
        QualSign::Positive,
    );
    let ages_science::graph::InsertOutcome::Inserted(base_id) = base else {
        panic!("inserted");
    };
    assert!(ages_science::graph::confirm_node(&mut tiny, base_id));
    let _ = ages_science::graph::publish_channel(&mut tiny, base_id);
    let leaf = ages_science::graph::insert_node(
        &mut tiny,
        ContentKey {
            sense: SenseId(2),
            phenomenon: PhenomenonId(2),
            relation: RelationType::None,
        },
        QualBand::Weak,
        QualSign::Unknown,
    );
    let ages_science::graph::InsertOutcome::Inserted(leaf_id) = leaf else {
        panic!("inserted");
    };
    assert!(
        !ages_science::graph::is_evictable(&tiny, base_id),
        "AC-P2-09 non-vacuity: a publishing foundation is NOT evictable (protected)"
    );
    assert!(
        ages_science::graph::is_evictable(&tiny, leaf_id),
        "AC-P2-09 non-vacuity: a plain leaf IS evictable (so the protection is real, not blanket)"
    );
    // Evicting once removes the LEAF, never the foundation.
    let victim = ages_science::graph::evict_one(&mut tiny).expect("an evictable leaf exists");
    assert_eq!(
        victim, leaf_id,
        "AC-P2-09: eviction takes the leaf, the foundation is protected"
    );
}

// ===================================================================================================
// AC-P2-10 — the planted law is STILL recovered under a TIGHT candidates_per_step budget
// ===================================================================================================

#[test]
fn ac_p2_10_planted_law_recovered_under_a_tight_budget() {
    // AC-P2-10: under a TIGHT candidates_per_step budget the planted-structure candidate is still
    // reachable across steps — it is never permanently starved by the budget truncation.
    let mut t = table();
    t.caps.candidates_per_step = 2; // a very tight budget

    // A planted strongly-structured periodicity channel with the SMALLEST content key (0,0) — so the
    // canonical-order truncation must keep it in the bounded frontier every step — plus filler.
    let mut chans = vec![periodicity_channel(0, 0, None)];
    for i in 5..12u16 {
        chans.push(periodicity_channel(i, 0, None));
    }
    let planted = CandidateKey::from_content_keys(
        RelationType::Periodic,
        &[ContentKey {
            sense: SenseId(0),
            phenomenon: PhenomenonId(0),
            relation: RelationType::None,
        }],
    );

    let mut arena = Arena::empty();
    let mut cursor = None;
    // The planted structure is reachable UNTIL it commits; then the D-035 (a) PROGRESS fix excludes its
    // now-confirmed content-key so the search ADVANCES (it does not endlessly re-commit it). So: it is
    // present in the bounded frontier every step BEFORE it commits (never starved by the tight budget),
    // it DOES commit, and once confirmed it leaves the frontier (progress holds).
    let mut planted_present_until_commit = true;
    let mut committed_tick: Option<u64> = None;
    for tick in 0..50u64 {
        let inp = StepInput {
            channels: &chans,
            constants: &t,
            seed: 5,
            macro_tick: tick,
            cell_index: 0,
        };
        let out = step(&mut arena, &inp, cursor);
        cursor = out.rotation_cursor;
        assert!(
            out.frontier.len() <= 2,
            "AC-P2-10: the frontier respects the tight budget"
        );
        if committed_tick.is_none() {
            if !out.frontier.contains(&planted) {
                planted_present_until_commit = false;
            }
            if out.committed_key == Some(planted) {
                committed_tick = Some(tick);
            }
        } else {
            assert!(
                !out.frontier.contains(&planted),
                "AC-P2-10 / D-035 (a): the confirmed planted base is excluded from re-selection (progress)"
            );
        }
    }
    assert!(
        planted_present_until_commit,
        "AC-P2-10: the planted structure stays in the bounded frontier until it commits (never starved)"
    );
    assert!(
        committed_tick.is_some(),
        "AC-P2-10: the planted structure was REACHABLE — it committed (not merely frontier-present)"
    );

    // And reachability is not merely frontier-presence: with a budget that fits the planted unary as
    // the best candidate (no higher-support binary competitor), it COMMITS.
    let mut solo = table();
    solo.caps.candidates_per_step = 4;
    let solo_chans = vec![periodicity_channel(0, 0, None)];
    let mut solo_arena = Arena::empty();
    let out = step(
        &mut solo_arena,
        &StepInput {
            channels: &solo_chans,
            constants: &solo,
            seed: 5,
            macro_tick: 0,
            cell_index: 0,
        },
        None,
    );
    assert_eq!(
        out.committed_key,
        Some(planted),
        "AC-P2-10: under a workable budget the planted law is recovered (committed)"
    );

    // NON-VACUITY: a budget of ZERO recovers NOTHING (an empty frontier) — proving the recovery hinges
    // on a non-degenerate budget, not on always-finding the law.
    let mut starved = table();
    starved.caps.candidates_per_step = 0;
    let mut starved_arena = Arena::empty();
    let out_starved = step(
        &mut starved_arena,
        &StepInput {
            channels: &solo_chans,
            constants: &starved,
            seed: 5,
            macro_tick: 0,
            cell_index: 0,
        },
        None,
    );
    assert!(
        out_starved.frontier.is_empty(),
        "AC-P2-10 non-vacuity: a zero budget starves the frontier (recovery needs a real budget)"
    );
    assert!(
        out_starved.committed.is_none(),
        "nothing committed at budget 0"
    );
}

// ===================================================================================================
// AC-P2-11 — candidate-ordering PARITY BY CONTRACT (the content-key tuple, never numeric scores)
// ===================================================================================================

#[test]
fn ac_p2_11_search_frontier_order_equals_the_canonical_candidate_order() {
    // AC-P2-11 (parity by CONTRACT): the search's candidate ORDER EQUALS the canonical
    // `ordering::candidate_order` on a planted set — parity is on the ORDERING (the content-key
    // tuple), NEVER on numeric scores. The golden baseline is the Rust kernel only.
    let t = table();
    let chans = periodicity_world(5);
    let mut arena = Arena::empty();
    let out = step(&mut arena, &input(&chans, &t), None);

    // The search's frontier (the order it emits) must equal the SAME keys re-sorted by the canonical
    // candidate_order — i.e. the frontier is in canonical content-key order, by contract.
    let mut canonical = out.frontier.clone();
    canonical.sort_by(candidate_order);
    assert_eq!(
        out.frontier, canonical,
        "AC-P2-11: the search frontier order EQUALS the canonical candidate_order (content-key tuple)"
    );
    // It is genuinely non-decreasing under the canonical order (a real ordering, not a no-op).
    for w in out.frontier.windows(2) {
        assert_ne!(
            candidate_order(&w[0], &w[1]),
            core::cmp::Ordering::Greater,
            "AC-P2-11: the frontier is sorted under the canonical order"
        );
    }
    // The frontier is non-trivial (more than one entry) so the ordering claim is binding.
    assert!(
        out.frontier.len() >= 2,
        "AC-P2-11: the planted set yields a multi-candidate frontier (the order claim is binding)"
    );

    // PARITY IS INPUT-ORDER INVARIANT: the SAME planted set in a DIFFERENT input order produces the
    // IDENTICAL frontier order (the order keys on content, never allocation/insertion order, NF-1).
    let mut shuffled = chans.clone();
    shuffled.reverse();
    let mut arena2 = Arena::empty();
    let out2 = step(&mut arena2, &input(&shuffled, &t), None);
    assert_eq!(
        out.frontier, out2.frontier,
        "AC-P2-11: the frontier order is input-order independent (content-keyed parity)"
    );

    // NON-VACUITY: the canonical order is NOT the trivial identity — a deliberately REVERSED frontier
    // does NOT equal the canonical order (so the parity assertion above has teeth).
    if out.frontier.len() >= 2 {
        let mut reversed = out.frontier.clone();
        reversed.reverse();
        assert_ne!(
            reversed, canonical,
            "AC-P2-11 non-vacuity: a reversed frontier is NOT in canonical order (parity is real)"
        );
    }
}

#[test]
fn ac_p2_11_canonical_order_is_a_pure_function_of_the_content_key_tuple_not_scores() {
    // AC-P2-11: parity is on the content-key TUPLE — never numeric scores. We derive two candidate
    // keys with the SAME content (sense, phenomenon, relation) and assert they compare Equal, and that
    // a different content key compares unequal — the order depends ONLY on the content-key tuple.
    let k_a = CandidateKey::from_content_keys(
        RelationType::Periodic,
        &[ContentKey {
            sense: SenseId(3),
            phenomenon: PhenomenonId(1),
            relation: RelationType::None,
        }],
    );
    let k_a2 = CandidateKey::from_content_keys(
        RelationType::Periodic,
        &[ContentKey {
            sense: SenseId(3),
            phenomenon: PhenomenonId(1),
            relation: RelationType::None,
        }],
    );
    assert_eq!(
        candidate_order(&k_a, &k_a2),
        core::cmp::Ordering::Equal,
        "AC-P2-11: equal content-key tuples compare Equal (order is a pure fn of the tuple)"
    );
    let k_b = CandidateKey::from_content_keys(
        RelationType::Periodic,
        &[ContentKey {
            sense: SenseId(3),
            phenomenon: PhenomenonId(2),
            relation: RelationType::None,
        }],
    );
    // sense 3, phenomenon 1 < 2 → k_a orders strictly before k_b (channel-key major component).
    assert_eq!(
        candidate_order(&k_a, &k_b),
        core::cmp::Ordering::Less,
        "AC-P2-11: the order is a deterministic total order over the content-key tuple"
    );
    // MAX_OPERANDS pins the operand-tuple bound to the versioned arity cap (NF-3 — the parity tuple
    // is bounded at the type level).
    assert_eq!(MAX_OPERANDS, table().caps.arity_cap as usize);
}

// ===================================================================================================
// AC-P2-12 — the grammar-symmetry / lattice-symmetry assertion holds (re-asserted on the harness)
// ===================================================================================================

#[test]
fn ac_p2_12_grammar_lattice_symmetry_holds_on_the_harness() {
    // AC-P2-12: the grammar-symmetry / lattice-symmetry assertion holds — re-asserted from the harness
    // (driving the science crate's PUBLIC `assert_lattice_symmetry`). No form/operand configuration is
    // reachable by FEWER dependency edges than its channel-relabeling rotations.
    assert!(
        assert_lattice_symmetry(),
        "AC-P2-12: the authored relation grammar is lattice-symmetric"
    );

    // NON-VACUITY: the lattice-symmetry property is genuinely discriminating — a channel-relabeling
    // INVARIANT (a symmetric relation type) yields the SAME canonical candidate key under operand
    // swap, while an ORDERED relation type does NOT (so the symmetry structure is real, not trivial).
    // Conservation is SYMMETRIC: swapping the two operand channels yields the SAME key.
    let conserved_ab = CandidateKey::new(
        RelationType::Conservation,
        &[
            ChannelKey::new(SenseId(5), PhenomenonId(1)),
            ChannelKey::new(SenseId(2), PhenomenonId(9)),
        ],
    );
    let conserved_ba = CandidateKey::new(
        RelationType::Conservation,
        &[
            ChannelKey::new(SenseId(2), PhenomenonId(9)),
            ChannelKey::new(SenseId(5), PhenomenonId(1)),
        ],
    );
    assert_eq!(
        conserved_ab, conserved_ba,
        "AC-P2-12: a symmetric relation type is relabel-invariant (lattice symmetry has teeth)"
    );
    // Threshold is ORDERED: swapping operands yields a DIFFERENT key — the non-vacuity counterexample
    // proving the symmetry/ordered distinction is real, not blanket.
    let threshold_ab = CandidateKey::new(
        RelationType::Threshold,
        &[
            ChannelKey::new(SenseId(5), PhenomenonId(1)),
            ChannelKey::new(SenseId(2), PhenomenonId(9)),
        ],
    );
    let threshold_ba = CandidateKey::new(
        RelationType::Threshold,
        &[
            ChannelKey::new(SenseId(2), PhenomenonId(9)),
            ChannelKey::new(SenseId(5), PhenomenonId(1)),
        ],
    );
    assert_ne!(
        threshold_ab, threshold_ba,
        "AC-P2-12 non-vacuity: an ordered relation type is position-sensitive (symmetry is not blanket)"
    );
}

// ===================================================================================================
// Determinism (NF-1) — the whole oracle run is deterministic: drive twice ⇒ identical verdicts
// ===================================================================================================

#[test]
fn determinism_driving_the_oracle_twice_yields_identical_verdicts() {
    // NF-1 / AC-P2-08: driving the whole oracle run twice produces byte-identical arenas + identical
    // outcomes across ALL planted worlds.
    let t = table();
    let worlds: Vec<Vec<ObservedChannel>> = vec![
        periodicity_world(4),
        vec![threshold_world().0],
        vec![conserved_world().0],
        vec![flat_channel(7, 7)],
    ];
    for chans in &worlds {
        let run = || {
            let mut arena = Arena::empty();
            let out = step(&mut arena, &input(chans, &t), None);
            (arena, out)
        };
        let (a1, o1) = run();
        let (a2, o2) = run();
        assert_eq!(
            a1, a2,
            "NF-1: byte-identical arena on a re-driven oracle world"
        );
        assert_eq!(
            o1, o2,
            "NF-1: identical outcome on a re-driven oracle world"
        );
    }

    // NON-VACUITY: a DIFFERENT planted world yields a DIFFERENT outcome — the determinism is not the
    // trivial "every run is identical regardless of input".
    let out_a = drive_once(&periodicity_world(4));
    let out_b = drive_once(&periodicity_world(2));
    assert_ne!(
        out_a.frontier, out_b.frontier,
        "determinism non-vacuity: different planted worlds yield different frontiers"
    );
}

#[test]
fn determinism_multi_step_run_is_reproducible_across_a_full_trajectory() {
    // NF-1: a MULTI-STEP run (with the rotation cursor threaded across steps) is reproducible — two
    // full trajectories over the same planted world agree at every step.
    let t = table();
    let chans = periodicity_world(6);
    let trajectory = || {
        let mut arena = Arena::empty();
        let mut cursor = None;
        let mut outs: Vec<StepOutcome> = Vec::new();
        for tick in 0..40u64 {
            let inp = StepInput {
                channels: &chans,
                constants: &t,
                seed: 11,
                macro_tick: tick,
                cell_index: 2,
            };
            let out = step(&mut arena, &inp, cursor);
            cursor = out.rotation_cursor;
            outs.push(out);
        }
        (arena, outs)
    };
    let (a1, o1) = trajectory();
    let (a2, o2) = trajectory();
    assert_eq!(
        a1, a2,
        "NF-1: the full trajectory's final arena is reproducible"
    );
    assert_eq!(
        o1, o2,
        "NF-1: every step outcome along the trajectory is reproducible"
    );
}

// ===================================================================================================
// Helpers (pure, deterministic)
// ===================================================================================================

/// How many live nodes in the arena publish an IN-USE (active) derived phase channel — the AC-P2-01
/// co-periodic prerequisite. Zero before any periodicity node confirms + publishes; the D-032
/// generation gate keys on this. Driven through the public graph API.
fn in_use_channel_count(arena: &Arena) -> usize {
    let mut count = 0usize;
    for i in 0..arena.nodes.capacity() {
        let id = NodeId(u16::try_from(i).unwrap_or(u16::MAX));
        if ages_science::graph::has_in_use_channel(arena, id) {
            count += 1;
        }
    }
    count
}

/// How many distinct bands in a fixed band-count array are occupied (count > 0) — the spread axis used
/// by the AC-P2-02 derived-quantity assertions.
fn occupied_bands(counts: &[u32]) -> u32 {
    let mut n = 0u32;
    for &c in counts {
        if c > 0 {
            n += 1;
        }
    }
    n
}

/// A small smoke that the basic gate + channel builders behave as the AC tests assume (the planted
/// stimuli land in the expected interior bands) — a guard against a silent gate re-banding breaking the
/// planted-world assumptions (LEARNINGS §L39: trace the actual band levels before asserting).
#[test]
fn planted_stimuli_land_in_the_expected_gate_bands() {
    use ages_harness_oracle::{STIM_LEVEL_1, STIM_LEVEL_2, STIM_LEVEL_3, STIM_SATURATING};
    assert_eq!(gated(STIM_LEVEL_1).level(), 1, "stim 1 → gate level 1");
    assert_eq!(gated(STIM_LEVEL_2).level(), 2, "stim 2 → gate level 2");
    assert_eq!(gated(STIM_LEVEL_3).level(), 3, "stim 3 → gate level 3");
    // A periodicity channel is genuinely structured (a non-zero admission score) — the planted law has
    // real structure for the search to recover.
    let chan: Channel = periodicity_channel(1, 1, None).channel;
    assert!(
        chan.score() > 0,
        "the planted periodicity channel is structured"
    );
    // The flat channel is genuinely flat (zero structured variation) — the non-vacuity counterexample
    // is real.
    let flat: Channel = flat_channel(2, 2).channel;
    assert_eq!(
        flat.score(),
        0,
        "the flat channel has no structured variation"
    );
    // The saturating observation registers + saturates (the strong passive-observation signal).
    let g = observe(&raw(&[STIM_SATURATING, STIM_SATURATING]));
    assert!(
        g.registered() && g.saturated(),
        "the passive observation is strong"
    );
}
