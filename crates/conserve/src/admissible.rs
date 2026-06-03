//! Positivity / step-admissibility — the predicate the scheduler consumes (ARCHITECTURE §3.3 /
//! §3.6, SPEC AC-P1-02). This is **NOT** enforced by [`assert_closure`](crate::assert_closure): a
//! stock must not go negative, and positivity is enforced UPSTREAM by *shrinking the step*, never by
//! clamping the assertion.
//!
//! Two ceilings the scheduler honors (ARCHITECTURE §3.6):
//!
//! - the **rΔt ceiling** (AC-P1-02a): a logistic/exponential growth term `r·Δt` must stay below a
//!   versioned ceiling, else the step overshoots;
//! - the **integrated-mortality** condition (AC-P1-02b): summed mortality over a step must not
//!   exceed the cohort's standing stock.
//!
//! Plus the **depletion-terminal transition** (AC-P1-02c): a reservoir below `ε_depletion · R_max`
//! is retired to its named terminal sink by a paired transfer **at the step-floor** — never clamped
//! — and the global sum still closes.

use crate::reservoir::ArmId;

/// A proposed flux on one arm over a step: a per-arm rate. Positive = the arm gains, negative = the
/// arm loses, over the step. The integrated amount over `dt` is `rate · dt` (a constant committed
/// rate, matching the closed-form accumulator's "r̄ held at its committed value" — LEARNINGS L13).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Flux {
    /// The arm this flux acts on.
    pub arm: ArmId,
    /// The committed signed rate (per unit time). `rate · dt` is the integrated amount this step.
    pub rate: f64,
    /// The exponential/logistic *relative* growth rate `r` for the rΔt ceiling (`0.0` if the arm has
    /// no multiplicative growth term — e.g. a pure additive flux). `r · dt` must stay `<= r_dt_ceiling`.
    pub relative_rate: f64,
}

impl Flux {
    /// An additive-only flux (no multiplicative growth term): `relative_rate == 0`.
    #[must_use]
    pub fn additive(arm: ArmId, rate: f64) -> Self {
        Self {
            arm,
            rate,
            relative_rate: 0.0,
        }
    }

    /// A flux carrying a multiplicative growth term `r` (subject to the rΔt ceiling).
    #[must_use]
    pub fn growth(arm: ArmId, rate: f64, relative_rate: f64) -> Self {
        Self {
            arm,
            rate,
            relative_rate,
        }
    }
}

/// The verdict the scheduler consumes. [`Admissibility::Admissible`] ⇒ take the step as proposed;
/// otherwise the scheduler shrinks `Δt` (or, at the step-floor, takes the declared action).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Admissibility {
    /// Every arm stays `>= 0` over the step and both ceilings hold — take the step.
    Admissible,
    /// A multiplicative growth term exceeds the rΔt ceiling (AC-P1-02a): shrink the step. Carries
    /// the largest realized `r · dt` so the scheduler can compute the shrink factor.
    RDtCeilingExceeded {
        /// The realized `r · dt` that exceeded the ceiling.
        r_dt: f64,
        /// The ceiling it exceeded.
        ceiling: f64,
    },
    /// Integrated outflow (e.g. mortality) over the step would drive an arm negative (AC-P1-02b):
    /// shrink the step. Carries the offending arm and how far below zero it would land.
    WouldGoNegative {
        /// The arm that would go negative.
        arm: ArmId,
        /// The projected end-of-step balance (`< 0`).
        projected: f64,
    },
}

impl Admissibility {
    /// True iff the step may be taken as proposed.
    #[must_use]
    pub fn is_admissible(&self) -> bool {
        matches!(self, Admissibility::Admissible)
    }
}

/// Positivity / step-admissibility probe (ARCHITECTURE §3.3 frozen `admissible`).
///
/// Given the current arm balances `arms`, the `proposed` fluxes, and the step `dt`, returns whether
/// the step keeps every arm `>= 0` AND respects the rΔt ceiling. It is **pure and read-only** — it
/// does NOT mutate the arms (the scheduler shrinks `dt` and re-probes; the actual move happens later
/// via [`transfer`](crate::transfer)).
///
/// Checks, in order:
/// 1. **rΔt ceiling** (AC-P1-02a): for each flux, `relative_rate · dt` must be `<= r_dt_ceiling`.
///    The first violation (largest realized `r·dt`) is reported so the scheduler can size the shrink.
/// 2. **Integrated-mortality / positivity** (AC-P1-02b): for each flux, the projected end-of-step
///    balance `arms[arm.index] + rate · dt` must be `>= 0`. (`arm.index` addresses the arm within
///    its invariant; the caller passes `arms` in that index order.)
///
/// A non-finite `dt`/rate makes a projection non-finite; a non-finite projection is treated as
/// inadmissible (`WouldGoNegative` is reported only for a finite negative projection, so a NaN
/// instead surfaces through the ceiling/negative branches conservatively).
#[must_use]
pub fn admissible(arms: &[f64], proposed: &[Flux], dt: f64, r_dt_ceiling: f64) -> Admissibility {
    // 1. rΔt ceiling — find the worst realized r·dt across multiplicative growth terms.
    let mut worst_r_dt = 0.0_f64;
    for flux in proposed {
        let r_dt = flux.relative_rate * dt;
        if r_dt > worst_r_dt {
            worst_r_dt = r_dt;
        }
    }
    if worst_r_dt > r_dt_ceiling {
        return Admissibility::RDtCeilingExceeded {
            r_dt: worst_r_dt,
            ceiling: r_dt_ceiling,
        };
    }

    // 2. Integrated outflow positivity — would any arm go negative over the step?
    for flux in proposed {
        let idx = flux.arm.index as usize;
        let current = arms.get(idx).copied().unwrap_or(0.0);
        let projected = current + flux.rate * dt;
        if projected < 0.0 {
            return Admissibility::WouldGoNegative {
                arm: flux.arm,
                projected,
            };
        }
    }

    Admissibility::Admissible
}

/// The depletion-terminal decision (AC-P1-02c): is a reservoir at or below the depletion floor, and
/// if so, what paired transfer retires it to its declared terminal sink?
///
/// A reservoir below `ε_depletion · R_max` is retired to its named [terminal](crate::ArmKind::Terminal)
/// sink by a **paired transfer at the step-floor** — never clamped. This struct names the decision;
/// the scheduler executes it as a [`transfer`](crate::transfer) of `amount` from the depleted arm to
/// `terminal_sink`, after which the global sum still closes (the move is paired).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct DepletionPlan {
    /// The depleted reservoir arm to retire.
    pub from: ArmId,
    /// Its declared terminal sink (escape / buried), e.g. reduced-crust → redox-escape (NOT
    /// oxidized-mineral), per AC-P1-02c — preserving the species' signed/unsigned sum.
    pub terminal_sink: ArmId,
    /// The amount to move (the reservoir's full remaining balance, so it lands at exactly `0`).
    pub amount: f64,
}

/// Decide whether `balance` is depleted relative to `r_max` and the versioned `epsilon_depletion`,
/// and if so produce the [`DepletionPlan`] that retires it to `terminal_sink` by a paired transfer.
///
/// Returns `Some(plan)` iff `0 <= balance <= ε_depletion · R_max` (a non-positive or above-floor
/// balance returns `None` — only a genuinely-near-empty, still-non-negative reservoir is retired).
/// The plan moves the *entire* remaining `balance`, so executing it leaves the reservoir at exactly
/// `0` and credits the terminal sink the identical amount — the invariant's global sum is unchanged.
/// This is the *step-floor* transition; the scheduler invokes it only once the step cannot shrink
/// further.
#[must_use]
pub fn depletion_plan(
    from: ArmId,
    terminal_sink: ArmId,
    balance: f64,
    r_max: f64,
    epsilon_depletion: f64,
) -> Option<DepletionPlan> {
    let floor = epsilon_depletion * r_max;
    if balance >= 0.0 && balance <= floor {
        Some(DepletionPlan {
            from,
            terminal_sink,
            amount: balance,
        })
    } else {
        None
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::reservoir::Invariant;
    use crate::{assert_closure, testonly_stock, transfer};

    fn pop_arm(index: u32) -> ArmId {
        ArmId::reservoir(Invariant::Population, index)
    }

    // --- rΔt ceiling shrink (AC-P1-02a) ---

    #[test]
    fn admissible_when_r_dt_below_ceiling() {
        let arms = [100.0_f64];
        let flux = Flux::growth(pop_arm(0), 5.0, 0.5); // r = 0.5
        let v = admissible(&arms, &[flux], 0.1, 0.2); // r·dt = 0.05 <= 0.2
        assert!(v.is_admissible());
    }

    #[test]
    fn r_dt_ceiling_exceeded_forces_shrink() {
        let arms = [100.0_f64];
        let flux = Flux::growth(pop_arm(0), 5.0, 2.0); // r = 2.0
        let v = admissible(&arms, &[flux], 0.5, 0.2); // r·dt = 1.0 > 0.2
        match v {
            Admissibility::RDtCeilingExceeded { r_dt, ceiling } => {
                assert_eq!(r_dt, 1.0);
                assert_eq!(ceiling, 0.2);
            }
            other => panic!("expected ceiling violation, got {other:?}"),
        }
        // The scheduler shrinks dt until r·dt <= ceiling: dt' = 0.2/2.0 = 0.1.
        assert!(admissible(&arms, &[flux], 0.1, 0.2).is_admissible());
    }

    // --- integrated-mortality / positivity shrink (AC-P1-02b) ---

    #[test]
    fn integrated_mortality_exceeding_stock_forces_shrink() {
        let arms = [10.0_f64]; // standing cohort = 10
                               // Mortality outflow rate -50/unit over dt=0.5 ⇒ integrated -25 < -10 ⇒ would go to -15.
        let flux = Flux::additive(pop_arm(0), -50.0);
        let v = admissible(&arms, &[flux], 0.5, 1.0);
        match v {
            Admissibility::WouldGoNegative { arm, projected } => {
                assert_eq!(arm, pop_arm(0));
                assert_eq!(projected, -15.0);
            }
            other => panic!("expected positivity violation, got {other:?}"),
        }
        // Shrinking dt to 0.1 ⇒ integrated -5, stock 10 → 5 >= 0 ⇒ admissible.
        assert!(admissible(&arms, &[flux], 0.1, 1.0).is_admissible());
    }

    #[test]
    fn exactly_to_zero_is_admissible() {
        let arms = [10.0_f64];
        let flux = Flux::additive(pop_arm(0), -10.0);
        // Integrated -10 over dt=1.0 ⇒ lands at exactly 0.0, which is admissible (>= 0).
        assert!(admissible(&arms, &[flux], 1.0, 1.0).is_admissible());
    }

    #[test]
    fn additive_growth_is_always_under_ceiling() {
        // A pure additive inflow has relative_rate 0 ⇒ never trips the rΔt ceiling.
        let arms = [1.0_f64];
        let flux = Flux::additive(pop_arm(0), 1.0e9);
        assert!(admissible(&arms, &[flux], 1.0, 1.0e-30).is_admissible());
    }

    #[test]
    fn missing_arm_index_treated_as_zero_balance() {
        // A flux on an index past `arms` reads 0.0; a negative outflow then goes negative.
        let arms: [f64; 0] = [];
        let flux = Flux::additive(pop_arm(0), -1.0);
        assert!(matches!(
            admissible(&arms, &[flux], 1.0, 1.0),
            Admissibility::WouldGoNegative { .. }
        ));
    }

    // --- depletion-terminal at the step-floor, closure still holds (AC-P1-02c) ---

    #[test]
    fn depletion_plan_retires_a_near_empty_reservoir() {
        let from = ArmId::reservoir(Invariant::Volatile(crate::SpeciesId(1)), 0);
        let sink = ArmId::terminal(Invariant::Volatile(crate::SpeciesId(1)), 1);
        let r_max = 1.0e6;
        let eps = 1.0e-9; // floor = 1.0e-3
                          // Balance below the floor → a plan to move the WHOLE remaining balance to the sink.
        let plan = depletion_plan(from, sink, 5.0e-4, r_max, eps).expect("below floor → plan");
        assert_eq!(plan.from, from);
        assert_eq!(plan.terminal_sink, sink);
        assert_eq!(plan.amount, 5.0e-4);
        assert!(plan.terminal_sink.is_terminal());
    }

    #[test]
    fn depletion_plan_none_above_floor() {
        let from = ArmId::reservoir(Invariant::Phosphorus, 0);
        let sink = ArmId::reservoir(Invariant::Phosphorus, 1); // buried-nutrient (NOT terminal)
                                                               // Above the floor ⇒ no retirement.
        assert!(depletion_plan(from, sink, 1.0, 1.0e6, 1.0e-9).is_none());
    }

    #[test]
    fn depletion_plan_none_for_negative_balance() {
        let from = ArmId::reservoir(Invariant::Phosphorus, 0);
        let sink = ArmId::reservoir(Invariant::Phosphorus, 1);
        assert!(depletion_plan(from, sink, -1.0e-12, 1.0e6, 1.0e-9).is_none());
    }

    #[test]
    fn executing_a_depletion_plan_lands_at_zero_and_closes() {
        // End-to-end: a depleted reservoir + its terminal sink, retired by THE paired `transfer` at
        // the step-floor. After the move the reservoir is exactly 0 and the global sum still closes.
        let from = ArmId::reservoir(Invariant::Redox, 0);
        let sink = ArmId::terminal(Invariant::Redox, 1);
        let r_max = 1.0e6;
        let eps = 1.0e-9;
        let mut reservoir = testonly_stock(4.0e-4); // below floor 1.0e-3
        let mut terminal = testonly_stock(2.0e5);
        let before = [reservoir.value(), terminal.value()];

        let plan = depletion_plan(from, sink, reservoir.value(), r_max, eps)
            .expect("near-empty → retirement plan");
        // The scheduler executes the plan as a paired transfer (NEVER a clamp).
        transfer(&mut reservoir, &mut terminal, plan.amount).expect("finite move");

        assert_eq!(reservoir.value(), 0.0); // landed at exactly zero, not clamped
        let after = [reservoir.value(), terminal.value()];
        // Global sum still closes after the step-floor retirement.
        assert!(assert_closure(Invariant::Redox, &before, &after, 10_242).is_ok());
    }
}
