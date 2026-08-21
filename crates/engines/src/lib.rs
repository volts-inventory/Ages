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

use ages_engine::{EngineSet, EngineSetError};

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

pub use belief::{belief_engine_set, BeliefEngine};
pub use civilizations::{
    engine_set as civilizations_engine_set, integrate_social_mortality_term, CivilizationsEngine,
};
pub use climate::{
    climate_lum_viable, engine_set as climate_engine_set, star_interior_climate_set,
    world_solvent_index, ClimateEngine, CLIMATE_VIABLE_LUM_HI, CLIMATE_VIABLE_LUM_LO, N_SOLVENTS,
};
pub use geology_deep::{
    engine_set as geology_deep_engine_set, full_geology_deep_set, GeologyDeepEngine,
};
pub use geology_surface::{
    engine_set as geology_surface_engine_set, full_geology_surface_set, GeologySurfaceEngine,
};
pub use interior::{engine_set as interior_engine_set, star_interior_set, InteriorEngine};
pub use knowledge::{knowledge_engine_set, KnowledgeEngine};
pub use life::{engine_set as life_engine_set, full_life_set, LifeEngine};
pub use placeholder::{engine_set, PlaceholderEngine};
pub use science::{science_engine_set, ScienceEngine};
pub use senses_minds::{engine_set as senses_minds_engine_set, SensesMindsEngine};
pub use star::{engine_set as star_engine_set, world_luminosity_factor, StarEngine};
pub use technology::{technology_engine_set, TechnologyEngine};

// M5/P3 (D-039): the four P3 social-layer engines (belief 9 / civilizations 10 / technology 11 /
// knowledge 12) are now implemented + critic-CLEAN and EXPORTED above (the deferred per-engine pub-use
// wiring, serialized by the orchestrator after Wave 2 to avoid the parallel-task lib.rs collision). The
// temporary module-scope `#![allow(dead_code)]` export seams in each engine file are removed now that the
// API is live.

/// The canonical FULL P3 engine set — all twelve modelling engines registered in ascending `const ID`
/// order (the host re-sorts regardless, but registering in order documents the canonical chain): Star(1),
/// Interior(2), Climate(3), Geology-deep(4), Geology-surface(5), Life(6), Senses/Minds(7), Science(8),
/// Belief(9), Civilizations(10), Technology(11), Knowledge(12). This is the set the Wave-3 P3 verification
/// harnesses (determinism / conservation / antichain) and the P3-INTEGRATION live smoke drive. Record
/// (conceptual engine 12 / register-id 13, OQ-P3-B/D-033) is NOT a host `Engine` — it is the edge/record
/// projection downstream of the host (§7 DAG), so the registered set tops out at id 12.
///
/// # Errors
///
/// Returns the [`EngineSetError`] from [`EngineSet::register`] (cannot trigger — IDs 1..=12 are in-range
/// and distinct — surfaced honestly as a value, NF-7).
pub fn full_p3_set() -> Result<EngineSet, EngineSetError> {
    EngineSet::new()
        .register(StarEngine::new())?
        .register(InteriorEngine::new())?
        .register(ClimateEngine::new())?
        .register(GeologyDeepEngine::new())?
        .register(GeologySurfaceEngine::new())?
        .register(LifeEngine::new())?
        .register(SensesMindsEngine::new())?
        .register(ScienceEngine::new())?
        .register(BeliefEngine::new())?
        .register(CivilizationsEngine::new())?
        .register(TechnologyEngine::new())?
        .register(KnowledgeEngine::new())
}
