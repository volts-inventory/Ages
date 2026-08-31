//! `ages-harness-census` — the standing **outcome-census engine** over the REAL gate chain
//! (M7/P5, BACKLOG `M7-CENSUS-HARNESS`; DECISIONS D-069 / D-070 / D-071 / D-036).
//!
//! # What this is
//!
//! A pure, deterministic function from a FROZEN seed corpus to a [`Census`] artifact. For each seed
//! it drives the SAME production chain `ages run` drives — the full twelve-engine
//! [`ages_engines::full_p3_set`] (D-036) at the reduced **64-cell** census grid (D-069), across the
//! production macro-tick budget [`census_constants::CENSUS_STEPS`] — projects each committed
//! transition through the production wire [`ages_world::RenderState::from_committed`], and classifies
//! it through the pure record reader `ages-classifier` (T1). The census then TALLIES:
//!
//! - **per-outcome-class counts** — Dead / Frozen / Boiled / Microbial (D-070, via
//!   [`ages_classifier::classify_record`]);
//! - **per-named-extreme rarity counts** — the D-070 extremes (intelligence/civilizational, runaway
//!   / snowball climate tips, the three tectonic modes, the three mind types, the metabolic-tempo
//!   corners, and the foundation/antichain capability coordinate);
//! - **a per-run GATE-CROSSING LOG** — for each run, which census gates were crossed and the
//!   `macro_tick` each was FIRST crossed at, plus the total **alive-time** (the count of macro-ticks
//!   the world was life-bearing).
//!
//! This data model is what the downstream P5 tasks consume: T3 (ledger axes), T4 (the one-sided
//! binomial confidence bounds over the deep corpus), T5 (the AC-P5-04 straddle + the two numbered
//! checks — active OR-path count per floored gate, and expected alive-time vs the summed
//! gate-crossing time). The model is laid out to make all of those computable from the artifact
//! alone (see [`Census`] / [`RunCensus`] / [`CensusGate`]).
//!
//! # Why the census holds the committed `WorldState` directly (the parity-enum resolution)
//!
//! Three D-070 parity extremes — `mind_type` {Solitary,Hive,Diffuse}, `tectonic_mode`
//! {Mobile,Stagnant,Episodic}, `metabolic_tempo` {Slow,Moderate,Fast} — are read here. `tectonic_mode`
//! IS mirrored into the committed `RenderState` projection; `mind_type` / `metabolic_tempo` are
//! `WorldState`-only per-cell fields the projection does NOT carry. Because the census HOLDS the
//! committed `WorldState` for each transition (it drives the chain itself, unlike the record-only
//! classifier), it reads those per-cell enums DIRECTLY off the committed state — no `ages-record`
//! re-export is needed (this resolves the T1-flagged parity-enum gap). The OUTCOME-CLASS tally and
//! the intelligence/thermal extremes still go through the production record wire + the classifier, so
//! the census exercises the same projection a user's NDJSON record carries.
//!
//! # Determinism (NF-1)
//!
//! The whole census is a pure deterministic function of the frozen corpus: no RNG, no clock, no
//! threads beyond the kernel's own deterministic stepping, no I/O. Re-running the corpus yields a
//! value-identical [`Census`] (asserted in `tests/`). Every run is a pure function of its seed (the
//! kernel's coordinate-addressed RNG is seeded from the header alone).
//!
//! # No `unwrap`/`expect`/`panic` in library code (NF-7)
//!
//! Every fallible path returns a value. A kernel `StepError` on a run does not abort the census — the
//! run is recorded as a [`RunOutcome::Aborted`] and classified `Dead` (a non-finished run carries no
//! committed life signal), so a single pathological seed cannot crash the standing test.
//!
//! # The firewall (D-010 / LEARNINGS §F)
//!
//! This crate does NOT enable `ages-world/testonly` — it builds genesis worlds via the PRODUCTION
//! `WorldState::from_header` path (exactly as `ages run` does), so no test-only seeder is linked, and
//! nothing depends on this `publish = false` crate. `cargo tree -p ages-cli -e features | grep -c
//! testonly` stays 0.
// Domain jargon (D-070, AC-P5-*, NF-*, macro_tick, n_civ, mind_type, tectonic_mode, OR-path, ...)
// floods `doc_markdown` in this doc-heavy harness; a module-scoped allow is cleaner than backticking
// every prose token (LEARNINGS §D).
#![allow(clippy::doc_markdown)]
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

/// The PURE rarity-confidence machinery (the one-sided Clopper-Pearson lower bound + family-wise
/// α-correction) the AC-P5-02 acceptance test grades the realized corpus with (M7/P5
/// `M7-CONFIDENCE-FAMILYWISE`; SPEC AC-P5-02). A leaf module — pure scalar stats, no engine
/// dependency — so it is unit-testable in isolation AND reusable by the census tests.
pub mod stats;

use ages_classifier::{classify_keyframe, thermal_extreme, ThermalExtreme};
// Re-export the outcome-class enum the census tallies so downstream tests (T3/T4/T5) read ONE path
// (`ages_harness_census::OutcomeClass`) without also depending on `ages-classifier` directly.
pub use ages_classifier::OutcomeClass;
use ages_constants::ConstantsTable;
use ages_engine::{step_with_grid, Grid, RunCtx};
use ages_engines::full_p3_set;
use ages_schedule::{classify, plan_step, EpochClass};
use ages_world::{
    CommittedEpochClass, Header, Keyframe, MetabolicTempo, MindType, RenderState, TectonicMode,
    WorldState, CARBON_ARM_BIOMASS,
};

/// The FROZEN, versioned census corpus + grid constants (D-069).
///
/// # PROVISIONAL — to be promoted to `ConstantsTable` + frozen by T6 (D-069 / D-072)
///
/// These are declared here as plain module consts (NOT added to `ConstantsTable` now) deliberately:
/// adding fields to `ConstantsTable` would force a `canonical_bytes` change owned by T6's single-owner
/// edit of `constants/src/lib.rs`, which this task must NOT touch (D-072 5→6 bump). T6 promotes these
/// into the table (`census_grid_cells`, `corpus_size_smoke`, `corpus_size_deep`, plus the seed-list
/// enumeration policy) and FREEZES them; until then they live here so the census is reachable +
/// testable without colliding with T6. The grid + corpus sizes are the values D-069 ratified.
pub mod census_constants {
    /// PROVISIONAL — T6-frozen (D-069). The reduced census grid: **64 cells** (~1.55s/run). The full
    /// gate chain + NF-1 + the production macro-tick budget are preserved; only the cell count is
    /// reduced (the AC-P15 reduced-grid precedent, run.rs:233-238). The non-vacuity spread is
    /// evaluated AT this grid (D-069 judge requirement).
    pub const CENSUS_GRID_CELLS: u32 = 64;

    /// PROVISIONAL — T6-frozen (D-069). The production macro-tick budget the census drives each run
    /// across (the same `DEFAULT_STEPS` the production `ages run` uses — args.rs:55). Mirrored as a
    /// local const (NOT imported from `ages-cli`, which the census must not depend on) so the census
    /// is a leaf of the production engine chain, not the CLI.
    pub const CENSUS_STEPS: u64 = 192;

    /// PROVISIONAL — T6-frozen (D-069). The **always-on** smoke corpus size for the standing
    /// `cargo test` ([`super::run_smoke_census`]). D-069 ratified `M_smoke = 256`; the MEASURED
    /// wall-time of 256 runs at 64 cells exceeded the ~3-4 min standing-test budget the brief sets,
    /// so the ALWAYS-ON corpus is sized DOWN to `SMOKE_CORPUS = 48` (still exercises the full chain +
    /// the non-vacuity spread + every accessor) and the full `M_smoke = 256` corpus is run behind the
    /// `census-deep`-adjacent opt-in [`super::run_smoke_full_census`] (`#[ignore]` in tests). The
    /// exact size + measured wall-time are reported to the orchestrator for reconciliation with D-069
    /// / T6.
    pub const SMOKE_CORPUS: u32 = 48;

    /// PROVISIONAL — T6-frozen (D-069). The D-069-ratified always-on size `M_smoke = 256`. Run via the
    /// opt-in [`super::run_smoke_full_census`] (it sizes the COMMON-class bands + non-vacuity spread,
    /// ~7 min at 64 cells — too slow for the default standing test, so `#[ignore]`d).
    pub const SMOKE_CORPUS_FULL: u32 = 256;

    /// PROVISIONAL — T6-frozen (D-069). The opt-in DEEP corpus size `M_deep = 4096` (behind the
    /// `census-deep` feature + `#[ignore]`, ~1.75h at 64 cells). Sizes the rarest per-extreme floors
    /// (intelligence / diffuse mind, N up to ~512) the T4 binomial lower bound grades.
    pub const DEEP_CORPUS: u32 = 4096;

    /// PROVISIONAL — T6-frozen (D-069). The deterministic seed-enumeration base. The corpus is the
    /// arithmetic sequence `nth_seed(0), nth_seed(1), …` — a FROZEN, deterministically-enumerated
    /// list (NF-1): no RNG chooses seeds. An odd 64-bit stride (a large odd constant) walks the seed
    /// space with full period and good low-bit mixing so successive seeds are decorrelated; the base
    /// offset keeps seed 0 (the all-zero header) out of the corpus.
    pub const SEED_BASE: u64 = 0x9E37_79B9_7F4A_7C15;

    /// PROVISIONAL — T6-frozen (D-069). The odd stride between successive corpus seeds (golden-ratio
    /// odd multiplier — full-period over `u64`, decorrelated successive draws).
    pub const SEED_STRIDE: u64 = 0xD1B5_4A32_D192_ED03;

    /// The `n`-th frozen corpus seed (pure, total — wrapping arithmetic, no overflow panic).
    #[must_use]
    pub fn nth_seed(n: u32) -> u64 {
        SEED_BASE.wrapping_add(u64::from(n).wrapping_mul(SEED_STRIDE))
    }
}

/// A single census **gate** — a named, observable crossing the census logs the first-crossing
/// `macro_tick` of, per run (D-070 named extremes + the life-onset gate the alive-time check needs).
///
/// Each gate is a monotone-once "has the world EVER reached this committed condition" signal: the
/// census records the FIRST `macro_tick` at which the condition holds (gates do not un-cross in the
/// log — the artifact records first-crossing, which is what T5's gate-crossing-time check consumes).
/// The set is FROZEN here as the closed list T3/T4/T5 grade against; adding a gate is a single
/// additive edit to this enum + [`CensusGate::ALL`].
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum CensusGate {
    /// A committed LIFE signal appeared (the world became life-bearing). The alive-time check (T5)
    /// reconciles this against the per-run alive-time count.
    LifeOnset,
    /// A committed INTELLIGENCE / civilizational signal appeared (D-070 item 1, floor ≥1/512).
    Intelligence,
    /// The committed climate mode reached RUNAWAY greenhouse (D-070 item 2, Boiled; floor ≥1/64).
    Runaway,
    /// The committed climate mode reached SNOWBALL (D-070 item 3, Frozen; floor ≥1/64).
    Snowball,
    /// The committed planetary tectonic mode reached MOBILE (D-070 item 4; floor ≥1/64).
    TectonicMobile,
    /// The committed planetary tectonic mode reached STAGNANT (D-070 item 5; floor ≥1/64). NOTE this
    /// is the genesis baseline, so it is crossed at tick 0 in practice — recorded for completeness so
    /// the three-mode parity coordinate is symmetric.
    TectonicStagnant,
    /// The committed planetary tectonic mode reached EPISODIC (D-070 item 6; floor ≥1/256).
    TectonicEpisodic,
    /// Some committed cell realized a SOLITARY mind (D-070 item 7; per-coordinate, floor ≥1/512).
    MindSolitary,
    /// Some committed cell realized a HIVE mind (D-070 item 8; per-coordinate, floor ≥1/512).
    MindHive,
    /// Some committed cell realized a DIFFUSE mind (D-070 item 9; per-coordinate, floor ≥1/512).
    MindDiffuse,
    /// Some committed cell realized a SLOW metabolic tempo (D-070 item 13+ chemistry proxy corner;
    /// per-coordinate, floor ≥1/256).
    MetabolicSlow,
    /// Some committed cell realized a MODERATE metabolic tempo (D-070 chemistry proxy corner).
    MetabolicModerate,
    /// Some committed cell realized a FAST metabolic tempo (D-070 chemistry proxy corner).
    MetabolicFast,
    /// The foundation/antichain capability coordinate (D-070 items 10-12): some committed civ realized
    /// at least one capability bit (a non-empty realized-capability union). The antichain GRADING is a
    /// T3/T5 concern over the recorded per-run capability union ([`RunCensus::capability_union`]); this
    /// gate marks the first tick any capability was realized so the OR-path count has a foundation
    /// tooth to count.
    FoundationCapability,
}

impl CensusGate {
    /// The FROZEN closed list of all census gates, in canonical declaration order. The per-run
    /// gate-crossing log is keyed by this order so T3/T4/T5 index it stably.
    pub const ALL: [CensusGate; 14] = [
        CensusGate::LifeOnset,
        CensusGate::Intelligence,
        CensusGate::Runaway,
        CensusGate::Snowball,
        CensusGate::TectonicMobile,
        CensusGate::TectonicStagnant,
        CensusGate::TectonicEpisodic,
        CensusGate::MindSolitary,
        CensusGate::MindHive,
        CensusGate::MindDiffuse,
        CensusGate::MetabolicSlow,
        CensusGate::MetabolicModerate,
        CensusGate::MetabolicFast,
        CensusGate::FoundationCapability,
    ];

    /// The number of distinct census gates.
    pub const COUNT: usize = Self::ALL.len();

    /// This gate's canonical index into [`CensusGate::ALL`] (stable per build).
    #[must_use]
    pub fn index(self) -> usize {
        // Linear scan over the closed 14-element list — total, no panic, no indexing-that-can-panic.
        let mut i = 0;
        while i < Self::ALL.len() {
            if Self::ALL[i] == self {
                return i;
            }
            i += 1;
        }
        // Unreachable: `self` is always one of the listed variants. Total fallback (NF-7).
        0
    }

    /// A short stable identifier for the gate (the gate id the dump / downstream ledger keys on).
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            CensusGate::LifeOnset => "life_onset",
            CensusGate::Intelligence => "intelligence",
            CensusGate::Runaway => "runaway",
            CensusGate::Snowball => "snowball",
            CensusGate::TectonicMobile => "tectonic_mobile",
            CensusGate::TectonicStagnant => "tectonic_stagnant",
            CensusGate::TectonicEpisodic => "tectonic_episodic",
            CensusGate::MindSolitary => "mind_solitary",
            CensusGate::MindHive => "mind_hive",
            CensusGate::MindDiffuse => "mind_diffuse",
            CensusGate::MetabolicSlow => "metabolic_slow",
            CensusGate::MetabolicModerate => "metabolic_moderate",
            CensusGate::MetabolicFast => "metabolic_fast",
            CensusGate::FoundationCapability => "foundation_capability",
        }
    }
}

/// Whether a run reached a clean end or aborted on a kernel `StepError` (NF-7: an abort is a recorded
/// value, never a panic). An aborted run is classified `Dead` (no committed life signal survives the
/// abort) and contributes a finished-tick count up to the abort.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RunOutcome {
    /// The run drove all [`census_constants::CENSUS_STEPS`] macro-steps to a clean end.
    Finished,
    /// The run aborted on a kernel `StepError` at the carried `macro_tick` (0-based). Recorded, not
    /// panicked (NF-7).
    Aborted {
        /// The macro-step at which the kernel returned a `StepError`.
        at_tick: u64,
    },
}

/// The per-run census record — everything T3/T4/T5 need about a SINGLE driven seed (D-070 / D-069).
///
/// Holds the run's frozen seed, its final [`OutcomeClass`] (via the production record wire + the T1
/// classifier), its run outcome (finished / aborted), the per-gate first-crossing `macro_tick`, the
/// total alive-time, and the run's realized-capability UNION (the foundation/antichain coordinate the
/// T3/T5 antichain grader reads). A pure deterministic function of the seed.
#[derive(Clone, Debug)]
pub struct RunCensus {
    /// The frozen corpus seed that produced this run.
    pub seed: u64,
    /// The run's final committed outcome class (Dead / Frozen / Boiled / Microbial), from the LAST
    /// committed keyframe through [`ages_classifier::classify_keyframe`] (the production record wire).
    pub outcome: OutcomeClass,
    /// Whether the run finished cleanly or aborted (NF-7).
    pub run_outcome: RunOutcome,
    /// The first-crossing `macro_tick` per census gate, indexed by [`CensusGate::index`]. `None` ⇒
    /// the gate was never crossed in this run. Length is exactly [`CensusGate::COUNT`].
    pub gate_first_crossed: [Option<u64>; CensusGate::COUNT],
    /// The total **alive-time**: the number of macro-ticks (committed transitions) at which the world
    /// carried a committed LIFE signal. T5's alive-time check reconciles this against the LifeOnset
    /// gate-crossing tick + the run length.
    pub alive_ticks: u64,
    /// The number of committed transitions actually driven (== [`census_constants::CENSUS_STEPS`] for
    /// a `Finished` run; the abort tick for an `Aborted` run). The denominator for per-run rates.
    pub committed_ticks: u64,
    /// The run's realized-capability UNION — the bitwise OR over every committed civ's
    /// `CivRender.capability` across the whole trajectory (the road footprint, M5 F-M5W3 lesson: a
    /// single-step bitset de-realizes under back-action depletion, so the UNION over the trajectory is
    /// the road's capability set). The foundation/antichain coordinate T3/T5 grade. Fixed-width
    /// `[u64; TECH_CAPABILITY_BASIS.div_ceil(64)]` (the versioned basis bound — currently one word).
    pub capability_union: [u64; ages_world::TECH_CAPABILITY_BASIS.div_ceil(64)],
}

impl RunCensus {
    /// Whether this run crossed `gate` at any point (pure accessor).
    #[must_use]
    pub fn crossed(&self, gate: CensusGate) -> bool {
        self.gate_first_crossed[gate.index()].is_some()
    }

    /// The first `macro_tick` this run crossed `gate`, if ever (pure accessor).
    #[must_use]
    pub fn first_crossed(&self, gate: CensusGate) -> Option<u64> {
        self.gate_first_crossed[gate.index()]
    }

    /// The popcount of the run's realized-capability union (the tool-count road footprint).
    #[must_use]
    pub fn capability_popcount(&self) -> u32 {
        self.capability_union.iter().map(|w| w.count_ones()).sum()
    }
}

/// The standing outcome-census artifact (D-069 / D-070) — the deterministic, inspectable data model
/// T3 (ledger axes) / T4 (binomial confidence bounds) / T5 (straddle + the two numbered checks)
/// consume.
///
/// Carries the FULL per-run log ([`Census::runs`]) plus the pre-aggregated counts the common-class
/// bands + rarity floors read. Every aggregate is recomputable from [`Census::runs`] alone, so the
/// artifact is self-describing; the pre-aggregates are conveniences (and the basis of the
/// non-vacuity + straddle checks). A pure deterministic function of the frozen corpus.
#[derive(Clone, Debug)]
pub struct Census {
    /// The census grid (cells/run) this corpus was driven at (D-069 — 64). Recorded so the artifact
    /// is self-describing (the non-vacuity spread is judged AT this grid).
    pub grid_cells: u32,
    /// The macro-tick budget each run was driven across (D-069 — `CENSUS_STEPS`).
    pub steps: u64,
    /// The full per-run census log — one [`RunCensus`] per corpus seed, in corpus order. The ground
    /// truth from which every aggregate is recomputable (T3/T4/T5 axis source).
    pub runs: Vec<RunCensus>,
    /// Per-outcome-class counts over the corpus, indexed by [`OutcomeClass`] via
    /// [`Census::class_count`] (Dead / Frozen / Boiled / Microbial). The common-class band basis
    /// (AC-P5-01).
    class_counts: ClassCounts,
    /// Per-census-gate counts: how many runs crossed each gate at least once, indexed by
    /// [`CensusGate::index`]. The rarity-floor basis (AC-P5-02 — T4 grades the one-sided binomial
    /// lower bound over these).
    gate_counts: [u32; CensusGate::COUNT],
}

/// The four-class outcome tally (private — read via [`Census::class_count`]).
#[derive(Clone, Copy, Debug, Default)]
struct ClassCounts {
    dead: u32,
    frozen: u32,
    boiled: u32,
    microbial: u32,
}

impl Census {
    /// The number of runs in the corpus.
    #[must_use]
    pub fn corpus_size(&self) -> usize {
        self.runs.len()
    }

    /// The corpus count of runs whose final outcome class is `class` (AC-P5-01 common-class band
    /// basis).
    #[must_use]
    pub fn class_count(&self, class: OutcomeClass) -> u32 {
        match class {
            OutcomeClass::Dead => self.class_counts.dead,
            OutcomeClass::Frozen => self.class_counts.frozen,
            OutcomeClass::Boiled => self.class_counts.boiled,
            OutcomeClass::Microbial => self.class_counts.microbial,
        }
    }

    /// The corpus fraction of runs whose final outcome class is `class` (the AC-P5-01 band axis). `0.0`
    /// for an empty corpus (total, no divide-by-zero).
    #[must_use]
    pub fn class_fraction(&self, class: OutcomeClass) -> f64 {
        let n = self.runs.len();
        if n == 0 {
            return 0.0;
        }
        // The corpus size is small (< 2^53); the cast is exact (this is a rate, not a conserved
        // quantity).
        #[allow(clippy::cast_precision_loss)]
        let denom = n as f64;
        f64::from(self.class_count(class)) / denom
    }

    /// The corpus count of runs that crossed `gate` at least once (the AC-P5-02 rarity-floor basis T4
    /// grades).
    #[must_use]
    pub fn gate_count(&self, gate: CensusGate) -> u32 {
        self.gate_counts[gate.index()]
    }

    /// The corpus fraction of runs that crossed `gate` at least once. `0.0` for an empty corpus.
    #[must_use]
    pub fn gate_fraction(&self, gate: CensusGate) -> f64 {
        let n = self.runs.len();
        if n == 0 {
            return 0.0;
        }
        #[allow(clippy::cast_precision_loss)]
        let denom = n as f64;
        f64::from(self.gate_count(gate)) / denom
    }

    /// The number of census gates that are PARTIALLY crossed over the corpus — crossed by at least
    /// one run but NOT by every run (`0 < count < corpus_size`). A partially-crossed gate is genuine
    /// per-run VARIATION (some worlds reach the extreme, others don't); a collapsed grid (every run
    /// identical) has ZERO partially-crossed gates. The non-vacuity discriminator (see
    /// [`Census::discriminating_signal_count`]).
    #[must_use]
    pub fn partially_crossed_gate_count(&self) -> usize {
        let n = u32::try_from(self.runs.len()).unwrap_or(u32::MAX);
        CensusGate::ALL
            .into_iter()
            .filter(|&g| {
                let c = self.gate_count(g);
                c > 0 && c < n
            })
            .count()
    }

    /// The corpus **non-vacuity discriminator** — the count of distinct discriminating signals the
    /// census exhibits AT the census grid: the number of distinct OUTCOME CLASSES that appear
    /// ([`Census::distinct_class_count`]) PLUS the number of PARTIALLY-crossed gates
    /// ([`Census::partially_crossed_gate_count`]).
    ///
    /// # Why this is the honest non-vacuity measure (D-069 / D-071)
    ///
    /// D-069 requires the non-vacuity spread be judged AT the census grid so "a grid that collapses
    /// the distribution fails loudly". A TRULY collapsed grid produces identical runs: one outcome
    /// class and zero partially-crossed gates ⇒ discriminator `1`. The census is non-degenerate iff
    /// this is `>= 2`. This counts BOTH axes (final-class spread AND per-run named-extreme variation)
    /// because at the PROVISIONAL constants the FINAL-CLASS axis alone is currently degenerate
    /// (T2 FINDING: at 64 cells / `CENSUS_STEPS` no run becomes life-bearing and transient snowball
    /// climate tips recover before the final keyframe, so every run's FINAL class is `Dead`), while
    /// the per-run extreme axis is richly non-degenerate (snowball + metabolic-tempo corners are
    /// partially crossed). The collapsed FINAL-class axis is a CALIBRATION signal for T6 (D-071: the
    /// honest fit tunes bands+levers+symbolic-constants so worlds reach life / persistent tips), NOT
    /// a defect the census fixes by touching engines — recorded so T6 sees it.
    #[must_use]
    pub fn discriminating_signal_count(&self) -> usize {
        self.distinct_class_count() + self.partially_crossed_gate_count()
    }

    /// The number of DISTINCT outcome classes that appear at least once in the corpus (the FINAL-class
    /// spread axis). One axis of [`Census::discriminating_signal_count`].
    #[must_use]
    pub fn distinct_class_count(&self) -> usize {
        [
            OutcomeClass::Dead,
            OutcomeClass::Frozen,
            OutcomeClass::Boiled,
            OutcomeClass::Microbial,
        ]
        .into_iter()
        .filter(|&c| self.class_count(c) > 0)
        .count()
    }

    /// Render the census artifact as a deterministic, inspectable multi-line string (mirrors
    /// `Ledger::dump`): the grid/steps header, the per-class counts+fractions, the per-gate
    /// counts+fractions, and the corpus size. A pure function of the artifact — stable per build (NF-1).
    #[must_use]
    pub fn dump(&self) -> String {
        use std::fmt::Write as _;
        let mut out = String::new();
        // `writeln!` into a String is infallible; `let _ =` the Result (LEARNINGS §D, no unwrap).
        let _ = writeln!(
            out,
            "census: grid_cells={} steps={} corpus_size={} distinct_classes={} \
             partial_gates={} discriminator={}",
            self.grid_cells,
            self.steps,
            self.corpus_size(),
            self.distinct_class_count(),
            self.partially_crossed_gate_count(),
            self.discriminating_signal_count()
        );
        let _ = writeln!(out, "outcome-classes:");
        for class in [
            OutcomeClass::Dead,
            OutcomeClass::Frozen,
            OutcomeClass::Boiled,
            OutcomeClass::Microbial,
        ] {
            let _ = writeln!(
                out,
                "  {:<10} count={:>6} fraction={:.6}",
                class_id(class),
                self.class_count(class),
                self.class_fraction(class)
            );
        }
        let _ = writeln!(out, "gates:");
        for gate in CensusGate::ALL {
            let _ = writeln!(
                out,
                "  {:<22} count={:>6} fraction={:.6}",
                gate.id(),
                self.gate_count(gate),
                self.gate_fraction(gate)
            );
        }
        out
    }
}

/// The stable identifier for an [`OutcomeClass`] (used by [`Census::dump`]).
#[must_use]
fn class_id(class: OutcomeClass) -> &'static str {
    match class {
        OutcomeClass::Dead => "Dead",
        OutcomeClass::Frozen => "Frozen",
        OutcomeClass::Boiled => "Boiled",
        OutcomeClass::Microbial => "Microbial",
    }
}

/// Run the ALWAYS-ON smoke census (size [`census_constants::SMOKE_CORPUS`]) — the standing
/// `cargo test` corpus. A pure deterministic function (NF-1): identical [`Census`] on every call.
#[must_use]
pub fn run_smoke_census() -> Census {
    run_corpus(census_constants::SMOKE_CORPUS)
}

/// Run the D-069 full smoke census (size [`census_constants::SMOKE_CORPUS_FULL`] = 256). Opt-in
/// (`#[ignore]`d in tests) — sizes the AC-P5-01 common-class bands. Pure / deterministic.
#[must_use]
pub fn run_smoke_full_census() -> Census {
    run_corpus(census_constants::SMOKE_CORPUS_FULL)
}

/// Run the opt-in DEEP census (size [`census_constants::DEEP_CORPUS`] = 4096) — the rarest-floor
/// corpus T4 grades the one-sided binomial lower bound over. Gated behind the `census-deep` feature +
/// `#[ignore]` in tests (~1.75h). Pure / deterministic.
#[must_use]
pub fn run_deep_census() -> Census {
    run_corpus(census_constants::DEEP_CORPUS)
}

/// Drive a census over the first `corpus_size` FROZEN corpus seeds at the census grid (the core).
///
/// Pure deterministic function of `corpus_size`: it enumerates the frozen seed list
/// ([`census_constants::nth_seed`]), drives each through the production chain via [`run_one`], and
/// aggregates the per-run records into a [`Census`]. No RNG, no clock, no threads, no I/O (NF-1 / §F).
#[must_use]
pub fn run_corpus(corpus_size: u32) -> Census {
    run_corpus_with_constants(corpus_size, &ConstantsTable::provisional())
}

/// Drive a census over the first `corpus_size` FROZEN corpus seeds at the census grid, with a
/// CALLER-SUPPLIED constants table (M7E-INTEGRATION / W-E5).
///
/// [`run_corpus`] is exactly `run_corpus_with_constants(corpus_size, &ConstantsTable::provisional())`
/// — this is the table-injecting variant the integration proof drives. Per D-081, each swept table
/// flows through [`WorldState::from_header`] PER candidate (the census re-mirrors the committed
/// emergence levers from `constants` for every run), so a perturbed emergence lever genuinely MOVES
/// the realized census (unlike `solver::solve`, which runs every candidate from a single pre-built
/// `initial` and never re-mirrors — D-081/L100). This is the census-level per-candidate re-mirror
/// that lets the M7 ladder's levers actuate the OUTCOME DISTRIBUTION, completing the actuation-boundary
/// proof at the census surface.
///
/// Pure deterministic function of `(corpus_size, constants)`: no RNG, no clock, no threads, no I/O
/// (NF-1 / §F). At `ConstantsTable::provisional()` it is byte-identical to [`run_corpus`].
#[must_use]
pub fn run_corpus_with_constants(corpus_size: u32, constants: &ConstantsTable) -> Census {
    let mut runs: Vec<RunCensus> = Vec::with_capacity(corpus_size as usize);
    let mut class_counts = ClassCounts::default();
    let mut gate_counts = [0u32; CensusGate::COUNT];

    for i in 0..corpus_size {
        let seed = census_constants::nth_seed(i);
        let run = run_one_with_constants(seed, constants);

        match run.outcome {
            OutcomeClass::Dead => class_counts.dead = class_counts.dead.saturating_add(1),
            OutcomeClass::Frozen => class_counts.frozen = class_counts.frozen.saturating_add(1),
            OutcomeClass::Boiled => class_counts.boiled = class_counts.boiled.saturating_add(1),
            OutcomeClass::Microbial => {
                class_counts.microbial = class_counts.microbial.saturating_add(1);
            }
        }
        for gate in CensusGate::ALL {
            if run.crossed(gate) {
                let idx = gate.index();
                gate_counts[idx] = gate_counts[idx].saturating_add(1);
            }
        }
        runs.push(run);
    }

    Census {
        grid_cells: census_constants::CENSUS_GRID_CELLS,
        steps: census_constants::CENSUS_STEPS,
        runs,
        class_counts,
        gate_counts,
    }
}

/// Drive ONE seed through the REAL production chain at the census grid and build its [`RunCensus`].
///
/// This MIRRORS the production `ages run` step loop (cli/src/run.rs `kernel`): build the header from
/// the seed at the census grid, the genesis `WorldState` from that header, the FULL twelve-engine set
/// [`full_p3_set`] (D-036), and drive `CENSUS_STEPS` macro-steps under the multi-rate scheduler. For
/// each committed transition it reads the committed `WorldState` (parity enums) + projects the
/// production record wire `RenderState::from_committed` + classifies via the T1 classifier, updating
/// the per-gate first-crossing log + the alive-time count. A kernel `StepError` is recorded as an
/// `Aborted` outcome (NF-7) — never a panic.
#[must_use]
pub fn run_one(seed: u64) -> RunCensus {
    run_one_with_constants(seed, &ConstantsTable::provisional())
}

/// Drive ONE seed through the REAL production chain at the census grid with a CALLER-SUPPLIED
/// constants table (M7E-INTEGRATION / W-E5) — the table-injecting core [`run_one`] delegates to.
///
/// IDENTICAL to [`run_one`] except the constants table is supplied by the caller rather than
/// hardcoded `ConstantsTable::provisional()`. The census FORCES the census grid
/// ([`census_constants::CENSUS_GRID_CELLS`]) onto a COPY of `constants` (so a swept table need not
/// pre-set `n_cells_default`), then builds the genesis world from the per-candidate header via
/// [`WorldState::from_header`] — which mirrors `constants.emergence` into the committed
/// `WorldState` lever fields the Life/Senses/Civilizations engines read (L95/M7E-LEVERS). This is the
/// per-candidate re-mirror (D-081) that makes an elevated emergence lever genuinely move the realized
/// census. At `ConstantsTable::provisional()` it is byte-identical to the pre-refactor [`run_one`].
#[must_use]
pub fn run_one_with_constants(seed: u64, constants: &ConstantsTable) -> RunCensus {
    // `foreclose = false` ⇒ byte-identical to the historical loop (no early exit).
    run_core(seed, constants, false)
}

/// Like [`run_one_with_constants`] but with the roadmap-#9 CORRECTNESS-PRESERVING mid-run foreclosure
/// enabled: the moment a world is PROVABLY lifeless-forever — its whole committed `Population` reservoir
/// (the reproduction reservoir abiogenesis recruits from, `SEED_SLOT → LIVE_SLOT`) is drained to ~0
/// across every cell — it can never originate life again, so the run stops early and classifies at the
/// state reached. This is NOT a time cutoff (the roadmap forbids those as sample-biasing); it triggers
/// ONLY on a provable no-future-life fixed point of the LIFE dimension. Outcome-equivalence to the full
/// run is asserted by `foreclosure_preserves_outcome`.
///
/// FINDING (empirical, `foreclosure_preserves_outcome`): in this kernel the foreclosure is SOUND but
/// INERT — it never triggers, because `Population` is CONSERVED (endowed at genesis, only moved via
/// paired transfers, never drained to zero), so the reservoir never fully empties and a climate-viable
/// seed can always eventually re-attempt abiogenesis. The only PROVABLE foreclosures are the
/// climate-latched (out-of-band `world_lum`) worlds, and those are already rejected CLOSED-FORM by the
/// seedbank scan BEFORE the sim runs (roadmap #8) — which is why the scan is already ~75% cheaper. A
/// non-inert deeper foreclosure would require a biased time/stability cutoff, which the roadmap rules
/// out. Kept as a sound, guarded mechanism (and the documentation of this finding).
#[must_use]
pub fn run_one_with_foreclosure(seed: u64, constants: &ConstantsTable) -> RunCensus {
    run_core(seed, constants, true)
}

/// The shared census-run core. `foreclose` gates the roadmap-#9 mid-run life foreclosure (see
/// [`run_one_with_foreclosure`]); at `false` it is byte-identical to the historical run.
#[must_use]
fn run_core(seed: u64, constants: &ConstantsTable, foreclose: bool) -> RunCensus {
    let mut constants = *constants;
    constants.n_cells_default = census_constants::CENSUS_GRID_CELLS;
    // The production header-build path (cli/src/run.rs `header_for`): expand the seed + census grid.
    let header = Header::new(seed, constants, PLANET_RADIUS);

    // State carried across the per-run accumulation.
    let mut gate_first_crossed: [Option<u64>; CensusGate::COUNT] = [None; CensusGate::COUNT];
    let mut alive_ticks: u64 = 0;
    let mut capability_union = [0u64; ages_world::TECH_CAPABILITY_BASIS.div_ceil(64)];
    let mut last_outcome = OutcomeClass::Dead;
    let mut run_outcome = RunOutcome::Finished;
    let mut committed_ticks: u64 = 0;

    // `full_p3_set` returns an `EngineSetError` only on a registration bug that this fixed 1..=12
    // distinct-ID set cannot trigger; a failure is still a VALUE (NF-7) — record an empty Aborted run
    // (no committed transition) rather than panicking.
    let Ok(engines) = full_p3_set() else {
        return RunCensus {
            seed,
            outcome: OutcomeClass::Dead,
            run_outcome: RunOutcome::Aborted { at_tick: 0 },
            gate_first_crossed,
            alive_ticks: 0,
            committed_ticks: 0,
            capability_union,
        };
    };

    let mut world = WorldState::from_header(&header);
    let mut epoch = EpochClass::SterileQuiescent;
    // Build the real equal-area grid ONCE per run from the header's grid params (cli/src/run.rs).
    let grid = Grid::new(header.grid.n_cells as usize, header.grid.planet_radius);
    // Carry the DISCRETE render fingerprint across steps so the census samples EXACTLY the production
    // sparse cadence — which now includes within-epoch render-significant keyframes (cli/src/run.rs).
    let mut prev_render_digest = RenderState::from_committed(&world).render_digest();

    for macro_tick in 0..census_constants::CENSUS_STEPS {
        let next_epoch = classify(&world, epoch, &constants);
        let schedule = plan_step(&world, next_epoch, &constants);
        let run = RunCtx::from_header(&header, macro_tick);
        match step_with_grid(&world, &schedule, &engines, run, &grid) {
            Ok((next_world, _events)) => {
                committed_ticks = macro_tick + 1;
                // Project the committed transition through the PRODUCTION record wire (the same
                // projection a user's NDJSON keyframe carries) — read-only, moves no quantity (§C).
                let render = RenderState::from_committed(&next_world);
                // The committed epoch classes the production emitter feeds `keyframe_due`
                // (cli/src/run.rs:172-177: `epoch.into()` = prev, `next_epoch.into()` = next).
                let prev_committed_epoch: CommittedEpochClass = epoch.into();
                let committed_epoch: CommittedEpochClass = next_epoch.into();
                let keyframe = Keyframe {
                    macro_tick,
                    epoch: committed_epoch,
                    render_state: render.clone(),
                };
                // MAJOR-1 (sparse-cadence fidelity, NF-4): the PRODUCTION telling
                // (`classify_record`) reads the SPARSE keyframe record — keyframes are emitted ONLY
                // when `keyframe_due` (crates/record/src/emit.rs:153, the SAME predicate + the SAME
                // committed `(prev_epoch, next_epoch, macro_tick)` arguments). So the production
                // verdict is the LAST SPARSE keyframe's class, NOT every committed transition's. The
                // census MUST sample EXACTLY that cadence — classify ONLY at the transitions that
                // WOULD emit a keyframe — so `last_outcome` ends as the LAST SPARSE keyframe's class
                // and the census `outcome` EQUALS `classify_record` over this run's sparse stream BY
                // CONSTRUCTION (a climate tip that recovers between the last keyframe and tick 191
                // must NOT count). Classifying every tick (the old behavior) would let the tick-191
                // transition's class win even when no keyframe is emitted there.
                let next_render_digest = render.render_digest();
                let render_significant = next_render_digest != prev_render_digest;
                prev_render_digest = next_render_digest;
                if ages_record::keyframe_due(
                    prev_committed_epoch,
                    committed_epoch,
                    macro_tick,
                    render_significant,
                ) {
                    // Classify THIS sparse keyframe via the T1 record reader (the production wire).
                    // D-083 Fix B / L104: thread the LIVE `census.freezing_mean`/`boiling_mean`
                    // `ConstantsTable` edges (the same two values the production telling reads from the
                    // header table) so the census Frozen/Boiled split is VALUE-tunable and agrees with
                    // the classifier's thermal class BY CONSTRUCTION (shared verdict, one source).
                    last_outcome = classify_keyframe(
                        &keyframe,
                        constants.census.freezing_mean,
                        constants.census.boiling_mean,
                    );
                }

                // Accumulate the run's capability UNION (the road footprint — F-M5W3).
                union_capability(&mut capability_union, &render);

                // The per-transition gate conditions, then fold first-crossings + alive-time.
                if committed_epoch_has_life(committed_epoch) {
                    alive_ticks += 1;
                }
                for (gate, condition) in gate_conditions(
                    &next_world,
                    &render,
                    committed_epoch,
                    constants.census.freezing_mean,
                    constants.census.boiling_mean,
                ) {
                    if condition {
                        let idx = gate.index();
                        if gate_first_crossed[idx].is_none() {
                            gate_first_crossed[idx] = Some(macro_tick);
                        }
                    }
                }

                world = next_world;
                epoch = next_epoch;

                // Roadmap #9: PROVABLE life-foreclosure. Once the reproduction reservoir is globally
                // exhausted AND no live cohort stands, abiogenesis (SEED_SLOT → LIVE_SLOT) has no source
                // — life can never (re)originate — so the LIFE dimension is at a fixed point and the run
                // can stop. `committed_ticks`/`alive_ticks`/gates/`last_outcome` are already folded for
                // the state reached, so the returned census is the same one the full run would yield if
                // life truly cannot return (verified by the corpus parity test). Genesis tick 0 is
                // skipped implicitly: at t=0 the reservoir carries its full charge, so it is not exhausted.
                if foreclose && life_foreclosed(&world) {
                    break;
                }
            }
            Err(_step_error) => {
                // A kernel abort: record it as a value (NF-7). The classified outcome is the LAST
                // committed transition's (or Dead if none committed). Stop driving this run.
                run_outcome = RunOutcome::Aborted {
                    at_tick: macro_tick,
                };
                break;
            }
        }
    }

    RunCensus {
        seed,
        outcome: last_outcome,
        run_outcome,
        gate_first_crossed,
        alive_ticks,
        committed_ticks,
        capability_union,
    }
}

/// Whether the world is PROVABLY lifeless-forever on the LIFE dimension (roadmap #9): the whole
/// committed [`Invariant::Population`] reservoir is drained to ~0 across EVERY lineage slot of EVERY
/// cell — the reproduction reservoir (`SEED_SLOT`) that abiogenesis recruits FROM is empty AND no live
/// cohort stands anywhere. Since Life only ever MOVES Population (paired, conserved — never creates),
/// an all-zero Population reservoir can never yield a living cohort again. Reads only committed balances
/// (moves nothing). Its outcome-equivalence to running to the end is asserted by the corpus parity test.
#[must_use]
fn life_foreclosed(world: &WorldState) -> bool {
    const EPS: f64 = 1e-12;
    let mut total = 0.0f64;
    for arena in world.lineage_population() {
        for stock in arena.iter() {
            total += stock.value();
        }
    }
    total <= EPS
}

/// A snapshot of the classified outcome at a chosen macro-tick — one point of an open-ended run's
/// OUTCOME TRAJECTORY (CONT-ACCEPTANCE). `at_tick` is the number of committed transitions driven; the
/// `outcome` is the production sparse-keyframe verdict as of that tick (the LAST keyframe at or before
/// it — exactly the cadence `run_one`'s endpoint verdict uses).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutcomeSnapshot {
    /// The committed-transition count at which the outcome was sampled.
    pub at_tick: u64,
    /// The classified outcome as of `at_tick` (the last sparse-keyframe class at or before it).
    pub outcome: OutcomeClass,
}

/// Classify a seed's outcome at EACH requested snapshot tick — the open-ended acceptance primitive
/// (CONT-ACCEPTANCE). Generalizes the fixed snapshot-at-`CENSUS_STEPS` ([`run_one_with_constants`]'s
/// single endpoint verdict) to a SCHEDULE of ticks, so an acceptance can grade an open-ended run as a
/// distribution / steady-state OVER TIME rather than at one lucky endpoint.
///
/// Drives ONE production-chain run (the SAME header/genesis/step path + the SAME sparse `keyframe_due`
/// classification cadence as `run_one_with_constants`) up to the largest requested tick, recording the
/// running outcome whenever the committed-transition count reaches a requested tick. At
/// `snapshot_ticks = [CENSUS_STEPS]` the single returned snapshot EQUALS `run_one_with_constants`'s
/// `outcome` BY CONSTRUCTION (same cadence, same endpoint) — so the 192-snapshot regression baseline is
/// preserved. Pure deterministic fn of `(seed, constants, snapshot_ticks)` (NF-1).
///
/// Snapshot ticks beyond where the run aborts (a kernel `StepError`) carry the run's LAST classified
/// outcome (the aborted verdict), so the returned vector always has one snapshot per requested tick, in
/// the requested order.
#[must_use]
pub fn outcome_trajectory(
    seed: u64,
    constants: &ConstantsTable,
    snapshot_ticks: &[u64],
) -> Vec<OutcomeSnapshot> {
    let mut constants = *constants;
    constants.n_cells_default = census_constants::CENSUS_GRID_CELLS;
    let header = Header::new(seed, constants, PLANET_RADIUS);
    let max_tick = snapshot_ticks.iter().copied().max().unwrap_or(0);

    let mut last_outcome = OutcomeClass::Dead;

    // A registration bug cannot trip this fixed 1..=12 set; a failure is still a VALUE (NF-7) — every
    // requested snapshot carries the genesis-Dead verdict (no transition committed).
    let Ok(engines) = full_p3_set() else {
        return snapshot_ticks
            .iter()
            .map(|&at_tick| OutcomeSnapshot {
                at_tick,
                outcome: OutcomeClass::Dead,
            })
            .collect();
    };

    let mut world = WorldState::from_header(&header);
    let mut epoch = EpochClass::SterileQuiescent;
    let grid = Grid::new(header.grid.n_cells as usize, header.grid.planet_radius);

    // Record snapshots keyed by committed-transition count, then re-emit in the requested order.
    let mut by_tick: std::collections::BTreeMap<u64, OutcomeClass> =
        std::collections::BTreeMap::new();
    // Carry the DISCRETE render fingerprint so this sampling matches the production sparse cadence
    // (which now includes within-epoch render-significant keyframes — cli/src/run.rs).
    let mut prev_render_digest = RenderState::from_committed(&world).render_digest();

    for macro_tick in 0..max_tick {
        let next_epoch = classify(&world, epoch, &constants);
        let schedule = plan_step(&world, next_epoch, &constants);
        let run = RunCtx::from_header(&header, macro_tick);
        let Ok((next_world, _events)) = step_with_grid(&world, &schedule, &engines, run, &grid)
        else {
            break; // a kernel abort: remaining snapshots take the last classified outcome (below).
        };
        // Update the running verdict at EXACTLY the production sparse-keyframe cadence (the same
        // predicate + committed `(prev_epoch, next_epoch, macro_tick)` the emitter uses), so the
        // sampled outcome equals the production telling's verdict by construction (MAJOR-1 / NF-4).
        let prev_committed_epoch: CommittedEpochClass = epoch.into();
        let committed_epoch: CommittedEpochClass = next_epoch.into();
        let next_render = RenderState::from_committed(&next_world);
        let next_render_digest = next_render.render_digest();
        let render_significant = next_render_digest != prev_render_digest;
        prev_render_digest = next_render_digest;
        if ages_record::keyframe_due(
            prev_committed_epoch,
            committed_epoch,
            macro_tick,
            render_significant,
        ) {
            let keyframe = Keyframe {
                macro_tick,
                epoch: committed_epoch,
                render_state: next_render,
            };
            last_outcome = classify_keyframe(
                &keyframe,
                constants.census.freezing_mean,
                constants.census.boiling_mean,
            );
        }
        let committed_ticks = macro_tick + 1;
        if snapshot_ticks.contains(&committed_ticks) {
            by_tick.insert(committed_ticks, last_outcome);
        }
        world = next_world;
        epoch = next_epoch;
    }

    // Emit one snapshot per requested tick, in the requested order; an unreached tick (run aborted, or
    // tick 0) carries the last classified outcome.
    snapshot_ticks
        .iter()
        .map(|&at_tick| OutcomeSnapshot {
            at_tick,
            outcome: by_tick.get(&at_tick).copied().unwrap_or(last_outcome),
        })
        .collect()
}

/// A long-horizon physics report (CONT-PHYSICS): does a run driven FAR past the production
/// `CENSUS_STEPS` stay a LIVING HISTORY — sensible, conserving, evolving — rather than panicking or
/// freezing into a static attractor?
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LongRunReport {
    /// The macro-tick at which the run aborted (a kernel `StepError`), if any. `None` ⇒ the full
    /// horizon committed cleanly — i.e. NF-7 totality AND NF-2 conservation held at EVERY tick (the
    /// per-step conservation check returns `Err` on any residual, so a clean long run proves both).
    pub aborted_at: Option<u64>,
    /// Committed transitions actually driven (== the requested horizon on a clean run).
    pub committed_ticks: u64,
    /// Mean per-cell insolation at the EARLY probe tick (the young-star brightness).
    pub mean_insolation_early: f64,
    /// Mean per-cell insolation at the LATE probe tick (the aged-star brightness). Main-sequence
    /// brightening ⇒ this EXCEEDS the early value: the world warms over deep time (a living history).
    pub mean_insolation_late: f64,
    /// Mean per-cell stellar XUV at the early probe tick.
    pub mean_xuv_early: f64,
    /// Mean per-cell stellar XUV at the late probe tick (XUV DECAYS with age ⇒ below the early value).
    pub mean_xuv_late: f64,
    /// The number of DISTINCT committed epoch classes the run visited over the horizon (epoch turnover —
    /// a living history passes through several epochs, not one frozen class).
    pub distinct_epochs: usize,
}

/// Drive ONE seed FAR past the production `CENSUS_STEPS` and report whether the long-run physics stays
/// sensible (CONT-PHYSICS). `cells` sets the grid (the long-run properties — totality, conservation, the
/// stellar secular trends, epoch turnover, determinism — hold at ANY cell count, so a SMALL grid keeps
/// the deep-time horizon cheap); `early_tick` / `late_tick` are the committed-transition counts at which
/// the stellar fields are probed (a tick near genesis and one deep in the horizon). Uses the SAME
/// production header/genesis/step path as [`run_one_with_constants`]; a kernel abort stops the drive and
/// is reported as `aborted_at` (NF-7 — a value, never a panic). Pure deterministic fn (NF-1).
///
/// The horizon is `late_tick` (the drive stops once the late probe is taken — no need to run further).
#[must_use]
pub fn long_run_report(
    seed: u64,
    constants: &ConstantsTable,
    cells: u32,
    early_tick: u64,
    late_tick: u64,
) -> LongRunReport {
    let mut constants = *constants;
    constants.n_cells_default = cells;
    let header = Header::new(seed, constants, PLANET_RADIUS);

    let mean = |v: &[f64]| -> f64 {
        if v.is_empty() {
            0.0
        } else {
            // Cell counts are tiny (≤ a few thousand) ⇒ the usize→f64 cast is exact.
            #[allow(clippy::cast_precision_loss)]
            let denom = v.len() as f64;
            v.iter().sum::<f64>() / denom
        }
    };

    let mut report = LongRunReport {
        aborted_at: None,
        committed_ticks: 0,
        mean_insolation_early: 0.0,
        mean_insolation_late: 0.0,
        mean_xuv_early: 0.0,
        mean_xuv_late: 0.0,
        distinct_epochs: 0,
    };

    let Ok(engines) = full_p3_set() else {
        report.aborted_at = Some(0);
        return report;
    };

    let mut world = WorldState::from_header(&header);
    let mut epoch = EpochClass::SterileQuiescent;
    let grid = Grid::new(header.grid.n_cells as usize, header.grid.planet_radius);
    // `CommittedEpochClass` is not `Ord`/`Hash`; track distinct classes in a small Vec via `PartialEq`
    // (the epoch alphabet is tiny, so linear containment is fine).
    let mut epochs_seen: Vec<CommittedEpochClass> = Vec::new();
    let note_epoch = |seen: &mut Vec<CommittedEpochClass>, e: CommittedEpochClass| {
        if !seen.contains(&e) {
            seen.push(e);
        }
    };
    note_epoch(&mut epochs_seen, epoch.into());

    for macro_tick in 0..late_tick {
        let next_epoch = classify(&world, epoch, &constants);
        let schedule = plan_step(&world, next_epoch, &constants);
        let run = RunCtx::from_header(&header, macro_tick);
        let Ok((next_world, _events)) = step_with_grid(&world, &schedule, &engines, run, &grid)
        else {
            report.aborted_at = Some(macro_tick);
            break;
        };
        let committed_ticks = macro_tick + 1;
        report.committed_ticks = committed_ticks;
        note_epoch(&mut epochs_seen, next_epoch.into());
        if committed_ticks == early_tick {
            report.mean_insolation_early = mean(&next_world.insolation);
            report.mean_xuv_early = mean(&next_world.spectrum_xuv);
        }
        if committed_ticks == late_tick {
            report.mean_insolation_late = mean(&next_world.insolation);
            report.mean_xuv_late = mean(&next_world.spectrum_xuv);
        }
        world = next_world;
        epoch = next_epoch;
    }

    report.distinct_epochs = epochs_seen.len();
    report
}

/// Per-run civ-FLOURISH detail (M75-RECALIBRATE deliverable demo): the peak civ activity a run
/// reaches over its trajectory, used to demonstrate that a RARE emerged civ now PERSISTS + builds
/// tools at the graduated default. NOT a census-band axis — a diagnostic projection for the probe.
#[derive(Debug, Clone, Copy, Default)]
pub struct CivFlourishDetail {
    /// The peak committed `n_civ` the run ever reaches (max over the trajectory).
    pub n_civ: u32,
    /// The peak per-civ `tool_count` any civ realizes over the trajectory (> 0 ⇒ flourished into tech).
    pub max_tool_count: u32,
    /// The peak confirmed-knowledge-node count any `(cell, civ)` arena reaches over the trajectory.
    pub max_confirmed: u32,
    /// The number of committed transitions with `n_civ > 0` — the civ-bearing span (a proxy for civ
    /// lifespan; a flourishing civ persists for many ticks rather than a 2-3 tick flicker).
    pub max_lifespan: u64,
}

/// Drive ONE seed through the production census chain and project the peak civ-flourish metrics
/// (M75-RECALIBRATE deliverable demo). Pure deterministic function of `(seed, constants)`; reuses the
/// SAME production header/genesis/step path as [`run_one_with_constants`] (no separate trajectory).
#[must_use]
pub fn civ_flourish_detail(seed: u64, constants: &ConstantsTable) -> CivFlourishDetail {
    let mut constants = *constants;
    constants.n_cells_default = census_constants::CENSUS_GRID_CELLS;
    let header = Header::new(seed, constants, PLANET_RADIUS);

    let mut detail = CivFlourishDetail::default();
    let Ok(engines) = full_p3_set() else {
        return detail;
    };
    let mut world = WorldState::from_header(&header);
    let mut epoch = EpochClass::SterileQuiescent;
    let grid = Grid::new(header.grid.n_cells as usize, header.grid.planet_radius);

    for macro_tick in 0..census_constants::CENSUS_STEPS {
        let next_epoch = classify(&world, epoch, &constants);
        let schedule = plan_step(&world, next_epoch, &constants);
        let run = RunCtx::from_header(&header, macro_tick);
        match step_with_grid(&world, &schedule, &engines, run, &grid) {
            Ok((next_world, _events)) => {
                let render = RenderState::from_committed(&next_world);
                let n_civ = render.global.n_civ;
                detail.n_civ = detail.n_civ.max(n_civ);
                if n_civ > 0 {
                    detail.max_lifespan += 1;
                }
                for civ in &render.civs {
                    detail.max_tool_count = detail.max_tool_count.max(civ.tool_count);
                }
                for k in &render.knowledge {
                    detail.max_confirmed = detail.max_confirmed.max(k.confirmed);
                }
                world = next_world;
                epoch = next_epoch;
            }
            Err(_step_error) => break,
        }
    }
    detail
}

/// M76-CIV-GUARANTEE tuning detail (ORCHESTRATOR PROBE — not a census axis). Walks one seed through
/// the production chain and reports the data needed to tune `genesis_resource_charge`: the peak
/// `tool_count` (AC-CIV-03 "develops"), the classified sparse-keyframe end-outcome (AC-CIV-01/02
/// habitable + life), whether any committed transition carried life, and a trace of the
/// `CARBON_ARM_BIOMASS` reservoir (genesis / min / max / value at first civ emergence) — the arm the
/// Technology resource gate reads (`res >= tech_resource_floor`). Pure deterministic fn of
/// `(seed, constants)`.
#[derive(Debug, Clone, Copy)]
pub struct CivTuningDetail {
    pub n_civ: u32,
    pub max_tool_count: u32,
    pub max_confirmed: u32,
    pub civ_bearing_ticks: u64,
    /// Did any committed transition carry a microbial-or-higher biosphere (AC-CIV-02 life onset)?
    pub life_onset: bool,
    /// The classified end-outcome over the run's SPARSE keyframe stream (the production verdict).
    pub end_outcome: OutcomeClass,
    pub biomass_genesis: f64,
    pub biomass_min: f64,
    pub biomass_max: f64,
    /// Biomass at the first committed transition where `n_civ > 0` (the develop window opens here).
    pub biomass_at_first_civ: f64,
    /// The UNION (over every civ × every committed transition) of realized capability bits — the
    /// total tech-tree FOOTPRINT a seed ever discovers (the `count_ones` is the "bunch of tools"
    /// metric, distinct from the peak per-civ `tool_count`). Basis is 64, so one `u64` word.
    pub cap_union: u64,
    /// The deepest longest-`DependsOn` chain any knowledge arena reaches at the END state (D-118 depth
    /// diagnostic): ≥ 2 means depth-2 knowledge genuinely CONFIRMS (the chain forms) even if it does not
    /// realize a capability bit — disambiguates "depth-2 never confirms" from "confirms but doesn't realize".
    pub end_max_graph_depth: u32,
    /// The FIRST committed tick at which any arena's max graph depth reaches ≥ 2 (D-119 band-2
    /// realization diagnostic — depth-2 knowledge EXISTS from here on). `None` = never.
    pub first_tick_gdepth2: Option<u64>,
    /// The LAST committed tick at which the biomass arm cleared the civ_rich `tech_resource_floor`
    /// (0.05) — the realization gate's resource leg passes only up to here. Together with
    /// `first_tick_gdepth2`, proves/refutes the "depth-2 confirms LATE, after the resource drained"
    /// hypothesis: NO overlap (first_gdepth2 > last_above_floor) ⇒ band-2 can never realize.
    pub last_tick_biomass_above_floor: Option<u64>,
}

/// See [`CivTuningDetail`]. Mirrors the [`civ_flourish_detail`] trajectory walk + the
/// [`run_one_with_constants`] sparse-keyframe classification, adding the biomass-arm trace + the D-118/
/// D-119 depth/resource-timing diagnostics (a diagnostic probe walk — length is from the extra metrics).
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn civ_tuning_detail(seed: u64, constants: &ConstantsTable) -> CivTuningDetail {
    let mut constants = *constants;
    constants.n_cells_default = census_constants::CENSUS_GRID_CELLS;
    let header = Header::new(seed, constants, PLANET_RADIUS);

    let mut detail = CivTuningDetail {
        n_civ: 0,
        max_tool_count: 0,
        max_confirmed: 0,
        civ_bearing_ticks: 0,
        life_onset: false,
        end_outcome: OutcomeClass::Dead,
        biomass_genesis: 0.0,
        biomass_min: f64::INFINITY,
        biomass_max: 0.0,
        biomass_at_first_civ: 0.0,
        cap_union: 0,
        end_max_graph_depth: 0,
        first_tick_gdepth2: None,
        last_tick_biomass_above_floor: None,
    };
    let Ok(engines) = full_p3_set() else {
        detail.biomass_min = 0.0;
        return detail;
    };
    let mut world = WorldState::from_header(&header);
    detail.biomass_genesis = world.carbon_arms()[CARBON_ARM_BIOMASS].value();
    let mut epoch = EpochClass::SterileQuiescent;
    let grid = Grid::new(header.grid.n_cells as usize, header.grid.planet_radius);
    let mut seen_first_civ = false;
    // Carry the DISCRETE render fingerprint so this probe samples the production sparse cadence
    // (now including within-epoch render-significant keyframes — cli/src/run.rs).
    let mut prev_render_digest = RenderState::from_committed(&world).render_digest();

    // D-121 QUICK-VERIFY: `AGES_STEP_CAP` caps the trajectory length for DEV ITERATION only — a ~40-tick
    // run confirms band-2 UNLOCK (depth-2 confirms ~tick 23) in ~1/5 the time. Default = the full
    // `CENSUS_STEPS` (192). DIAGNOSTIC-ONLY: this is `civ_tuning_detail` (the probe path) — the standing
    // census/acceptance tests use `run_one_with_constants` / `run_corpus_with_constants` which are NOT
    // capped (they need the full end-state). A capped run under-reports the final `union`/end-outcome, so
    // use it ONLY to check "does band-2 unlock?", never as the acceptance verdict.
    let steps = std::env::var("AGES_STEP_CAP")
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
        .filter(|&n| n >= 1)
        .unwrap_or(census_constants::CENSUS_STEPS);
    for macro_tick in 0..steps {
        let next_epoch = classify(&world, epoch, &constants);
        let schedule = plan_step(&world, next_epoch, &constants);
        let run = RunCtx::from_header(&header, macro_tick);
        match step_with_grid(&world, &schedule, &engines, run, &grid) {
            Ok((next_world, _events)) => {
                let biomass = next_world.carbon_arms()[CARBON_ARM_BIOMASS].value();
                detail.biomass_min = detail.biomass_min.min(biomass);
                detail.biomass_max = detail.biomass_max.max(biomass);
                // D-119 band-2 realization diagnostic: the resource leg of the realization gate passes
                // while `biomass >= tech_resource_floor`; record the LAST tick it does.
                if biomass >= constants.emergence.tech_resource_floor {
                    detail.last_tick_biomass_above_floor = Some(macro_tick);
                }
                // ... and the FIRST tick depth-2 knowledge EXISTS (one O(nodes+edges) pass per arena per
                // tick — affordable for the diagnostic probe; skipped once found).
                if detail.first_tick_gdepth2.is_none() {
                    let cap = constants.caps.graph_depth_cap;
                    let deep = next_world
                        .knowledge
                        .iter()
                        .any(|a| ages_science::graph::max_graph_depth(a, cap) >= 2);
                    if deep {
                        detail.first_tick_gdepth2 = Some(macro_tick);
                    }
                }

                let render = RenderState::from_committed(&next_world);
                let n_civ = render.global.n_civ;
                detail.n_civ = detail.n_civ.max(n_civ);
                if n_civ > 0 {
                    detail.civ_bearing_ticks += 1;
                    if !seen_first_civ {
                        seen_first_civ = true;
                        detail.biomass_at_first_civ = biomass;
                    }
                }
                for civ in &render.civs {
                    detail.max_tool_count = detail.max_tool_count.max(civ.tool_count);
                    if let Some(&w) = civ.capability.first() {
                        detail.cap_union |= w;
                    }
                }
                for k in &render.knowledge {
                    detail.max_confirmed = detail.max_confirmed.max(k.confirmed);
                }

                let prev_committed_epoch: CommittedEpochClass = epoch.into();
                let committed_epoch: CommittedEpochClass = next_epoch.into();
                if committed_epoch_has_life(committed_epoch) {
                    detail.life_onset = true;
                }
                let next_render_digest = render.render_digest();
                let render_significant = next_render_digest != prev_render_digest;
                prev_render_digest = next_render_digest;
                if ages_record::keyframe_due(
                    prev_committed_epoch,
                    committed_epoch,
                    macro_tick,
                    render_significant,
                ) {
                    let keyframe = Keyframe {
                        macro_tick,
                        epoch: committed_epoch,
                        render_state: render.clone(),
                    };
                    detail.end_outcome = classify_keyframe(
                        &keyframe,
                        constants.census.freezing_mean,
                        constants.census.boiling_mean,
                    );
                }

                world = next_world;
                epoch = next_epoch;
            }
            Err(step_error) => {
                if std::env::var("AGES_STEP_DEBUG").is_ok() {
                    eprintln!("STEPDBG abort at macro_tick={macro_tick}: {step_error:?}");
                }
                break;
            }
        }
    }
    if !detail.biomass_min.is_finite() {
        detail.biomass_min = 0.0;
    }
    // D-118 depth diagnostic: the deepest DependsOn chain any END-state arena holds (one O(nodes+edges)
    // pass per arena; end-state only — per-step would be too costly). ≥ 2 ⇒ depth-2 knowledge confirms.
    let depth_cap = constants.caps.graph_depth_cap;
    for arena in &world.knowledge {
        let d = ages_science::graph::max_graph_depth(arena, depth_cap);
        detail.end_max_graph_depth = detail.end_max_graph_depth.max(d);
    }
    detail
}

/// The fixed planet radius the seed expands into the header — the production value (cli/src/run.rs
/// `PLANET_RADIUS`, Earth radius in metres). Mirrored locally (NOT imported from `ages-cli`) so the
/// census is a leaf of the engine chain, not the CLI.
const PLANET_RADIUS: f64 = 6.371e6;

/// OR the committed render's per-civ realized-capability bitsets into the run's union accumulator (the
/// road footprint — F-M5W3: the UNION over the trajectory is the road's capability set).
fn union_capability(
    acc: &mut [u64; ages_world::TECH_CAPABILITY_BASIS.div_ceil(64)],
    render: &RenderState,
) {
    for civ in &render.civs {
        for (w, &word) in acc.iter_mut().zip(civ.capability.iter()) {
            *w |= word;
        }
    }
}

/// The per-transition census-gate CONDITIONS — `(gate, holds)` for every gate at this committed
/// transition. Reads the committed `WorldState` (the parity enums `mind_type` / `metabolic_tempo` /
/// `tectonic_mode` / `climate_mode`) + the production render projection (intelligence / capability).
/// In canonical [`CensusGate::ALL`] order; the caller folds first-crossings.
fn gate_conditions(
    world: &WorldState,
    render: &RenderState,
    committed_epoch: CommittedEpochClass,
    freezing_mean: f64,
    boiling_mean: f64,
) -> [(CensusGate, bool); CensusGate::COUNT] {
    [
        (
            CensusGate::LifeOnset,
            committed_epoch_has_life(committed_epoch),
        ),
        (CensusGate::Intelligence, has_intelligence(render)),
        // MAJOR-2 (D-070 thermal-extreme fidelity): the named Runaway/Snowball extremes are defined
        // on the committed `RenderState.map.surface_temp` CELL-MEAN aggregate vs the thermal
        // thresholds (classifier `thermal_extreme` / `surface_temp_mean` vs `boiling_mean` /
        // `freezing_mean`), NOT on the discrete `climate_mode` enum. Binding to `climate_mode` made
        // the census's named-extreme gate axis disagree with the production D-070 thermal class (a
        // different reduction). Both now route through the SHARED `ages_classifier::thermal_extreme`
        // verdict over the SAME committed aggregate the classifier reads — so the census gate and the
        // classifier's Boiled/Frozen class agree BY CONSTRUCTION (one source of truth).
        //
        // D-083 Fix B / L104: the two edges are the LIVE `census.freezing_mean`/`boiling_mean`
        // `ConstantsTable` fields threaded from `run_one_with_constants` — the SAME two values the
        // run's `classify_keyframe` outcome reads. So the Runaway/Snowball rarity gates and the
        // classifier's Frozen/Boiled class are VALUE-tunable TOGETHER off one table source and can
        // never disagree (the shared-verdict invariant, asserted in
        // `thermal_gates_agree_with_classifier_thermal_verdict`).
        (
            CensusGate::Runaway,
            thermal_extreme(&render.map.surface_temp, freezing_mean, boiling_mean)
                == Some(ThermalExtreme::Runaway),
        ),
        (
            CensusGate::Snowball,
            thermal_extreme(&render.map.surface_temp, freezing_mean, boiling_mean)
                == Some(ThermalExtreme::Snowball),
        ),
        (
            CensusGate::TectonicMobile,
            world.tectonic_mode == TectonicMode::Mobile,
        ),
        (
            CensusGate::TectonicStagnant,
            world.tectonic_mode == TectonicMode::Stagnant,
        ),
        (
            CensusGate::TectonicEpisodic,
            world.tectonic_mode == TectonicMode::Episodic,
        ),
        // Mind gates read "this cognition realized on ANY committed cell" (presence). The metabolic gates
        // below switched to the DOMINANT tempo to give `metabolic_fast` un-Earth-like-side straddle mass,
        // but the MIND gates must stay PRESENCE-based: the M7E ladder-integration proofs depend on it —
        // `MindDiffuse` is the rare, purely-emergence rung whose count is the lever-non-inertness signal
        // (zeroing `mind_rate_diffuse` must collapse the diffuse PRESENCE to 0; a dominance read is inert
        // because a sterile/lever-off world can still have a diffuse plurality among its few mind cells).
        // The mind gates are common (minds robustly emerge) but NOT straddling, so AC-P5-04(a) excludes
        // them (see `STRADDLE_GATES`), the same as the all-or-nothing tectonic baselines.
        (
            CensusGate::MindSolitary,
            any_mind(world, MindType::Solitary),
        ),
        (CensusGate::MindHive, any_mind(world, MindType::Hive)),
        (CensusGate::MindDiffuse, any_mind(world, MindType::Diffuse)),
        // Metabolic gates read the world's DOMINANT (representative) tempo, NOT "this tempo present on
        // ANY cell ever". A born-warm world has a few fast cells almost immediately, so "any-fast-ever"
        // crossed for nearly every world (the AC-P5-04 straddle had no un-Earth-like-side mass for
        // `metabolic_fast`). The dominant tempo is the world's metabolic CHARACTER — a frozen / tide-locked
        // world is dominantly slow even if one substellar cell is briefly fast — so the gates partition
        // worlds by their sustained metabolism and each carries mass on both sides.
        (
            CensusGate::MetabolicSlow,
            dominant_tempo(world) == Some(MetabolicTempo::Slow),
        ),
        (
            CensusGate::MetabolicModerate,
            dominant_tempo(world) == Some(MetabolicTempo::Moderate),
        ),
        (
            CensusGate::MetabolicFast,
            dominant_tempo(world) == Some(MetabolicTempo::Fast),
        ),
        (
            CensusGate::FoundationCapability,
            render.civs.iter().any(|c| c.tool_count > 0),
        ),
    ]
}

/// Whether a committed epoch class carries a committed life signal (mirrors the classifier's life
/// axis — biospheric / civilizational ⇒ life; sterile / pure-catastrophe ⇒ no committed life).
/// Exhaustive over the five [`CommittedEpochClass`] variants (a future variant is a compile error
/// here — no silent default).
#[must_use]
fn committed_epoch_has_life(epoch: CommittedEpochClass) -> bool {
    match epoch {
        CommittedEpochClass::BiosphericQuiescent
        | CommittedEpochClass::BiosphericActive
        | CommittedEpochClass::Civilizational => true,
        CommittedEpochClass::SterileQuiescent | CommittedEpochClass::CatastropheActive => false,
    }
}

/// Whether the committed render carries an INTELLIGENCE signal (D-070 item 1) — `n_civ > 0` AND some
/// committed civ holds at least one realized capability (tool_count > 0) OR a confirmed-knowledge
/// node. Mirrors the classifier's `has_intelligence_signal` over the SAME committed render values
/// (the census reads the render directly since it holds it).
#[must_use]
fn has_intelligence(render: &RenderState) -> bool {
    if render.global.n_civ == 0 {
        return false;
    }
    let capable = render.civs.iter().any(|c| c.tool_count > 0);
    let knowledge = render.knowledge.iter().any(|k| k.confirmed > 0);
    capable || knowledge
}

/// Whether ANY committed cell realized mind type `m` (presence — reads the `WorldState`-only per-cell
/// `mind_type` SoA directly). PRESENCE, not dominance: the M7E ladder-integration lever proofs key on
/// the diffuse-PRESENCE count (a sterile / lever-off world has NO diffuse cell ⇒ count 0), which a
/// dominance read cannot express (a diffuse plurality among few mind cells survives the lever-off case).
#[must_use]
fn any_mind(world: &WorldState, m: MindType) -> bool {
    world.mind_type.contains(&m)
}

/// The world's DOMINANT (most common) committed metabolic tempo among cells that HAVE one (ignoring
/// `None` — no organism), or `None` if no cell carries a tempo. The world's metabolic CHARACTER: it
/// reflects the sustained climate (a temperate world is dominantly Fast, a frozen / tide-locked world
/// dominantly Slow) rather than the presence of a single outlier cell. Deterministic tie-break: the
/// COOLER tempo wins (Slow > Moderate > Fast) so a marginal world reads as the less-extreme character.
#[must_use]
fn dominant_tempo(world: &WorldState) -> Option<MetabolicTempo> {
    let mut slow = 0usize;
    let mut moderate = 0usize;
    let mut fast = 0usize;
    for t in &world.metabolic_tempo {
        match t {
            MetabolicTempo::Slow => slow += 1,
            MetabolicTempo::Moderate => moderate += 1,
            MetabolicTempo::Fast => fast += 1,
            MetabolicTempo::None => {}
        }
    }
    let max = slow.max(moderate).max(fast);
    if max == 0 {
        return None;
    }
    // Cooler-wins tie-break (Slow first, then Moderate, then Fast).
    if slow == max {
        Some(MetabolicTempo::Slow)
    } else if moderate == max {
        Some(MetabolicTempo::Moderate)
    } else {
        Some(MetabolicTempo::Fast)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Driving the SAME seed twice yields a value-identical run (NF-1). Checks every field of the
    /// per-run record (outcome, gates, alive-time, capability union).
    #[test]
    fn run_one_is_deterministic() {
        let seed = census_constants::nth_seed(3);
        let a = run_one(seed);
        let b = run_one(seed);
        assert_eq!(a.outcome, b.outcome);
        assert_eq!(a.run_outcome, b.run_outcome);
        assert_eq!(a.gate_first_crossed, b.gate_first_crossed);
        assert_eq!(a.alive_ticks, b.alive_ticks);
        assert_eq!(a.committed_ticks, b.committed_ticks);
        assert_eq!(a.capability_union, b.capability_union);
    }

    /// Roadmap #9: the mid-run life foreclosure is CORRECTNESS-PRESERVING — it must never change a
    /// classified outcome (or the intelligence-gate crossing), only stop early once life is provably
    /// impossible forever (the whole committed Population reservoir is drained to ~0). This corpus parity
    /// check IS the soundness guarantee; it also reports the trigger rate + tick savings so the
    /// optimization stays honest (an inert foreclosure is sound but saves nothing).
    #[test]
    #[allow(clippy::cast_precision_loss)]
    fn foreclosure_preserves_outcome() {
        let constants = ConstantsTable::provisional();
        let n = 24u32; // a corpus slice big enough to include lifeless + life-bearing worlds
        let mut foreclosed = 0u32;
        let (mut ticks_full, mut ticks_fore) = (0u64, 0u64);
        for i in 0..n {
            let seed = census_constants::nth_seed(i);
            let full = run_one_with_constants(seed, &constants);
            let fore = run_one_with_foreclosure(seed, &constants);
            assert_eq!(
                full.outcome, fore.outcome,
                "seed {seed}: foreclosure changed the classified outcome"
            );
            assert_eq!(
                full.crossed(CensusGate::Intelligence),
                fore.crossed(CensusGate::Intelligence),
                "seed {seed}: foreclosure changed the intelligence-gate crossing"
            );
            if fore.committed_ticks < full.committed_ticks {
                foreclosed += 1;
            }
            ticks_full += full.committed_ticks;
            ticks_fore += fore.committed_ticks;
        }
        eprintln!(
            "#9 foreclosure over {n} seeds: {foreclosed} foreclosed early; committed ticks {ticks_fore}/{ticks_full} ({:.0}% of full)",
            100.0 * ticks_fore as f64 / ticks_full.max(1) as f64
        );
    }

    /// A finished run committed exactly `CENSUS_STEPS` transitions; alive-time never exceeds them.
    #[test]
    fn finished_run_committed_full_budget() {
        let run = run_one(census_constants::nth_seed(1));
        if run.run_outcome == RunOutcome::Finished {
            assert_eq!(run.committed_ticks, census_constants::CENSUS_STEPS);
        }
        assert!(run.alive_ticks <= run.committed_ticks);
    }

    /// The LifeOnset gate-crossing tick + alive-time are consistent: if the world was ever alive, it
    /// has a LifeOnset crossing tick, and the alive-time is positive (the T5 reconciliation precondition).
    #[test]
    fn life_onset_consistent_with_alive_time() {
        for i in 0..3u32 {
            let run = run_one(census_constants::nth_seed(i));
            if run.alive_ticks > 0 {
                assert!(
                    run.first_crossed(CensusGate::LifeOnset).is_some(),
                    "alive ticks but no LifeOnset crossing (seed idx {i})"
                );
            } else {
                assert!(
                    run.first_crossed(CensusGate::LifeOnset).is_none(),
                    "no alive ticks but a LifeOnset crossing (seed idx {i})"
                );
            }
        }
    }

    /// Gate index/id mapping is a stable bijection over the closed list.
    #[test]
    fn gate_index_is_stable_bijection() {
        for (i, gate) in CensusGate::ALL.into_iter().enumerate() {
            assert_eq!(gate.index(), i, "gate {} index", gate.id());
        }
        // Ids are distinct.
        let mut ids: Vec<&str> = CensusGate::ALL.iter().map(|g| g.id()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), CensusGate::COUNT, "gate ids are distinct");
    }

    /// The capability popcount equals the union's bit count (accessor sanity).
    #[test]
    fn capability_popcount_matches_union() {
        let run = run_one(census_constants::nth_seed(5));
        let expected: u32 = run.capability_union.iter().map(|w| w.count_ones()).sum();
        assert_eq!(run.capability_popcount(), expected);
    }

    // ---- MAJOR-1: the census samples EXACTLY the production sparse cadence -------------------

    use ages_world::Event;

    /// Re-drive ONE seed through the SAME production chain as [`run_one`] and collect the SPARSE
    /// keyframe `Event` stream the production emitter would emit — keyframes ONLY at `keyframe_due`
    /// (the SAME predicate + the SAME committed `(prev, next, macro_tick)` arguments the emitter and
    /// the census loop use). This is the production telling's input: `classify_record` over THIS
    /// stream is what `ages run` records. Test-only oracle (the census itself does not retain events).
    fn sparse_keyframe_stream(seed: u64) -> Vec<Event> {
        let mut constants = ConstantsTable::provisional();
        constants.n_cells_default = census_constants::CENSUS_GRID_CELLS;
        let header = Header::new(seed, constants, PLANET_RADIUS);
        let Ok(engines) = full_p3_set() else {
            // The fixed 1..=12 engine set always registers; a failure is still a value (no panic).
            return Vec::new();
        };
        let mut world = WorldState::from_header(&header);
        let mut epoch = EpochClass::SterileQuiescent;
        let grid = Grid::new(header.grid.n_cells as usize, header.grid.planet_radius);

        let mut events: Vec<Event> = Vec::new();
        let mut prev_render_digest = RenderState::from_committed(&world).render_digest();
        for macro_tick in 0..census_constants::CENSUS_STEPS {
            let next_epoch = classify(&world, epoch, &constants);
            let schedule = plan_step(&world, next_epoch, &constants);
            let run = RunCtx::from_header(&header, macro_tick);
            let Ok((next_world, _events)) = step_with_grid(&world, &schedule, &engines, run, &grid)
            else {
                break;
            };
            let prev_committed_epoch: CommittedEpochClass = epoch.into();
            let committed_epoch: CommittedEpochClass = next_epoch.into();
            let next_render = RenderState::from_committed(&next_world);
            let next_render_digest = next_render.render_digest();
            let render_significant = next_render_digest != prev_render_digest;
            prev_render_digest = next_render_digest;
            if ages_record::keyframe_due(
                prev_committed_epoch,
                committed_epoch,
                macro_tick,
                render_significant,
            ) {
                events.push(Event::Keyframe(Keyframe {
                    macro_tick,
                    epoch: committed_epoch,
                    render_state: next_render,
                }));
            }
            world = next_world;
            epoch = next_epoch;
        }
        events
    }

    /// PIN: the census `outcome` EQUALS the production telling (`classify_record`) over the run's
    /// SPARSE keyframe stream — for several seeds. This is the MAJOR-1 fidelity contract: the census
    /// grades EXACTLY the sparse record `ages run` would record, not every committed transition.
    #[test]
    fn census_outcome_equals_classify_record_over_sparse_keyframes() {
        for i in 0..4u32 {
            let seed = census_constants::nth_seed(i);
            let run = run_one(seed);
            let sparse = sparse_keyframe_stream(seed);
            // The census ran at `ConstantsTable::provisional()`, whose `census.freezing_mean`/
            // `boiling_mean` are the canonical 0.6/2.2; the production telling reads the SAME table
            // edges (D-083 Fix B / L104) ⇒ the verdicts agree off one source.
            let table = ConstantsTable::provisional();
            assert_eq!(
                run.outcome,
                ages_classifier::classify_record(
                    &sparse,
                    table.census.freezing_mean,
                    table.census.boiling_mean,
                ),
                "census outcome must equal classify_record over the sparse keyframes (seed idx {i})"
            );
        }
    }

    /// The census's classified outcome is the LAST SPARSE keyframe's class — i.e. it would FAIL under
    /// the old every-tick behavior whenever the tick-(N-1) transition is NOT a keyframe and its class
    /// differs from the last sparse keyframe's. We assert the cadence gating DIRECTLY (the robust
    /// witness that does not depend on a divergence being reachable at the provisional rates): the
    /// final committed macro-tick is NOT a keyframe on a quiescent tail, so the every-tick verdict
    /// would read that non-keyframe tick — whereas the census (and `classify_record`) read the last
    /// DUE keyframe. We prove the two sampling points differ in tick, which is exactly what MAJOR-1
    /// fixes.
    #[test]
    fn census_samples_last_sparse_keyframe_not_final_tick() {
        let final_tick = census_constants::CENSUS_STEPS - 1;
        // Find a seed with a QUIESCENT TAIL — one whose last DUE keyframe precedes the final tick, so
        // the sparse and every-tick sampling points are DISTINCT (the precondition the MAJOR-1 fix
        // relies on). A specific seed is no longer guaranteed to have this gap: within-epoch
        // render-significant keyframes (the panels-vs-chronicle fix) can put a keyframe at the final
        // tick when a civ is still active there. A sterile / render-quiescent world has no such tail
        // activity, so its last keyframe is a periodic anchor (<= 128) — scan for the first such seed.
        let last_kf_tick_of = |seed: u64| -> Option<u64> {
            let mut last: Option<u64> = None;
            for e in &sparse_keyframe_stream(seed) {
                if let Event::Keyframe(kf) = e {
                    last = Some(last.map_or(kf.macro_tick, |t: u64| t.max(kf.macro_tick)));
                }
            }
            last
        };
        let (seed, last_kf_tick) = (0..16u32)
            .map(census_constants::nth_seed)
            .find_map(|seed| match last_kf_tick_of(seed) {
                Some(t) if t < final_tick => Some((seed, t)),
                _ => None,
            })
            .expect("some census seed has a quiescent tail (last keyframe before the final tick)");
        // On such a tail the last DUE keyframe is a periodic/epoch anchor strictly before tick 191,
        // NOT the final tick. The old every-tick census classified tick 191; the fixed census
        // classifies the last sparse keyframe — the two sampling points are distinct.
        assert!(
            last_kf_tick < final_tick,
            "last sparse keyframe tick {last_kf_tick} must precede the final tick {final_tick} \
             (else there is no sparse/every-tick distinction to test)"
        );
        // And the census outcome agrees with the sparse telling, not a hypothetical final-tick read.
        let sparse = sparse_keyframe_stream(seed);
        let run = run_one(seed);
        let table = ConstantsTable::provisional();
        assert_eq!(
            run.outcome,
            ages_classifier::classify_record(
                &sparse,
                table.census.freezing_mean,
                table.census.boiling_mean,
            )
        );
    }

    // ---- MAJOR-2: the Runaway/Snowball gates bind to the D-070 thermal aggregate ------------

    /// The census's thermal gate axis agrees with the classifier's thermal verdict BY CONSTRUCTION:
    /// for any committed surface-temperature aggregate the census's Runaway/Snowball gate predicate
    /// is EXACTLY `thermal_extreme(..) == Some(Runaway/Snowball)` — the SAME shared rule the classifier
    /// routes its Boiled/Frozen class through. We exercise tipped + temperate + degenerate aggregates
    /// and confirm the gate condition and the classifier verdict never disagree.
    #[test]
    fn thermal_gates_agree_with_classifier_thermal_verdict() {
        // D-083 Fix B / L104: BOTH the census gate predicate and the classifier thermal class read
        // the SAME two `census.freezing_mean`/`boiling_mean` `ConstantsTable` edges (here the
        // provisional 0.6/2.2) — so they agree BY CONSTRUCTION. We grade the boundary corpus at the
        // TABLE edges AND at PERTURBED edges (proving the agreement holds under tuning, not just at
        // the canonical pair — the previously-DEAD fields are now live on both sides at once).
        let table = ConstantsTable::provisional();
        let frz = table.census.freezing_mean;
        let boil = table.census.boiling_mean;
        let aggregates: Vec<Vec<f64>> = vec![
            vec![boil + 0.3, boil + 0.5],   // runaway
            vec![boil],                     // runaway boundary
            vec![frz - 0.3],                // snowball
            vec![frz],                      // snowball boundary
            vec![f64::midpoint(frz, boil)], // temperate
            vec![],                         // empty ⇒ no extreme
            vec![f64::INFINITY, 0.0],       // non-finite ⇒ no extreme
        ];
        // (edges, label) pairs: the live table edges, then a perturbation that narrows the band so a
        // formerly-temperate aggregate tips — agreement must hold for whatever edges are threaded.
        for (efrz, eboil) in [(frz, boil), (1.0_f64, 1.6_f64)] {
            for temps in &aggregates {
                // Plant the aggregate on a lifeless committed render and grade it BOTH ways.
                let mut rs = RenderState::default();
                rs.map.surface_temp = temps.clone();
                // The census gate predicates, verbatim from `gate_conditions` — threaded with the SAME
                // edges the classifier keyframe class below reads.
                let census_runaway = thermal_extreme(&rs.map.surface_temp, efrz, eboil)
                    == Some(ThermalExtreme::Runaway);
                let census_snowball = thermal_extreme(&rs.map.surface_temp, efrz, eboil)
                    == Some(ThermalExtreme::Snowball);
                // The PRODUCTION classifier's named thermal class over the SAME committed aggregate (a
                // lifeless keyframe ⇒ the lifeless thermal split: Boiled⇔Runaway, Frozen⇔Snowball).
                let kf = Keyframe {
                    macro_tick: 0,
                    epoch: CommittedEpochClass::SterileQuiescent,
                    render_state: rs,
                };
                let class = classify_keyframe(&kf, efrz, eboil);
                // The census Runaway gate fires IFF the classifier grades Boiled; Snowball IFF Frozen.
                assert_eq!(
                    census_runaway,
                    class == OutcomeClass::Boiled,
                    "Runaway gate must equal the classifier's Boiled class for {temps:?}"
                );
                assert_eq!(
                    census_snowball,
                    class == OutcomeClass::Frozen,
                    "Snowball gate must equal the classifier's Frozen class for {temps:?}"
                );
                // A tipped aggregate is gated by EXACTLY one extreme; a temperate/degenerate one by none.
                assert!(
                    !(census_runaway && census_snowball),
                    "the two thermal gates are mutually exclusive for {temps:?}"
                );
            }
        }
    }
}
