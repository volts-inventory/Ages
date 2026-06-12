//! ★ M76-HABITABILITY-GUARANTEE (D-104 / D-106, AC-CIV-01 + AC-CIV-04) — the every-world-civ
//! "any seed -> a UNIQUE habitable world" proof.
//!
//! Re-run the FROZEN corpus at the every-world-civ `ConstantsTable::civ_rich()` profile and assert the
//! HARD guarantee: **ZERO** worlds final-classify Frozen / Boiled / Dead — every seed reaches a
//! HABITABLE (Microbial-or-higher) committed end-state. The mechanism is purely a LEVER VALUE in the
//! `civ_rich` table (D-097 / D-106): we DO NOT disable the climate physics (no `gain = 0` flattening —
//! D-106 rejects "accept flatter diversity"). Instead we CONSTRAIN genesis luminosity into the bistable
//! latch's temperate BASIN and KEEP the latch ON: `climate_feedback_gain` stays at the provisional
//! default 0.95 (real, just dormant) and `luminosity_spread = 0.10` maps each world's `world_lum` into
//! `[0.90, 1.10)`, strictly inside the basin (climate.rs feedback is EXACTLY 0 for 0.9 ≤ w ≤ 1.1). So
//! the latch never fires, yet each world's luminosity VARIES across the window ⇒ a genuinely DIFFERENT,
//! UNIQUE climate per seed. Per D-097's measurements the attractor floors committed temp ~0.94 at
//! w=0.90 and caps ~1.76 at w→1.10 — both well inside the viable band (the classifier sterilizes only
//! at/beyond census `freezing_mean` 0.35 / `boiling_mean` 2.10).
//!
//! `provisional()` / `ConstantsProfile::Default` is UNTOUCHED (keeps `luminosity_spread = 0.40` +
//! `climate_feedback_gain = 0.95`), so all realistic-mode P0–P4 goldens stay byte-identical and the
//! AC-P5 census bands are unaffected — this proof grades ONLY the opt-in every-world-civ table. NF-1 /
//! NF-2 intact: no new draw, no new constants field, deterministic function of `(corpus, civ_rich())`.
//!
//! AC-CIV-04 ("range, not rarity") is touched here at the habitability layer: the corpus must show
//! VARIETY across seeds in ≥ 2 character/trajectory dimensions while AC-CIV-01 holds for ALL. We assert
//! the two dimensions reachable from the census artifact without new harness API: abiogenesis/emergence
//! timing (`LifeOnset` first-crossing tick) and trajectory tech footprint (realized-capability
//! popcount) each exhibit ≥ 2 distinct realized values over the corpus.
//!
//! `#[ignore]`d for SPEED only (a 64-world census drives the full twelve-engine chain — ~30-50 s, like
//! the other census-driving proofs); run at the milestone gate and on demand. NOT a non-convergence
//! marker — the body PASSES at the shipped `civ_rich()` lever values.
#![allow(clippy::doc_markdown)]

use std::collections::BTreeSet;

use ages_constants::ConstantsTable;
use ages_harness_census::{run_corpus_with_constants, CensusGate, OutcomeClass};

/// The habitability corpus: the first 64 FROZEN corpus seeds, driven at the 64-cell census grid under
/// the every-world-civ `civ_rich()` table. 64 is large enough that any residual non-habitable tail
/// (Frozen/Boiled/Dead) would surface, yet stays within the per-wave runtime budget (~30-50 s). N is
/// documented here so the cost is explicit; the assertion is ZERO non-habitable at THIS N (the
/// guarantee is a per-seed property, not a band, so it does not weaken with N).
const HABITABILITY_CORPUS: u32 = 64;

#[test]
#[ignore = "HABITABILITY GUARANTEE (M76-HABITABILITY-GUARANTEE, AC-CIV-01): every seed under civ_rich() \
            reaches a HABITABLE end-state — ZERO Frozen/Boiled/Dead. #[ignore]'d for SPEED (64-world \
            census ~30-50 s); run at the milestone gate + on demand."]
fn every_world_is_habitable_under_civ_rich() {
    let table = ConstantsTable::civ_rich();
    let c = run_corpus_with_constants(HABITABILITY_CORPUS, &table);

    // --- AC-CIV-01: the HARD guarantee. Count the non-habitable end-states (Frozen = permanent
    //     snowball, Boiled = runaway greenhouse, Dead = temperate-but-lifeless / sterile). The
    //     guarantee is that this count is EXACTLY 0 — every world is Microbial-or-higher. ---
    let frozen = c.class_count(OutcomeClass::Frozen);
    let boiled = c.class_count(OutcomeClass::Boiled);
    let dead = c.class_count(OutcomeClass::Dead);
    let microbial = c.class_count(OutcomeClass::Microbial);
    let non_habitable = frozen + boiled + dead;

    assert_eq!(
        non_habitable,
        0,
        "AC-CIV-01 VIOLATED: {non_habitable} non-habitable end-states under civ_rich() \
         (Frozen={frozen}, Boiled={boiled}, Dead={dead}) — every world must be HABITABLE \
         (Microbial). REDUCE luminosity_spread in civ_rich() until this is 0.\n{}",
        c.dump()
    );
    assert_eq!(
        microbial,
        HABITABILITY_CORPUS,
        "AC-CIV-01: every one of the {HABITABILITY_CORPUS} seeds must be Microbial (habitable); \
         got {microbial}\n{}",
        c.dump()
    );

    // --- AC-CIV-04 (range, not rarity): with AC-CIV-01 holding for ALL seeds, the corpus must still
    //     VARY. Two character/trajectory dimensions reachable from the census artifact, each required
    //     to show ≥ 2 distinct realized values over the corpus:
    //       (1) abiogenesis/emergence TIMING — the LifeOnset first-crossing tick (luminosity_spread
    //           gives each world a different baseline temp ⇒ life onsets at different ticks);
    //       (2) trajectory tech FOOTPRINT — the realized-capability popcount (how far up the tech
    //           subgraph the run climbed). ---
    let life_onset_ticks: BTreeSet<Option<u64>> = c
        .runs
        .iter()
        .map(|r| r.first_crossed(CensusGate::LifeOnset))
        .collect();
    let capability_popcounts: BTreeSet<u32> = c
        .runs
        .iter()
        .map(ages_harness_census::RunCensus::capability_popcount)
        .collect();

    assert!(
        life_onset_ticks.len() >= 2,
        "AC-CIV-04: LifeOnset timing must show ≥ 2 distinct values across the corpus (world \
         CHARACTER varies inside the habitable band); got {} distinct: {life_onset_ticks:?}\n{}",
        life_onset_ticks.len(),
        c.dump()
    );
    assert!(
        capability_popcounts.len() >= 2,
        "AC-CIV-04: realized-capability footprint must show ≥ 2 distinct values across the corpus \
         (trajectories vary); got {} distinct: {capability_popcounts:?}\n{}",
        capability_popcounts.len(),
        c.dump()
    );
}
