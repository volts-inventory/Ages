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
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Stock(f64);

impl Stock {
    /// Read-only accessor — the ONLY public way to observe a stock's magnitude.
    #[must_use]
    pub fn value(&self) -> f64 {
        self.0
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
