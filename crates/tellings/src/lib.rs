//! `ages-tellings` — the three tellings as pure deterministic views over the record (M6/P4).
//!
//! A LEAF, pure-VIEW crate: it READS the already-stored canonical record (the FROZEN
//! [`ages_world::Event`] / keyframe / [`ages_world::RenderState`] / [`ages_world::Header`] value
//! types) and renders the written history + territory/influence maps + highlight reel, the terminal
//! live view, and the template/grammar prose. It NEVER re-runs the simulation — re-render only — so
//! it depends DOWN only on `ages-world` (the frozen types) and `ages-constants` (the supported
//! `feed_schema_version`), and on NO engine / scheduler / kernel crate (preserving the §7 DAG and
//! keeping `cli` thin).
//!
//! # Structural invariant (AC-P4-03 / AC-P4-04): no LLM, no network, no subgraph-classifier
//!
//! This crate carries NO network crate (reqwest/tokio/hyper/ureq/…), NO LLM/AI crate, NO
//! ages-classifier / subgraph-classifier crate, and NO engine / scheduler / kernel / edge crate —
//! proven STRUCTURALLY by a `Cargo.toml` that simply lacks them (the AC-P2-04 structural-absence
//! pattern; verify with `cargo tree -p ages-tellings -e normal`). serde / serde_json (the record
//! reader's deserialize path — D-064) ARE present and PERMITTED: serde is neither an LLM nor a network
//! nor a classifier, so it does not breach the firewall (LEARNINGS §F). Every telling is a
//! template-and-grammar / table-driven view; the development-character/archetype label is read
//! VERBATIM from the core-emitted record field (no renderer-side classifier). "No LLM, no network, no
//! subgraph-classifier in the renderer path" is therefore an ABSENCE, not a runtime guard.
//!
//! # Reading discipline (D-064): deterministic deserialize-into-typed-struct
//!
//! All reading is deterministic (NF-1: byte-identical tellings per build): a fixed-order pass over the
//! stored record (header line first, then events in file order), deserialized via `serde_json` into
//! tellings-local `#[derive(Deserialize)]` view structs (NO `serde_json::Value`/`Map` on the read path
//! → order-independent, AC-P4-01 byte-identity safe). It is version-gated on `feed_schema_version` (the
//! split version gate, NF-6 — re-render gates ONLY on feed/projection schema version, never on the full
//! reproduce key), and never re-runs the kernel (re-render reads STORED values → no FP-chaos).
//!
//! # Module layout & re-exports (P4-TELLINGS, complete)
//!
//! The tellings are IMPLEMENTED: each module (`feed_read`, `history`, `maps`, `prose`, `live`,
//! `highlight`, `labels`) carries its own rendering logic. This `lib.rs` both DECLARES the modules
//! (so consumers can reach `ages_tellings::X::item` — e.g. `ages_tellings::live::render_live_from_record`)
//! AND re-exports each module's public surface at the crate root (so the same items are addressable as
//! `ages_tellings::<Item>` — the L58 downstream compile-smoke). The crate was scaffolded with doc-only
//! module stubs and the `pub use` re-exports were landed once at integration (LEARNINGS §D module
//! pre-declaration discipline, L-D / L85), so each Wave-3 telling task edited only its own file without
//! colliding on this root; the named re-exports below are the result of that single integration pass.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]
// The crate doc names crate identifiers as prose firewall jargon (serde_json, feed_schema_version,
// NF-1/NF-6, L-D, AC-P4-*); a module-scoped allow is cleaner than backticking every token (§D).
#![allow(clippy::doc_markdown)]

pub mod feed_read;
/// Shared tellings-internal float formatting (M7-TELLINGS-FMT-CONSOLIDATE) — one byte-stable `fmt_f64`.
mod fmt;
pub mod highlight;
pub mod history;
pub mod labels;
pub mod live;
pub mod maps;
/// Per-world TIME derivation (M75-ORBITAL-TIME) — orbits / days from `macro_tick` + planet-card scalars.
mod orbital_time;
pub mod prose;

// Deferred `pub use` re-exports (L-D / §D): declaring `pub mod X;` (above) was enough for each
// Wave-3 telling task to edit ONLY its own file and stay addressable as `ages_tellings::X::item`
// without colliding on this `lib.rs`. INTEGRATION (Wave 4) lands the crate-root re-exports ONCE so
// every public telling fn/type is also addressable as `ages_tellings::<Item>` (L58 downstream
// compile-smoke). The `pub mod` declarations stay (the CLI uses module paths like
// `ages_tellings::live::render_live_from_record`). The telling fn/type names are all distinct
// across modules → no collision, so explicit named re-exports (never globs) suffice.
pub use feed_read::{
    parse_header, parse_record, read_window, supported_feed_schema_version, AtmosphereRenderView,
    BeliefDescriptorView, CellBiosphereRenderView, CivRenderView, CivStateView, CollapseScalarView,
    EventView, FeedReadError, FeedWindow, FigureView, GlobalRenderView, HeaderView,
    KnowledgeSummaryRenderView, LineageRenderView, PerCellMapRenderView, PlanetCardView,
    RecordView, RenderStateView,
};
pub use highlight::{render_highlights, render_highlights_in};
pub use history::{render_history, render_history_in};
pub use labels::{archetype_label_text, archetype_label_text_in, classify_tech_road, TechLineage};
pub use live::{
    frame_at_keyframe, render_live, render_live_from_record, render_live_from_record_in,
    snapshot_at_keyframe, LivePacing,
};
pub use maps::{
    biome_band, build_world_map, nomad_present, population_digit, render_maps, render_world_map,
    MapViewport, WorldMapCell, WorldMapGrid, NOMAD_GLYPH,
};
pub use prose::{render_prose, render_prose_in};
