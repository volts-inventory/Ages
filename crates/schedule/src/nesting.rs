//! The exact intra-macro-step nesting (ARCHITECTURE §3.6, build-plan §1.3) as a documented,
//! testable value.
//!
//! The scheduler does **not** execute engines — the engine-host does. The scheduler's job is to
//! describe the canonical schedule the host must drive. [`MacroStepPlan`] is that description: a
//! pure value the host consumes. It is a function only of `N_sub` (the per-epoch sub-step count),
//! so it is reproducible and FP-free.
//!
//! # The frozen nesting (ARCHITECTURE §3.6)
//!
//! 1. **Slow engines fire once at macro-step start**, in canonical order. This includes Geology's
//!    **deep-volatile sub-component**, which fires once per macro-step — *not* per fine sub-step.
//! 2. Then **`N_sub` fine sub-steps**. Each sub-step fires the **intermediate engines (Climate,
//!    Geology-surface) in canonical order, then the fast engines in canonical order**, each engine
//!    reading the **previous sub-step's committed** intermediate state (read-old / write-new
//!    recurses into the sub-steps).
//! 3. The record sees the **final sub-step as the macro-step transition**.
//! 4. On a sterile-quiescent world `N_sub == 1` (a single fine sub-step).
//!
//! Cross-tier shared reservoirs are **fine-tier owned**: the fast tier accumulates the integrated
//! amount over `N_sub`; the slow tier applies the **bit-identical** matching debit/credit at
//! macro-commit (the deferred paired transfer, AC-MR-0d). The plan flags the final sub-step
//! ([`SubStepPlan::is_macro_commit`]) so the host knows where to apply that deferred transfer.

/// The rate tier of an engine — the canonical phase ordering within the macro-step (ARCHITECTURE
/// §3.6 / §3.7 `RateClass`). Ordered as it fires: slow once at the top, then per sub-step the
/// intermediate phase, then the fast phase.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RateTier {
    /// Slow engines: fire ONCE at macro-step start (incl. Geology's deep-volatile sub-component).
    Slow,
    /// Intermediate engines (Climate, Geology-surface): fire each fine sub-step, before the fast
    /// engines, in canonical order.
    Intermediate,
    /// Fast engines: fire each fine sub-step, after the intermediate engines, in canonical order.
    Fast,
}

/// One ordered phase within a single fine sub-step: which tier fires at this point.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TierPhase {
    /// The tier firing in this phase.
    pub tier: RateTier,
}

/// One fine sub-step's plan: its ordinal, its sim-time fraction coordinate, the ordered tier phases
/// it fires, and whether it is the macro-commit (final) sub-step.
#[derive(Clone, PartialEq, Debug)]
pub struct SubStepPlan {
    /// Zero-based ordinal of this sub-step within the macro-step (`0..n_sub`).
    pub index: u32,
    /// The sim-time fraction at the START of this sub-step, as `floor(index / n_sub * 2^32)` — the
    /// SAME encoding the coordinate RNG uses for `DrawAddr::sub_step_coord` (LEARNINGS L10), so
    /// refining `N_sub` does not re-index draws (1/4 == 2/8 yields the same coordinate).
    pub sub_step_coord: u32,
    /// The ordered tier phases this sub-step fires: intermediate engines, then fast engines.
    pub phases: [TierPhase; 2],
    /// True iff this is the FINAL sub-step — the one the record sees as the macro-step transition,
    /// and where the slow tier applies its deferred bit-identical paired transfer (AC-MR-0d).
    pub is_macro_commit: bool,
}

/// The full canonical nesting for one macro-step (the value the engine-host consumes).
#[derive(Clone, PartialEq, Debug)]
pub struct MacroStepPlan {
    /// The number of fine sub-steps (`>= 1`; `1` on a sterile-quiescent world).
    pub n_sub: u32,
    /// The slow-tier phase fired ONCE at macro-step start, before any sub-step. Carries the
    /// slow-tier sentinel coordinate ([`SLOW_TIER_COORD`]) so its draws never collide with a fine
    /// sub-step's fraction (LEARNINGS L10).
    pub slow_start: TierPhase,
    /// The slow-tier sub-step coordinate sentinel (`u32::MAX`) — distinct from every real fraction.
    pub slow_coord: u32,
    /// The `n_sub` fine sub-steps in order.
    pub sub_steps: Vec<SubStepPlan>,
}

/// The slow-tier sub-step coordinate sentinel: `u32::MAX`, reserved so the once-per-macro-step slow
/// tier's RNG draws never collide with any fine sub-step's `floor(k/N_sub * 2^32)` fraction (which
/// is always `< 2^32`). Mirrors `ages_numerics`'s `SLOW_TIER_SENTINEL` (LEARNINGS L10).
pub const SLOW_TIER_COORD: u32 = u32::MAX;

impl MacroStepPlan {
    /// Build the canonical nesting for a macro-step with `n_sub` fine sub-steps.
    ///
    /// Total / no-panic: `n_sub` is clamped up to at least `1` (a degenerate `0` would describe a
    /// macro-step that commits nothing — sterile-quiescent is the floor at `1`). The slow tier is
    /// emitted once; each sub-step carries the intermediate-then-fast phase order and its sim-time
    /// fraction coordinate. The last sub-step is flagged [`SubStepPlan::is_macro_commit`].
    #[must_use]
    pub fn new(n_sub: u32) -> Self {
        let n = n_sub.max(1);
        let mut sub_steps = Vec::with_capacity(n as usize);
        for index in 0..n {
            sub_steps.push(SubStepPlan {
                index,
                sub_step_coord: sub_step_fraction(index, n),
                phases: [
                    TierPhase {
                        tier: RateTier::Intermediate,
                    },
                    TierPhase {
                        tier: RateTier::Fast,
                    },
                ],
                is_macro_commit: index == n - 1,
            });
        }
        Self {
            n_sub: n,
            slow_start: TierPhase {
                tier: RateTier::Slow,
            },
            slow_coord: SLOW_TIER_COORD,
            sub_steps,
        }
    }

    /// The canonical flat firing order of tiers across the whole macro-step: `Slow` once, then for
    /// each sub-step `Intermediate` then `Fast`. The list the host walks top to bottom.
    #[must_use]
    pub fn firing_order(&self) -> Vec<RateTier> {
        let mut order = Vec::with_capacity(1 + 2 * self.sub_steps.len());
        order.push(self.slow_start.tier);
        for ss in &self.sub_steps {
            for phase in &ss.phases {
                order.push(phase.tier);
            }
        }
        order
    }
}

/// The sim-time fraction coordinate at the start of sub-step `index` of `n` sub-steps:
/// `floor(index / n * 2^32)`. Schedule-invariant (1/4 == 2/8 → same value), always `< 2^32` so it
/// never collides with [`SLOW_TIER_COORD`]. Pure integer arithmetic (no float, no rounding).
#[must_use]
fn sub_step_fraction(index: u32, n: u32) -> u32 {
    // index < n (caller guarantees), and n >= 1. (index * 2^32) / n fits in u64 and is < 2^32.
    let numerator = u64::from(index) << 32;
    let denom = u64::from(n.max(1));
    // numerator / denom < 2^32 because index < n, so the truncation back to u32 is lossless.
    let frac = numerator / denom;
    // frac < 2^32 by construction; the mask makes the truncation explicit and total.
    (frac & 0xFFFF_FFFF) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sterile_quiescent_is_one_sub_step() {
        let plan = MacroStepPlan::new(1);
        assert_eq!(plan.n_sub, 1);
        assert_eq!(plan.sub_steps.len(), 1);
        assert!(plan.sub_steps[0].is_macro_commit);
        assert_eq!(plan.sub_steps[0].index, 0);
        // The single sub-step starts at fraction 0.
        assert_eq!(plan.sub_steps[0].sub_step_coord, 0);
    }

    #[test]
    fn zero_sub_steps_clamps_to_one() {
        // Total/no-panic: a degenerate 0 clamps up to 1.
        let plan = MacroStepPlan::new(0);
        assert_eq!(plan.n_sub, 1);
        assert_eq!(plan.sub_steps.len(), 1);
    }

    #[test]
    fn slow_tier_fires_once_at_the_start() {
        let plan = MacroStepPlan::new(8);
        assert_eq!(plan.slow_start.tier, RateTier::Slow);
        assert_eq!(plan.slow_coord, SLOW_TIER_COORD);
        assert_eq!(plan.slow_coord, u32::MAX);
        // The slow tier appears exactly once in the whole firing order.
        let order = plan.firing_order();
        let slow_count = order.iter().filter(|t| **t == RateTier::Slow).count();
        assert_eq!(slow_count, 1);
        // ...and it is first.
        assert_eq!(order[0], RateTier::Slow);
    }

    #[test]
    fn each_sub_step_fires_intermediate_then_fast() {
        let plan = MacroStepPlan::new(4);
        assert_eq!(plan.sub_steps.len(), 4);
        for ss in &plan.sub_steps {
            assert_eq!(ss.phases[0].tier, RateTier::Intermediate);
            assert_eq!(ss.phases[1].tier, RateTier::Fast);
        }
    }

    #[test]
    fn only_the_last_sub_step_is_the_macro_commit() {
        let plan = MacroStepPlan::new(8);
        let commits: Vec<u32> = plan
            .sub_steps
            .iter()
            .filter(|s| s.is_macro_commit)
            .map(|s| s.index)
            .collect();
        assert_eq!(commits, vec![7]);
    }

    #[test]
    fn firing_order_is_slow_then_intermediate_fast_per_sub_step() {
        let plan = MacroStepPlan::new(2);
        // Slow, then (Intermediate, Fast) x2.
        assert_eq!(
            plan.firing_order(),
            vec![
                RateTier::Slow,
                RateTier::Intermediate,
                RateTier::Fast,
                RateTier::Intermediate,
                RateTier::Fast,
            ]
        );
    }

    #[test]
    fn sub_step_fraction_is_schedule_invariant() {
        // The frozen RNG property: 1/4 == 2/8, i.e. refining N_sub does not re-index a coordinate
        // that lands at the same sim-time fraction (LEARNINGS L10).
        let quarter_of_4 = MacroStepPlan::new(4).sub_steps[1].sub_step_coord;
        let two_eighths = MacroStepPlan::new(8).sub_steps[2].sub_step_coord;
        assert_eq!(quarter_of_4, two_eighths);

        // Half is the same at 2, 4, 8, 16 sub-steps.
        let half = |n: u32| MacroStepPlan::new(n).sub_steps[(n / 2) as usize].sub_step_coord;
        assert_eq!(half(2), half(4));
        assert_eq!(half(4), half(8));
        assert_eq!(half(8), half(16));
        // Half of the range is exactly 2^31.
        assert_eq!(half(2), 1u32 << 31);
    }

    #[test]
    fn fractions_are_strictly_increasing_and_below_the_sentinel() {
        for n in [1u32, 2, 4, 8, 16] {
            let plan = MacroStepPlan::new(n);
            let mut last: Option<u32> = None;
            for ss in &plan.sub_steps {
                assert!(ss.sub_step_coord < SLOW_TIER_COORD);
                if let Some(prev) = last {
                    assert!(ss.sub_step_coord > prev, "fractions must strictly increase");
                }
                last = Some(ss.sub_step_coord);
            }
        }
    }

    #[test]
    fn plan_is_reproducible() {
        // Same N_sub -> identical plan value.
        assert_eq!(MacroStepPlan::new(16), MacroStepPlan::new(16));
    }
}
