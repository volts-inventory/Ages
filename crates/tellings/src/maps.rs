//! Territory / influence maps telling (M6/P4, Wave 3 — P4-HISTORY-MAPS).
//!
//! This module WILL own the per-cell territory/influence maps over the equal-area cell grid: a
//! display-only projection of committed per-cell aggregate state (territory, influence) onto a
//! deterministic map view. It reads the [`crate::feed_read`] view only and authors no new kernel
//! facts (D-056: render modeled scalars, placeholder the rest). Doc-only stub; logic is deferred to
//! its Wave-3 task.
