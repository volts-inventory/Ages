//! `replay` — the REPLAY-SEEK (M8.9 — REQUIREMENTS-TUI.md §8 K-12 / K-12a, §11 C-15, §14 H-3). The
//! display-only scrubbing of a STORED record (C-15): seek to a keyframe; `<` / `>` step keyframes,
//! `g` / `G` first / last (K-12). Seeking is PURE view state (D-3) — it re-renders the telling AT
//! keyframe `k` byte-stably and NEVER re-runs the sim from the user's view; the checkpoint acceleration
//! for a disk-stream reconstruct is byte-identical to genesis (D-124/D-131, NF-1).
//!
//! Children (owned here):
//! - [`mode`]  — the [`mode::ReplayMode`] (LIVE vs REPLAY) + [`mode::ReplayState`] (the parsed record +
//!   keyframe index + seek cursor) + the [`mode::SeekAction`] K-12 transitions (step / first / last,
//!   clamped at `[0, keyframe_count)`, no wrap).
//! - [`scrub`] — the SCRUB RENDERER: the byte-stable frame AS OF keyframe `k`, via the parsed in-memory
//!   keyframe snapshot (the common path) or a checkpoint-accelerated disk-stream reconstruct (path 2,
//!   byte-identical to genesis — D-124).
//!
//! The orchestrator declares `pub mod replay;` in `crate::lib`; this `mod.rs` declares the two
//! submodules. The loop's K-12 actions (`<` / `>` / `g` / `G`) are wired to [`mode::ReplayState::apply`]
//! in `crate::paint` (NOT here — this module is pure view state, no terminal IO).

pub mod mode;
pub mod scrub;
