//! Continuous civ cohesion (V1 civ-detail port, D-136). [`WorldState::civ_cohesion`] is authoritative;
//! it drifts toward a V1 target (sprawl penalty `cells / cohesion_size_penalty_cells`, food, dogmatism,
//! literacy, tools) at `cohesion_drift_rate` per civ-year, and the [`ages_world::CivState::cohesion`]
//! band is derived from it so every band reader is untouched.

use ages_engine::StepCtx;
use ages_numerics::accumulate;
use ages_world::{CivBand, CivPhase, MetabolicTempo, WorldState, DOGMATISM_ACCUMULATOR_MAX};

use super::{
    arena_idx, band_rank, civ_tech_breadth, home_cell, home_resource, standing_at,
    CIV_ELITE_THRESHOLD, DEFICIT_THRESHOLD, SURPLUS_THRESHOLD,
};

/// Lower edge of the Nascent band (below it the derived band is `None`; also V1's civil-war floor).
pub(super) const NASCENT_FLOOR: f64 = 0.10;
/// Lower edge of the Developed band (V1's breakaway trigger).
pub(super) const DEVELOPED_FLOOR: f64 = 0.35;
/// Lower edge of the Advanced band.
pub(super) const ADVANCED_FLOOR: f64 = 0.70;
/// V1 founding cohesion (`Civilization::new` starts a unified populace at 1.0).
const COHESION_FOUNDING: f64 = 1.0;
/// V1 food-crisis threshold; also where [`food_security`] places the Deficit edge.
pub(super) const FOOD_CRISIS_SECURITY: f64 = 0.3;
/// Food security below this pulls the target down by `FOOD_PENALTY_GAIN · (1 − security)` (V1).
const FOOD_PENALTY_EDGE: f64 = 0.5;
const FOOD_PENALTY_GAIN: f64 = 0.5;
const DOGMA_BONUS_GAIN: f64 = 0.2;
const LITERACY_BONUS_GAIN: f64 = 0.2;
/// V1 caps the tool cohesion bonus at +0.40.
const TOOL_BONUS_MAX: f64 = 0.4;
/// Tech breadth at which literacy reaches 0.5 (V1's `x / (1 + x)` literacy squash).
const LITERACY_BREADTH_HALF: f64 = 4.0;

/// True when the continuous-cohesion path owns the band (the lever is on).
pub(super) fn enabled(ws: &WorldState) -> bool {
    ws.civ_levers.cohesion_drift_rate > 0.0
}

/// The cohesion band a scalar falls in (`None <0.10 ≤ Nascent <0.35 ≤ Developed <0.70 ≤ Advanced`).
pub(super) fn band_of(c: f64) -> CivBand {
    if c >= ADVANCED_FLOOR {
        CivBand::Advanced
    } else if c >= DEVELOPED_FLOOR {
        CivBand::Developed
    } else if c >= NASCENT_FLOOR {
        CivBand::Nascent
    } else {
        CivBand::None
    }
}

/// The `[lo, hi)` scalar interval a band covers.
fn band_interval(b: CivBand) -> (f64, f64) {
    match b {
        CivBand::None => (0.0, NASCENT_FLOOR),
        CivBand::Nascent => (NASCENT_FLOOR, DEVELOPED_FLOOR),
        CivBand::Developed => (DEVELOPED_FLOOR, ADVANCED_FLOOR),
        CivBand::Advanced => (ADVANCED_FLOOR, 1.0),
    }
}

/// Move `c` the least distance needed to sit inside band `b`.
fn clamp_into(c: f64, b: CivBand) -> f64 {
    let (lo, hi) = band_interval(b);
    if matches!(b, CivBand::Advanced) {
        c.clamp(lo, hi)
    } else {
        c.clamp(lo, hi.next_down())
    }
}

fn clamp01(x: f64) -> f64 {
    if x.is_finite() {
        x.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Continuous food security in `[0, 1]` from the committed home resource. Piecewise linear so the V1
/// crisis floor (0.3) lands exactly on V2's Deficit edge and full security on the Surplus edge — the
/// discrete `resource_status` and the continuous V1 reading agree at the thresholds.
pub(super) fn food_security(home: f64) -> f64 {
    if !home.is_finite() || home <= 0.0 {
        return 0.0;
    }
    if home < DEFICIT_THRESHOLD {
        FOOD_CRISIS_SECURITY * home / DEFICIT_THRESHOLD
    } else {
        let span = (SURPLUS_THRESHOLD - DEFICIT_THRESHOLD).max(f64::MIN_POSITIVE);
        let above = ((home - DEFICIT_THRESHOLD) / span).min(1.0);
        FOOD_CRISIS_SECURITY + (1.0 - FOOD_CRISIS_SECURITY) * above
    }
}

/// The civ's territory: claimed-cell count (`influence > 0`) and the standing live population summed
/// over those cells. Ascending cell order.
pub(super) fn territory(prev: &WorldState, civ: usize) -> (usize, f64) {
    let (n_cells, n_civ) = (prev.n_cells, prev.n_civ);
    let mut cells = 0usize;
    let mut pop = 0.0f64;
    for cell in 0..n_cells {
        let claimed = arena_idx(cell, civ, n_cells, n_civ)
            .and_then(|i| prev.influence.get(i).copied())
            .unwrap_or(0)
            > 0;
        if claimed {
            cells += 1;
            pop += standing_at(prev, cell);
        }
    }
    (cells, pop)
}

/// Dogmatism in `[0, 1]`: the Belief engine's leaky accumulator at the civ's home cell.
pub(super) fn dogmatism(prev: &WorldState, civ: usize) -> f64 {
    let Some(cell) = home_cell(&prev.civ_home_cell, civ, prev.n_cells) else {
        return 0.0;
    };
    arena_idx(cell, civ, prev.n_cells, prev.n_civ)
        .and_then(|i| prev.dogmatism_accumulator.get(i).copied())
        .map_or(0.0, |a| f64::from(a) / f64::from(DOGMATISM_ACCUMULATOR_MAX))
}

/// V1's metabolism multiplier from the home cell's metabolic tempo: a slow chemistry runs societal
/// change at half pace (drift ×0.5, streaks ×2); every other tempo is the baseline.
pub(super) fn tempo(prev: &WorldState, civ: usize) -> f64 {
    let slow = home_cell(&prev.civ_home_cell, civ, prev.n_cells)
        .and_then(|cell| prev.metabolic_tempo.get(cell))
        .is_some_and(|t| matches!(t, MetabolicTempo::Slow));
    if slow {
        0.5
    } else {
        1.0
    }
}

/// The V1 cohesion equilibrium `clamp01(1 − cells/penalty − food + dogma + literacy + tools)`.
/// Literacy is squashed tech breadth; the tool bonus is the institutions band (law, canon and
/// administration are what V1's binding tools model).
fn target(prev: &WorldState, civ: usize) -> f64 {
    let penalty_cells = prev.civ_levers.cohesion_size_penalty_cells;
    let (cells, _) = territory(prev, civ);
    let size_penalty = if penalty_cells > 0.0 {
        f64::from(u32::try_from(cells).unwrap_or(u32::MAX)) / penalty_cells
    } else {
        0.0
    };
    let security = food_security(home_resource(prev, civ));
    let food_penalty = if security < FOOD_PENALTY_EDGE {
        FOOD_PENALTY_GAIN * (1.0 - security)
    } else {
        0.0
    };
    let breadth = f64::from(civ_tech_breadth(prev, civ, prev.n_cells, prev.n_civ));
    let literacy = breadth / (breadth + LITERACY_BREADTH_HALF);
    let institutions = prev
        .civ_state
        .get(civ)
        .map_or(0, |s| band_rank(s.institutions));
    let tool_bonus =
        TOOL_BONUS_MAX * f64::from(institutions) / f64::from(band_rank(CivBand::Advanced));
    clamp01(
        1.0 - size_penalty - food_penalty
            + DOGMA_BONUS_GAIN * dogmatism(prev, civ)
            + LITERACY_BONUS_GAIN * literacy
            + tool_bonus,
    )
}

/// Drift each civ's `civ_cohesion` toward its target and re-derive its cohesion band. Reads `prev`,
/// writes `next`, ascending civ order. Inert at the neutral levers.
///
/// Each firing integrates `civ_years_per_tick · dt / n_sub` civ-years through the closed-form
/// [`accumulate`] (`dc/dt = λ(target − c)`), so with a steady target the macro tick's drift is
/// independent of the sub-step split (AC-MR-00).
pub(super) fn drift(ctx: &StepCtx, prev: &WorldState, next: &mut WorldState, n_sub: u32) {
    if !enabled(prev) {
        return;
    }
    let levers = prev.civ_levers;
    let dt = if ctx.dt.is_finite() {
        ctx.dt.max(0.0)
    } else {
        0.0
    };
    let years = levers.civ_years_per_tick.max(0.0) * dt / f64::from(n_sub.max(1));
    for civ in 0..prev.n_civ.min(prev.civ_state.len()) {
        let (Some(committed), Some(now)) = (prev.civ_state.get(civ), next.civ_state.get(civ))
        else {
            continue;
        };
        if !matches!(now.phase, CivPhase::Rising | CivPhase::Mature) {
            continue;
        }
        let prev_c = prev.civ_cohesion.get(civ).copied().unwrap_or(0.0);
        let c0 = if matches!(committed.phase, CivPhase::Dormant) {
            // A slot pre-seeded before activation (e.g. a breakaway child) keeps its value.
            if prev_c > 0.0 {
                clamp01(prev_c)
            } else {
                COHESION_FOUNDING
            }
        } else if band_of(prev_c) == committed.cohesion {
            prev_c
        } else {
            // The band was written outside this path (a fixture, or a band-only writer): honour it with
            // the smallest scalar move.
            clamp_into(prev_c, committed.cohesion)
        };
        let lambda = levers.cohesion_drift_rate * tempo(prev, civ);
        let goal = target(prev, civ);
        let mut c = clamp01(accumulate(c0, lambda, lambda * goal, years));
        // Elite overproduction caps cohesion inside the Nascent band (the scalar form of the band cap).
        if next.civ_elite.get(civ).copied().unwrap_or(0) >= CIV_ELITE_THRESHOLD {
            c = c.min(DEVELOPED_FLOOR.next_down());
        }
        if let Some(slot) = next.civ_cohesion.get_mut(civ) {
            *slot = c;
        }
        if let Some(s) = next.civ_state.get_mut(civ) {
            s.cohesion = band_of(c);
        }
    }
}

/// The war-casualty cohesion cost on a losing civ. Lever off: one band down (the #38 rule). Lever on:
/// the scalar drops to just below its band's lower edge — the same one-band loss, expressed on the
/// authoritative scalar — and the band is re-derived.
pub(super) fn war_loss(next: &mut WorldState, civ: usize) {
    if !enabled(next) {
        if let Some(slot) = next.civ_state.get_mut(civ) {
            slot.cohesion = super::band_down(slot.cohesion);
        }
        return;
    }
    let (Some(c), Some(band)) = (
        next.civ_cohesion.get(civ).copied(),
        next.civ_state.get(civ).map(|s| s.cohesion),
    ) else {
        return;
    };
    let c = clamp_into(c, band);
    let (lo, _) = band_interval(band);
    let lowered = if lo > 0.0 { c.min(lo.next_down()) } else { c };
    if let Some(slot) = next.civ_cohesion.get_mut(civ) {
        *slot = lowered;
    }
    if let Some(slot) = next.civ_state.get_mut(civ) {
        slot.cohesion = band_of(lowered);
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;
    use ages_engine::Grid;
    use ages_world::CivState;

    fn ctx(grid: &Grid, dt: f64) -> StepCtx<'_> {
        StepCtx {
            seed: 7,
            draw_schema_version: 1,
            macro_tick: 3,
            sub_step_coord: 0,
            dt,
            grid,
        }
    }

    /// One Rising civ, no territory and an empty home cell: food security 0, so the target is exactly
    /// `1 − 0.5·(1 − 0) = 0.5` (no dogma, literacy or institutions).
    fn world(c: f64) -> WorldState {
        let mut ws = WorldState::with_dims(2, 1);
        ws.civ_levers.cohesion_drift_rate = 0.06;
        ws.civ_levers.cohesion_size_penalty_cells = 90.0;
        ws.civ_levers.civ_years_per_tick = 10.0;
        ws.civ_cohesion[0] = c;
        ws.civ_state[0] = CivState {
            phase: CivPhase::Rising,
            cohesion: band_of(c),
            ..CivState::EMPTY
        };
        ws
    }

    #[test]
    fn band_edges() {
        assert_eq!(band_of(0.0), CivBand::None);
        assert_eq!(band_of(NASCENT_FLOOR.next_down()), CivBand::None);
        assert_eq!(band_of(NASCENT_FLOOR), CivBand::Nascent);
        assert_eq!(band_of(DEVELOPED_FLOOR.next_down()), CivBand::Nascent);
        assert_eq!(band_of(DEVELOPED_FLOOR), CivBand::Developed);
        assert_eq!(band_of(ADVANCED_FLOOR.next_down()), CivBand::Developed);
        assert_eq!(band_of(ADVANCED_FLOOR), CivBand::Advanced);
        assert_eq!(band_of(1.0), CivBand::Advanced);
    }

    #[test]
    fn food_security_meets_resource_status_edges() {
        assert_eq!(food_security(0.0), 0.0);
        assert_eq!(food_security(DEFICIT_THRESHOLD), FOOD_CRISIS_SECURITY);
        assert_eq!(food_security(SURPLUS_THRESHOLD), 1.0);
        assert_eq!(food_security(f64::NAN), 0.0);
    }

    #[test]
    fn drift_converges_monotonically_toward_target() {
        let grid = Grid::new(8, 1.0);
        let mut prev = world(0.95);
        let mut last = 0.95;
        for _ in 0..60 {
            let mut next = prev.clone();
            drift(&ctx(&grid, 1.0), &prev, &mut next, 1);
            let c = next.civ_cohesion[0];
            assert!(
                c <= last && c >= 0.5,
                "moves toward 0.5 without overshoot: {c}"
            );
            assert_eq!(next.civ_state[0].cohesion, band_of(c));
            last = c;
            prev = next;
        }
        assert!((last - 0.5).abs() < 1e-9, "converged to the target: {last}");
    }

    #[test]
    fn drift_is_sub_step_invariant() {
        let grid = Grid::new(8, 1.0);
        let start = world(0.95);
        let mut one = start.clone();
        drift(&ctx(&grid, 1.0), &start, &mut one, 1);
        let mut half = start.clone();
        drift(&ctx(&grid, 1.0), &start, &mut half, 2);
        let mut two = half.clone();
        drift(&ctx(&grid, 1.0), &half, &mut two, 2);
        let tol = 4.0 * f64::EPSILON;
        assert!(
            (one.civ_cohesion[0] - two.civ_cohesion[0]).abs() <= tol,
            "n_sub=1 {} vs n_sub=2 {}",
            one.civ_cohesion[0],
            two.civ_cohesion[0]
        );
        assert!(one.civ_cohesion[0] < 0.9, "non-vacuous: the step moved");
    }

    #[test]
    fn neutral_lever_is_a_no_op() {
        let grid = Grid::new(8, 1.0);
        let mut prev = world(0.95);
        prev.civ_levers.cohesion_drift_rate = 0.0;
        let mut next = prev.clone();
        drift(&ctx(&grid, 1.0), &prev, &mut next, 1);
        assert_eq!(next, prev);
        war_loss(&mut next, 0);
        assert_eq!(next.civ_state[0].cohesion, CivBand::Developed);
        assert_eq!(next.civ_cohesion[0], 0.95, "lever off: only the band moves");
    }

    #[test]
    fn activation_founds_at_one_and_keeps_a_preset_value() {
        let grid = Grid::new(8, 1.0);
        let mut prev = world(0.0);
        prev.civ_state[0].phase = CivPhase::Dormant;
        let mut next = prev.clone();
        next.civ_state[0].phase = CivPhase::Rising;
        let mut fresh = next.clone();
        drift(&ctx(&grid, 0.0), &prev, &mut fresh, 1);
        assert_eq!(fresh.civ_cohesion[0], COHESION_FOUNDING);
        assert_eq!(fresh.civ_state[0].cohesion, CivBand::Advanced);

        prev.civ_cohesion[0] = 0.85;
        let mut preset = next.clone();
        drift(&ctx(&grid, 0.0), &prev, &mut preset, 1);
        assert_eq!(preset.civ_cohesion[0], 0.85);
    }

    #[test]
    fn a_band_written_elsewhere_reseeds_the_scalar_into_that_band() {
        let grid = Grid::new(8, 1.0);
        let mut prev = world(0.0);
        prev.civ_state[0].cohesion = CivBand::Developed;
        let mut next = prev.clone();
        drift(&ctx(&grid, 0.0), &prev, &mut next, 1);
        assert_eq!(next.civ_cohesion[0], DEVELOPED_FLOOR);
        assert_eq!(next.civ_state[0].cohesion, CivBand::Developed);
    }

    #[test]
    fn elite_overproduction_caps_inside_nascent() {
        let grid = Grid::new(8, 1.0);
        let prev = world(0.95);
        let mut next = prev.clone();
        next.civ_elite[0] = CIV_ELITE_THRESHOLD;
        drift(&ctx(&grid, 1.0), &prev, &mut next, 1);
        assert_eq!(next.civ_cohesion[0], DEVELOPED_FLOOR.next_down());
        assert_eq!(next.civ_state[0].cohesion, CivBand::Nascent);
    }

    #[test]
    fn war_loss_is_one_band_on_the_scalar() {
        let mut ws = world(0.95);
        war_loss(&mut ws, 0);
        assert_eq!(ws.civ_cohesion[0], ADVANCED_FLOOR.next_down());
        assert_eq!(ws.civ_state[0].cohesion, CivBand::Developed);
        war_loss(&mut ws, 0);
        assert_eq!(ws.civ_state[0].cohesion, CivBand::Nascent);
        war_loss(&mut ws, 0);
        war_loss(&mut ws, 0);
        assert_eq!(ws.civ_state[0].cohesion, CivBand::None, "None is the floor");
    }
}
