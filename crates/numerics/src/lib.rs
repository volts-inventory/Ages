//! `ages-numerics` — coordinate RNG (counter-hash), seed->prior quantile expansion,
//! pinned-FP conventions, canonical reductions (`N_cells` pairwise tree / integer), and
//! the FP-env set+assert helper. std-only (DECISIONS D-003).
//!
//! Frozen contracts: ARCHITECTURE §3.4 (`DrawAddr`, `draw_u64`/`draw_unit`/`quantile`),
//! §3.3 (`canonical_sum`, `accumulate`), §4 (`enter_kernel_fp_env`).
//!
//! This task (P0-NUM-RNG) owns the coordinate RNG and the seed->prior quantile expansion
//! ([`rng`] + [`quantile`]). The canonical reductions, the closed-form accumulator, and the
//! FP-env helper (`reduce` / `accumulate` / `fpenv`) are a later serialized task
//! (P0-NUM-REDUCE) and are intentionally NOT declared here yet.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

mod quantile;
mod rng;

pub use quantile::{quantile, PriorId};
pub use rng::{draw_u64, draw_unit, DrawAddr, SLOW_TIER_SENTINEL};
