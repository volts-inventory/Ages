//! `ages-conserve` — the conservation layer: named reservoirs, the [`Stock`] newtype, the ONLY
//! `pub` stock mutator [`transfer`], terminal sinks, the read-only [`assert_closure`] check, and
//! the positivity / step-admissibility probe the scheduler consumes.
//!
//! # Frozen contract (ARCHITECTURE §3.3, SPEC §3.3, LEARNINGS L03)
//!
//! - [`Stock`] wraps a **private** `f64`. The only read path is [`Stock::value`]; the only write
//!   path is the `pub(crate)` debit/credit pair, reachable *exclusively* through the single public
//!   [`transfer`] primitive. There is **no `pub` field, no `pub` setter, no `DerefMut`, no
//!   `AddAssign`/`+=`** — any other mutation route does not compile (AC-P0-06, proven by the
//!   `compile_fail` doctests on [`Stock`]).
//! - [`transfer`] is THE single paired debit/credit primitive: it subtracts `amount` from `from`
//!   and adds the *identical bit-pattern* `amount` to `to`, in one operation. This is "the one place
//!   the type system cannot enforce closure" (L03) so it is exhaustively unit-tested as the single
//!   trusted mutator.
//! - [`assert_closure`] is **READ-ONLY**: it computes an invariant's global sum via
//!   [`ages_numerics::canonical_sum`] (f64 path) or [`ages_numerics::canonical_sum_int`] (exact
//!   integer path) and checks closure within `ε_tol = ε · log2(N_cells) · Σ|arms|`
//!   ([`ages_numerics::epsilon_tolerance`]; integer path ⇒ exact equality). It **NEVER**
//!   clamps/rescales/redistributes — a residual past tolerance is an off-book mutation that FAILS
//!   the run, returned as an `Err` value (NF-2, NF-7), never a panic and never a clamp.
//! - [`admissible`] is the predicate the scheduler consumes; positivity is enforced UPSTREAM by
//!   shrinking the step, NOT by [`assert_closure`].
//!
//! # Representation (D-008 / OQ-7)
//!
//! Durable state is `f64` reduced by the canonical pairwise tree ([`Stock`]); a *specific*
//! reservoir may adopt an exact integer accumulator ([`StockInt`]) where closure degenerates to
//! equality. Both keep the identical encapsulation discipline.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

mod admissible;
mod closure;
mod reservoir;
mod stock;
mod transfer;

pub use admissible::{admissible, depletion_plan, Admissibility, DepletionPlan, Flux};
pub use closure::{assert_closure, assert_closure_int, ClosureResidual};
pub use reservoir::{ArmId, ArmKind, Invariant, SpeciesId};
pub use stock::{Stock, StockInt};
pub use transfer::{transfer, transfer_int, ConserveError, TransferReceipt};

/// Test-only constructor for a [`Stock`] with a chosen raw value.
///
/// This exists ONLY so the crate's own tests and the `compile_fail` doctests can build a `Stock`
/// to attack; it is deliberately NOT a general public constructor (it is named `testonly_*` and
/// documented as such). It does NOT provide a mutation path — the returned `Stock` still has no
/// `pub` write route, so the encapsulation invariant (AC-P0-06) is intact.
#[must_use]
#[doc(hidden)]
pub fn testonly_stock(value: f64) -> Stock {
    Stock::seed(value)
}

/// Test-only constructor for a [`StockInt`]. See [`testonly_stock`].
#[must_use]
#[doc(hidden)]
pub fn testonly_stock_int(value: i64) -> StockInt {
    StockInt::seed(value)
}
