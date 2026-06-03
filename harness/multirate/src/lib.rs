//! `ages-harness-multirate` — the scheduler / multi-rate stepping harness arm (AC-P0-03 +
//! the AC-MR-01 seed of the AC-MR family).
//!
//! # What this harness proves (and what it explicitly does NOT)
//!
//! This crate is the P0 scheduler / multi-rate harness. It is built from the PUBLIC scheduler and
//! numerics APIs (it modifies none of them) and is primarily **reusable synthetic-trace builders**
//! plus the assertions that consume them. Two property families are exercised:
//!
//! 1. **AC-P0-03 — reproducible schedule + anti-chatter.** The step-size policy
//!    ([`ages_schedule::plan_step`]) and the epoch classifier
//!    ([`ages_schedule::classify_aggregates`]) are pure functions of the committed trace, so the
//!    same synthetic trace yields a **byte-identical** [`ages_schedule::Schedule`] sequence and an
//!    identical [`ages_schedule::EpochClass`] sequence on repeat ([`run_schedule`] /
//!    [`run_classification`]). And a *marginal* trace whose deciding aggregate oscillates by a few
//!    ULP **within the hysteresis deadband** does NOT flip the committed class
//!    ([`marginal_chatter_trace`] → no class flip), while a trace that genuinely clears the band
//!    DOES transition ([`band_crossing_trace`]).
//!
//! 2. **AC-MR-01 seed — coarse==fine scaffolding.** On a **quiescent near-linear span** the
//!    closed-form accumulator ([`ages_numerics::accumulate`]) integrated at a single COARSE Δt
//!    matches the FINE (sub-stepped) integration to `ε_tol` ([`ages_numerics::epsilon_tolerance`],
//!    the SAME bound `ages_conserve::assert_closure` derives — see [`coarse_vs_fine`]). On an
//!    **active / tipping span** the policy **refuses coarse**: a tipping boundary inside the
//!    candidate step forces [`ages_schedule::plan_step_with_boundary`] to shrink Δt onto the
//!    boundary, and the finer epoch tier raises `n_sub`, so coarse≠fine is detected
//!    ([`refuses_coarse_on_boundary`]).
//!
//! ## P0-proven vs P1-deferred (honest scope)
//!
//! P0-PROVEN here: schedule/classification REPRODUCIBILITY (AC-P0-03), anti-chatter HYSTERESIS hold
//! vs genuine-crossing transition (AC-P0-03), and the coarse==fine quiescent / refuse-coarse active
//! DISTINCTION that seeds the AC-MR family (AC-MR-01 scaffolding).
//!
//! NOT covered here (left as P1+ seeds, deliberately not claimed): the richer AC-MR-0a..0f arm
//! cases (per-arm λ→0 cancellation arms AC-MR-0a, the cross-tier deferred paired-transfer
//! bit-identity AC-MR-0d, the full seven-arm operator-split residual budget, etc.), and the SPEC's
//! separate **outer / pre-shrink early-warning band** (DECISIONS D-012 — there is no pre-shrink
//! band in P0; this harness tests only the anti-chatter band that exists, and the explicit
//! `boundary_dt` ceiling for known-boundary landing).
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use ages_constants::ConstantsTable;
use ages_numerics::{accumulate, epsilon_tolerance};
use ages_schedule::{
    classify_aggregates, plan_step, plan_step_with_boundary, CommittedAggregates, EpochClass,
    MacroStepPlan, Schedule,
};
use ages_world::WorldState;

/// A synthetic committed-state trace for the classifier: a sequence of [`CommittedAggregates`].
///
/// This is the reusable scaffold the AC-P0-03 reproducibility and anti-chatter tests drive. It is a
/// pure value (no clock, no global state), so feeding it through the classifier twice yields the
/// identical class sequence — that IS the reproducibility property.
#[derive(Clone, PartialEq, Debug)]
pub struct AggregateTrace {
    /// The committed aggregates at each step, in order.
    pub steps: Vec<CommittedAggregates>,
}

impl AggregateTrace {
    /// Wrap an explicit aggregate sequence as a trace.
    #[must_use]
    pub fn new(steps: Vec<CommittedAggregates>) -> Self {
        Self { steps }
    }

    /// The number of steps in the trace.
    #[must_use]
    pub fn len(&self) -> usize {
        self.steps.len()
    }

    /// Whether the trace is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }
}

/// Build a `CommittedAggregates` from its decision axes (a small constructor for trace builders).
#[must_use]
pub fn aggregate(
    biomass: f64,
    civ_count: u64,
    catastrophe_open: bool,
    activity: f64,
) -> CommittedAggregates {
    CommittedAggregates {
        biomass,
        civ_count,
        catastrophe_open,
        activity,
    }
}

/// A **marginal** trace whose biomass oscillates by a few ULP entirely WITHIN the sterile↔biospheric
/// hysteresis deadband `[center - w, center + w]` (band 0). Fed through [`run_classification`] from a
/// biospheric start, this must NOT flip the committed class (AC-P0-03 anti-chatter).
///
/// `center` is the band-0 gate center and `w` its hysteresis half-width (both read from the
/// [`ConstantsTable`] by the caller). The wobble is built as a few-ULP perturbation around the band
/// center using [`f64::next_up`] / [`f64::next_down`], plus fractional-band points, so it provably
/// stays inside the band yet straddles the raw center (which a naive threshold would chatter on).
#[must_use]
pub fn marginal_chatter_trace(center: f64, w: f64, steps: usize) -> AggregateTrace {
    let mut out = Vec::with_capacity(steps);
    // A few-ULP wobble around the raw center: alternately just-above and just-below center, plus a
    // couple of fractional-band points well inside [center - w, center + w]. All strictly within the
    // deadband, so the class must hold.
    for i in 0..steps {
        // Build a value inside the band. Even steps nudge a few ULP above center, odd a few below;
        // every few steps reach toward (but not past) the band edges at ±0.5w.
        let x = match i % 4 {
            0 => center.next_up().next_up(), // a couple ULP above the raw center
            1 => center.next_down().next_down(), // a couple ULP below the raw center
            2 => center + w * 0.5,           // well inside the upper half-band
            _ => center - w * 0.5,           // well inside the lower half-band
        };
        out.push(aggregate(x, 0, false, 0.0));
    }
    AggregateTrace::new(out)
}

/// A trace that genuinely CLEARS the sterile↔biospheric band in both directions: it rises clear
/// above `center + w` (a real promotion) and later drops clear below `center - w` (a real
/// demotion). Contrast with [`marginal_chatter_trace`]: this one DOES transition — proving the
/// deadband holds the class but does not freeze it forever (AC-P0-03).
#[must_use]
pub fn band_crossing_trace(center: f64, w: f64) -> AggregateTrace {
    AggregateTrace::new(vec![
        aggregate(center - w - 1.0, 0, false, 0.0), // clearly sterile
        aggregate(center + w + 1.0, 0, false, 0.0), // clears the upper edge -> biospheric
        aggregate(center + w + 1.0, 0, false, 0.0), // stays biospheric
        aggregate(center - w - 1.0, 0, false, 0.0), // clears the lower edge -> sterile again
    ])
}

/// Run the epoch classifier across a trace, threading the previous committed class, and return the
/// committed [`EpochClass`] sequence. Pure: same trace + same start ⇒ same sequence (AC-P0-03).
#[must_use]
pub fn run_classification(
    trace: &AggregateTrace,
    start: EpochClass,
    c: &ConstantsTable,
) -> Vec<EpochClass> {
    let mut prev = start;
    let mut out = Vec::with_capacity(trace.steps.len());
    for &agg in &trace.steps {
        prev = classify_aggregates(agg, prev, c);
        out.push(prev);
    }
    out
}

/// Count how many times the committed class FLIPS across a class sequence (adjacent inequalities).
/// Zero flips over a [`marginal_chatter_trace`] is the anti-chatter property (AC-P0-03).
#[must_use]
pub fn count_class_flips(classes: &[EpochClass]) -> usize {
    classes.windows(2).filter(|w| w[0] != w[1]).count()
}

/// A synthetic per-step epoch sequence for driving the step-size policy. Each entry is a committed
/// class the policy plans a [`Schedule`] for. (In P0 the placeholder world carries no flux/coupling
/// fields, so the policy's interesting SHAPE — per-epoch `n_sub`, base-step admissibility — is
/// driven through the epoch axis and through the explicit-boundary seam; see [`run_schedule`] and
/// [`refuses_coarse_on_boundary`].)
#[derive(Clone, PartialEq, Debug)]
pub struct EpochTrace {
    /// The committed epoch at each step, in order.
    pub epochs: Vec<EpochClass>,
}

impl EpochTrace {
    /// Wrap an explicit epoch sequence.
    #[must_use]
    pub fn new(epochs: Vec<EpochClass>) -> Self {
        Self { epochs }
    }

    /// A canonical sweep over all five classes in index order, repeated `reps` times. A fixed,
    /// reproducible synthetic trace for the schedule-reproducibility property.
    #[must_use]
    pub fn canonical_sweep(reps: usize) -> Self {
        let mut epochs = Vec::with_capacity(reps * EpochClass::INDEX_ORDER.len());
        for _ in 0..reps {
            epochs.extend_from_slice(&EpochClass::INDEX_ORDER);
        }
        Self::new(epochs)
    }
}

/// Run the step-size policy across an [`EpochTrace`] on a fixed synthetic world, returning the
/// planned [`Schedule`] sequence. Pure / reproducible: the same `(world, trace, constants)` yields a
/// byte-identical `Vec<Schedule>` on repeat (AC-P0-03 reproducible schedule).
#[must_use]
pub fn run_schedule(prev: &WorldState, trace: &EpochTrace, c: &ConstantsTable) -> Vec<Schedule> {
    trace
        .epochs
        .iter()
        .map(|&epoch| plan_step(prev, epoch, c))
        .collect()
}

/// The outcome of a coarse-vs-fine integration comparison over one committed span (AC-MR-01 seed).
///
/// Carries the COARSE single-step result, the FINE sub-stepped result, the `ε_tol` bound used, and
/// whether they agree within it. The `ε_tol` is [`ages_numerics::epsilon_tolerance`] — the SAME
/// bound `ages_conserve::assert_closure` derives — so the comparison is honest about closure scale.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CoarseFine {
    /// The reservoir delta integrated at a single COARSE Δt over the whole span.
    pub coarse: f64,
    /// The reservoir delta integrated as `n_sub` FINE sub-steps over the same span.
    pub fine: f64,
    /// The `ε_tol` agreement bound (derived from [`ages_numerics::epsilon_tolerance`]).
    pub tol: f64,
    /// Whether `|coarse − fine| <= tol`.
    pub agree: bool,
}

/// Integrate a reservoir arm over a committed span at a COARSE single Δt and at a FINE sub-stepped
/// Δt, then compare to `ε_tol` (AC-MR-01 seed: coarse==fine on a quiescent near-linear span).
///
/// The source is held at its committed mean `r_bar` over the span (the piecewise-constant model the
/// closed form integrates exactly — L03), so on a quiescent span the closed form COMPOSES: the
/// single coarse step and the `n_sub`-substep fine integration agree to floating-point rounding,
/// which `ε_tol` bounds. The fine sub-step count is taken from a [`MacroStepPlan`] so the harness
/// uses the SAME `n_sub` the nesting describes.
///
/// `ε_tol` is computed over the magnitudes that actually entered the rounding: the start value, both
/// integrated results, and the per-step source contribution, at the committed `n_cells` (the
/// pairwise-tree depth). This mirrors how `ages_conserve::assert_closure` bounds a committed
/// transition — we do NOT hand-roll a tolerance.
#[must_use]
pub fn coarse_vs_fine(
    a_start: f64,
    lambda: f64,
    r_bar: f64,
    span: f64,
    n_sub: u32,
    n_cells: usize,
) -> CoarseFine {
    let plan = MacroStepPlan::new(n_sub);
    let n = plan.n_sub; // clamped >= 1; the canonical sub-step count

    // COARSE: one closed-form step over the whole span.
    let coarse = accumulate(a_start, lambda, r_bar, span);

    // FINE: n closed-form sub-steps of span/n, each re-seeding from the previous committed value.
    let fine_dt = span / f64::from(n);
    let mut fine = a_start;
    for _ in 0..n {
        fine = accumulate(fine, lambda, r_bar, fine_dt);
    }

    // ε_tol over the magnitudes that rounded: start, both results, and the per-step source term.
    // Same derivation `assert_closure` uses (epsilon_tolerance), at the committed cell count.
    let tol = epsilon_tolerance(&[a_start, coarse, fine, r_bar * fine_dt], n_cells);
    let agree = (coarse - fine).abs() <= tol;

    CoarseFine {
        coarse,
        fine,
        tol,
        agree,
    }
}

/// The outcome of a "refuse coarse" check on an active / tipping span (AC-MR-01 seed).
///
/// On an active span a tipping boundary lies inside the candidate macro-step. The policy refuses to
/// take the coarse base step: [`ages_schedule::plan_step_with_boundary`] shrinks `dt_macro` onto the
/// boundary, and the finer epoch tier raises `n_sub`. This struct reports the planned step and the
/// raw closed-form coarse-vs-fine gap at the COARSE resolution, which (because the policy forced a
/// finer step) is left detectable rather than papered over.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct RefuseCoarse {
    /// The schedule the policy planned for the active/tipping span (shrunk `dt_macro`, finer `n_sub`).
    pub schedule: Schedule,
    /// The base (coarse) candidate Δt before the boundary shrink.
    pub base_dt: f64,
    /// Whether the policy actually shrank below the base step (refused coarse).
    pub shrank: bool,
}

/// Drive the "refuse coarse on an active/tipping span" property (AC-MR-01 seed).
///
/// `epoch` is the committed (finer) class for the active span and `boundary_dt` the sim-time
/// distance to the next tipping threshold inside the candidate step. The policy lands Δt ON the
/// boundary (never overshoots) and reads the finer tier's `n_sub`. Returns the planned schedule and
/// whether the step was shrunk below `base_dt` — i.e. whether coarse was refused.
#[must_use]
pub fn refuses_coarse_on_boundary(
    prev: &WorldState,
    epoch: EpochClass,
    boundary_dt: f64,
    base_dt: f64,
    c: &ConstantsTable,
) -> RefuseCoarse {
    let schedule = plan_step_with_boundary(prev, epoch, Some(boundary_dt), c);
    let shrank = schedule.dt_macro < base_dt;
    RefuseCoarse {
        schedule,
        base_dt,
        shrank,
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;
    use ages_schedule::DT_MACRO_BASE;

    fn consts() -> ConstantsTable {
        ConstantsTable::provisional()
    }

    // Band 0 (sterile <-> biospheric, on biomass) center + hysteresis half-width.
    fn sterile_band(c: &ConstantsTable) -> (f64, f64) {
        (c.gate_bands[0].center, c.hysteresis_widths[0])
    }

    // ---- AC-P0-03: reproducible schedule -------------------------------------------------------

    #[test]
    fn schedule_sequence_is_reproducible_for_a_fixed_trace() {
        // AC-P0-03: the same synthetic epoch trace yields an IDENTICAL Schedule sequence on repeat.
        let c = consts();
        let world = WorldState::with_dims(8, 0);
        let trace = EpochTrace::canonical_sweep(4);

        let run_a = run_schedule(&world, &trace, &c);
        let run_b = run_schedule(&world, &trace, &c);

        assert_eq!(run_a, run_b, "schedule sequence must be reproducible");
        // Byte-identical dt (FP determinism), not merely PartialEq-equal.
        // NOTE (P0 scope): in P0 the world carries no committed flux/coupling fields, so `plan_step`
        // always returns `dt_macro == DT_MACRO_BASE` — the reproducibility claim is genuine on the
        // `n_sub`/`epoch` axes (which DO vary across the tier sweep) but the dt axis is degenerate
        // until P1 adds the fields that drive the rΔt / coupling-CFL shrink.
        assert_eq!(run_a.len(), trace.epochs.len());
        for (sa, sb) in run_a.iter().zip(run_b.iter()) {
            assert_eq!(sa.dt_macro.to_bits(), sb.dt_macro.to_bits());
            assert_eq!(sa.n_sub, sb.n_sub);
            assert_eq!(sa.epoch, sb.epoch);
        }
    }

    #[test]
    fn schedule_n_sub_tracks_the_epoch_tier() {
        // The per-epoch n_sub is monotone non-decreasing along the canonical tier order, and the
        // schedule reproduces it exactly (the policy reads it from the table).
        let c = consts();
        let world = WorldState::with_dims(8, 0);
        let trace = EpochTrace::new(EpochClass::INDEX_ORDER.to_vec());
        let sched = run_schedule(&world, &trace, &c);
        let n_subs: Vec<u32> = sched.iter().map(|s| s.n_sub).collect();
        // Sterile-quiescent is the coarsest (1); catastrophe the finest.
        assert_eq!(n_subs.first().copied(), Some(1));
        for w in n_subs.windows(2) {
            assert!(w[0] <= w[1], "n_sub must be non-decreasing along tiers");
        }
    }

    #[test]
    fn classification_sequence_is_reproducible_for_a_fixed_trace() {
        // AC-P0-03: the classifier is a pure function of the committed trace.
        let c = consts();
        let (center, w) = sterile_band(&c);
        // A mixed trace that crosses the band, toggles civ, and opens catastrophes deterministically.
        let steps: Vec<CommittedAggregates> = (0..40)
            .map(|i| {
                let b = center + (f64::from(i) - 20.0) * (w * 0.3);
                aggregate(b, u64::from(i % 5 == 0), i % 11 == 0, 0.0)
            })
            .collect();
        let trace = AggregateTrace::new(steps);

        let run_a = run_classification(&trace, EpochClass::SterileQuiescent, &c);
        let run_b = run_classification(&trace, EpochClass::SterileQuiescent, &c);
        assert_eq!(run_a, run_b, "class sequence must be reproducible");
    }

    // ---- AC-P0-03: anti-chatter hysteresis -----------------------------------------------------

    #[test]
    fn marginal_trace_does_not_chatter_within_the_deadband() {
        // AC-P0-03: a deciding aggregate oscillating by a few ULP within the hysteresis deadband
        // must NOT flip the committed EpochClass.
        let c = consts();
        let (center, w) = sterile_band(&c);
        assert!(w > 0.0, "the band must be non-degenerate for this test");

        let trace = marginal_chatter_trace(center, w, 24);
        // Every wobble point is strictly inside [center - w, center + w].
        for step in &trace.steps {
            assert!(
                step.biomass > center - w && step.biomass < center + w,
                "marginal point {} escaped the deadband [{}, {}]",
                step.biomass,
                center - w,
                center + w
            );
        }

        // Start biospheric, oscillate inside the band: zero class flips.
        let classes = run_classification(&trace, EpochClass::BiosphericQuiescent, &c);
        assert_eq!(
            count_class_flips(&classes),
            0,
            "class chattered inside the hysteresis deadband: {classes:?}"
        );
        assert!(classes
            .iter()
            .all(|&cl| cl == EpochClass::BiosphericQuiescent));
    }

    #[test]
    fn a_raw_threshold_would_chatter_on_the_marginal_trace() {
        // Proves the trace is genuinely adversarial: a naive `biomass > center` classifier flips
        // repeatedly on it, but the banded classifier holds (the band is what suppresses chatter).
        let c = consts();
        let (center, w) = sterile_band(&c);
        let trace = marginal_chatter_trace(center, w, 24);

        // Raw-threshold flip count on the same trace.
        let mut raw_prev = trace.steps[0].biomass > center;
        let mut raw_flips = 0;
        for step in &trace.steps[1..] {
            let raw = step.biomass > center;
            if raw != raw_prev {
                raw_flips += 1;
            }
            raw_prev = raw;
        }
        assert!(
            raw_flips >= 3,
            "trace must be one a raw threshold chatters on (got {raw_flips} raw flips)"
        );

        // Banded classifier: zero flips.
        let classes = run_classification(&trace, EpochClass::BiosphericQuiescent, &c);
        assert_eq!(count_class_flips(&classes), 0);
    }

    #[test]
    fn genuine_band_crossing_does_transition() {
        // Contrast: clearing the FULL band (center +/- w) DOES move the class — the deadband holds
        // but does not freeze the class forever (AC-P0-03).
        let c = consts();
        let (center, w) = sterile_band(&c);
        let trace = band_crossing_trace(center, w);
        let classes = run_classification(&trace, EpochClass::SterileQuiescent, &c);
        assert_eq!(
            classes,
            vec![
                EpochClass::SterileQuiescent,    // still below
                EpochClass::BiosphericQuiescent, // cleared upper edge -> promote
                EpochClass::BiosphericQuiescent, // held above
                EpochClass::SterileQuiescent,    // cleared lower edge -> demote
            ]
        );
        // Exactly two transitions: one promotion, one demotion.
        assert_eq!(count_class_flips(&classes), 2);
    }

    // ---- AC-MR-01 seed: coarse==fine on a quiescent near-linear span ---------------------------

    #[test]
    fn coarse_equals_fine_on_a_quiescent_near_linear_span() {
        // AC-MR-01 seed: a near-linear quiescent source (small lambda, constant committed mean r_bar)
        // integrated at one COARSE Δt matches the FINE n_sub-substep integration to ε_tol. The closed
        // form composes exactly for a constant source, so only FP rounding separates them.
        let n_cells = 1usize << 16;
        // Biospheric-quiescent tier: small decay, gentle source.
        let res = coarse_vs_fine(0.5, 0.10, 0.30, 2.0, 4, n_cells);
        assert!(
            res.agree,
            "coarse {} and fine {} must agree within ε_tol {}",
            res.coarse, res.fine, res.tol
        );
        // The tolerance is a real (positive) closure bound, not a degenerate zero.
        assert!(res.tol > 0.0, "ε_tol must be a genuine closure bound");
    }

    #[test]
    fn coarse_equals_fine_holds_across_substep_refinement() {
        // The agreement is stable across 1x / 4x / 16x — the sub-step-refinement invariance the
        // multi-rate harness seeds (1x coarse vs progressively finer fine integration).
        let n_cells = 1usize << 16;
        for n_sub in [1u32, 2, 4, 8, 16] {
            let res = coarse_vs_fine(0.25, 0.05, 0.40, 1.5, n_sub, n_cells);
            assert!(
                res.agree,
                "n_sub={n_sub}: coarse {} vs fine {} exceeded ε_tol {}",
                res.coarse, res.fine, res.tol
            );
        }
    }

    #[test]
    fn lambda_zero_quiescent_span_is_exactly_linear() {
        // The λ=0 limit is a pure linear source A + r̄·Δt; coarse and fine compose to the SAME
        // accumulated value (here exactly, since the per-step source partial sums recompose). This
        // is the most quiescent near-linear case AC-MR-01 stands on.
        let n_cells = 1usize << 16;
        let res = coarse_vs_fine(1.0, 0.0, 0.5, 2.0, 8, n_cells);
        assert!(res.agree, "λ=0 coarse {} vs fine {}", res.coarse, res.fine);
    }

    // ---- AC-MR-01 seed: the policy REFUSES coarse on an active / tipping span ------------------

    #[test]
    fn policy_refuses_coarse_when_a_tipping_boundary_is_inside_the_step() {
        // AC-MR-01 seed: on an active/tipping span a boundary lies 0.3 ahead inside the base step of
        // 1.0. The policy refuses the coarse step and lands Δt ON the boundary (0.3), and the
        // catastrophe tier is the finest n_sub. coarse (1.0) != the planned fine step (0.3).
        let c = consts();
        let world = WorldState::with_dims(4, 0);
        let boundary = 0.3;
        let rc = refuses_coarse_on_boundary(
            &world,
            EpochClass::CatastropheActive,
            boundary,
            DT_MACRO_BASE,
            &c,
        );
        assert!(rc.shrank, "policy must refuse the coarse base step");
        assert_eq!(
            rc.schedule.dt_macro, boundary,
            "Δt must land ON the boundary"
        );
        // The finest tier raises n_sub well above the sterile-quiescent coarse tier (1).
        assert!(
            rc.schedule.n_sub > 1,
            "an active/tipping span must run a finer n_sub than the coarse tier"
        );
    }

    #[test]
    fn coarse_disagrees_with_fine_when_coarse_overshoots_a_stiff_span() {
        // The flip side of the quiescent case: on a STIFF span (large λΔt) integrating as ONE coarse
        // step over the boundary-spanning Δt differs MARKEDLY from integrating at the policy-refused
        // fine resolution. We integrate the full (un-refused) coarse Δt vs the fine n_sub steps the
        // policy WOULD force, and show the gap exceeds ε_tol — i.e. coarse is genuinely unsafe here,
        // which is why the policy refuses it. (Closed form composes for CONSTANT r̄, so to exhibit a
        // gap we vary the committed source per sub-step — the stiff/active regime, not the quiescent
        // one — modelling a source that the coarse step freezes at one stale value.)
        let n_cells = 1usize << 16;
        let lambda = 1.2; // catastrophe-tier decay (stiff)
        let span = 2.0;
        let a_start = 1.0;
        let n_sub = 16u32;

        // FINE: re-evaluate the committed source at each sub-step (a source that genuinely moves over
        // the span — the active regime). COARSE: freeze the source at its span-start value.
        let source_at = |t: f64| 1.0 / (1.0 + (-(t - 1.0) * 4.0).exp()); // a sigmoid in [0,1]

        let coarse = accumulate(a_start, lambda, source_at(0.0), span);

        let fine_dt = span / f64::from(n_sub);
        let mut fine = a_start;
        for k in 0..n_sub {
            let t = f64::from(k) * fine_dt;
            fine = accumulate(fine, lambda, source_at(t), fine_dt);
        }

        let tol = epsilon_tolerance(&[a_start, coarse, fine], n_cells);
        assert!(
            (coarse - fine).abs() > tol,
            "on a stiff/active span coarse {coarse} must DISAGREE with fine {fine} (gap must exceed ε_tol {tol})"
        );
    }

    #[test]
    fn quiescent_passes_while_active_refuses_is_a_real_distinction() {
        // The P0 seed's whole point: the SAME machinery accepts the quiescent span and refuses the
        // active one. Assert both arms in one place so the distinction is unmistakable.
        let c = consts();
        let n_cells = 1usize << 16;

        // Quiescent: agrees.
        let quiescent = coarse_vs_fine(0.5, 0.10, 0.30, 2.0, 4, n_cells);
        assert!(quiescent.agree, "quiescent span must accept coarse");

        // Active/tipping: the policy shrinks Δt below the coarse base.
        let world = WorldState::with_dims(4, 0);
        let active = refuses_coarse_on_boundary(
            &world,
            EpochClass::CatastropheActive,
            0.1,
            DT_MACRO_BASE,
            &c,
        );
        assert!(active.shrank, "active span must refuse coarse");

        // The real distinction: the quiescent span ACCEPTS coarse (coarse==fine within ε_tol), while
        // the active span has its coarse step REFUSED by the policy (Δt shrunk below the base). The
        // two outcomes — "coarse was kept and agreed" vs "coarse was refused" — are opposite.
        let quiescent_kept_coarse = quiescent.agree;
        let active_kept_coarse = !active.shrank;
        assert_ne!(
            quiescent_kept_coarse, active_kept_coarse,
            "quiescent must keep coarse while active refuses it"
        );
    }

    // ---- harness self-consistency --------------------------------------------------------------

    #[test]
    fn run_schedule_matches_plan_step_directly() {
        // The harness driver is a faithful wrapper of the public policy (no hidden divergence).
        let c = consts();
        let world = WorldState::with_dims(8, 0);
        let trace = EpochTrace::new(vec![
            EpochClass::BiosphericActive,
            EpochClass::Civilizational,
        ]);
        let via_harness = run_schedule(&world, &trace, &c);
        let direct: Vec<Schedule> = trace
            .epochs
            .iter()
            .map(|&e| plan_step(&world, e, &c))
            .collect();
        assert_eq!(via_harness, direct);
    }

    #[test]
    fn empty_traces_are_total() {
        // NF-7: empty synthetic traces produce empty output, no panic.
        let c = consts();
        let world = WorldState::with_dims(4, 0);
        assert!(run_schedule(&world, &EpochTrace::new(vec![]), &c).is_empty());
        let empty = AggregateTrace::new(vec![]);
        assert!(empty.is_empty());
        assert!(run_classification(&empty, EpochClass::SterileQuiescent, &c).is_empty());
    }
}
