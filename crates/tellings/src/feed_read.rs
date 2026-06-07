//! Std-only record reader (M6/P4, Wave 3 — P4-FEED-READ).
//!
//! This module WILL own the std-only NDJSON record reader: the fixed-order pass over the stored
//! record (header leading, then the keyframe + event stream) decoding it into the in-memory view
//! structs the other tellings read. It version-gates on `feed_schema_version` (the split version
//! gate, NF-6) and uses NO serde — the parse is hand-rolled std-only (D-003) so the reader carries
//! the structural no-serde/no-network guarantee. Doc-only stub; logic is deferred to its Wave-3 task.
