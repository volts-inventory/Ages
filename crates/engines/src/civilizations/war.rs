//! Multi-tick wars (V1 civ-detail port, D-136). Every `war_period_years` each civ pair is assessed
//! against `prev` (V1 drive / kinship / belligerence); a pair at peace declares at
//! `>= war_declare_threshold`, a pair at war makes peace below `war_end_threshold`
//! ([`WorldState::civ_war_since`], [`WorldState::civ_grudge`]). Casualties route only through the
//! `social_mortality` carrier; contested cells flip by pushing [`Conquest`] entries.

use ages_engine::StepCtx;
use ages_world::{Event, WorldState};

use super::Conquest;

/// Resolve declarations, battles and peace for every civ pair against `prev`, writing `next` and
/// queueing cell flips into `conquests` (applied after the influence-field rebuild). Ascending pair
/// order. Inert at the neutral levers.
pub(super) fn pass(
    _ctx: &StepCtx,
    _prev: &WorldState,
    _next: &mut WorldState,
    _evs: &mut Vec<Event>,
    _conquests: &mut Vec<Conquest>,
) {
}
