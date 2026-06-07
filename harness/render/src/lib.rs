//! `ages-harness-render` — the M6/P4 split-version-gate PROTO harness (Wave 0, DECISIONS D-054 context).
//!
//! The isolation-first risk-retirement harness for the **split version gate** (NF-6): it PROVES the
//! re-render vs reproduce admission semantics of the [`ages_world::Header`] gate keys against
//! SYNTHETIC hand-built headers — no engine run, no real render payload — BEFORE any M6 payload churn
//! moves the determinism surface. It is the M6 analogue of harness/oracle: a standalone harness that
//! drives the PUBLIC `ages-world` / `ages-constants` API (no engine internals), depending DOWN only on
//! the frozen header types + the constants table that seeds a header.
//!
//! # The two orthogonal gate keys it proves (NF-6, FROZEN in `crates/world/src/header.rs`)
//!
//! - [`ages_world::Header::render_key`] = `feed_schema_version` ONLY. A **re-render** of a stored
//!   record gates on THIS alone, so a draw-schema / constants / build change does NOT block re-render,
//!   but a feed-schema bump DOES (AC-P4-01).
//! - [`ages_world::Header::reproduce_key`] = `(draw_schema_version, constants_content_fp,
//!   build_platform_fp)`. A **reproduce** gates on THIS, deliberately EXCLUDING `feed_schema_version`
//!   so a layout-only feed bump does not block reproduce (AC-P4-02).
//!
//! The two keys must share NO field; conflating them is the named defect NF-6. The behavioural proof
//! (all five acceptance criteria) lives in `tests/split_gate.rs`; this module holds only the two tiny
//! TOTAL admission helpers it asserts over — each returns a VALUE and never panics (NF-7), mirroring
//! the CLI reproduce gate's value-refusal discipline (`crates/cli/src/reproduce.rs`).
//!
//! # Determinism (NF-1)
//!
//! Both helpers are pure functions of their arguments (an integer / tuple equality) — no RNG, no
//! clock — so the gate decision is reproducible.
#![forbid(unsafe_code)]

use ages_world::Header;

/// The re-render admission decision (NF-6 / AC-P4-01), expressed as a TOTAL function returning a VALUE
/// (never panics, NF-7).
///
/// A stored record re-renders iff its [`Header::render_key`] (the feed/projection schema version)
/// equals the building binary's render key. A draw-schema / constants / build drift leaves
/// `render_key` UNCHANGED, so it does not block re-render; only a feed-schema bump does.
#[must_use]
pub fn render_admits(record: &Header, build_render_key: u16) -> bool {
    record.render_key() == build_render_key
}

/// The reproduce admission decision (NF-6 / AC-P4-02), the mirror of [`render_admits`] over the
/// reproduce key. TOTAL, returns a VALUE (never panics, NF-7) — mirroring the CLI reproduce gate which
/// refuses a `reproduce_key` mismatch as a value (`ReproduceError::ReproduceKeyMismatch`).
///
/// A reproduce is admissible iff the recorded `(draw_schema_version, constants_content_fp,
/// build_platform_fp)` triple equals the reconstructed one. It deliberately excludes
/// `feed_schema_version`, so a feed-only bump (which does not move this triple) still admits.
#[must_use]
pub fn reproduce_admits(record_key: (u16, u64, u64), build_key: (u16, u64, u64)) -> bool {
    record_key == build_key
}
