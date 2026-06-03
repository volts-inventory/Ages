//! [`transfer`] — THE single public paired debit/credit primitive (ARCHITECTURE §3.3, LEARNINGS
//! L03). It is the ONLY `pub` function that mutates a [`Stock`]; every other route is a compile
//! error (AC-P0-06). Because it is the one place the type system cannot itself enforce closure, it
//! is exhaustively unit-tested as the single trusted mutator.

use crate::stock::{Stock, StockInt};

/// A returnable error from a paired transfer (failures-as-values, NF-7 — never a panic).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ConserveError {
    /// The requested `amount` was not a finite, non-negative number. `transfer` moves an
    /// *integrated quantity* which is non-negative by construction; a NaN/∞/negative amount is a
    /// caller bug surfaced as a value, not a silent wrap.
    NonFiniteAmount {
        /// The offending amount.
        amount: f64,
    },
    /// An integer move requested a negative `amount`. `transfer_int` moves an *integrated quantity*
    /// which is non-negative by construction; an `i64` is always finite, so a negative count is its
    /// own category error (NOT a [`ConserveError::NonFiniteAmount`], which is for the f64 path).
    NegativeAmount {
        /// The offending amount.
        amount: i64,
    },
    /// An integer move would overflow the `i64` arm (checked arithmetic refused it). The stocks are
    /// left UNCHANGED — the move is atomic-or-nothing so no half-applied debit can break closure.
    IntegerOverflow {
        /// The offending amount.
        amount: i64,
    },
}

/// The record of a committed move: which (unsigned) amount went from `from` to `to`. The amount is
/// the *integrated quantity* (non-negative); the debit and credit are the identical bit pattern, so
/// a downstream closure check sees an exactly paired flux.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct TransferReceipt {
    /// The non-negative amount moved (f64 path records `amount`; integer path records it as `f64`
    /// for a uniform receipt — the exact integer value is implied by the integer call).
    pub amount: f64,
}

/// THE ONLY public stock mutator (ARCHITECTURE §3.3, LEARNINGS L03).
///
/// Subtract `amount` from `from` and add the **identical bit-pattern** `amount` to `to`, as one
/// paired operation. `from` and `to` are `&mut Stock` handles; the move is the integrated quantity
/// and is **non-negative** by contract (direction is chosen by which handle is `from`). The two
/// updates use the same `amount` binding, so debit == credit bit-for-bit and a paired flux closes
/// to the f64 round-off of the two `±amount` adds (well within `ε_tol`).
///
/// Positivity is **not** enforced here — a stock may legitimately pass through a transfer that the
/// scheduler has already sized so it stays non-negative (positivity is an UPSTREAM step-shrink
/// concern, [`crate::admissible`]). The only refusal is a non-finite / negative `amount`, returned
/// as a [`ConserveError`] value (NF-7) with both stocks left untouched.
///
/// # Errors
///
/// Returns [`ConserveError::NonFiniteAmount`] if `amount` is NaN, infinite, or negative; in that
/// case neither stock is modified.
pub fn transfer(
    from: &mut Stock,
    to: &mut Stock,
    amount: f64,
) -> Result<TransferReceipt, ConserveError> {
    if !amount.is_finite() || amount < 0.0 {
        return Err(ConserveError::NonFiniteAmount { amount });
    }
    // One amount binding feeds both sides ⇒ debit and credit are the identical bit pattern.
    from.debit(amount);
    to.credit(amount);
    Ok(TransferReceipt { amount })
}

/// The exact-integer sibling of [`transfer`] for a reservoir using a [`StockInt`] accumulator
/// (D-008 / OQ-7). Moves an exact `i64` quantum count; closure on an integer arm is exact equality.
///
/// The move is **atomic-or-nothing**: it is applied to a scratch copy first, and only committed if
/// BOTH the checked debit and the checked credit succeed. An overflow on either side leaves both
/// stocks UNCHANGED and returns an error, so a half-applied move can never break integer closure.
///
/// # Errors
///
/// Returns [`ConserveError::NegativeAmount`] if `amount` is negative (an integrated quantity is
/// non-negative; an `i64` is always finite, so this is a distinct variant from the f64 path's
/// [`ConserveError::NonFiniteAmount`]), or [`ConserveError::IntegerOverflow`] if the move would
/// overflow either `i64` arm; in both cases neither stock is modified.
pub fn transfer_int(
    from: &mut StockInt,
    to: &mut StockInt,
    amount: i64,
) -> Result<TransferReceipt, ConserveError> {
    if amount < 0 {
        // An `i64` is always finite, so a negative count is a category error of its own — reported
        // as `NegativeAmount`, NOT the f64 path's `NonFiniteAmount`.
        return Err(ConserveError::NegativeAmount { amount });
    }
    // Apply to scratch copies so a failure on the SECOND leg cannot leave the first leg applied.
    let mut from_scratch = *from;
    let mut to_scratch = *to;
    if !from_scratch.debit_checked(amount) || !to_scratch.credit_checked(amount) {
        return Err(ConserveError::IntegerOverflow { amount });
    }
    *from = from_scratch;
    *to = to_scratch;
    Ok(TransferReceipt {
        amount: integer_amount_as_f64(amount),
    })
}

/// Lossless-enough widening of an `i64` quantum count into the receipt's `f64` amount field.
///
/// The receipt is a record value, not used in any closure arithmetic (integer closure reads the
/// `StockInt`s directly), so the precision-loss cast above `2^53` is acceptable here and annotated.
#[allow(clippy::cast_precision_loss)]
fn integer_amount_as_f64(amount: i64) -> f64 {
    amount as f64
}

#[cfg(test)]
#[allow(clippy::float_cmp, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::{testonly_stock, testonly_stock_int};

    // --- f64 transfer: paired exactness (debit == credit, the global sum is conserved) ---

    #[test]
    fn transfer_moves_the_exact_amount_and_conserves_the_pair() {
        let mut a = testonly_stock(10.0);
        let mut b = testonly_stock(3.0);
        let before = a.value() + b.value();
        let receipt = transfer(&mut a, &mut b, 4.0).expect("finite non-negative amount");
        assert_eq!(receipt.amount, 4.0);
        assert_eq!(a.value(), 6.0);
        assert_eq!(b.value(), 7.0);
        // The pair's sum is unchanged (exact here: 4.0 is exactly representable around these magnitudes).
        assert_eq!(a.value() + b.value(), before);
    }

    #[test]
    fn transfer_debit_equals_credit_bit_for_bit() {
        // Pick an amount whose representation makes the two adds round; the debit and credit use the
        // SAME bit pattern, so the move is paired regardless of round-off.
        let amount = 0.1_f64 + 0.2_f64; // not exactly 0.3
        let mut a = testonly_stock(1.0);
        let mut b = testonly_stock(0.0);
        let r = transfer(&mut a, &mut b, amount).expect("finite");
        // Receipt carries the identical bit pattern that drove both legs.
        assert_eq!(r.amount.to_bits(), amount.to_bits());
        // `b` received exactly `amount` (b started at 0.0 so the credit is `0.0 + amount`).
        assert_eq!(b.value().to_bits(), amount.to_bits());
    }

    #[test]
    fn transfer_into_a_terminal_sink_is_just_a_paired_move() {
        // A "terminal sink" is, at the Stock level, an ordinary destination — the terminal flag
        // lives on the ArmId, not on Stock. Closure still holds because it is a paired move.
        let mut reservoir = testonly_stock(5.0);
        let mut escape = testonly_stock(0.0);
        let before = reservoir.value() + escape.value();
        transfer(&mut reservoir, &mut escape, 5.0).expect("finite");
        assert_eq!(reservoir.value(), 0.0);
        assert_eq!(escape.value(), 5.0);
        assert_eq!(reservoir.value() + escape.value(), before);
    }

    #[test]
    fn transfer_zero_is_a_noop_pair() {
        let mut a = testonly_stock(2.0);
        let mut b = testonly_stock(2.0);
        transfer(&mut a, &mut b, 0.0).expect("zero is finite and non-negative");
        assert_eq!(a.value(), 2.0);
        assert_eq!(b.value(), 2.0);
    }

    #[test]
    fn transfer_may_drive_a_stock_negative_positivity_is_upstream() {
        // `transfer` does NOT enforce positivity (that is the scheduler's job via `admissible`).
        // A move larger than the source still pairs exactly — proving the assertion catches nothing
        // here and positivity is an upstream concern.
        let mut a = testonly_stock(1.0);
        let mut b = testonly_stock(0.0);
        let before = a.value() + b.value();
        transfer(&mut a, &mut b, 3.0).expect("finite");
        assert_eq!(a.value(), -2.0);
        assert_eq!(b.value(), 3.0);
        assert_eq!(a.value() + b.value(), before);
    }

    #[test]
    fn transfer_rejects_negative_amount_without_mutating() {
        let mut a = testonly_stock(5.0);
        let mut b = testonly_stock(5.0);
        let err = transfer(&mut a, &mut b, -1.0).expect_err("negative is rejected");
        assert_eq!(err, ConserveError::NonFiniteAmount { amount: -1.0 });
        assert_eq!(a.value(), 5.0);
        assert_eq!(b.value(), 5.0);
    }

    #[test]
    fn transfer_rejects_nan_amount_without_mutating() {
        let mut a = testonly_stock(5.0);
        let mut b = testonly_stock(5.0);
        let err = transfer(&mut a, &mut b, f64::NAN).expect_err("NaN is rejected");
        assert!(matches!(err, ConserveError::NonFiniteAmount { .. }));
        assert_eq!(a.value(), 5.0);
        assert_eq!(b.value(), 5.0);
    }

    #[test]
    fn transfer_rejects_infinite_amount_without_mutating() {
        let mut a = testonly_stock(5.0);
        let mut b = testonly_stock(5.0);
        let err = transfer(&mut a, &mut b, f64::INFINITY).expect_err("inf is rejected");
        assert_eq!(
            err,
            ConserveError::NonFiniteAmount {
                amount: f64::INFINITY
            }
        );
        assert_eq!(a.value(), 5.0);
        assert_eq!(b.value(), 5.0);
    }

    // --- integer transfer: exact pairing + atomic overflow refusal ---

    #[test]
    fn transfer_int_moves_exactly_and_conserves() {
        let mut a = testonly_stock_int(100);
        let mut b = testonly_stock_int(10);
        let before = a.value() + b.value();
        transfer_int(&mut a, &mut b, 40).expect("non-negative fits");
        assert_eq!(a.value(), 60);
        assert_eq!(b.value(), 50);
        assert_eq!(a.value() + b.value(), before); // exact integer closure
    }

    #[test]
    fn transfer_int_rejects_negative_without_mutating() {
        let mut a = testonly_stock_int(5);
        let mut b = testonly_stock_int(5);
        let err = transfer_int(&mut a, &mut b, -3).expect_err("negative rejected");
        assert_eq!(err, ConserveError::NegativeAmount { amount: -3 });
        assert_eq!(a.value(), 5);
        assert_eq!(b.value(), 5);
    }

    #[test]
    fn transfer_int_overflow_on_credit_leaves_both_unchanged() {
        // `to` is at i64::MAX so any positive credit overflows — the atomic-or-nothing rule must
        // leave BOTH stocks unchanged (no half-applied debit).
        let mut a = testonly_stock_int(50);
        let mut b = testonly_stock_int(i64::MAX);
        let err = transfer_int(&mut a, &mut b, 1).expect_err("credit overflow");
        assert_eq!(err, ConserveError::IntegerOverflow { amount: 1 });
        assert_eq!(a.value(), 50); // debit NOT applied
        assert_eq!(b.value(), i64::MAX);
    }

    #[test]
    fn transfer_int_overflow_on_debit_leaves_both_unchanged() {
        // `from` is at i64::MIN so any positive debit underflows.
        let mut a = testonly_stock_int(i64::MIN);
        let mut b = testonly_stock_int(0);
        let err = transfer_int(&mut a, &mut b, 1).expect_err("debit overflow");
        assert_eq!(err, ConserveError::IntegerOverflow { amount: 1 });
        assert_eq!(a.value(), i64::MIN);
        assert_eq!(b.value(), 0);
    }

    #[test]
    fn transfer_int_zero_is_a_noop() {
        let mut a = testonly_stock_int(7);
        let mut b = testonly_stock_int(9);
        transfer_int(&mut a, &mut b, 0).expect("zero is fine");
        assert_eq!(a.value(), 7);
        assert_eq!(b.value(), 9);
    }
}
