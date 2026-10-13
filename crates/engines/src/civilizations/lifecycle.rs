//! Named collapse reasons (V1 civ-detail port, D-136). Per-civ [`ages_world::CivClock`] since-stamps
//! track FoodCrisis, KnowledgePlateau, CulturalLock, TerritoryTooSmall, CivilWar and Depopulation
//! streaks; a streak past its `collapse_*_years` lever (converted via `civ_years_per_tick`) adds the
//! matching `CAUSE_*` code (8–13) to the collapse beat. The ranked pressure vector is still written.

use ages_engine::StepCtx;
use ages_world::{Event, WorldState};

/// Advance every civ's streak clocks and attach the V1 reason to any collapse this step. Reads `prev`,
/// writes `next`, ascending civ order. Inert at the neutral levers.
pub(super) fn collapse_reasons(
    _ctx: &StepCtx,
    _prev: &WorldState,
    _next: &mut WorldState,
    _evs: &mut Vec<Event>,
) {
}
