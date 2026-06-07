//! Verbatim archetype / development-character label table (M6/P4, Wave 3 — P4-LABELS).
//!
//! This module WILL own the verbatim archetype/development-character label table (AC-P4-04): the
//! label is read VERBATIM from the core-emitted record field — there is NO renderer-side subgraph
//! classifier. An unrecognized label id still prints verbatim (the reader never re-derives or
//! second-guesses the core's classification). Its public fn takes ONLY the stored record field, so
//! the no-classifier guarantee is structural. Doc-only stub; logic is deferred to its Wave-3 task.
