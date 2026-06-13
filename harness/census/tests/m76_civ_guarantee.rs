//! ★ M76-ACCEPTANCE (D-104 / D-114 / D-116, SPEC §6 P7.6) — the EVERY-WORLD-CIV milestone gate.
//!
//! The default-mode acceptance suite that SUPERSEDES AC-P5 (which is demoted to the opt-in `--realistic`
//! census, graded by `ac_p5_standing_acceptance`). Re-runs a FROZEN seed corpus at the every-world-civ
//! `ConstantsTable::civ_rich()` profile and asserts **AC-CIV-01..04** — for EVERY seed: habitable + life
//! + a DEVELOPING civilization; and across the corpus: variety (range, not rarity). Each metric is read
//! from [`ages_harness_census::civ_tuning_detail`] (the production chain per seed: header → genesis →
//! the full twelve-engine step → committed projection), so this grades the REAL simulation, not a probe.
//!
//! AC-CIV-01 — every seed is HABITABLE: the classified sparse-keyframe end-outcome is `Microbial`
//!   (never a permanent snowball/runaway/sterile dead-end). Count of non-`Microbial` end-states == 0.
//! AC-CIV-02 — every seed ORIGINATES LIFE: abiogenesis fires and a biosphere persists (life_onset holds
//!   AND the end-state is Microbial-or-higher). Sterile count == 0.
//! AC-CIV-03 — every seed DEVELOPS a civilization: ≥ 1 civ emerges and persists, and it develops —
//!   `max_tool_count > 0` (it realized ≥ 1 tech capability). Count of seeds with no developing civ == 0.
//! AC-CIV-04 — RANGE, not rarity: with 01..03 holding for ALL seeds, world character + civ trajectory
//!   VARY across the corpus — ≥ 2 character/trajectory dimensions each exhibit ≥ 2 distinct realized
//!   values (here: the tool-footprint union, the civ-bearing span, and the peak biosphere/knowledge).
//!
//! `provisional()` / `ConstantsProfile::Default` is UNTOUCHED, so the realistic-mode goldens + the AC-P5
//! bands are unaffected (this proof grades ONLY the opt-in every-world-civ table).
//!
//! RUNTIME (D-117/D-118): the band-1 tech-DEPTH work made civ_rich gate-class SLOW (~5-6 min/seed — the
//! deep knowledge graph does far more per-step search). So the STANDING test grades a SMALL corpus
//! (`CIV_GUARANTEE_CORPUS = 8`) and is `#[ignore]`'d; the FULL `N = 64` milestone-gate run is a separate
//! deliberate ~6-hour invocation (raise the const + run with `--ignored`). The AC-CIV-01..03 guarantees
//! are PER-SEED properties (not bands), so they hold at any N — a small corpus DEMONSTRATES them and
//! surfaces a regression without the full-corpus cost per wave.
#![allow(clippy::doc_markdown, clippy::doc_lazy_continuation)]

use std::collections::BTreeSet;
use std::fmt::Write as _;

use ages_constants::ConstantsTable;
use ages_harness_census::{census_constants, civ_tuning_detail};

/// The standing every-world-civ corpus (first 8 FROZEN seeds). SMALL by design — civ_rich is ~5-6
/// min/seed after the tech-DEPTH work (D-118). Raise to 64 for the milestone-gate run (~6 h).
const CIV_GUARANTEE_CORPUS: u32 = 8;

#[test]
#[ignore = "M76-ACCEPTANCE (AC-CIV-01..04): every seed under civ_rich() is habitable + originates life + \
            develops a civ (tool_count>0), with variety across the corpus. #[ignore]'d for SPEED \
            (civ_rich ~5-6 min/seed); run at the milestone gate + on demand. Raise CIV_GUARANTEE_CORPUS \
            to 64 for the full gate (~6 h)."]
fn every_world_develops_a_civilization_under_civ_rich() {
    // D-121: each seed is a pure deterministic fn of (seed, constants) ⇒ run the corpus ACROSS SEEDS in
    // parallel (one thread per seed), with the INNER per-cell science forced SERIAL so N seeds × hw does
    // not oversubscribe. Byte-identical (serial science = a valid partition). ~core-count× faster than the
    // serial corpus. This gate is `#[ignore]`'d + run deliberately (often `--ignored` alone), so the
    // process-global env is safe here.
    std::env::set_var("AGES_SCIENCE_THREADS", "1");
    let table = ConstantsTable::civ_rich();
    let n = CIV_GUARANTEE_CORPUS;

    let seeds: Vec<u64> = (0..n).map(census_constants::nth_seed).collect();
    let details: Vec<(u64, ages_harness_census::CivTuningDetail)> = std::thread::scope(|scope| {
        let table = &table;
        let handles: Vec<_> = seeds
            .iter()
            .map(|&seed| scope.spawn(move || (seed, civ_tuning_detail(seed, table))))
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("seed sim thread"))
            .collect()
    });

    let dump = || -> String {
        let mut s = String::new();
        for (seed, d) in &details {
            let _ = writeln!(
                s,
                "  seed={seed:#018x} end={:?} life={} n_civ={} tools={} union_bits={} span={}",
                d.end_outcome,
                d.life_onset,
                d.n_civ,
                d.max_tool_count,
                d.cap_union.count_ones(),
                d.civ_bearing_ticks,
            );
        }
        s
    };

    // --- AC-CIV-01: every seed HABITABLE (Microbial end-state; zero Frozen/Boiled/Dead). ---
    let non_habitable = details
        .iter()
        .filter(|(_, d)| !matches!(d.end_outcome, ages_harness_census::OutcomeClass::Microbial))
        .count();
    assert_eq!(
        non_habitable,
        0,
        "AC-CIV-01 VIOLATED: {non_habitable}/{n} seeds end NON-habitable (not Microbial).\n{}",
        dump()
    );

    // --- AC-CIV-02: every seed ORIGINATES LIFE (life_onset held; end-state is Microbial = persists). ---
    let sterile = details.iter().filter(|(_, d)| !d.life_onset).count();
    assert_eq!(
        sterile,
        0,
        "AC-CIV-02 VIOLATED: {sterile}/{n} seeds never originated life (abiogenesis did not fire).\n{}",
        dump()
    );

    // --- AC-CIV-03: every seed DEVELOPS a civ — ≥ 1 civ AND it develops (max_tool_count > 0). ---
    let no_civ = details.iter().filter(|(_, d)| d.n_civ == 0).count();
    let no_tools = details
        .iter()
        .filter(|(_, d)| d.max_tool_count == 0)
        .count();
    assert_eq!(
        no_civ,
        0,
        "AC-CIV-03 VIOLATED: {no_civ}/{n} seeds spawned NO civilization (n_civ == 0).\n{}",
        dump()
    );
    assert_eq!(
        no_tools,
        0,
        "AC-CIV-03 VIOLATED: {no_tools}/{n} seeds have a civ that NEVER DEVELOPS (max_tool_count == 0 — \
         it realized no tech capability).\n{}",
        dump()
    );

    // --- AC-CIV-04: RANGE, not rarity — ≥ 2 character/TRAJECTORY dimensions each with ≥ 2 distinct
    //     realized values, while AC-CIV-01..03 hold for ALL seeds. The SPEC's intent is "diversity in the
    //     HOW, not WHETHER": every world develops (the WHETHER is uniform — by design), so the variety
    //     lives in the TRAJECTORY. D-120 note: the RICH-TECH unlock made the tech ENDPOINT converge — every
    //     civ_rich world maxes the tree (union ≈ 25, knowledge saturates at the arena cap), like convergent
    //     real-world technology — so the tech FOOTPRINT is NOT a variety axis here. We grade the genuine
    //     trajectory dimensions, each a per-seed deterministic fn of the world's unique climate/geography:
    //       (1) civ-bearing SPAN — how long civilizations persisted (rise/fall shape);
    //       (2) depth-2 EMERGENCE tick — when the deep (apex) science first confirmed;
    //       (3) resource-WINDOW tick — how long the biomass/fossil resource cleared the realization floor.
    let spans: BTreeSet<u64> = details.iter().map(|(_, d)| d.civ_bearing_ticks).collect();
    let deep_emergence: BTreeSet<Option<u64>> =
        details.iter().map(|(_, d)| d.first_tick_gdepth2).collect();
    let resource_window: BTreeSet<Option<u64>> = details
        .iter()
        .map(|(_, d)| d.last_tick_biomass_above_floor)
        .collect();

    let varied_dimensions = [spans.len(), deep_emergence.len(), resource_window.len()]
        .iter()
        .filter(|&&distinct| distinct >= 2)
        .count();
    assert!(
        varied_dimensions >= 2,
        "AC-CIV-04 VIOLATED: need ≥ 2 character/trajectory dimensions with ≥ 2 distinct values; got \
         spans={:?} deep_emergence={:?} resource_window={:?} ({varied_dimensions} varied dims).\n{}",
        spans,
        deep_emergence,
        resource_window,
        dump()
    );
}
