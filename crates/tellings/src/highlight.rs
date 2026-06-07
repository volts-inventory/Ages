//! Highlight-reel telling (M6/P4, Wave 3 — P4-HISTORY-MAPS).
//!
//! This module WILL own the highlight reel of significant timestamped beats: it collapses the event
//! stream to the most significant moments (by a severity / pressure-vector ordering over the
//! recorded beats) into a deterministic, timestamped reel. It reads the [`crate::feed_read`] view
//! only and authors no new kernel facts. Doc-only stub; logic is deferred to its Wave-3 task.
