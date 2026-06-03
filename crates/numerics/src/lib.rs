//! `ages-numerics` — coordinate RNG (counter-hash), seed->prior quantile expansion,
//! pinned-FP conventions, canonical reductions (`N_cells` pairwise tree / integer), and
//! the FP-env set+assert helper. std-only (DECISIONS D-003).
//!
//! Frozen contracts: ARCHITECTURE §3.4 (`DrawAddr`, `draw_u64`/`draw_unit`/`quantile`),
//! §3.3 (`canonical_sum`, `accumulate`), §4 (`enter_kernel_fp_env`). Bodies are left to
//! the P0 implementer; this file is an intentionally empty, documented stub.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]
