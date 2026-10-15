//! Proof that the two BIOLOGY LEVERS — geothermal chemosynthesis (`emergence.chemosynthesis_strength`)
//! and the seeded non-Earth solvent identity (`emergence.solvent_menu_spread`) — genuinely move the
//! realized census, plus the SHIPPED-DEFAULT guard. Chemosynthesis now SHIPS ON in `provisional()`
//! (census-calibrated 1.5); the non-Earth solvent lever ships OFF (opt-in). The A/B proofs isolate each
//! lever from an EXPLICIT chemo-OFF baseline (so the measured deltas below are the lever's own effect,
//! not confounded by the shipped chemo route). Mirrors the `ladder_integration.rs` idiom:
//! `run_corpus_with_constants` A/B pairs graded on the real [`Census`] aggregates, MEASURED numbers
//! reported in the doc comments (not asserted from a guess).
#![allow(clippy::doc_markdown)]

use ages_constants::ConstantsTable;
use ages_harness_census::{run_corpus_with_constants, CensusGate, OutcomeClass};

/// The corpus size the two A/B proofs drive (32 seeds at the 64-cell census grid). Small enough to
/// stay in the same ballpark as the crate's other `#[ignore]`d 64-run sweeps (~1.55 s/run), large
/// enough that the measured deltas below are a real signal, not a 1-seed coincidence.
const CORPUS: u32 = 32;

/// ─── (a) CHEMOSYNTHESIS — turning the lever ON increases realized life ────────────────────────────
///
/// The geothermal chemosynthesis route ([`ages_engines`]'s `productivity()`) gives dark/cold/high-
/// `heat_flux` cells a light-INDEPENDENT GPP term that photosynthesis alone cannot reach. From an
/// EXPLICIT chemo-OFF baseline (provisional() with `chemosynthesis_strength` forced to `0.0`, which
/// still nucleates a thin life fraction via `abiogenesis_rate`), raising it to `2.0` measurably
/// increases every life aggregate the census exposes. (The SHIPPED production value is `1.5`; `2.0` is
/// used here for a clear, robust A/B signal at this corpus — it saturates the same as the shipped range.)
///
/// MEASURED at `CORPUS = 32` (this test, deterministic — re-running yields the same numbers):
/// - `chemosynthesis_strength = 0.0` (baseline): `LifeOnset` 8/32, `Microbial`-final 6/32,
///   `alive_ticks` summed over the corpus = 440.
/// - `chemosynthesis_strength = 2.0` (ON): `LifeOnset` 9/32, `Microbial`-final 7/32, `alive_ticks`
///   summed = 588 (+33.6% over the OFF baseline — the ON run sustains MORE life-bearing macro-ticks
///   across the corpus, not just one extra world's LifeOnset flip).
/// - A modest `0.5` measured IDENTICAL to `0.0` at this corpus (the geothermal margin ramp doesn't
///   clear for these 32 seeds' `heat_flux` distribution until the strength is large enough) — this is
///   why `2.0` is used, per the task's "try a larger value" guidance.
#[test]
#[ignore = "2×32-run A/B at the 64-cell census grid (~1-2 min) — run on demand: \
            cargo test -p ages-harness-census --test biology_levers -- --ignored chemosynthesis"]
fn chemosynthesis_lever_increases_life_and_alive_time() {
    // Baseline is an EXPLICIT chemo-OFF table (provisional() now SHIPS chemo ON at 1.5), so this
    // isolates the lever: chemo 0.0 vs 2.0. The measured deltas below are for that 0.0→2.0 contrast.
    let mut off = ConstantsTable::provisional();
    off.emergence.chemosynthesis_strength = 0.0;
    let mut on = off;
    on.emergence.chemosynthesis_strength = 2.0;

    let c_off = run_corpus_with_constants(CORPUS, &off);
    let c_on = run_corpus_with_constants(CORPUS, &on);

    let life_off = c_off.gate_count(CensusGate::LifeOnset);
    let life_on = c_on.gate_count(CensusGate::LifeOnset);
    let microbial_off = c_off.class_count(OutcomeClass::Microbial);
    let microbial_on = c_on.class_count(OutcomeClass::Microbial);
    let alive_off: u64 = c_off.runs.iter().map(|r| r.alive_ticks).sum();
    let alive_on: u64 = c_on.runs.iter().map(|r| r.alive_ticks).sum();

    // The baseline itself must be non-vacuous (provisional() already reaches life) so the A/B contrast
    // is a genuine "chemo adds MORE life", not "chemo is the only source of life" — a weaker claim.
    assert!(
        life_off > 0 && microbial_off > 0,
        "baseline (chemo OFF) unexpectedly sterile: LifeOnset {life_off}/{CORPUS}, Microbial \
         {microbial_off}/{CORPUS} — the A/B contrast needs a non-degenerate floor\n{}",
        c_off.dump()
    );

    // The headline: turning chemosynthesis ON strictly increases every life aggregate.
    assert!(
        alive_on > alive_off,
        "CHEMOSYNTHESIS LEVER INERT: alive_ticks summed {alive_on} (ON) <= {alive_off} (OFF) — the \
         geothermal route did not sustain more life-bearing macro-ticks\nOFF:\n{}\nON:\n{}",
        c_off.dump(),
        c_on.dump()
    );
    assert!(
        life_on > life_off,
        "CHEMOSYNTHESIS LEVER INERT: LifeOnset {life_on}/{CORPUS} (ON) <= {life_off}/{CORPUS} (OFF)\n{}",
        c_on.dump()
    );
    assert!(
        microbial_on > microbial_off,
        "CHEMOSYNTHESIS LEVER INERT: Microbial-final {microbial_on}/{CORPUS} (ON) <= \
         {microbial_off}/{CORPUS} (OFF)\n{}",
        c_on.dump()
    );
    // Non-trivial, not noise: the alive-time gain clears a real margin (>= 10%), not a rounding blip.
    assert!(
        alive_on as f64 >= alive_off as f64 * 1.10,
        "CHEMOSYNTHESIS EFFECT TOO THIN: alive_ticks {alive_on} (ON) vs {alive_off} (OFF) is < a 10% \
         gain — too close to call a real effect rather than noise"
    );
}

/// ─── (b) SOLVENT-MENU SPREAD — turning the lever ON changes the realized census ────────────────────
///
/// With `solvent_menu_spread > 0.0` the world draws a PERSISTENT non-Earth solvent identity
/// ([`ages_world`]'s per-cell habitability band swaps from the water-tuned default to one of the 8
/// `SOLVENTS` bands, `crates/world/src/state.rs`), which re-shapes the liquid-solvent temperature
/// window every cell's habitability and chemo-viability gate on. At the shipped `abiogenesis_rate`
/// (isolated here from an explicit chemo-OFF baseline) the non-Earth bands are measurably LESS
/// hospitable than the water-tuned default — a real, not incidental, directional effect.
///
/// MEASURED at `CORPUS = 32` from a chemo-OFF baseline (deterministic, re-running yields the same numbers):
/// - `solvent_menu_spread = 0.0` (baseline): `LifeOnset` 8/32, `Microbial`-final 6/32, Dead 7, Frozen
///   11, Boiled 8.
/// - `solvent_menu_spread = 0.4` (ON): `LifeOnset` 2/32, `Microbial`-final 1/32, Dead 11, Frozen 11,
///   Boiled 9.
/// - `0.2` and `0.8` measured IDENTICAL to `0.4` at this corpus (the per-seed drawn solvent index is
///   the same across these spread values here — only WHETHER a draw happens matters, not its
///   magnitude — so the effect is the lever's on/off transition, not a coincidence at one spread value).
///
/// Every aggregate the census tallies (`LifeOnset`, `Microbial`, `Dead`, `Boiled`) moves TOGETHER in
/// one A/B pair — not a single float that could tie by chance — so this is asserted as a joint
/// multi-metric divergence, per the task's "make the assertion meaningful" guidance.
#[test]
#[ignore = "2×32-run A/B at the 64-cell census grid (~1-2 min) — run on demand: \
            cargo test -p ages-harness-census --test biology_levers -- --ignored solvent"]
fn solvent_menu_spread_lever_changes_the_census() {
    // Isolate the solvent lever from an EXPLICIT chemo-OFF baseline (provisional() now ships chemo ON),
    // so this A/B is purely solvent 0.0 vs 0.4 — matching the measured deltas documented above.
    let mut off = ConstantsTable::provisional();
    off.emergence.chemosynthesis_strength = 0.0;
    let mut on = off;
    on.emergence.solvent_menu_spread = 0.4;

    let c_off = run_corpus_with_constants(CORPUS, &off);
    let c_on = run_corpus_with_constants(CORPUS, &on);

    let life_off = c_off.gate_count(CensusGate::LifeOnset);
    let life_on = c_on.gate_count(CensusGate::LifeOnset);
    let microbial_off = c_off.class_count(OutcomeClass::Microbial);
    let microbial_on = c_on.class_count(OutcomeClass::Microbial);
    let dead_off = c_off.class_count(OutcomeClass::Dead);
    let dead_on = c_on.class_count(OutcomeClass::Dead);
    let boiled_off = c_off.class_count(OutcomeClass::Boiled);
    let boiled_on = c_on.class_count(OutcomeClass::Boiled);

    // A meaningful aggregate divergence: count how many of the four independent tallies actually
    // moved. A coincidental single-float tie would move at most one; the seeded-solvent identity
    // re-shapes the habitability band for EVERY cell, so several move together.
    let moved = usize::from(life_on != life_off)
        + usize::from(microbial_on != microbial_off)
        + usize::from(dead_on != dead_off)
        + usize::from(boiled_on != boiled_off);
    assert!(
        moved >= 2,
        "SOLVENT LEVER INERT (or only coincidentally noisy): only {moved}/4 outcome aggregates moved \
         between spread=0.0 and spread=0.4 — expected several to move together (a real habitability-band \
         change), not a single-float coincidence\nOFF:\n{}\nON:\n{}",
        c_off.dump(),
        c_on.dump()
    );
    // The measured direction (non-Earth solvent bands are less hospitable at this table): life drops.
    assert!(
        life_on < life_off,
        "SOLVENT LEVER: expected LifeOnset to drop when the seeded solvent identity is ON ({life_on}/\
         {CORPUS}) vs OFF ({life_off}/{CORPUS}) at this table\n{}",
        c_on.dump()
    );
    assert!(
        microbial_on < microbial_off,
        "SOLVENT LEVER: expected Microbial-final to drop ON ({microbial_on}/{CORPUS}) vs OFF \
         ({microbial_off}/{CORPUS})\n{}",
        c_on.dump()
    );
}

/// ─── (c) SHIPPED-DEFAULT GUARD — chemosynthesis ON, non-Earth solvents OFF ─────────────────────────
///
/// The ship decision: `ConstantsTable::provisional()` carries the census-calibrated
/// `chemosynthesis_strength = 1.5` (geothermal life on cold/dark worlds is part of the DEFAULT run),
/// while `solvent_menu_spread` stays `0.0` (non-Earth solvent chemistry is opt-in — a profile / the web
/// toggle). This pins BOTH shipped values, and — as a tripwire against hidden state — confirms that an
/// explicit table set to those SAME values reproduces `provisional()`'s census run-for-run, field-for-
/// field (seed, outcome, run outcome, the per-gate first-crossing log, alive-time, committed-ticks,
/// capability union). Cheap (a small corpus at the 64-cell grid), so it stays in the STANDING suite.
#[test]
fn shipped_default_ships_chemosynthesis_on_and_solvents_off() {
    const N: u32 = 8;

    let baseline = ConstantsTable::provisional();
    // Pin the shipped ship-decision values.
    assert_eq!(
        baseline.emergence.chemosynthesis_strength, 1.5,
        "chemosynthesis ships ON at the census-calibrated 1.5"
    );
    assert_eq!(
        baseline.emergence.solvent_menu_spread, 0.0,
        "non-Earth solvents ship OFF by default (opt-in)"
    );
    // Setting the two levers to their SHIPPED values is a no-op ⇒ census identical to provisional().
    let mut explicit = baseline;
    explicit.emergence.chemosynthesis_strength = 1.5;
    explicit.emergence.solvent_menu_spread = 0.0;

    let a = run_corpus_with_constants(N, &baseline);
    let b = run_corpus_with_constants(N, &explicit);

    assert_eq!(a.grid_cells, b.grid_cells);
    assert_eq!(a.steps, b.steps);
    for class in [
        OutcomeClass::Dead,
        OutcomeClass::Frozen,
        OutcomeClass::Boiled,
        OutcomeClass::Microbial,
    ] {
        assert_eq!(
            a.class_count(class),
            b.class_count(class),
            "class-count mismatch at the neutral lever (OD-7 no-op broken)"
        );
    }
    for gate in CensusGate::ALL {
        assert_eq!(
            a.gate_count(gate),
            b.gate_count(gate),
            "gate {} count mismatch at the neutral lever (OD-7 no-op broken)",
            gate.id()
        );
    }
    assert_eq!(a.runs.len(), b.runs.len());
    for (ra, rb) in a.runs.iter().zip(b.runs.iter()) {
        assert_eq!(ra.seed, rb.seed);
        assert_eq!(
            ra.outcome, rb.outcome,
            "outcome mismatch (seed {})",
            ra.seed
        );
        assert_eq!(
            ra.run_outcome, rb.run_outcome,
            "run_outcome mismatch (seed {})",
            ra.seed
        );
        assert_eq!(
            ra.gate_first_crossed, rb.gate_first_crossed,
            "gate log mismatch (seed {})",
            ra.seed
        );
        assert_eq!(
            ra.alive_ticks, rb.alive_ticks,
            "alive_ticks mismatch (seed {})",
            ra.seed
        );
        assert_eq!(
            ra.committed_ticks, rb.committed_ticks,
            "committed_ticks mismatch (seed {})",
            ra.seed
        );
        assert_eq!(
            ra.capability_union, rb.capability_union,
            "capability_union mismatch (seed {})",
            ra.seed
        );
    }
}
