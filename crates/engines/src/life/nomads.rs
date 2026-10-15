//! Nomads (V1 civ-detail port, D-136) on Life's FOCAL slot. On a mind-bearing cell no civ claims, the
//! FOCAL lineage is the nomadic people: Verhulst growth toward `nomad_cap_fraction · capacity ·
//! habitability`, plus Fisher-Skellam diffusion as paired FOCAL→FOCAL neighbour transfers sized from
//! `prev`. On a mind-bearing claimed cell the nomads are absorbed (FOCAL → LIVE / DEATH). Every move is
//! a paired `transfer_population`, so Population closes. `nomad_cap_fraction == 0` disables everything.
//!
//! On mind-bearing cells nomads REPLACE Life's trophic-consumer block: there the FOCAL daughter is the
//! mind-bearing species itself, so its ceiling is the forager cap, not `0.1 · producer`.

use ages_engine::StepCtx;
use ages_numerics::accumulate;
use ages_world::{BodyPlan, CivPhase, MetabolicTempo, MindType, WorldState, SINCE_INACTIVE};

use super::{
    cell_habitability, favored_trait_bin, move_population, move_population_cross,
    next_slot_standing, trait_fitness, CAPACITY_SCALE, DEATH_SLOT, FOCAL_SLOT, LIVE_SLOT, N_BINS,
    SEED_SLOT,
};

/// Generation time (civ-years) of a moderate-tempo mind-bearing species.
const BASE_GENERATION_YEARS: f64 = 25.0;
/// Intrinsic growth per generation (`r · T_gen`).
const GROWTH_PER_GENERATION: f64 = 1.0;
/// Hard ceiling on `r · T_gen` (the plan's `r ≤ 2/T_gen`).
const MAX_GROWTH_PER_GENERATION: f64 = 2.0;
/// FOCAL below this is "no nomads here" (V1 `NOMAD_PRESENCE_EPSILON`).
pub(crate) const PRESENCE_EPSILON: f64 = 1.0e-3;
/// Elevation difference (m) that halves dispersal (V1 `ELEV_FRICTION_HALF_M`).
const ELEV_FRICTION_HALF_M: f64 = 1_000.0;
/// Metres of relief per unit of `orography` (which is normalised to `[0, 1]`).
const OROGRAPHY_RELIEF_M: f64 = 8_000.0;
const M_PER_KM: f64 = 1_000.0;
/// V1 cluster gate: at least this many supporting neighbours.
const FOUND_MIN_NEIGHBOURS: usize = 2;
/// Tech proxy floor on `max(manipulator_capability, complexity)`. V2 has no pre-civ tech accumulator;
/// this only rejects cells whose complexity has eroded below the mind gate's range.
const FOUND_TECH_FLOOR: f64 = 0.5;

/// Nomad levers are live.
pub(crate) fn active(prev: &WorldState) -> bool {
    let f = prev.civ_levers.nomad_cap_fraction;
    f.is_finite() && f > 0.0
}

fn finite_nonneg(x: f64) -> f64 {
    if x.is_finite() {
        x.max(0.0)
    } else {
        0.0
    }
}

/// Committed FOCAL standing at `cell`.
pub(crate) fn focal_at(prev: &WorldState, cell: usize) -> f64 {
    prev.lineage_population()
        .get(cell)
        .and_then(|arena| arena.get(FOCAL_SLOT))
        .map_or(0.0, ages_world::Stock::value)
        .max(0.0)
}

fn mind_bearing(prev: &WorldState, cell: usize) -> bool {
    !matches!(
        prev.mind_type.get(cell).copied().unwrap_or(MindType::None),
        MindType::None
    )
}

/// A civ claims `cell`: some civ holds influence there, or it is the home of a civ that has not fallen.
pub(crate) fn cell_claimed(prev: &WorldState, cell: usize) -> bool {
    let n_civ = prev.n_civ;
    if n_civ == 0 || cell >= prev.n_cells {
        return false;
    }
    let base = cell * n_civ;
    if (0..n_civ).any(|civ| prev.influence.get(base + civ).copied().unwrap_or(0) > 0) {
        return true;
    }
    (0..n_civ).any(|civ| {
        prev.civ_home_cell(civ) == Some(cell)
            && prev
                .civ_state
                .get(civ)
                .is_some_and(|s| !matches!(s.phase, CivPhase::Collapsing | CivPhase::Succeeded))
    })
}

/// Civ-years spanned by one fine firing. The host passes `dt = dt_macro` to every one of the `n_sub`
/// firings, so the span is `dt / n_sub` or the rates would scale with the sub-step count.
fn span_years(prev: &WorldState, dt: f64, n_sub: u32) -> f64 {
    finite_nonneg(dt) * finite_nonneg(prev.civ_levers.civ_years_per_tick) / f64::from(n_sub.max(1))
}

/// Generation time in civ-years from the committed metabolic tempo (fast metabolisms turn over faster).
fn generation_years(prev: &WorldState, cell: usize) -> f64 {
    let stretch = match prev
        .metabolic_tempo
        .get(cell)
        .copied()
        .unwrap_or(MetabolicTempo::None)
    {
        MetabolicTempo::Fast => 0.5,
        MetabolicTempo::Slow => 2.0,
        MetabolicTempo::Moderate | MetabolicTempo::None => 1.0,
    };
    BASE_GENERATION_YEARS * stretch
}

/// Intrinsic growth rate per civ-year, `≤ 2 / T_gen`.
pub(super) fn growth_rate(t_gen: f64) -> f64 {
    if !(t_gen.is_finite() && t_gen > 0.0) {
        return 0.0;
    }
    GROWTH_PER_GENERATION.min(MAX_GROWTH_PER_GENERATION) / t_gen
}

/// Exact Verhulst solution over `years`. The reciprocal `u = 1/N` obeys `du/dt = r/K − r·u`, a linear
/// relaxation `accumulate` integrates exactly, so the result is sub-step invariant. With no habitat
/// (`cap ≤ 0`) the population decays at `decay`.
pub(super) fn logistic(n0: f64, cap: f64, r: f64, decay: f64, years: f64) -> f64 {
    let n0 = finite_nonneg(n0);
    if n0 <= 0.0 {
        return 0.0;
    }
    if !(cap.is_finite() && cap > 0.0) {
        return finite_nonneg(accumulate(n0, finite_nonneg(decay), 0.0, years));
    }
    let r = finite_nonneg(r);
    let u1 = accumulate(1.0 / n0, r, r / cap, years);
    if u1.is_finite() && u1 > 0.0 {
        finite_nonneg(1.0 / u1)
    } else {
        0.0
    }
}

/// Dispersal kernel length (m) per generation, scaled by body plan (motile bodies range further).
fn dispersal_length_m(prev: &WorldState, cell: usize) -> f64 {
    let scale = match prev.body_plan.get(cell).copied().unwrap_or(BodyPlan::None) {
        BodyPlan::Radial => 0.5,
        BodyPlan::Modular => 0.25,
        BodyPlan::Bilateral | BodyPlan::None => 1.0,
    };
    finite_nonneg(prev.civ_levers.nomad_dispersal_km) * M_PER_KM * scale
}

/// Per-neighbour exchange fraction `D·t/area` with `D = L²/(4·T_gen)`.
pub(super) fn exchange_fraction(length_m: f64, t_gen: f64, years: f64, area: f64) -> f64 {
    if !(t_gen > 0.0 && area > 0.0 && area.is_finite()) {
        return 0.0;
    }
    let d = length_m * length_m / (4.0 * t_gen);
    finite_nonneg(d * years / area)
}

/// Orography friction `1000 / (1000 + |Δelev_m|)`.
fn friction(prev: &WorldState, a: usize, b: usize) -> f64 {
    let ea = finite_nonneg(prev.orography.get(a).copied().unwrap_or(0.0));
    let eb = finite_nonneg(prev.orography.get(b).copied().unwrap_or(0.0));
    let delta = (ea - eb).abs() * OROGRAPHY_RELIEF_M;
    ELEV_FRICTION_HALF_M / (ELEV_FRICTION_HALF_M + delta)
}

/// Scale `amounts` so their sum is at most `budget`.
pub(super) fn cap_outflow(amounts: &mut [f64], budget: f64) {
    let total: f64 = amounts.iter().sum();
    let budget = finite_nonneg(budget);
    if total > budget && total > 0.0 {
        let scale = budget / total;
        for a in amounts.iter_mut() {
            *a *= scale;
        }
    }
}

/// How the FOCAL slot of `cell` is governed this firing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Role {
    /// Life's trophic consumer block owns FOCAL (lever off, or no mind here).
    Consumer,
    /// Free nomads: growth + dispersal.
    Nomad,
    /// A civ claims the cell: nomads are absorbed.
    Absorb,
}

fn role(prev: &WorldState, cell: usize) -> Role {
    if !active(prev) || !mind_bearing(prev, cell) {
        Role::Consumer
    } else if cell_claimed(prev, cell) {
        Role::Absorb
    } else {
        Role::Nomad
    }
}

/// `src` holds free nomads with a non-zero dispersal kernel.
fn is_source(prev: &WorldState, src: usize) -> bool {
    role(prev, src) == Role::Nomad
        && focal_at(prev, src) > PRESENCE_EPSILON
        && dispersal_length_m(prev, src) > 0.0
}

/// Nomads at `src` flow to neighbour `nb`: unclaimed, productive, downhill in density, passable.
fn link_open(prev: &WorldState, src: usize, nb: usize) -> bool {
    nb < prev.n_cells
        && !cell_claimed(prev, nb)
        && finite_nonneg(prev.gpp.get(nb).copied().unwrap_or(0.0)) > 0.0
        && focal_at(prev, src) - focal_at(prev, nb) > 0.0
        && friction(prev, src, nb) > 0.0
}

/// Fisher-Skellam dispersal for the whole world, run once before Life's per-cell loop so every transfer
/// is sized from `prev` and lands before any cell reads `next` (cell-order independent). Each source sends
/// `gap · D·t/area · friction` to every lower-density, unclaimed, productive neighbour, total capped at
/// half its standing nomads. No-op unless the levers are live and `ctx.grid` matches the world.
pub(super) fn disperse(ctx: &StepCtx, prev: &WorldState, next: &mut WorldState, n_sub: u32) {
    if !active(prev) {
        return;
    }
    let n = prev.n_cells;
    if ctx.grid.n_cells() != n {
        return;
    }
    let years = span_years(prev, ctx.dt, n_sub);
    if years <= 0.0 {
        return;
    }
    let mut targets: Vec<usize> = Vec::new();
    let mut amounts: Vec<f64> = Vec::new();
    for src in 0..n {
        if !is_source(prev, src) {
            continue;
        }
        let n0 = focal_at(prev, src);
        let Ok(coord) = u32::try_from(src) else {
            continue;
        };
        let f = exchange_fraction(
            dispersal_length_m(prev, src),
            generation_years(prev, src),
            years,
            ctx.grid.area(coord),
        );
        targets.clear();
        amounts.clear();
        for &nb in ctx.grid.neighbors(coord) {
            let nb = nb as usize;
            if !link_open(prev, src, nb) {
                continue;
            }
            targets.push(nb);
            amounts.push((n0 - focal_at(prev, nb)) * f * friction(prev, src, nb));
        }
        let available = next_slot_standing(next, src, FOCAL_SLOT);
        cap_outflow(&mut amounts, 0.5 * n0.min(available));
        for (&nb, &amount) in targets.iter().zip(amounts.iter()) {
            move_population_cross(next, (src, FOCAL_SLOT), (nb, FOCAL_SLOT), amount);
        }
    }
}

/// Per-cell nomad growth / absorption. `capacity` is Life's carrying capacity for the cell and
/// `habitability` its habitability factor (V2's analogue of V1 survivability). Returns `true` when
/// nomads own the FOCAL slot here, so Life skips its trophic-consumer block.
pub(super) fn step(
    ctx: &StepCtx,
    prev: &WorldState,
    next: &mut WorldState,
    cell: usize,
    capacity: f64,
    habitability: f64,
    n_sub: u32,
) -> bool {
    match role(prev, cell) {
        Role::Consumer => false,
        Role::Absorb => {
            let people = next_slot_standing(next, cell, FOCAL_SLOT);
            let loss = finite_nonneg(prev.civ_levers.nomad_absorb_loss).min(1.0);
            let dead = people * loss;
            move_population(next, cell, FOCAL_SLOT, DEATH_SLOT, dead);
            move_population(next, cell, FOCAL_SLOT, LIVE_SLOT, people - dead);
            true
        }
        Role::Nomad => {
            let n0 = focal_at(prev, cell);
            let cap = finite_nonneg(prev.civ_levers.nomad_cap_fraction)
                * finite_nonneg(capacity)
                * finite_nonneg(habitability).min(1.0);
            let t_gen = generation_years(prev, cell);
            let years = span_years(prev, ctx.dt, n_sub);
            let n1 = logistic(n0, cap, growth_rate(t_gen), 1.0 / t_gen, years);
            if n1 > n0 {
                let seed = next_slot_standing(next, cell, SEED_SLOT);
                move_population(next, cell, SEED_SLOT, FOCAL_SLOT, (n1 - n0).min(seed));
            } else {
                let here = next_slot_standing(next, cell, FOCAL_SLOT);
                move_population(next, cell, FOCAL_SLOT, DEATH_SLOT, (n0 - n1).min(here));
            }
            true
        }
    }
}

/// The world-level inputs of the nomad cap that are not per-cell (the liquid-solvent band).
pub(crate) struct CapEnv {
    solvent_gated: bool,
    world_solvent: Option<(f64, f64)>,
}

impl CapEnv {
    /// Derive the solvent band from committed temperatures, the same way Life's `advance` does.
    pub(crate) fn of(prev: &WorldState) -> Self {
        let n = prev.n_cells;
        let solvent_gated = prev.hydrosphere > 0.0;
        let world_solvent = if solvent_gated && n > 0 {
            let sum: f64 = (0..n)
                .map(|c| prev.surface_temp.get(c).copied().unwrap_or(0.0))
                .sum();
            #[allow(clippy::cast_precision_loss)]
            crate::climate::world_solvent_band(prev.solvent_id, sum / n as f64)
        } else {
            None
        };
        Self {
            solvent_gated,
            world_solvent,
        }
    }

    /// Nomad cap at `cell` from committed state (Life's capacity formula on `prev.gpp`).
    pub(crate) fn cap(&self, prev: &WorldState, cell: usize) -> f64 {
        let gpp = finite_nonneg(prev.gpp.get(cell).copied().unwrap_or(0.0));
        let temp = prev.surface_temp.get(cell).copied().unwrap_or(0.0);
        let dose = prev.radiation_dose.get(cell).copied().unwrap_or(0.0);
        let traits = prev
            .biosphere
            .get(cell)
            .and_then(|arena| arena.get(LIVE_SLOT))
            .map_or([0.0; N_BINS], |s| s.traits.bins);
        let capacity =
            gpp * CAPACITY_SCALE * trait_fitness(traits, favored_trait_bin(gpp, temp, dose));
        let hab = cell_habitability(temp, self.solvent_gated, self.world_solvent);
        finite_nonneg(prev.civ_levers.nomad_cap_fraction * capacity * hab)
    }
}

/// True when some claimed cell lies fewer than `min_hops` grid hops from `cell` (the cell included).
fn claimed_within(ctx: &StepCtx, prev: &WorldState, cell: usize, min_hops: u32) -> bool {
    let n = prev.n_cells;
    if min_hops == 0 {
        return false;
    }
    let mut seen = vec![false; n];
    let mut frontier = vec![cell];
    if let Some(s) = seen.get_mut(cell) {
        *s = true;
    }
    for depth in 0..min_hops {
        let mut grown = Vec::new();
        for &c in &frontier {
            if cell_claimed(prev, c) {
                return true;
            }
            if depth + 1 == min_hops {
                continue;
            }
            let Ok(coord) = u32::try_from(c) else {
                continue;
            };
            for &nb in ctx.grid.neighbors(coord) {
                let nb = nb as usize;
                if let Some(s) = seen.get_mut(nb) {
                    if !*s {
                        *s = true;
                        grown.push(nb);
                    }
                }
            }
        }
        frontier = grown;
    }
    false
}

/// Outcome of the V1 founding gates at one cell.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Founding {
    /// `1.0` when every gate passes, else `0.0` (multiplies the emergence hazard source).
    pub(crate) gate: f64,
    /// The updated `nomad_sustain_since` stamp for the cell.
    pub(crate) since: u32,
}

/// V1's founding gates on committed state: saturated (FOCAL ≥ `found_cap_frac · cap`) and sustained for
/// `nomad_found_sustain_years`; ≥ 2 neighbours at `found_neighbour_frac` of their own cap; unclaimed and
/// at least `nomad_found_min_hops` from any claimed cell; tech proxy. `None` when the levers are off.
pub(crate) fn founding(
    ctx: &StepCtx,
    prev: &WorldState,
    env: &CapEnv,
    cell: usize,
) -> Option<Founding> {
    if !active(prev) {
        return None;
    }
    let levers = prev.civ_levers;
    let tick = u32::try_from(ctx.macro_tick)
        .unwrap_or(u32::MAX - 1)
        .min(u32::MAX - 1);
    let cap = env.cap(prev, cell);
    let saturated = cap > 0.0
        && mind_bearing(prev, cell)
        && !cell_claimed(prev, cell)
        && focal_at(prev, cell) >= finite_nonneg(levers.nomad_found_cap_frac) * cap;
    let prev_since = prev
        .nomad_sustain_since
        .get(cell)
        .copied()
        .unwrap_or(SINCE_INACTIVE);
    let since = match (saturated, prev_since == SINCE_INACTIVE) {
        (false, _) => SINCE_INACTIVE,
        (true, true) => tick,
        (true, false) => prev_since,
    };
    let closed = Founding { gate: 0.0, since };
    if !saturated {
        return Some(closed);
    }
    let held_years =
        f64::from(tick.saturating_sub(since)) * finite_nonneg(levers.civ_years_per_tick);
    if held_years < finite_nonneg(levers.nomad_found_sustain_years) {
        return Some(closed);
    }
    let Ok(coord) = u32::try_from(cell) else {
        return Some(closed);
    };
    let supporting = ctx
        .grid
        .neighbors(coord)
        .iter()
        .map(|&nb| nb as usize)
        .filter(|&nb| nb < prev.n_cells)
        .filter(|&nb| {
            let nb_cap = env.cap(prev, nb);
            nb_cap > 0.0
                && focal_at(prev, nb) >= finite_nonneg(levers.nomad_found_neighbour_frac) * nb_cap
        })
        .count();
    if supporting < FOUND_MIN_NEIGHBOURS {
        return Some(closed);
    }
    let tech = finite_nonneg(
        prev.manipulator_capability
            .get(cell)
            .copied()
            .unwrap_or(0.0),
    )
    .max(finite_nonneg(
        prev.complexity.get(cell).copied().unwrap_or(0.0),
    ));
    if tech < FOUND_TECH_FLOOR {
        return Some(closed);
    }
    if claimed_within(ctx, prev, cell, levers.nomad_found_min_hops) {
        return Some(closed);
    }
    Some(Founding { gate: 1.0, since })
}

/// Mind travels with people: a mindless cell receiving nomads takes the mind type of the lowest-index
/// neighbour whose nomads disperse into it. Fires on the first fine sub-step only, so the spread is one
/// hop per macro tick whatever `n_sub` is. `None` when the levers are off or nothing qualifies.
pub(crate) fn inherited_mind(ctx: &StepCtx, prev: &WorldState, cell: usize) -> Option<MindType> {
    if !active(prev)
        || ctx.sub_step_coord != 0
        || ctx.grid.n_cells() != prev.n_cells
        || focal_at(prev, cell) < PRESENCE_EPSILON
    {
        return None;
    }
    let coord = u32::try_from(cell).ok()?;
    ctx.grid
        .neighbors(coord)
        .iter()
        .map(|&nb| nb as usize)
        .filter(|&nb| is_source(prev, nb) && link_open(prev, nb, cell))
        .min()
        .and_then(|nb| prev.mind_type.get(nb).copied())
}

#[cfg(test)]
#[allow(clippy::float_cmp, clippy::expect_used, clippy::cast_precision_loss)]
mod tests {
    use super::*;
    use ages_engine::{step_with_grid, Grid, RunCtx};
    use ages_schedule::{EpochClass, Schedule};
    use ages_world::{CivDetailLevers, K};

    fn levers() -> CivDetailLevers {
        CivDetailLevers {
            civ_years_per_tick: 10.0,
            nomad_cap_fraction: 0.5,
            nomad_dispersal_km: 30.0,
            nomad_found_cap_frac: 0.8,
            nomad_found_neighbour_frac: 0.3,
            nomad_found_min_hops: 4,
            nomad_found_sustain_years: 5.0,
            nomad_absorb_loss: 0.15,
            ..CivDetailLevers::NEUTRAL
        }
    }

    /// Every cell productive, mind-bearing, with a large SEED reservoir.
    fn world(n: usize, focal: f64) -> WorldState {
        let mut ws = WorldState::with_dims(n, 0);
        ws.civ_levers = levers();
        for c in 0..n {
            ws.surface_temp[c] = 1.5;
            ws.radiation_dose[c] = 0.1;
            ws.gpp[c] = 0.5;
            ws.complexity[c] = 0.8;
            ws.mind_type[c] = MindType::Solitary;
            ws.seed_lineage_population(c, SEED_SLOT, 1000.0);
            ws.seed_lineage_population(c, FOCAL_SLOT, focal);
        }
        ws
    }

    fn ctx(grid: &Grid, tick: u64, dt: f64) -> StepCtx<'_> {
        StepCtx {
            seed: 7,
            draw_schema_version: 1,
            macro_tick: tick,
            sub_step_coord: 0,
            dt,
            grid,
        }
    }

    fn slot(ws: &WorldState, cell: usize, s: usize) -> f64 {
        ws.lineage_population()[cell]
            .get(s)
            .map_or(0.0, ages_world::Stock::value)
    }

    fn total(ws: &WorldState) -> f64 {
        (0..ws.n_cells)
            .flat_map(|c| (0..K).map(move |s| (c, s)))
            .map(|(c, s)| slot(ws, c, s))
            .sum()
    }

    fn run(ws: &WorldState, grid: &Grid, ticks: u64, n_sub: u32) -> WorldState {
        let set = super::super::engine_set().expect("life registers");
        let sched = Schedule {
            dt_macro: 1.0,
            n_sub,
            epoch: EpochClass::BiosphericQuiescent,
        };
        let mut w = ws.clone();
        for t in 0..ticks {
            let rc = RunCtx {
                seed: 7,
                draw_schema_version: 1,
                macro_tick: t + 1,
            };
            w = step_with_grid(&w, &sched, &set, rc, grid)
                .expect("step closes")
                .0;
        }
        w
    }

    #[test]
    fn logistic_is_exact_under_substep_refinement() {
        let (n0, cap, r, years) = (0.3, 12.0, 0.04, 250.0);
        let whole = logistic(n0, cap, r, 0.04, years);
        for parts in [4_u32, 16] {
            let mut n = n0;
            for _ in 0..parts {
                n = logistic(n, cap, r, 0.04, years / f64::from(parts));
            }
            assert!((n - whole).abs() <= 1e-9 * whole, "{parts}: {n} vs {whole}");
        }
        assert!(whole > n0 && whole < cap);
        assert!(logistic(20.0, cap, r, 0.04, years) > cap);
        assert!(logistic(20.0, cap, r, 0.04, years) < 20.0);
        assert!(logistic(5.0, 0.0, r, 0.04, years) < 5.0);
        assert_eq!(logistic(0.0, cap, r, 0.04, years), 0.0);
    }

    #[test]
    fn nomad_step_is_substep_invariant() {
        let grid = Grid::new(1, 1.0);
        let refine = |start: f64, parts: u32| {
            let mut ws = world(1, start);
            for _ in 0..parts {
                let mut next = ws.clone();
                step(
                    &ctx(&grid, 1, 3.0 / f64::from(parts)),
                    &ws,
                    &mut next,
                    0,
                    20.0,
                    1.0,
                    1,
                );
                ws = next;
            }
            (slot(&ws, 0, FOCAL_SLOT), total(&ws))
        };
        for start in [0.5, 25.0] {
            let (whole, mass) = refine(start, 1);
            assert!(whole != start);
            for parts in [4, 16] {
                let (fine, fine_mass) = refine(start, parts);
                assert!(
                    (fine - whole).abs() <= 1e-9 * whole,
                    "{start}: {fine} vs {whole}"
                );
                assert!((fine_mass - mass).abs() <= 1e-9 * mass);
            }
        }
    }

    /// Through the real host, which hands every fine firing `dt = dt_macro`: one macro tick at
    /// `n_sub` = 1 / 4 / 16 must leave the same nomad total. Growth and decay are exact; dispersal is a
    /// first-order operator split, so with it on the residual is O(exchange fraction ≈ 1e-6).
    #[test]
    fn nomads_are_invariant_to_host_n_sub() {
        let grid = Grid::new(24, 6.371e6);
        let mut ws = world(24, 0.0);
        for c in 0..24 {
            ws.seed_lineage_population(c, FOCAL_SLOT, 0.2 + (c % 5) as f64);
        }
        ws.seed_lineage_population(7, FOCAL_SLOT, 60.0);
        // Keep the producer from recruiting so Life's capacity (trait fitness) stays fixed.
        ws.abiogenesis_rate = 1e-12;
        let focal = |w: &WorldState| (0..24).map(|c| slot(w, c, FOCAL_SLOT)).sum::<f64>();
        for (km, tol) in [(0.0, 1e-9), (30.0, 1e-5)] {
            ws.civ_levers.nomad_dispersal_km = km;
            let base = focal(&run(&ws, &grid, 1, 1));
            assert!((base - focal(&ws)).abs() > 1e-3, "nomads moved");
            for n_sub in [4, 16] {
                let got = focal(&run(&ws, &grid, 1, n_sub));
                assert!(
                    (got - base).abs() <= tol * base,
                    "km {km} n_sub {n_sub}: {got} vs {base}"
                );
            }
        }
    }

    #[test]
    fn growth_rate_never_exceeds_two_per_generation() {
        for t_gen in [0.1, 1.0, 12.5, 25.0, 50.0] {
            let r = growth_rate(t_gen);
            assert!(r > 0.0 && r <= 2.0 / t_gen);
            let years = 1e-3;
            let n1 = logistic(1.0, 1e12, r, 0.0, years);
            assert!((n1 - 1.0) / years <= 2.0 / t_gen * (1.0 + 1e-6));
        }
        assert_eq!(growth_rate(0.0), 0.0);
    }

    #[test]
    fn dispersal_outflow_capped_at_half_standing() {
        let grid = Grid::new(16, 1.0);
        let mut ws = world(16, 0.0);
        ws.seed_lineage_population(5, FOCAL_SLOT, 40.0);
        let mut next = ws.clone();
        disperse(&ctx(&grid, 1, 1.0), &ws, &mut next, 1);
        assert!((slot(&next, 5, FOCAL_SLOT) - 20.0).abs() < 1e-9);
        let spread: f64 = grid
            .neighbors(5)
            .iter()
            .map(|&nb| slot(&next, nb as usize, FOCAL_SLOT))
            .sum();
        assert!((spread - 20.0).abs() < 1e-9);
    }

    #[test]
    fn dispersal_conserves_and_never_takes_more_than_half() {
        let grid = Grid::new(32, 6.371e3);
        let mut ws = world(32, 0.0);
        for c in 0..32 {
            ws.seed_lineage_population(c, FOCAL_SLOT, ((c * 7) % 11) as f64);
            ws.orography[c] = (c % 3) as f64 * 0.1;
        }
        let mut next = ws.clone();
        disperse(&ctx(&grid, 1, 1.0), &ws, &mut next, 1);
        let before: f64 = (0..32).map(|c| slot(&ws, c, FOCAL_SLOT)).sum();
        let after: f64 = (0..32).map(|c| slot(&next, c, FOCAL_SLOT)).sum();
        assert!((before - after).abs() < 1e-9);
        assert!((0..32).any(|c| slot(&next, c, FOCAL_SLOT) != slot(&ws, c, FOCAL_SLOT)));
        for c in 0..32 {
            assert!(slot(&next, c, FOCAL_SLOT) >= 0.5 * slot(&ws, c, FOCAL_SLOT) - 1e-12);
            assert_eq!(slot(&next, c, SEED_SLOT), slot(&ws, c, SEED_SLOT));
        }
    }

    #[test]
    fn population_closes_with_dispersal_on() {
        let grid = Grid::new(24, 6.371e3);
        let mut ws = world(24, 0.0);
        ws.seed_lineage_population(3, FOCAL_SLOT, 5.0);
        ws.seed_lineage_population(17, FOCAL_SLOT, 2.0);
        let start = total(&ws);
        let end_state = run(&ws, &grid, 20, 4);
        assert!((total(&end_state) - start).abs() <= 1e-9 * start);
        for c in 0..24 {
            for s in 0..K {
                assert!(slot(&end_state, c, s) >= 0.0, "cell {c} slot {s}");
            }
        }
        let occupied = (0..24)
            .filter(|&c| slot(&end_state, c, FOCAL_SLOT) > PRESENCE_EPSILON)
            .count();
        assert!(occupied > 2, "nomads spread to {occupied} cells");
    }

    /// 1-D chain driven by the module's own growth and exchange kernels: front speed ≈ 2√(rD).
    #[test]
    fn wave_front_speed_matches_fisher() {
        let (t_gen, length, spacing, dt) = (1.0, 2.0, 0.5, 0.02);
        let rate = growth_rate(t_gen);
        let diffusivity = length * length / (4.0 * t_gen);
        let frac = exchange_fraction(length, t_gen, dt, spacing * spacing);
        let cells = 400;
        let mut pop = vec![0.0; cells];
        pop[0] = 1.0;
        let front = |p: &[f64]| p.iter().rposition(|&x| x >= 0.5).unwrap_or(0) as f64 * spacing;
        let mut time = 0.0;
        let mut samples = Vec::new();
        while time < 60.0 {
            let grown: Vec<f64> = pop
                .iter()
                .map(|&x| logistic(x, 1.0, rate, 0.0, dt))
                .collect();
            let mut delta = vec![0.0; cells];
            for src in 0..cells {
                let out: Vec<usize> = [src.wrapping_sub(1), src + 1]
                    .into_iter()
                    .filter(|&dst| dst < cells && pop[src] > pop[dst])
                    .collect();
                let mut amounts: Vec<f64> = out
                    .iter()
                    .map(|&dst| (pop[src] - pop[dst]) * frac)
                    .collect();
                cap_outflow(&mut amounts, 0.5 * pop[src]);
                for (&dst, amount) in out.iter().zip(amounts) {
                    delta[src] -= amount;
                    delta[dst] += amount;
                }
            }
            for (p, (g, d)) in pop.iter_mut().zip(grown.iter().zip(&delta)) {
                *p = g + d;
            }
            time += dt;
            samples.push((time, front(&pop)));
        }
        let (t1, x1) = samples[samples.len() / 2];
        let (t2, x2) = samples[samples.len() - 1];
        let speed = (x2 - x1) / (t2 - t1);
        let fisher = 2.0 * (rate * diffusivity).sqrt();
        assert!(
            (speed - fisher).abs() <= 0.1 * fisher,
            "speed {speed} vs {fisher}"
        );
    }

    fn found_world() -> (Grid, WorldState, usize) {
        let grid = Grid::new(64, 1.0);
        let mut ws = world(64, 0.0);
        let env = CapEnv::of(&ws);
        for c in 0..64 {
            let cap = env.cap(&ws, c);
            ws.seed_lineage_population(c, FOCAL_SLOT, cap);
        }
        ws.nomad_sustain_since = vec![0; 64];
        (grid, ws, 30)
    }

    fn gate(grid: &Grid, ws: &WorldState, cell: usize) -> Founding {
        founding(&ctx(grid, 10, 1.0), ws, &CapEnv::of(ws), cell).expect("levers on")
    }

    fn hops(grid: &Grid, from: usize, n: usize) -> Vec<u32> {
        let mut d = vec![u32::MAX; n];
        d[from] = 0;
        let mut q = std::collections::VecDeque::from([from]);
        while let Some(c) = q.pop_front() {
            for &nb in grid.neighbors(u32::try_from(c).unwrap_or(0)) {
                let nb = nb as usize;
                if d[nb] == u32::MAX {
                    d[nb] = d[c] + 1;
                    q.push_back(nb);
                }
            }
        }
        d
    }

    #[test]
    fn founding_gates_pass_and_each_fails() {
        let (grid, ws, cell) = found_world();
        let open = Founding {
            gate: 1.0,
            since: 0,
        };
        assert_eq!(gate(&grid, &ws, cell), open);

        let mut low = ws.clone();
        low.seed_lineage_population(cell, FOCAL_SLOT, 0.5 * CapEnv::of(&ws).cap(&ws, cell));
        let reset = Founding {
            gate: 0.0,
            since: SINCE_INACTIVE,
        };
        assert_eq!(gate(&grid, &low, cell), reset);

        let mut fresh = ws.clone();
        fresh.nomad_sustain_since[cell] = SINCE_INACTIVE;
        let stamped = Founding {
            gate: 0.0,
            since: 10,
        };
        assert_eq!(gate(&grid, &fresh, cell), stamped);

        let mut lonely = ws.clone();
        for &nb in grid.neighbors(u32::try_from(cell).unwrap_or(0)) {
            lonely.seed_lineage_population(nb as usize, FOCAL_SLOT, 0.0);
        }
        assert_eq!(gate(&grid, &lonely, cell).gate, 0.0);

        let mut primitive = ws.clone();
        primitive.complexity[cell] = 0.1;
        primitive.manipulator_capability[cell] = 0.1;
        assert_eq!(gate(&grid, &primitive, cell).gate, 0.0);

        let mut mindless = ws.clone();
        mindless.mind_type[cell] = MindType::None;
        assert_eq!(gate(&grid, &mindless, cell).gate, 0.0);

        let dist = hops(&grid, cell, 64);
        let near = (0..64).find(|&c| dist[c] == 2).expect("a cell 2 hops away");
        let mut crowded = ws.clone();
        crowded.emerge_civilization(near).expect("room for a civ");
        assert_eq!(gate(&grid, &crowded, cell).gate, 0.0);
        let far = (0..64)
            .find(|&c| dist[c] >= 4 && dist[c] != u32::MAX)
            .expect("a cell 4 hops away");
        let mut distant = ws.clone();
        distant.emerge_civilization(far).expect("room for a civ");
        assert_eq!(gate(&grid, &distant, cell).gate, 1.0);

        let mut claimed = ws.clone();
        claimed.emerge_civilization(cell).expect("room for a civ");
        assert_eq!(gate(&grid, &claimed, cell).gate, 0.0);
    }

    #[test]
    fn absorption_splits_85_15() {
        let grid = Grid::new(4, 1.0);
        let mut ws = world(4, 100.0);
        ws.emerge_civilization(1).expect("room for a civ");
        let mut next = ws.clone();
        assert!(step(&ctx(&grid, 1, 1.0), &ws, &mut next, 1, 10.0, 1.0, 1));
        assert_eq!(slot(&next, 1, FOCAL_SLOT), 0.0);
        assert!((slot(&next, 1, LIVE_SLOT) - slot(&ws, 1, LIVE_SLOT) - 85.0).abs() < 1e-9);
        assert!((slot(&next, 1, DEATH_SLOT) - slot(&ws, 1, DEATH_SLOT) - 15.0).abs() < 1e-9);
        assert!((total(&next) - total(&ws)).abs() < 1e-9);
    }

    #[test]
    fn mind_follows_nomads_lowest_neighbour_wins() {
        let grid = Grid::new(16, 1.0);
        let mut ws = world(16, 0.0);
        let cell = 6;
        let nbs: Vec<usize> = grid.neighbors(6).iter().map(|&n| n as usize).collect();
        for c in 0..16 {
            ws.mind_type[c] = MindType::None;
        }
        let lo = *nbs.iter().min().expect("neighbours");
        let hi = *nbs.iter().max().expect("neighbours");
        ws.mind_type[lo] = MindType::Hive;
        ws.mind_type[hi] = MindType::Diffuse;
        let c = ctx(&grid, 1, 1.0);
        assert_eq!(inherited_mind(&c, &ws, cell), None, "no nomads, no mind");
        ws.seed_lineage_population(cell, FOCAL_SLOT, 1.0);
        assert_eq!(
            inherited_mind(&c, &ws, cell),
            None,
            "consumer FOCAL with no nomad gradient does not inherit"
        );
        ws.seed_lineage_population(hi, FOCAL_SLOT, 5.0);
        assert_eq!(inherited_mind(&c, &ws, cell), Some(MindType::Diffuse));
        ws.seed_lineage_population(lo, FOCAL_SLOT, 5.0);
        assert_eq!(inherited_mind(&c, &ws, cell), Some(MindType::Hive));
        let later = StepCtx {
            sub_step_coord: 1 << 30,
            ..c
        };
        assert_eq!(
            inherited_mind(&later, &ws, cell),
            None,
            "one hop per macro tick"
        );
        ws.civ_levers = CivDetailLevers::NEUTRAL;
        assert_eq!(inherited_mind(&c, &ws, cell), None);
    }

    #[test]
    fn neutral_levers_are_byte_identical() {
        let grid = Grid::new(24, 6.371e3);
        let mut on = world(24, 3.0);
        on.civ_levers.nomad_cap_fraction = 0.0;
        let mut off = on.clone();
        off.civ_levers = CivDetailLevers::NEUTRAL;
        let a = run(&on, &grid, 8, 2);
        let mut b = run(&off, &grid, 8, 2);
        b.civ_levers = a.civ_levers;
        assert!(a == b, "cap fraction 0 disables every nomad path");
        let c = ctx(&grid, 1, 1.0);
        let mut next = off.clone();
        disperse(&c, &off, &mut next, 1);
        assert!(!step(&c, &off, &mut next, 0, 10.0, 1.0, 1));
        assert!(next == off);
        assert!(founding(&c, &off, &CapEnv::of(&off), 0).is_none());
    }
}
