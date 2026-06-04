//! Deterministic build-time coordinate-descent solver + the `Verdict` enum (P15-SOLVER).
//!
//! This module will hold the deterministic build-time coordinate-descent search over the live
//! degree-of-freedom lattice and the structural `Verdict` enum
//! (`Feasible | DidNotConverge | EmptyRegion`, AC-P15-02 / DECISIONS D-026). The search actuates the
//! `LiveDof` levers, evaluates each candidate via the reduced-grid [`crate::driver`] against the
//! [`crate::ledger`] constraints/bands, and is a pure function of the seed/header so the verdict is
//! reproducible. `EmptyRegion` is the structural "a single constraint's attainable interval over
//! the whole lattice never intersects its band" design-fault signal — distinct from
//! `DidNotConverge` (the search ran out of budget), which is the AC-P15-02 empty-vs-converge
//! distinction.
//!
//! Intentionally an empty, documented scaffold; the solver lands in P15-SOLVER (DECISIONS D-026).
