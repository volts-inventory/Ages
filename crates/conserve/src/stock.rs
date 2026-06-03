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
//! [`crate::transfer`] primitive (the debit/credit functions are `pub(crate)`, never `pub`). Any
//! attempt to mutate a stock by another route is a compile error — proven by the `compile_fail`
//! doctests below.
//!
//! ```compile_fail
//! # use ages_conserve::Stock;
//! let mut s = ages_conserve::testonly_stock(1.0);
//! s.0 = 5.0; // ERROR: field `0` of `Stock` is private
//! ```
//!
//! ```compile_fail
//! # use ages_conserve::Stock;
//! let mut s = ages_conserve::testonly_stock(1.0);
//! s += 5.0; // ERROR: no `AddAssign` impl — `Stock` cannot be `+=`'d
//! ```
//!
//! ```compile_fail
//! # use ages_conserve::Stock;
//! let mut s = ages_conserve::testonly_stock(1.0);
//! *s = 5.0; // ERROR: `Stock` is not `DerefMut` (and not `Deref`)
//! ```
//!
//! ```compile_fail
//! # use ages_conserve::Stock;
//! let mut s = ages_conserve::testonly_stock(1.0);
//! s.set_value(5.0); // ERROR: no such method — there is NO pub setter
//! ```
//!
//! ```compile_fail
//! # use ages_conserve::Stock;
//! // `Stock` has no public constructor that takes a raw value either; only the seed path and the
//! // test-only helper build one. A bare tuple-struct literal does not compile from outside.
//! let s = Stock(5.0); // ERROR: cannot initialize a private tuple field from another crate
//! ```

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

    /// Seed-only constructor (crate-private). A stock is created here or by [`crate::transfer`]'s
    /// machinery; there is no public `new`/`from` so callers cannot fabricate an off-book balance.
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

    /// Seed-only constructor (crate-private).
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
