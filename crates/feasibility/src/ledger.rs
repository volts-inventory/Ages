//! Ledger data model — the constraint-vs-degrees-of-freedom bookkeeping (P15-LEDGER-CORE).
//!
//! This module will hold the reusable ledger types: the degree-of-freedom model (the genuine
//! `LiveDof` `ConstantsTable` levers the solver actuates, split from the `FrozenDof`/`SourceConst`
//! that are encoded full + append-only for the P5 hand-off — DECISIONS D-026), the `Constraint`
//! model (each engine quantity must land inside its admissible `Band`), the `Band` interval type,
//! and the `ScalarSource` projection that reads a comparable scalar from committed world state. It
//! also seeds the P1-PLAN §5 71-degree-of-freedom catalogue.
//!
//! Intentionally an empty, documented scaffold; the data model lands in P15-LEDGER-CORE
//! (DECISIONS D-026).
