//! `ages-engines` — engine implementations (placeholder in P0; Star..Knowledge in P1+).
//!
//! One module per engine, collision-managed per-engine (ARCHITECTURE §2). Engines depend
//! only DOWNWARD on foundations + the host (§7 DAG).
//!
//! # P0: the placeholder engine
//!
//! [`PlaceholderEngine`] is the single P0 engine (BACKLOG P0-ENGINE-PLACEHOLDER, AC-P0-02). It
//! exercises the substrate end-to-end: it draws via the coordinate RNG ([`DrawAddr`]), moves ONE
//! paired flux through the [`Reservoirs`] handle (so it conserves by construction), and emits one
//! [`Event::Beat`] per committed transition. It NEVER panics — every failure is a returned value or a
//! total no-op (NF-7).
//!
//! It is the engine the P0 sub-smoke runs twice for byte-identity (AC-P0-01) + conservation closure
//! (AC-P0-02), and the engine the RNG-independence harness (AC-P0-04) perturbs.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

mod belief;
mod civilizations;
mod climate;
mod geology_deep;
mod geology_surface;
mod interior;
mod knowledge;
mod life;
mod placeholder;
mod science;
mod senses_minds;
mod star;
mod technology;

pub use civilizations::{
    engine_set as civilizations_engine_set, integrate_social_mortality_term, CivilizationsEngine,
};
pub use climate::{engine_set as climate_engine_set, star_interior_climate_set, ClimateEngine};
pub use geology_deep::{
    engine_set as geology_deep_engine_set, full_geology_deep_set, GeologyDeepEngine,
};
pub use geology_surface::{
    engine_set as geology_surface_engine_set, full_geology_surface_set, GeologySurfaceEngine,
};
pub use interior::{engine_set as interior_engine_set, star_interior_set, InteriorEngine};
pub use life::{engine_set as life_engine_set, full_life_set, LifeEngine};
pub use placeholder::{engine_set, PlaceholderEngine};
pub use science::{science_engine_set, ScienceEngine};
pub use senses_minds::{engine_set as senses_minds_engine_set, SensesMindsEngine};
pub use star::{engine_set as star_engine_set, StarEngine};

// M5/P3 (D-039, P3-SCHEMA): the four P3 social-layer engine modules are PRE-DECLARED above as doc-only
// compiling stubs (`belief` / `civilizations` / `technology` / `knowledge`) so each Wave-2 engine task
// edits ONLY its own file (LEARNINGS §D). They export NO public surface yet — each Wave-2 task adds its
// own `pub use <module>::{engine_set..., <Engine>};` line here when it implements the engine (rustfmt
// owns the alphabetical order — do NOT hand-order).
