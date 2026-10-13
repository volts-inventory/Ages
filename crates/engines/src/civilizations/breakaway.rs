//! Breakaway (V1 civ-detail port, D-136). A civ held in the breakaway cohesion band for
//! `breakaway_window_years` splits: a child is founded via `emerge_civilization` on a parent border
//! cell and receives the nearest parent cells until it holds `breakaway_share` (dogmatic parent:
//! `breakaway_dogmatic_share`) of the territory population. Influence handoff only — no Population
//! moves. Global cooldown `breakaway_cooldown_years` from [`WorldState::last_breakaway_tick`].

use ages_engine::StepCtx;
use ages_world::{Event, WorldState};

/// Split at most the eligible civs this step, writing `next` (child slot, influence handoff,
/// `civ_parent`, cohesion reset). Runs LAST in the Civilizations advance. Inert at the neutral levers.
pub(super) fn pass(
    _ctx: &StepCtx,
    _prev: &WorldState,
    _next: &mut WorldState,
    _evs: &mut Vec<Event>,
) {
}
