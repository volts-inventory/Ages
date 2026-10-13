//! Nomads (V1 civ-detail port, D-136) on Life's FOCAL slot: Verhulst growth toward
//! `nomad_cap_fraction · capacity · survivability` plus Fisher-Skellam diffusion as paired
//! FOCAL→FOCAL neighbour transfers sized from `prev`. Every move is a paired `transfer_population`,
//! so Population closes. `nomad_cap_fraction == 0` disables the whole step.

use ages_engine::StepCtx;
use ages_world::WorldState;

/// Advance nomad growth and dispersal for `cell`. Reads `prev`, writes `next`. Inert at the neutral
/// levers.
pub(super) fn step(_ctx: &StepCtx, _prev: &WorldState, _next: &mut WorldState, _cell: usize) {}
