//! The M7 EMERGENCE-LADDER INTEGRATION PROOF (M7/P5 `M7E-INTEGRATION`, W-E5) — the capstone that the
//! now-wired emergence ladder genuinely MOVES the realized OUTCOME CENSUS through its `ConstantsTable`
//! levers, INVERTING the D-074 finding that production `ages run` was 0%-reaching (sterile at every
//! grid + step budget).
//!
//! # What this proves (and what it deliberately does NOT)
//!
//! This is a REACHABILITY + NON-INERTNESS + LADDER-ORDERING proof at the CENSUS surface, driven at the
//! frozen 64-cell census grid ([`census_constants::CENSUS_GRID_CELLS`]) across the production macro-tick
//! budget ([`census_constants::CENSUS_STEPS`] = 192), through [`run_corpus_with_constants`] — the
//! table-injecting census entry point that re-mirrors each candidate table through
//! [`ages_world::WorldState::from_header`] PER run (the D-081 census-level per-candidate re-mirror, the
//! actuation-boundary completion: unlike `solver::solve` which runs every candidate from one pre-built
//! `initial` and never re-mirrors the committed lever fields — L100/D-081). At the PROVISIONAL constants
//! the census is DEGENERATE / sterile by DESIGN (L95/D-074: the provisional emergence rates are
//! deliberately too low for the chain to nucleate in 192 steps); these proofs use ELEVATED emergence
//! rates to demonstrate that the levers CAN drive the census off the sterile floor. This is NOT a claim
//! about shipped defaults — production calibration is the downstream `M7-CONSTANTS-FREEZE` task. Every
//! assertion surfaces the MEASURED census numbers so a critic / calibrator reads the evidence directly.
//!
//! # ★ THE OD-6 CEILING — SUPERSEDED for `Intelligence` (D-091/D-092 + D-094 GAP A LIFTED it)
//!
//! The ORIGINAL headline finding (D-093, now historical) was a STRUCTURAL CEILING: at grid 64 neither
//! the final-class `Microbial` nor `Intelligence` was reachable by emergence-rate levers. Two fixes have
//! since LIFTED both halves of that ceiling, so the old "UNREACHABLE" framing below is OBSOLETE:
//!
//! - **`LifeOnset` (epoch life) — REACHABLE.** Crosses on a thin fraction at elevated rates.
//! - **`MindDiffuse` (R4 mind, the PURELY-emergence rung) — REACHABLE + lever-actuated + chained.**
//! - **final-class `Microbial` — REACHABLE** (D-091/D-092: the episodic-catastrophe fix cleared the
//!   stuck `catastrophe_open` latch; the cohort now persists to ~tick 189/192 and final-classifies
//!   Microbial — see `od6_alive_window_bounds_the_ladder`).
//! - **`Intelligence` (`n_civ > 0`) — REACHABLE at a RAISED `civ_emergence_rate` (D-094 GAP A).** GAP A
//!   re-wired the civ surplus proxy off the always-empty `nutrient()` reservoir onto the POPULATED
//!   `gpp`, so civ now genuinely FIRES on the productive sustained tail. The old "the ~3-tick window
//!   cannot supply a sustained surplus" claim was an artifact of the pre-D-092 short alive-window AND
//!   the dead surplus proxy — BOTH fixed. Intelligence-reachability is proven by the dedicated
//!   `#[ignore]`d `civ_emergence_reachable_at_a_raised_rate_d094` proof below.
//!
//! ★ WHY THE STANDING SUITE STILL HOLDS CIV QUIET (it is NOT a reachability claim — it is SPEED). The
//! civ engine is O(n_civ²); once a raised `civ_emergence_rate` saturates `n_civ` to the civ ceiling,
//! each standing run blows up to ~27 minutes (was ~1.55 s) and the workspace hangs. So `elevated()`
//! pins `civ_emergence_rate` to the sterile floor (`1e-6`) — the 5 standing proofs test LIFE/MIND and
//! never needed civ. Civilization-emergence is meant to be RARE (L1713) and is proven ON DEMAND in the
//! `#[ignore]`d civ-reachability proof + the `civilizations.rs` unit tests + M7-CONSTANTS-FREEZE.
//!
//! # The MindSolitary / MindHive caveat (why the proofs key on MindDiffuse)
//!
//! `mind_type` Solitary/Hive are set by an INSTANTANEOUS incumbent route (senses_minds.rs) that does
//! NOT read the emergence `mind_rate_*` levers — they cross even at the PROVISIONAL (and even at
//! `mind_rate_* == 0`) on any complex cell. So `MindSolitary`/`MindHive` are NOT clean emergence-ladder
//! signals. The R4 soft-hazard is a `None`-FILLER: the incumbent `mind_type` CAN in principle return
//! Diffuse under high connectivity (senses_minds.rs:601), but MEASURED at the 64-cell census grid it
//! does NOT (the zeroed-lever A/B in `mind_rate_diffuse_lever_moves_the_census` reads 0/N — empirical
//! proof census worlds never hit that incumbent path), so `MindDiffuse` is the one mind gate that is
//! purely emergence-lever driven AT THIS GRID. The non-inertness + ladder-ordering proofs therefore key
//! on `MindDiffuse` (and `LifeOnset`).
//!
//! # Determinism (NF-1) + grid/steps parity (D-069)
//!
//! Every census here is a pure deterministic function of `(corpus_size, constants)` (no RNG/clock/
//! threads/I/O) driven at the 64-cell census grid across `CENSUS_STEPS`. The standing (non-`#[ignore]`)
//! corpus is kept SMALL (~1.55 s/run, D-069); heavier sweeps are `#[ignore]`d and run on demand.
// Domain jargon (D-070/D-074/D-081, OD-6, AC-P5-*, NF-*, macro_tick, n_civ, MindDiffuse, ...) floods
// `doc_markdown` in this doc-heavy harness test (each integration-test file is its own crate root —
// LEARNINGS §D).
#![allow(clippy::doc_markdown)]

use ages_constants::ConstantsTable;
use ages_harness_census::{
    census_constants, run_corpus_with_constants, Census, CensusGate, OutcomeClass,
};

/// The standing (always-on) integration corpus size. Kept SMALL (each run is ~1.55 s at the 64-cell
/// grid, D-069) so the four standing proofs stay within the `cargo test` budget; the broader sweeps
/// (`full_*`) are `#[ignore]`d. Size 8 is enough for the reachability / non-inertness / ordering A/B
/// contrasts to clear comfortable margins (the elevated-rate signals are ~5/8..8/8 — see the report).
const STANDING_CORPUS: u32 = 8;

/// The ELEVATED emergence-rate table the reachability + non-inertness proofs drive (M7E-INTEGRATION).
///
/// The LIFE/MIND rungs are cranked WELL above the provisional placeholders (abiogenesis 1e-4 → 16,
/// complexity 1e-5 → 0.5, focal 1e-5 → 0.5, mind 1e-6 → 0.5) so the leaky-accumulator hazards reach
/// their firing bands within `CENSUS_STEPS`. These are NOT shipped defaults — they demonstrate
/// REACHABILITY (the levers CAN drive the census off the sterile floor), per L95/D-074. The census
/// FORCES the 64-cell grid onto the table itself, so `n_cells_default` need not be pre-set here.
///
/// ★ CIV HELD QUIET HERE (`civ_emergence_rate = 1e-6`, the sterile floor). The 5 STANDING proofs that
/// drive this table test LIFE/MIND (reachability/inversion/ordering/determinism) — NONE genuinely tests
/// civilizations. After D-094 GAP A re-wired the civ surplus proxy onto the populated `gpp`, a RAISED
/// `civ_emergence_rate` makes civ ACTUALLY FIRE and saturate `n_civ` to the civ ceiling; the
/// O(n_civ²) civ engine then makes each standing run ~27 minutes (was ~1.55 s). So civ is held quiet
/// at THIS table purely for standing-suite SPEED — it does NOT mean civ is unreachable. Civ-emergence
/// reachability (the GAP A result, Intelligence reachable) is proven SEPARATELY: the dedicated
/// `#[ignore]`d `civ_emergence_reachable_at_a_raised_rate_d094` proof below, the `civilizations.rs`
/// unit tests, and the M7-CONSTANTS-FREEZE calibration.
fn elevated() -> ConstantsTable {
    let mut t = ConstantsTable::provisional();
    let e = &mut t.emergence;
    // R0 genesis primordial SEED charge (the reproduction reservoir abiogenesis draws from).
    e.genesis_primordial_charge = 1.0;
    // R1 abiogenesis: cranked so the habitability-gated leaky hazard fires the first cohort early.
    e.abiogenesis_rate = 16.0;
    // R2/R3 complexity + focal-lineage: the upstream rungs the R4 mind gate is chained on.
    e.complexity_rate = 0.5;
    e.focal_split_rate = 0.5;
    // R4 mind (per-type). Solitary/Hive ALSO fire via the non-emergence incumbent route; DIFFUSE is
    // the purely-emergence rung the lever proofs key on.
    e.mind_rate_solitary = 0.5;
    e.mind_rate_hive = 0.5;
    e.mind_rate_diffuse = 0.5;
    // R5 civilization emergence: HELD FULLY OFF (0.0) for standing-suite SPEED. Post D-094 GAP A the
    // surplus proxy reads the populated gpp, so ANY positive rate makes civ FIRE + saturate n_civ; the
    // O(n_civ²) civ engine then makes each run ~27 min. The former sterile-floor pin (1e-6) was no longer
    // quiet once the LIFE engine got more productive (stabilized-climate temperate worlds clear the
    // gpp-keyed emergence surplus even at 1e-6), leaking civ into this LIFE/MIND table; 0.0 makes the
    // civ-quiet construction ROBUST (advance_civ_emergence early-returns at rate ≤ 0 — no civ, period).
    // Civ-reachability is proven in the dedicated #[ignore]'d proof below — NOT held quiet because it is
    // unreachable (it is reachable, D-094).
    e.civ_emergence_rate = 0.0;
    t
}

/// A STERILE reference table — the pre-M7-CONSTANTS-FREEZE provisional emergence values (tiny rates +
/// a tiny genesis charge) that produce a DEGENERATE / sterile census (LifeOnset 0, MindDiffuse 0) at
/// the 64-cell grid (L95/D-074). The shipped `provisional()` is now CALIBRATED (M7-CONSTANTS-FREEZE):
/// it nucleates the reachable rungs (LifeOnset/MindDiffuse fire), so it is NO LONGER a sterile baseline
/// — the inversion proof contrasts `elevated()` against THIS explicit sterile reference instead.
fn sterile_reference() -> ConstantsTable {
    let mut t = ConstantsTable::provisional();
    let e = &mut t.emergence;
    e.genesis_primordial_charge = 1.0e-3;
    e.abiogenesis_rate = 1.0e-4;
    e.complexity_rate = 1.0e-5;
    e.focal_split_rate = 1.0e-5;
    // R4 is the SOLE mind-onset authority (the instantaneous incumbent route was removed), so the mind
    // rate levers alone control emergence — a genuinely STERILE floor zeroes them. (Under the old
    // incumbent route a tiny 1e-6 rate READ as sterile only because the incumbent grabbed complex cells
    // as Solitary first and R4's fill-only precedence left nothing for Diffuse; with the incumbent gone,
    // 1e-6 is tiny-but-nonzero, not 0 — see the redesign. Zeroing is the honest sterile reference.)
    e.mind_rate_solitary = 0.0;
    e.mind_rate_hive = 0.0;
    e.mind_rate_diffuse = 0.0;
    e.civ_emergence_rate = 1.0e-6;
    e.persistence_damping = 0.05;
    t
}

/// The maximum single-run alive-window (committed macro-ticks of life) over a census (the OD-6
/// persistence measurement).
fn max_alive_ticks(c: &Census) -> u64 {
    c.runs.iter().map(|r| r.alive_ticks).max().unwrap_or(0)
}

/// ★ PROOF 1 — INVERSION / REACHABILITY (the headline, inverting the D-074 0%-reaching finding).
///
/// At the ELEVATED emergence table the frozen census REACHES the off-sterile-floor signals the
/// PROVISIONAL census cannot: the `LifeOnset` epoch gate AND the purely-emergence `MindDiffuse` rung
/// both cross on >= 1 world, where the STERILE reference (mind rates zeroed) crosses NEITHER. The ladder
/// is no longer 0%-reaching: the levers genuinely drive the census off the sterile floor. (With the
/// instantaneous incumbent route removed, ALL mind types are emergence-driven via R4 — the sterile
/// reference zeroes the mind rates, so no mind fires there and any mind at `elevated()` is LEVER-driven.)
///
/// HONEST SCOPE: this proof keys on the LIFE/MIND rungs (`LifeOnset` + `MindDiffuse`). The
/// `Intelligence` (`n_civ > 0`) gate IS reachable at a RAISED `civ_emergence_rate` (D-094 GAP A — the
/// civ surplus proxy now reads the populated `gpp`); it is held OUT of this standing table only because
/// the O(n_civ²) civ engine makes a saturated census ~27 min/run (see `elevated()` + the dedicated
/// `#[ignore]`d `civ_emergence_reachable_at_a_raised_rate_d094` proof). This proof does not assert civ.
#[test]
fn elevated_rates_invert_the_sterile_census_reachability() {
    // Compare ELEVATED against an explicit STERILE reference (the pre-freeze low-rate values). The
    // shipped provisional() is now CALIBRATED (M7-CONSTANTS-FREEZE) and NUCLEATES the reachable rungs,
    // so it is no longer a sterile baseline — the inversion is proven against `sterile_reference()`.
    let prov = run_corpus_with_constants(STANDING_CORPUS, &sterile_reference());
    let elev = run_corpus_with_constants(STANDING_CORPUS, &elevated());

    let prov_life = prov.gate_count(CensusGate::LifeOnset);
    let prov_diffuse = prov.gate_count(CensusGate::MindDiffuse);
    let elev_life = elev.gate_count(CensusGate::LifeOnset);
    let elev_diffuse = elev.gate_count(CensusGate::MindDiffuse);
    let n = STANDING_CORPUS;

    // The STERILE REFERENCE is degenerate on the emergence-driven signals (the sterile floor, L95/D-074).
    assert_eq!(
        prov_life,
        0,
        "STERILE-REFERENCE census expected sterile on LifeOnset (L95/D-074), got {prov_life}/{n}\n{}",
        prov.dump()
    );
    assert_eq!(
        prov_diffuse, 0,
        "STERILE-REFERENCE census expected 0 emergence MindDiffuse (L95/D-074), got {prov_diffuse}/{n}",
    );

    // ELEVATED REACHES both emergence-driven rungs (the inversion).
    assert!(
        elev_life > 0,
        "INVERSION FAILED: elevated rates did not reach LifeOnset ({elev_life}/{n} vs provisional \
         {prov_life}/{n}) — the ladder is still 0%-reaching\n{}",
        elev.dump()
    );
    assert!(
        elev_diffuse > 0,
        "INVERSION FAILED: elevated rates did not reach the purely-emergence MindDiffuse rung \
         ({elev_diffuse}/{n} vs provisional {prov_diffuse}/{n})\n{}",
        elev.dump()
    );

    // The elevated census is genuinely NON-DEGENERATE (a richer discriminator than provisional).
    assert!(
        elev.discriminating_signal_count() >= prov.discriminating_signal_count(),
        "elevated discriminator {} < provisional {} — elevation did NOT enrich the census\n{}",
        elev.discriminating_signal_count(),
        prov.discriminating_signal_count(),
        elev.dump()
    );
}

/// ★ PROOF 2 — NON-INERTNESS at the CENSUS level (completes M7E-LEVERS / D-081 at the census surface).
///
/// Perturbing the R4 `mind_rate_diffuse` lever MOVES the realized census: at the elevated table the
/// `MindDiffuse` gate crosses on >= 1 world; zeroing JUST `mind_rate_diffuse` (every other rung held
/// elevated) collapses `MindDiffuse` to ZERO. This DIRECTLY proves the lever is non-inert THROUGH the
/// realized census (not merely the `from_header` mirror M7E-LEVERS asserted) — the production
/// per-candidate re-mirror path actuates the OUTCOME DISTRIBUTION. `MindDiffuse` is the chosen rung
/// because, MEASURED at the census grid, it is the one mind type the non-emergence incumbent route does
/// not classify (Solitary/Hive cross regardless — a false A/B; see the module header).
#[test]
fn mind_rate_diffuse_lever_moves_the_census() {
    let base = elevated();
    let mut zeroed = base;
    zeroed.emergence.mind_rate_diffuse = 0.0;

    let on = run_corpus_with_constants(STANDING_CORPUS, &base);
    let off = run_corpus_with_constants(STANDING_CORPUS, &zeroed);
    let n = STANDING_CORPUS;

    let on_d = on.gate_count(CensusGate::MindDiffuse);
    let off_d = off.gate_count(CensusGate::MindDiffuse);
    assert!(
        on_d > 0,
        "elevated mind_rate_diffuse did not reach MindDiffuse ({on_d}/{n})\n{}",
        on.dump()
    );
    assert_eq!(
        off_d, 0,
        "NON-INERTNESS FAILED: zeroing mind_rate_diffuse left MindDiffuse {off_d}/{n} (expected 0) \
         — the lever is INERT at the census (rate-on {on_d}/{n})\n{}",
        off.dump()
    );
}

/// ★ PROOF 3 — LADDER ORDERING / gating (the rungs are genuinely chained, not independent).
///
/// The DOWNSTREAM `MindDiffuse` rung cannot fire without its UPSTREAM complexity (R2) and focal-lineage
/// (R3) rungs — even with `mind_rate_diffuse` held HIGH. Killing the upstream `complexity_rate` (then,
/// separately, `focal_split_rate`) collapses `MindDiffuse` to ZERO despite the downstream rate being
/// maxed: the R4 hazard accumulator only FILLS while `complexity >= isolation_criterion &&
/// focal_lineage` (senses_minds.rs), so the chain is real. This is the gating proof: a downstream
/// signal VANISHES when an upstream rate is killed.
#[test]
fn ladder_ordering_downstream_needs_upstream() {
    let base = elevated();

    let mut no_complexity = base;
    no_complexity.emergence.complexity_rate = 0.0;
    let mut no_focal = base;
    no_focal.emergence.focal_split_rate = 0.0;

    let full = run_corpus_with_constants(STANDING_CORPUS, &base);
    let cx0 = run_corpus_with_constants(STANDING_CORPUS, &no_complexity);
    let fs0 = run_corpus_with_constants(STANDING_CORPUS, &no_focal);
    let n = STANDING_CORPUS;

    let full_d = full.gate_count(CensusGate::MindDiffuse);
    assert!(
        full_d > 0,
        "fully-elevated ladder did not reach MindDiffuse ({full_d}/{n}) — ordering test vacuous\n{}",
        full.dump()
    );
    assert_eq!(
        cx0.gate_count(CensusGate::MindDiffuse),
        0,
        "ORDERING FAILED: killing upstream complexity_rate left MindDiffuse {}/{n} (expected 0) \
         while mind_rate_diffuse stayed HIGH — the rungs are NOT chained (full ladder {full_d}/{n})",
        cx0.gate_count(CensusGate::MindDiffuse),
    );
    assert_eq!(
        fs0.gate_count(CensusGate::MindDiffuse),
        0,
        "ORDERING FAILED: killing upstream focal_split_rate left MindDiffuse {}/{n} (expected 0) \
         while mind_rate_diffuse stayed HIGH (full ladder {full_d}/{n})",
        fs0.gate_count(CensusGate::MindDiffuse),
    );
}

/// ★ PROOF 5 — OD-6 measurement: the alive-window CONTAINS the ladder gate-crossing time.
///
/// MEASURES + asserts the OD-6 relationship from the per-run gate-crossing log + alive-time: every
/// REACHED ladder gate (`LifeOnset`, `MindDiffuse`) is first-crossed at a tick WITHIN the world's
/// committed budget AND no LATER than the alive-window's reach.
///
/// ★ D-092 RE-ASSESS (deliberate, NOT papered over): this proof previously asserted a STRUCTURAL
/// CEILING — that the alive-window was SHORT (a few macro-ticks) so the top rungs (final `Microbial`)
/// did NOT fit, with `assert_eq!(microbial, 0)` as a tripwire DESIGNED to fire the moment Microbial
/// became reachable. The D-091/D-092 episodic-catastrophe fix LIFTED that ceiling: the alive-window
/// was structurally short ONLY because `catastrophe_open` was a one-way STUCK FLAG that latched the
/// world catastrophe-active forever (so the alive metric stopped ~tick 66 and the world final-classified
/// Dead). With the flag now DERIVED-and-episodic it CLEARS on recovery — the cohort persists to ~tick
/// 189/192 and final Microbial is REACHABLE (the WHOLE POINT). So this proof now asserts the NEW (and
/// correct) reality: the alive-window PERSISTS and Microbial-final is REACHABLE.
///
/// ★ INTELLIGENCE — NO LONGER an "unreachable" claim (D-094 GAP A). The old framing here asserted
/// `intel == 0` as a TRIPWIRE for "the upper-rung ceiling lifted; re-grade". That ceiling HAS lifted:
/// GAP A re-wired the civ surplus proxy onto the populated `gpp`, so at a RAISED `civ_emergence_rate`
/// civ genuinely fires and `Intelligence` crosses (proven in `civ_emergence_reachable_at_a_raised_rate_d094`).
/// At THIS standing table `elevated()` deliberately holds `civ_emergence_rate` FULLY OFF (0.0) — civ is
/// held quiet purely for SPEED (the O(n_civ²) civ engine makes a saturated census ~27 min/run). So
/// `intel == 0` here is true BY CONSTRUCTION (no civ machinery fires), NOT a claim that Intelligence is
/// unreachable. The assertion below is a CONSTRUCTION check, not a reachability ceiling.
#[test]
fn od6_alive_window_bounds_the_ladder() {
    let elev = run_corpus_with_constants(STANDING_CORPUS, &elevated());
    let alive_max = max_alive_ticks(&elev);
    let n = STANDING_CORPUS;

    // Every reached ladder gate is first-crossed within the committed budget (the T5 precondition) AND
    // while/just-after the world was alive (the gate fires on a committed life-bearing transition).
    for run in &elev.runs {
        for gate in [CensusGate::LifeOnset, CensusGate::MindDiffuse] {
            if let Some(tick) = run.first_crossed(gate) {
                assert!(
                    tick < run.committed_ticks,
                    "gate {} first-crossed at {tick} >= committed {} (seed {})",
                    gate.id(),
                    run.committed_ticks,
                    run.seed
                );
            }
        }
        // OD-6 core: a world that crossed LifeOnset has a POSITIVE alive-window that the mind rung
        // crossing falls inside of (the ladder time is contained by the alive window).
        if run.crossed(CensusGate::LifeOnset) {
            assert!(
                run.alive_ticks > 0,
                "OD-6 VIOLATED: LifeOnset crossed but alive_ticks == 0 (seed {})",
                run.seed
            );
        }
    }

    // ★ THE OD-6 CEILING — RE-ASSESSED for D-092 (the episodic-catastrophe fix). FORMERLY the
    // alive-window was a HANDFUL of macro-ticks because `catastrophe_open` LATCHED open forever (the
    // D-091 stuck flag), so final Microbial was unreachable. With the flag now episodic the catastrophe
    // CLEARS on recovery and the cohort PERSISTS — so the assertions below now encode the NEW reality.
    let intel = elev.gate_count(CensusGate::Intelligence);
    let microbial = elev.class_count(OutcomeClass::Microbial);
    // The alive-window now PERSISTS (the catastrophe no longer clamps it). At least one world reaches
    // well past a quarter of the budget — the D-092 persistence property (measured ~189/192).
    assert!(
        alive_max > census_constants::CENSUS_STEPS / 4,
        "D-092 REGRESSION: alive_max {alive_max}/{} <= a quarter of the budget — the catastrophe is \
         clamping the alive window again (the stuck flag may have RE-LATCHED).\n{}",
        census_constants::CENSUS_STEPS,
        elev.dump()
    );
    // Final-class Microbial is now REACHABLE — the D-091 counterfactual realized (the persisting
    // biosphere clears the catastrophe before the final keyframe and final-classifies Microbial).
    assert!(
        microbial > 0,
        "D-092 REGRESSION: final Microbial unreachable ({microbial}/{n}) at the elevated table even \
         with the episodic-catastrophe fix — the sustained worlds are being misclassified Dead again.\n{}",
        elev.dump()
    );
    // `Intelligence` is 0 here BY CONSTRUCTION: `elevated()` holds `civ_emergence_rate` fully OFF (0.0)
    // so civ stays quiet for standing-suite SPEED (the O(n_civ²) civ engine — see `elevated()`). This is
    // NOT a reachability ceiling: post D-094 GAP A Intelligence IS reachable at a RAISED civ rate (proven
    // in `civ_emergence_reachable_at_a_raised_rate_d094`). So this asserts the civ-quiet construction held
    // — if it fires, civ leaked into the standing table (a SPEED regression).
    assert_eq!(
        intel, 0,
        "CIV-QUIET CONSTRUCTION BROKEN: Intelligence {intel}/{n} at the civ-quiet standing table \
         (civ_emergence_rate held off at 0.0) — civ leaked in and will blow up the standing-suite \
         runtime (O(n_civ²)); reachability itself is proven separately (D-094). alive_max {alive_max}/{}",
        census_constants::CENSUS_STEPS
    );
}

/// ★ PROOF 6 — DETERMINISM (NF-1) at a fixed elevated table.
///
/// The census is value-identical on re-run at a FIXED constants table (the per-class + per-gate counts
/// AND the full per-run log). Determinism holds at ANY table; this exercises the table-injecting path
/// specifically (the refactor must not introduce table-dependent nondeterminism).
#[test]
fn elevated_census_is_deterministic_on_rerun() {
    let table = elevated();
    let a = run_corpus_with_constants(STANDING_CORPUS, &table);
    let b = run_corpus_with_constants(STANDING_CORPUS, &table);

    for class in [
        OutcomeClass::Dead,
        OutcomeClass::Frozen,
        OutcomeClass::Boiled,
        OutcomeClass::Microbial,
    ] {
        assert_eq!(
            a.class_count(class),
            b.class_count(class),
            "class re-run mismatch at elevated table"
        );
    }
    for gate in CensusGate::ALL {
        assert_eq!(
            a.gate_count(gate),
            b.gate_count(gate),
            "gate {} re-run mismatch at elevated table",
            gate.id()
        );
    }
    assert_eq!(a.runs.len(), b.runs.len());
    for (ra, rb) in a.runs.iter().zip(b.runs.iter()) {
        assert_eq!(ra.seed, rb.seed);
        assert_eq!(ra.outcome, rb.outcome);
        assert_eq!(
            ra.gate_first_crossed, rb.gate_first_crossed,
            "gate log re-run"
        );
        assert_eq!(ra.alive_ticks, rb.alive_ticks, "alive re-run");
        assert_eq!(
            ra.capability_union, rb.capability_union,
            "capability re-run"
        );
    }
}

/// ★ D-094 GAP A — CIV-EMERGENCE REACHABILITY PROOF (Intelligence reachable; the OD-6 ceiling LIFTED).
///
/// The dedicated proof that `Intelligence` (`n_civ > 0`) IS reachable by a RAISED `civ_emergence_rate`,
/// realizing the D-093 RE-ASSESS: the old "Intelligence ≡ 0 STRUCTURAL" finding (the surplus proxy read
/// the always-empty Phosphorus `nutrient()` reservoir vs a hardcoded 50.0 threshold, so `surplus_gain ≡
/// 0 ⇒ r̄ ≡ 0` regardless of the rate) was FIXED in D-094 GAP A: the civ surplus proxy now reads the
/// POPULATED `gpp`, so on the sustained (post-D-092) productive tail a raised civ rate makes civ
/// genuinely FIRE. Builds `elevated()` (the LIFE/MIND ladder cranked) but RAISES `civ_emergence_rate`
/// back to 0.1 so civ nucleates, then asserts `Intelligence > 0`.
///
/// `#[ignore]`d because the O(n_civ²) civ engine makes a saturated `n_civ` census SLOW (~minutes/run —
/// the very reason `elevated()` holds civ quiet for the standing suite). Run on demand:
/// `cargo test -p ages-harness-census --test ladder_integration -- --ignored --nocapture civ_emergence_reachable`.
#[test]
#[ignore = "civ-engine O(n_civ²) at a saturated n_civ is slow (~minutes) — run on demand (D-094 GAP A proof)"]
fn civ_emergence_reachable_at_a_raised_rate_d094() {
    // The LIFE/MIND ladder cranked (so the productive sustained tail the civ surplus proxy reads on gpp
    // exists), with civ_emergence_rate RAISED off the standing-suite sterile floor so civ FIRES.
    let mut table = elevated();
    table.emergence.civ_emergence_rate = 0.1;

    let c = run_corpus_with_constants(STANDING_CORPUS, &table);
    let n = STANDING_CORPUS;
    let intel = c.gate_count(CensusGate::Intelligence);
    println!(
        "D-094 GAP A CIV-REACHABILITY (corpus {n}, elevated + civ_emergence_rate 0.1): \
         Intelligence = {intel}/{n}, LifeOnset = {}/{n}, MindDiffuse = {}/{n}",
        c.gate_count(CensusGate::LifeOnset),
        c.gate_count(CensusGate::MindDiffuse),
    );
    // ★ The GAP A result: Intelligence is REACHABLE once the surplus proxy reads the populated gpp. The
    // OD-6 "Intelligence UNREACHABLE by emergence-rate levers" ceiling (D-093, historical) is LIFTED.
    assert!(
        intel > 0,
        "D-094 GAP A FAILED: Intelligence still 0 ({intel}/{n}) at a raised civ_emergence_rate — the \
         civ surplus proxy is not firing on gpp (GAP A regressed / the productive tail vanished)\n{}",
        c.dump()
    );
}

/// ★ D-092 REAL-CENSUS VALIDATION — the episodic-catastrophe fix's decisive evidence.
///
/// The full 64-world census on the PROVISIONAL (shipped) constants, after making `catastrophe_open`
/// EPISODIC (D-091 stuck-flag fix / D-092). The D-091 COUNTERFACTUAL predicts: the sustained worlds
/// (LIVE biomass to ~tick 191) — formerly misclassified Dead because the latched-open catastrophe
/// shadowed them — now CLEAR the catastrophe before the final keyframe and classify Microbial-final.
/// Asserts the saga's resolution: Microbial-final > 0 AND max-alive ~191. Pre-calibration the Microbial
/// fraction may be HIGH (rareness is the M7-CONSTANTS-FREEZE job); the KEY pass is reachability (> 0).
/// `#[ignore]`d — 64 runs at ~1.55 s/run (~100 s). Run on demand:
/// `cargo test -p ages-harness-census --test ladder_integration -- --ignored --nocapture d092`.
#[test]
#[ignore = "real 64-world census (~100 s) — run on demand (D-092 validation)"]
fn d092_episodic_catastrophe_real_census_reaches_microbial_final() {
    let c = run_corpus_with_constants(64, &ConstantsTable::provisional());
    let n = c.runs.len();
    let microbial = c.class_count(OutcomeClass::Microbial);
    let dead = c.class_count(OutcomeClass::Dead);
    let alive_max = max_alive_ticks(&c);
    let intel = c.gate_count(CensusGate::Intelligence);
    let life_onset = c.gate_count(CensusGate::LifeOnset);
    let mind = c.gate_count(CensusGate::MindDiffuse);
    println!(
        "D-092 REAL CENSUS (64 worlds, provisional table, {} steps):\n\
         Microbial-final = {microbial}/{n}\n\
         Dead-final      = {dead}/{n}\n\
         max_alive       = {alive_max}/{}\n\
         LifeOnset       = {life_onset}/{n}\n\
         Intelligence    = {intel}/{n}\n\
         MindDiffuse     = {mind}/{n}",
        census_constants::CENSUS_STEPS,
        census_constants::CENSUS_STEPS,
    );
    // ★ The saga's resolution: the latched-open catastrophe no longer shadows sustained biospheres.
    assert!(
        microbial > 0,
        "D-092 FAILED TO CLOSE: Microbial-final == 0 even with the episodic-catastrophe fix — the \
         counterfactual was wrong / a deeper sink remains (ESCALATE). max_alive {alive_max}/{}",
        census_constants::CENSUS_STEPS,
    );
    // ★ The alive-window metric is no longer stuck at ~66 (the catastrophe-clamped reach) — the
    // recovered sustained worlds reach (near) the full budget.
    assert!(
        alive_max > census_constants::CENSUS_STEPS / 2,
        "D-092: max_alive {alive_max}/{} still short — the catastrophe still clamps the alive window",
        census_constants::CENSUS_STEPS,
    );
}

// ─── PROOF 4 + the broader sweeps — `#[ignore]`d (each is N runs at ~1.55 s/run, too slow standing) ───

/// ★ PROOF 4 — RARITY ENSEMBLE (L1713: a mind/intelligence is the EXCEPTION, a thin fraction).
///
/// At a MODEST (not maxed) emergence rate, `LifeOnset` is REACHABLE but a THIN fraction of the corpus —
/// the rarity ensemble. Asserts a small UPPER bound on the LifeOnset-crossing fraction while it is
/// still > 0. `#[ignore]`d (a larger corpus is needed to estimate a fraction; ~25 runs ≈ 40 s). NOTE
/// the L1713 "intelligence is the exception" target rung (`Intelligence`) IS reachable at a raised
/// civ rate (D-094 GAP A — see `civ_emergence_reachable_at_a_raised_rate_d094`) but is held out here
/// (civ_emergence not raised) because the O(n_civ²) civ engine is slow; the rarity ensemble is therefore
/// demonstrated on the cheap reachable emergence-driven rung (`LifeOnset`) at a modest rate — the same
/// thin-fraction property, on a rung the levers move without the civ-engine cost.
///
/// Run on demand: `cargo test -p ages-harness-census --test ladder_integration -- --ignored rarity`.
#[test]
#[ignore = "rarity ensemble needs a larger corpus (~25 runs, ~40 s) — run on demand"]
fn rarity_ensemble_life_onset_is_thin_at_a_modest_rate() {
    // A MODEST table: abiogenesis just above the provisional floor (5e-4, NOT the maxed 16) so the
    // leaky onset-hazard ceiling (r̄/λ) sits LOW and fires on only a THIN minority within 192 steps —
    // the L1713 rarity property. (Measured gradient at this grid: rate 1e-4 → 0.12, 5e-4 → 0.32,
    // 1e-3 → 0.40, 5e-3 → 0.48 of the corpus — a clean rarity dial.)
    let mut modest = ConstantsTable::provisional();
    modest.emergence.genesis_primordial_charge = 1.0;
    modest.emergence.abiogenesis_rate = 5.0e-4;
    modest.emergence.complexity_rate = 0.5;
    modest.emergence.focal_split_rate = 0.5;
    modest.emergence.mind_rate_diffuse = 0.5;

    let corpus = 25;
    let c = run_corpus_with_constants(corpus, &modest);
    let crossed = c.gate_count(CensusGate::LifeOnset);
    let frac = c.gate_fraction(CensusGate::LifeOnset);
    assert!(
        crossed > 0,
        "rarity ensemble vacuous: LifeOnset never crossed at the modest rate ({crossed}/{corpus})\n{}",
        c.dump()
    );
    assert!(
        frac < 0.5,
        "rarity ensemble FAILED: LifeOnset fraction {frac:.3} ({crossed}/{corpus}) is NOT thin at \
         the modest rate — expected a small minority (L1713)\n{}",
        c.dump()
    );
}

/// The broader REACHABILITY sweep over the larger D-069 corpus scale (sizes the thin-fraction estimate
/// of the emergence-driven rungs). `#[ignore]`d (~48 runs ≈ 75 s). Drives the CIV-QUIET `elevated()`
/// table, so LifeOnset + MindDiffuse stay reachable at scale while final Microbial fires; `Intelligence`
/// is 0 here BY CONSTRUCTION (civ held quiet for speed — NOT a reachability ceiling: it is reachable at
/// a raised civ rate per D-094 GAP A / `civ_emergence_reachable_at_a_raised_rate_d094`).
///
/// Run: `cargo test -p ages-harness-census --test ladder_integration -- --ignored full_reachability`.
#[test]
#[ignore = "full reachability sweep is ~48 runs (~75 s) at 64 cells — run on demand"]
fn full_reachability_sweep_holds_the_reachable_rungs_at_scale() {
    let corpus = 48;
    let elev = run_corpus_with_constants(corpus, &elevated());
    assert!(
        elev.gate_count(CensusGate::LifeOnset) > 0,
        "LifeOnset unreachable at scale\n{}",
        elev.dump()
    );
    assert!(
        elev.gate_count(CensusGate::MindDiffuse) > 0,
        "MindDiffuse unreachable at scale\n{}",
        elev.dump()
    );
    // Final Microbial is REACHABLE at scale (D-091/D-092 episodic-catastrophe fix — the cohort persists
    // to the final keyframe and final-classifies Microbial).
    assert!(
        elev.class_count(OutcomeClass::Microbial) > 0,
        "D-092 REGRESSION at scale: final Microbial unreachable ({}/{corpus})\n{}",
        elev.class_count(OutcomeClass::Microbial),
        elev.dump()
    );
    // Intelligence is 0 here BY CONSTRUCTION: `elevated()` holds civ quiet (civ_emergence_rate 1e-6) for
    // speed. This is NOT a reachability ceiling — it is reachable at a raised civ rate (D-094 GAP A,
    // `civ_emergence_reachable_at_a_raised_rate_d094`). The assert guards the civ-quiet construction.
    assert_eq!(
        elev.gate_count(CensusGate::Intelligence),
        0,
        "CIV-QUIET CONSTRUCTION BROKEN at scale: Intelligence {}/{corpus} (civ leaked into the \
         civ-quiet elevated table — a speed regression; reachability is proven separately, D-094)",
        elev.gate_count(CensusGate::Intelligence)
    );
}

// ─── M7-CONSTANTS-FREEZE — the AC-P5 calibration-EVIDENCE test (#[ignore]d: NON-CONVERGED) ──────────

/// ★ M7-CONSTANTS-FREEZE evidence — does `provisional()` land the realized census in the AC-P5-01
/// bands + clear the AC-P5-02 floors? ★ CONVERGED.
///
/// # CONVERGENCE (M7-CONSTANTS-FREEZE re-run — VALUE-ONLY, D-075 OD-5)
///
/// The shipped `provisional()` now lands ALL FOUR AC-P5-01 class bands AND clears the AC-P5-02
/// Intelligence floor SIMULTANEOUSLY at the 64-cell census grid. The earlier NON-CONVERGENCE (gaps
/// civ-structural / Frozen-Boiled-uncarvable / Microbial-un-dial-downable) is SUPERSEDED — all three
/// were resolved by the mechanisms that landed after that escalation:
///
/// 1. **CIV-EMERGENCE — RESOLVED (D-094 GAP A).** The surplus proxy was re-wired off the always-empty
///    Phosphorus `nutrient()` reservoir onto the POPULATED `gpp`, so civ now FIRES on the sustained-
///    Microbial productive tail. At the shipped `civ_emergence_rate` 1e-6 (kept LOW for rarity + the
///    O(n_civ²) speed) Intelligence measures ~2/64 ≈ 0.031 — RARE (L1713) but well above the 1/512 floor.
///
/// 2. **FROZEN/BOILED — CARVABLE (D-096 luminosity-spread + D-097 bistable-climate-feedback).** The
///    world ensemble now has real thermal diversity: a per-world luminosity spread (0.40) drives the
///    final-temp distribution, the bistable climate feedback (gain 0.95) latches the displaced tails into
///    PERMANENT cold/hot extremes, and the lowered classifier edges (freezing_mean 0.35 / boiling_mean
///    2.10) classify the lifeless thermally-extreme worlds as Frozen/Boiled — boiling_mean held ABOVE the
///    ~1.76 temperate baseline so a lifeless-TEMPERATE world stays Dead, not Boiled.
///
/// 3. **MICROBIAL DIAL — onset-rarity (abiogenesis_rate 1.2e-6).** The D-085/D-087 sustain loop carries
///    the few worlds that DO onset to final-Microbial, so the onset rate cleanly dials the Microbial-vs-
///    Dead split (no sustain-side extinction lever needed).
///
/// REALIZED at `provisional()` (N=64, measured, POST fixes 1-6 + recalibration + chemosynthesis SHIPPED
/// ON at 1.5): Dead 0.250, Frozen 0.281, Boiled 0.250, Microbial 0.219, Intelligence 2/64 ≈ 0.031.
///
/// BAND PHILOSOPHY CHANGED (post-fix): the pre-fix two-sided point-bands (Dead 0.55±0.15, Frozen/Boiled
/// 0.12±0.08) were FITTED to a census the removed climate thermostat had RIGGED — that thermostat pulled
/// every watered world toward the habitable set-point, artificially converting would-be Frozen/Boiled
/// worlds into temperate-Dead ones, which is why the old Dead was high (0.50) and extremes low (0.12
/// each). With the thermostat gone, the extreme fraction is now set by the true baseline-luminosity
/// distribution (`luminosity_spread = 0.40` ⇒ ~half the worlds fall outside the viable band), so
/// Frozen+Boiled ≈ 0.55 is the HONEST rate, not a regression. Fitting a point-band to a rigged output was
/// the tautology `build/DECISIONS.md` warned against; this test now asserts REQUIREMENT-DERIVED BOUNDS
/// (most worlds die/simple; life rare; civilizations rare; BOTH extremes present and not smoothed away)
/// that the honest distribution satisfies — not a fitted point. NOTE: `mind_rate_*` (1e-4→1e-6) and
/// `civ_emergence_rate` (1e-6→2e-7) were recalibrated because fix-1 (R4 as sole mind onset) un-suppressed
/// Diffuse and over-produced minds/civs; Intelligence is back to 2/64.
///
/// `#[ignore]`d for SPEED only (a 64-world census is ~90-170 s) — NOT for non-convergence. Run on demand:
/// `cargo test -p ages-harness-census --test ladder_integration -- --ignored census_lands`.
#[test]
#[ignore = "requirement-bounds census check; #[ignore]'d for SPEED (64-world census ~90-170 s). Run on \
            demand. Post fixes 1-6 + chemo ON 1.5: Dead 0.25 / Frozen 0.28 / Boiled 0.25 / Microbial 0.22 / Intel 2/64."]
fn census_lands_in_ac_p5_bands_and_floors() {
    // Measure the realized census at the SHIPPED calibrated provisional() over a modest corpus.
    let corpus = 64;
    let c = run_corpus_with_constants(corpus, &ConstantsTable::provisional());

    let dead = c.class_fraction(OutcomeClass::Dead);
    let frozen = c.class_fraction(OutcomeClass::Frozen);
    let boiled = c.class_fraction(OutcomeClass::Boiled);
    let microbial = c.class_fraction(OutcomeClass::Microbial);
    let intel = c.gate_fraction(CensusGate::Intelligence);
    let life = c.gate_fraction(CensusGate::LifeOnset);
    let diffuse = c.gate_fraction(CensusGate::MindDiffuse);

    // REQUIREMENT-DERIVED BOUNDS (not fitted points — see the doc above). Each encodes a clause of the
    // REQUIREMENTS "keep the full range reachable" mandate that the HONEST (un-rigged) census must meet:
    let most_die = dead + frozen + boiled >= 0.70; // "most worlds should die or stay simple"
    let life_rare = microbial <= 0.30; // life is the exception, not the rule
    let civ_rare = intel <= 0.08 && intel >= 1.0 / 512.0; // civilizations rarer still, but reachable
    let frozen_present = frozen >= 0.08; // global glaciation occurs at an honest rate…
    let boiled_present = boiled >= 0.08; // …as does the runaway greenhouse…
    let extremes_not_smoothed = frozen + boiled >= 0.20; // …and are NOT smoothed to an Earth-like default
    let life_reachable = life >= 1.0 / 64.0; // abiogenesis still fires on some world

    assert!(
        most_die
            && life_rare
            && civ_rare
            && frozen_present
            && boiled_present
            && extremes_not_smoothed
            && life_reachable,
        "census violates a REQUIREMENTS range bound: \
         Dead={dead:.3} Frozen={frozen:.3} Boiled={boiled:.3} Microbial={microbial:.3} Intel={intel:.3} \
         (most_die={most_die} life_rare={life_rare} civ_rare={civ_rare} \
         frozen_present={frozen_present} boiled_present={boiled_present} \
         extremes_not_smoothed={extremes_not_smoothed} life_reachable={life_reachable}; \
         reachable gates: LifeOnset={life:.3} MindDiffuse={diffuse:.3})\n{}",
        c.dump()
    );
}

// ─── PART C — EmptyRegion (D-081 (ii)) ───────────────────────────────────────────────────────────────
//
// A real census-band `Verdict::EmptyRegion` via the FEASIBILITY SOLVER would require `solver::solve`
// (crates/feasibility/src/solver.rs) to RUN THE CENSUS per candidate so an emergence lever genuinely
// moves the deciding scalar. But `solve(ledger, initial, seed)` runs every candidate from a SINGLE
// pre-built `initial` `WorldState` and never re-mirrors the committed emergence lever fields from the
// candidate's perturbed table (L100/D-081 — the actuation boundary): the solver works over WorldState
// SCALAR probes, not a per-candidate census-corpus run. Wiring an EmptyRegion that ranges over the
// census is therefore a HEAVY architectural solver-run-path change (a census-driving objective in the
// descent loop), well outside this task's "small + clean" gate and its touch-scope (it would re-shape
// the solver core). Per the W-E5 Part-C directive it is DEFERRED, and the reachability / unreachability
// it would formalize is demonstrated EMPIRICALLY above (the OD-6 ceiling proofs ARE the empirical
// EmptyRegion over the Intelligence band: that band is provably EMPTY under emergence-rate levers at
// grid 64).
//
// DEFERRED (D-081): formal solver Verdict::EmptyRegion over the census -> M7-CONSTANTS-FREEZE /
// calibration infra.
