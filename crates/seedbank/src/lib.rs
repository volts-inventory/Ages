//! `ages-seedbank` — closed-form seed VIABILITY + a persistent seed→outcome DATABASE.
//!
//! # What this crate is for (roadmap Stream A, tasks #7 / #8 / #12)
//!
//! Two honest, physics-faithful jobs — neither touches the simulation's math (INVARIANT #1):
//!
//! 1. **Closed-form viability** ([`viability`]): a world's fate-luminosity `world_lum` is a single
//!    genesis draw — a PURE function of the seed (and constants), computable WITHOUT simulating
//!    (the Star engine draws it at a tick-invariant cell-0 coordinate, so
//!    [`ages_engines::world_luminosity_factor`] is the exact value). The climate engine permanently
//!    latches dead outside its own `[LO, HI]` luminosity band, so a config whose `world_lum` falls
//!    outside it is PROVABLY doomed and rejectable for free. This is a NECESSARY-condition filter —
//!    it rejects the hopeless, it never predicts life/intelligence (which are emergent).
//!
//! 2. **Outcome database** ([`outcome`] + [`db`]): a persistent table keyed on
//!    `(seed, cells, steps, constants_content_fingerprint)` storing the classified [`OutcomeTier`]
//!    (`dead|frozen|boiled|microbial|civ`) + the peak `n_civ`. "Good" is a THRESHOLD chosen at
//!    query time over the ordered ladder, NOT a stored bool. The fingerprint in the key
//!    auto-invalidates rows when the constants change.
//!
//! # Layering (D-003 / D-026)
//!
//! A LEAF crate: it depends DOWN on the kernel (`ages-constants`, `ages-engines`) and nothing in the
//! kernel depends on it, so it cannot perturb the DAG. It is `std`-only (no external crates), so the
//! [`db`] file format is a hand-rolled versioned line format — which lets the CLI pull this crate into
//! its runtime graph for the #8 pre-flight gate without breaching the CLI's serde-free posture.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

pub mod db;
pub mod outcome;
pub mod scan;
pub mod viability;

pub use db::{Coverage, DbError, SeedDb};
pub use outcome::{OutcomeTier, SeedKey, SeedRecord};
pub use scan::{scan_range, ScanConfig, ScanError, ScanStats};
pub use viability::{
    climate_viable_bounds, climate_viable_fraction, viable_config, world_lum, Verdict, Viability,
    ViableFractionStats, CENSUS_SCAN_CELLS, CENSUS_SCAN_STEPS, MIN_VIABLE_CELLS,
};
