//! `ages-numerics` — coordinate RNG (counter-hash), seed->prior quantile expansion,
//! pinned-FP conventions, canonical reductions (`N_cells` pairwise tree / integer), and
//! the FP-env set+assert helper. std-only (DECISIONS D-003).
//!
//! Frozen contracts: ARCHITECTURE §3.4 (`DrawAddr`, `draw_u64`/`draw_unit`/`quantile`),
//! §3.3 (`canonical_sum`, `accumulate`), §4 (`enter_kernel_fp_env`).
//!
//! P0-NUM-RNG owns the coordinate RNG and the seed->prior quantile expansion ([`rng`] +
//! [`quantile`]). P0-NUM-REDUCE adds the canonical reductions ([`reduce`]), the closed-form
//! accumulator + `ε_tol` derivation ([`accumulate`]), and the FP-env helper ([`fpenv`]).
//!
//! Unsafe policy: the crate is `#![deny(unsafe_code)]` (NOT `forbid`) ONLY so the FP-env helper's
//! MXCSR access can live behind a single scoped `#[allow(unsafe_code)]` in `fpenv::arch` (forbid
//! cannot be locally relaxed). Every other module inherits the deny — no stray `unsafe` compiles
//! outside that one carve-out. See [`fpenv`] for the justification.
#![deny(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

mod accumulate;
mod fpenv;
mod quantile;
mod reduce;
mod rng;

pub use accumulate::{
    accumulate, epsilon_tolerance, CONSERVATION_EPSILON, LAMBDA_DT_SERIES_THRESHOLD,
};
pub use fpenv::{enter_kernel_fp_env, FpEnvError, FpGuard};
pub use quantile::{quantile, PriorId};
pub use reduce::{
    canonical_combine, canonical_partitions, canonical_subtree_sum, canonical_sum,
    canonical_sum_int,
};
pub use rng::{draw_u64, draw_unit, DrawAddr, SLOW_TIER_SENTINEL};
