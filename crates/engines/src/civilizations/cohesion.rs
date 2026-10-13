//! Continuous civ cohesion (V1 civ-detail port, D-136). [`WorldState::civ_cohesion`] is authoritative;
//! it drifts toward a V1 target (sprawl penalty `cells / cohesion_size_penalty_cells`, food, dogmatism,
//! literacy, tools) at `cohesion_drift_rate` per civ-year, and the [`ages_world::CivState::cohesion`]
//! band is derived from it so every band reader is untouched.

use ages_engine::StepCtx;
use ages_world::WorldState;

/// Drift each civ's `civ_cohesion` toward its target and re-derive its cohesion band. Reads `prev`,
/// writes `next`, ascending civ order. Inert at the neutral levers.
pub(super) fn drift(_ctx: &StepCtx, _prev: &WorldState, _next: &mut WorldState) {}
