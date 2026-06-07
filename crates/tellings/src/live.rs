//! Terminal live view telling (M6/P4, Wave 3 — P4-LIVE-VIEW).
//!
//! This module WILL own the terminal live view over the streamed projection: a read-only view whose
//! pacing is decoupled from sim-time (it consumes the projection stream — for tests an in-memory
//! `Vec<Event>`, D-057 — without driving or mutating the simulation). Display only, no re-run.
//! Doc-only stub; logic is deferred to its Wave-3 task.
