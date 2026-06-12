//! The [`Stock`] conserved-quantity newtype and its exact-integer sibling [`StockInt`].
//!
//! # Encapsulation discipline (AC-P0-06 — uncompilable-if-violated)
//!
//! `Stock` wraps a **private** `f64`. There is:
//!
//! - **no `pub` field** (the inner `f64` is private to this module),
//! - **no `pub` setter**,
//! - **no `DerefMut`**,
//! - **no `AddAssign` / `+=`**, no `SubAssign`, no arithmetic-assign of any kind.
//!
//! The ONLY read path is [`Stock::value`]. The ONLY write path is the crate-private
//! [`Stock::debit`] / [`Stock::credit`] pair, which is reachable *only* through the single public
//! [`crate::transfer`] primitive (the debit/credit functions are `pub(crate)`, never `pub`).
//!
//! # AC-P0-06 proof, part 1: EXTERNAL CONSTRUCTION is impossible (these doctests)
//!
//! From a downstream crate building `ages-conserve` with **default features**, there is no public
//! way to construct a [`Stock`] *at all* — and that impossibility IS the externally-observable form
//! of AC-P0-06 ("`transfer` is the only way to create OR change stock quantity"). These
//! `compile_fail` doctests compile as an external crate against the default (non-`testonly`) build,
//! need no `Stock` instance, and are std-only. Each fails for the RIGHT reason: there is no public
//! constructor. (The `testonly_*` helpers are `#[cfg(any(test, feature = "testonly"))]`, so they are
//! NOT in this build — these blocks never depend on them.)
//!
//! ```compile_fail
//! let _ = ages_conserve::Stock(5.0); // ERROR: tuple field `0` of `Stock` is private
//! ```
//!
//! ```compile_fail
//! let _ = ages_conserve::Stock::new(5.0); // ERROR: no associated function `new` on `Stock`
//! ```
//!
//! ```compile_fail
//! let _: ages_conserve::Stock = 5.0.into(); // ERROR: no `From<f64>` for `Stock`
//! ```
//!
//! ```compile_fail
//! let _ = ages_conserve::StockInt(5); // ERROR: tuple field `0` of `StockInt` is private
//! ```
//!
//! ```compile_fail
//! let _ = ages_conserve::StockInt::new(5); // ERROR: no associated function `new` on `StockInt`
//! ```
//!
//! ```compile_fail
//! let _: ages_conserve::StockInt = 5_i64.into(); // ERROR: no `From<i64>` for `StockInt`
//! ```
//!
//! # AC-P0-06 proof, part 2: the field-MUTATION routes
//!
//! The mutation routes (`s.0 = x`, `s += x`, `*s = x`, `s.set_value(x)`) need a `Stock` instance to
//! attack. Because external construction is impossible (part 1), those routes are already moot in the
//! shipped API. They are nonetheless proven non-vacuously by the `trybuild` compile-fail harness in
//! `crates/conserve/tests/compile_fail.rs` (+ `tests/ui/*.rs`), compiled WITH `--features testonly`
//! so it can build a `Stock` via the feature-gated [`crate::testonly_stock`] helper and then show
//! each mutation route fails to compile — with the exact compiler error captured in a `.stderr`
//! fixture so a "wrong reason" failure is caught. Run via
//! `cargo test -p ages-conserve --features testonly`.

/// A conserved quantity. The inner `f64` is **private**; the only read path is [`Stock::value`] and
/// the only write path is the `pub(crate)` debit/credit pair reached via [`crate::transfer`]
/// (ARCHITECTURE §3.3, LEARNINGS L03). D-008: durable state is `f64` reduced by the canonical
/// pairwise tree.
// M8-CHECKPOINT-SERDE (D-124): feature-gated serde so a `Stock` can round-trip into a checkpoint
// sidecar. Additive attribute only — OFF by default, so the kernel build is byte-identical.
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Stock(f64);

impl Stock {
    /// Read-only accessor — the ONLY public way to observe a stock's magnitude.
    #[must_use]
    pub fn value(&self) -> f64 {
        self.0
    }

    /// **World-init endowment / conservation-baseline constructor (D-010).**
    ///
    /// Builds the *t = 0* initial reservoir value — the genesis endowment determined by the
    /// header/seed priors — that becomes the conservation BASELINE: the "before" of the first
    /// per-transition closure check. A reservoir array must EXIST before the first
    /// [`crate::transfer`] can debit/credit it, so genesis construction at world-init is legitimate
    /// and required (build-plan §1.1; D-010: AC-P0-06 forbids off-book **mutation** mid-run, NOT
    /// construction at t = 0).
    ///
    /// This is a **constructor, NOT a mutator**: it produces a fresh `Stock` and grants NO write
    /// route to it. [`crate::transfer`] remains the only `pub` mutator of a committed stock, and the
    /// per-transition closure assertion is unaffected. There is still no `pub` setter / `+=` /
    /// `DerefMut` / pub field, so AC-P0-06's mutation invariant holds.
    #[must_use]
    pub fn genesis(value: f64) -> Self {
        Stock(value)
    }

    /// Seed-only constructor (crate-private), itself compiled ONLY under `--cfg test` or the
    /// non-default `testonly` feature — it has no caller in the shipped default build (only the
    /// `cfg`-gated [`crate::testonly_stock`] helper uses it), so gating it keeps the default build
    /// free of dead code while still letting the in-crate tests and the `trybuild` harness build a
    /// `Stock`. There is no public `new`/`from`, so callers cannot fabricate an off-book balance.
    #[cfg(any(test, feature = "testonly"))]
    pub(crate) fn seed(value: f64) -> Self {
        Stock(value)
    }

    /// Subtract `amount` from this stock. `pub(crate)` — reachable ONLY through [`crate::transfer`],
    /// which always pairs it with a matching [`Stock::credit`] of the identical bit-pattern amount.
    pub(crate) fn debit(&mut self, amount: f64) {
        self.0 -= amount;
    }

    /// Add `amount` to this stock. `pub(crate)` — see [`Stock::debit`]; never called unpaired.
    pub(crate) fn credit(&mut self, amount: f64) {
        self.0 += amount;
    }
}

/// An exact-integer conserved quantity (D-008 / OQ-7: a *specific* reservoir may adopt an exact
/// integer accumulator where closure degenerates to equality). Same encapsulation discipline as
/// [`Stock`]: private inner `i64`, read-only [`StockInt::value`], paired `pub(crate)` mutators.
///
/// The unit is the reservoir's smallest indivisible quantum (e.g. one individual for `Population`);
/// integer arms reduce with [`ages_numerics::canonical_sum_int`] and close to EXACT equality.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct StockInt(i64);

impl StockInt {
    /// Read-only accessor — the ONLY public way to observe an integer stock.
    #[must_use]
    pub fn value(&self) -> i64 {
        self.0
    }

    /// **World-init endowment / conservation-baseline constructor (D-010)** — the integer-reservoir
    /// analogue of [`Stock::genesis`]. Builds the *t = 0* initial reservoir count (the genesis
    /// endowment) that becomes the exact-equality conservation baseline for the first per-transition
    /// closure check. A constructor, NOT a mutator: [`crate::transfer_int`] remains the only `pub`
    /// mutator, and the returned `StockInt` has no `pub` write route (AC-P0-06 mutation invariant
    /// intact).
    #[must_use]
    pub fn genesis(value: i64) -> Self {
        StockInt(value)
    }

    /// Seed-only constructor (crate-private); gated like [`Stock::seed`] — absent from the shipped
    /// default build (only the `cfg`-gated [`crate::testonly_stock_int`] helper uses it).
    #[cfg(any(test, feature = "testonly"))]
    pub(crate) fn seed(value: i64) -> Self {
        StockInt(value)
    }

    /// Paired debit, reachable only via [`crate::transfer_int`]. Uses checked arithmetic so an
    /// out-of-range move is a returnable error, never a wrap (NF-7); on overflow it is a no-op and
    /// the caller reports [`crate::ConserveError`].
    pub(crate) fn debit_checked(&mut self, amount: i64) -> bool {
        match self.0.checked_sub(amount) {
            Some(v) => {
                self.0 = v;
                true
            }
            None => false,
        }
    }

    /// Paired credit, reachable only via [`crate::transfer_int`]. See [`StockInt::debit_checked`].
    pub(crate) fn credit_checked(&mut self, amount: i64) -> bool {
        match self.0.checked_add(amount) {
            Some(v) => {
                self.0 = v;
                true
            }
            None => false,
        }
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::transfer;

    #[test]
    fn genesis_value_round_trips_via_value() {
        // The production world-init endowment ctor: the seeded baseline reads back exactly (D-010).
        let s = Stock::genesis(123.5);
        assert_eq!(s.value(), 123.5);
        // The zero genesis baseline (the world-init reservoir seed) round-trips too.
        assert_eq!(Stock::genesis(0.0).value(), 0.0);
    }

    #[test]
    fn genesis_then_transfer_composes() {
        // genesis builds the t=0 baseline; transfer (the only mutator) then moves quantity through
        // it. A paired move conserves: the from/to baseline sum equals the post-transfer sum.
        let mut from = Stock::genesis(100.0);
        let mut to = Stock::genesis(25.0);
        let before = from.value() + to.value();
        let receipt = transfer(&mut from, &mut to, 30.0).expect("finite non-negative move");
        assert_eq!(receipt.amount, 30.0);
        assert_eq!(from.value(), 70.0);
        assert_eq!(to.value(), 55.0);
        // Paired flux closes (no off-book change): the total is unchanged.
        assert_eq!(from.value() + to.value(), before);
    }

    #[test]
    fn integer_genesis_value_round_trips() {
        // The integer-reservoir analogue: the exact count baseline reads back exactly.
        let s = StockInt::genesis(42);
        assert_eq!(s.value(), 42);
        assert_eq!(StockInt::genesis(0).value(), 0);
    }
}
