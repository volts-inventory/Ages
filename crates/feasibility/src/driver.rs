//! Reduced-grid real-engine runner (P15-DRIVER).
//!
//! This module will hold the reduced-grid driver that exercises the REAL engine set at build time:
//! it constructs the full life set ([`ages_engines::full_life_set`]) and steps it through the pure
//! kernel ([`ages_engine::step_with`]) on a deliberately reduced grid, so the solver can evaluate a
//! candidate `ConstantsTable` assignment against the actual engine dynamics (not a stub). The
//! reduced grid keeps the build-time search tractable while remaining the genuine engine code path.
//!
//! Intentionally an empty, documented scaffold; the driver lands in P15-DRIVER (DECISIONS D-026).
