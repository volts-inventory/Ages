//! Named collapse reasons (V1 civ-detail port, D-136). Per-civ [`ages_world::CivClock`] since-stamps
//! track FoodCrisis, KnowledgePlateau, CulturalLock, TerritoryTooSmall, CivilWar and Depopulation
//! streaks; a streak past its `collapse_*_years` lever (converted via `civ_years_per_tick`) adds the
//! matching `CAUSE_*` code (8–13) to the collapse beat. The ranked pressure vector is still written.

use ages_engine::StepCtx;
use ages_world::{
    CivClock, CivPhase, WorldState, CAUSE_CIVIL_WAR, CAUSE_CULTURAL_LOCK, CAUSE_DEPOPULATION,
    CAUSE_FOOD_CRISIS, CAUSE_KNOWLEDGE_PLATEAU, CAUSE_TERRITORY_TOO_SMALL, SINCE_INACTIVE,
};

use super::cohesion::{
    dogmatism, food_security, tempo, territory, FOOD_CRISIS_SECURITY, NASCENT_FLOOR,
};
use super::{arena_idx, home_resource};

/// V1 `CULTURAL_LOCK_DOGMA`: dogmatism at/above this with no refinement for the window locks a culture.
const CULTURAL_LOCK_DOGMA: f64 = 0.85;
/// V1 `TINY_TERRITORY_CELLS`.
const TINY_TERRITORY_CELLS: usize = 1;
/// Territory population at/below this counts as depopulated — a few hundredths of one cell's Life
/// carrying scale (`CAPACITY_SCALE` 30), i.e. effectively nobody left.
const DEPOPULATION_FLOOR: f64 = 1.0;

/// True when any named collapse reason can fire (the year→tick conversion and one streak lever are on).
fn enabled(ws: &WorldState) -> bool {
    let l = ws.civ_levers;
    l.civ_years_per_tick > 0.0
        && [
            l.collapse_food_crisis_years,
            l.collapse_plateau_years,
            l.collapse_cultural_lock_years,
            l.collapse_small_territory_years,
            l.collapse_civil_war_years,
            l.collapse_depopulation_years,
        ]
        .iter()
        .any(|y| *y > 0.0)
}

/// A streak lever in macro ticks, stretched by the civ's tempo; `None` disables that reason.
pub(super) fn streak_ticks(years: f64, years_per_tick: f64, tempo: f64) -> Option<f64> {
    let per_tick = years_per_tick * tempo;
    (years > 0.0 && per_tick > 0.0).then(|| years / per_tick)
}

/// Advance a since-stamp: open it on the first tick the condition holds, close it when it lapses.
pub(super) fn stamp(since: u32, holds: bool, tick: u32) -> u32 {
    match (holds, since == SINCE_INACTIVE) {
        (false, _) => SINCE_INACTIVE,
        (true, true) => tick,
        (true, false) => since,
    }
}

/// True once a stamp has been held for the full streak (`tick − since ≥ streak`).
pub(super) fn elapsed(since: u32, tick: u32, streak: Option<f64>) -> bool {
    since != SINCE_INACTIVE && streak.is_some_and(|s| f64::from(tick.saturating_sub(since)) >= s)
}

/// Whether Science (which fires before Civ in the same fast sub-step) confirmed a new node in any of
/// `civ`'s arenas this firing, and whether one of those confirmations extended an arena that already
/// held confirmed knowledge (a refinement). Compares the committed `prev` arena with Science's freshly
/// written `next` arena — the within-sub-step writer/reader pattern the collapse tags use.
fn knowledge_progress(prev: &WorldState, next: &WorldState, civ: usize) -> (bool, bool) {
    let (n_cells, n_civ) = (prev.n_cells, prev.n_civ);
    let mut discovery = false;
    let mut refinement = false;
    for cell in 0..n_cells {
        let Some(idx) = arena_idx(cell, civ, n_cells, n_civ) else {
            continue;
        };
        let (Some(before), Some(after)) = (prev.knowledge.get(idx), next.knowledge.get(idx)) else {
            continue;
        };
        if std::sync::Arc::ptr_eq(before, after) {
            continue;
        }
        let was = ages_science::graph::confirmed_node_count(before);
        if ages_science::graph::confirmed_node_count(after) > was {
            discovery = true;
            refinement |= was > 0;
            if refinement {
                break;
            }
        }
    }
    (discovery, refinement)
}

/// Advance every developing civ's streak clocks into `next.civ_clock` and return, per civ, the V1
/// collapse reason whose streak completed this firing (V1 priority order when several complete at
/// once). Reads `prev` (plus Science's `next.knowledge`), writes `next.civ_clock`, ascending civ order.
/// Runs before `resolve_civ_layer`, which folds a returned reason into its collapse trigger. Inert (all
/// `None`, no clock write) at the neutral levers.
pub(super) fn collapse_reasons(
    ctx: &StepCtx,
    prev: &WorldState,
    next: &mut WorldState,
) -> Vec<Option<u16>> {
    let n_civ = prev.n_civ.min(prev.civ_state.len());
    let mut reasons = vec![None; n_civ];
    if !enabled(prev) {
        return reasons;
    }
    let l = prev.civ_levers;
    let tick = u32::try_from(ctx.macro_tick).unwrap_or(SINCE_INACTIVE - 1);
    for (civ, reason) in reasons.iter_mut().enumerate() {
        let Some(state) = prev.civ_state.get(civ) else {
            continue;
        };
        if !matches!(state.phase, CivPhase::Rising | CivPhase::Mature) {
            continue;
        }
        let was = prev
            .civ_clock
            .get(civ)
            .copied()
            .unwrap_or(CivClock::INACTIVE);
        let mut clock = next.civ_clock.get(civ).copied().unwrap_or(was);
        // First developing firing: V1 dates the knowledge clocks from founding.
        let mut last_discovery = if was.last_discovery == SINCE_INACTIVE {
            tick
        } else {
            was.last_discovery
        };
        let mut last_refinement = if was.last_refinement == SINCE_INACTIVE {
            tick
        } else {
            was.last_refinement
        };
        let (discovery, refinement) = knowledge_progress(prev, next, civ);
        if discovery {
            last_discovery = tick;
        }
        if refinement {
            last_refinement = tick;
        }
        let (cells, pop) = territory(prev, civ);
        let cohesion = prev.civ_cohesion.get(civ).copied().unwrap_or(0.0);
        let t = tempo(prev, civ);
        let ticks = |years| streak_ticks(years, l.civ_years_per_tick, t);
        let lock_ticks = ticks(l.collapse_cultural_lock_years);

        clock.food_crisis = stamp(
            was.food_crisis,
            food_security(home_resource(prev, civ)) <= FOOD_CRISIS_SECURITY,
            tick,
        );
        clock.small_territory = stamp(
            was.small_territory,
            (1..=TINY_TERRITORY_CELLS).contains(&cells),
            tick,
        );
        clock.depopulation = stamp(was.depopulation, pop <= DEPOPULATION_FLOOR, tick);
        // Civil war reads the continuous scalar, which only exists while the cohesion lever is on.
        clock.civil_war = stamp(
            was.civil_war,
            super::cohesion::enabled(prev) && cohesion < NASCENT_FLOOR,
            tick,
        );
        clock.last_discovery = last_discovery;
        clock.last_refinement = last_refinement;

        // CulturalLock has no stamp of its own: it reads current dogmatism against the refinement gap
        // (V1's double window collapses to one).
        let locked = dogmatism(prev, civ) >= CULTURAL_LOCK_DOGMA
            && elapsed(last_refinement, tick, lock_ticks);
        *reason = if elapsed(clock.food_crisis, tick, ticks(l.collapse_food_crisis_years)) {
            Some(CAUSE_FOOD_CRISIS)
        } else if elapsed(last_discovery, tick, ticks(l.collapse_plateau_years)) {
            Some(CAUSE_KNOWLEDGE_PLATEAU)
        } else if locked {
            Some(CAUSE_CULTURAL_LOCK)
        } else if elapsed(
            clock.small_territory,
            tick,
            ticks(l.collapse_small_territory_years),
        ) {
            Some(CAUSE_TERRITORY_TOO_SMALL)
        } else if elapsed(clock.civil_war, tick, ticks(l.collapse_civil_war_years)) {
            Some(CAUSE_CIVIL_WAR)
        } else if elapsed(
            clock.depopulation,
            tick,
            ticks(l.collapse_depopulation_years),
        ) {
            Some(CAUSE_DEPOPULATION)
        } else {
            None
        };
        if let Some(slot) = next.civ_clock.get_mut(civ) {
            *slot = clock;
        }
    }
    reasons
}

#[cfg(test)]
#[allow(clippy::panic)]
mod tests {
    use super::*;
    use ages_engine::Grid;
    use ages_world::{CivBand, CivDetailLevers, CivState, DOGMATISM_ACCUMULATOR_MAX};

    const STREAK: u32 = 5;

    /// One Rising civ on an empty home cell with no territory, one civ-year per tick, and only the
    /// lever `set` names switched on (so exactly one reason can fire).
    fn world(set: impl FnOnce(&mut CivDetailLevers)) -> WorldState {
        let mut ws = WorldState::with_dims(2, 1);
        ws.civ_levers.civ_years_per_tick = 1.0;
        set(&mut ws.civ_levers);
        ws.civ_state[0] = CivState {
            phase: CivPhase::Rising,
            cohesion: CivBand::Advanced,
            ..CivState::EMPTY
        };
        ws.civ_cohesion[0] = 1.0;
        ws
    }

    /// Fire `collapse_reasons` once per tick from tick 0 and return the first tick and cause it names.
    fn first_reason(mut prev: WorldState) -> Option<(u32, u16)> {
        let grid = Grid::new(8, 1.0);
        for tick in 0..=2 * STREAK {
            let ctx = StepCtx {
                seed: 1,
                draw_schema_version: 1,
                macro_tick: u64::from(tick),
                sub_step_coord: 0,
                dt: 1.0,
                grid: &grid,
            };
            let mut next = prev.clone();
            let reasons = collapse_reasons(&ctx, &prev, &mut next);
            if let Some(Some(cause)) = reasons.first() {
                return Some((tick, *cause));
            }
            prev = next;
        }
        None
    }

    #[test]
    fn food_crisis_fires_at_its_streak() {
        let ws = world(|l| l.collapse_food_crisis_years = f64::from(STREAK));
        assert_eq!(first_reason(ws), Some((STREAK, CAUSE_FOOD_CRISIS)));
    }

    #[test]
    fn knowledge_plateau_fires_at_its_streak() {
        let ws = world(|l| l.collapse_plateau_years = f64::from(STREAK));
        assert_eq!(first_reason(ws), Some((STREAK, CAUSE_KNOWLEDGE_PLATEAU)));
    }

    #[test]
    fn cultural_lock_needs_dogma_and_fires_at_its_streak() {
        let calm = world(|l| l.collapse_cultural_lock_years = f64::from(STREAK));
        assert_eq!(first_reason(calm), None, "no dogma, no lock");
        let mut ws = world(|l| l.collapse_cultural_lock_years = f64::from(STREAK));
        ws.dogmatism_accumulator[0] = DOGMATISM_ACCUMULATOR_MAX;
        assert_eq!(first_reason(ws), Some((STREAK, CAUSE_CULTURAL_LOCK)));
    }

    #[test]
    fn small_territory_fires_at_its_streak() {
        let mut ws = world(|l| l.collapse_small_territory_years = f64::from(STREAK));
        assert_eq!(
            first_reason(ws.clone()),
            None,
            "no claimed cell is not a tiny territory"
        );
        ws.influence[0] = 1;
        assert_eq!(first_reason(ws), Some((STREAK, CAUSE_TERRITORY_TOO_SMALL)));
    }

    #[test]
    fn civil_war_fires_at_its_streak() {
        let mut ws = world(|l| {
            l.collapse_civil_war_years = f64::from(STREAK);
            l.cohesion_drift_rate = 0.06;
        });
        assert_eq!(
            first_reason(ws.clone()),
            None,
            "a cohesive civ has no civil war"
        );
        ws.civ_cohesion[0] = 0.05;
        assert_eq!(first_reason(ws), Some((STREAK, CAUSE_CIVIL_WAR)));
    }

    #[test]
    fn depopulation_fires_at_its_streak() {
        let ws = world(|l| l.collapse_depopulation_years = f64::from(STREAK));
        assert_eq!(first_reason(ws), Some((STREAK, CAUSE_DEPOPULATION)));
    }

    #[test]
    fn a_lapse_restarts_the_streak() {
        assert_eq!(stamp(3, true, 9), 3);
        assert_eq!(stamp(3, false, 9), SINCE_INACTIVE);
        assert_eq!(stamp(SINCE_INACTIVE, true, 9), 9);
        assert!(!elapsed(SINCE_INACTIVE, 100, Some(1.0)));
        assert!(!elapsed(0, 100, None));
    }

    #[test]
    fn slow_tempo_doubles_the_streak() {
        let mut ws = world(|l| l.collapse_food_crisis_years = f64::from(STREAK));
        ws.metabolic_tempo[0] = ages_world::MetabolicTempo::Slow;
        assert_eq!(first_reason(ws), Some((2 * STREAK, CAUSE_FOOD_CRISIS)));
    }

    fn plant_confirmed(ws: &mut WorldState, idx: usize, phenom: u16) {
        use ages_science::graph;
        use ages_world::{ContentKey, PhenomenonId, QualBand, QualSign, RelationType, SenseId};
        let Some(slot) = ws.knowledge.get_mut(idx) else {
            panic!("arena {idx}");
        };
        let arena = std::sync::Arc::make_mut(slot);
        let key = ContentKey {
            sense: SenseId(1),
            phenomenon: PhenomenonId(phenom),
            relation: RelationType::Periodic,
        };
        let graph::InsertOutcome::Inserted(id) =
            graph::insert_node(arena, key, QualBand::Strong, QualSign::Positive)
        else {
            panic!("insert");
        };
        assert!(graph::confirm_node(arena, id));
    }

    #[test]
    fn a_science_confirmation_stamps_discovery_then_refinement() {
        let mut prev = world(|l| l.collapse_plateau_years = f64::from(STREAK));
        prev.civ_clock[0].last_discovery = 0;
        prev.civ_clock[0].last_refinement = 0;
        let grid = Grid::new(8, 1.0);
        let ctx = StepCtx {
            seed: 1,
            draw_schema_version: 1,
            macro_tick: 3,
            sub_step_coord: 0,
            dt: 1.0,
            grid: &grid,
        };
        let mut next = prev.clone();
        plant_confirmed(&mut next, 0, 1);
        collapse_reasons(&ctx, &prev, &mut next);
        assert_eq!(
            next.civ_clock[0].last_discovery, 3,
            "a first confirmation is a discovery"
        );
        assert_eq!(
            next.civ_clock[0].last_refinement, 0,
            "but refines nothing yet"
        );

        let prev = next.clone();
        let mut next = prev.clone();
        plant_confirmed(&mut next, 0, 2);
        let ctx = StepCtx {
            macro_tick: 4,
            ..ctx
        };
        collapse_reasons(&ctx, &prev, &mut next);
        assert_eq!(next.civ_clock[0].last_discovery, 4);
        assert_eq!(
            next.civ_clock[0].last_refinement, 4,
            "extending a confirmed corpus refines it"
        );
    }

    /// A healthy (Stable-resource, cohesive) Mature civ under a mortality wave and a spent mineral stock:
    /// the stress model does not collapse it, so only the V1 streak can.
    fn healthy_world(set: impl FnOnce(&mut CivDetailLevers)) -> WorldState {
        let mut ws = world(set);
        ws.civ_state[0].phase = CivPhase::Mature;
        ws.civ_collapse_resource_gpp_scale = 100.0;
        ws.gpp[0] = 0.3;
        ws.seed_lineage_population(0, 0, 100.0);
        ws.mineral_stocks[0] = 0.0;
        ws.mortality[0] = 6.0;
        ws
    }

    fn step_once(ws: &WorldState, tick: u64) -> (WorldState, Vec<ages_world::Event>) {
        use ages_schedule::{EpochClass, Schedule};
        let Ok(set) = super::super::engine_set() else {
            panic!("civ engine set registers");
        };
        let schedule = Schedule {
            dt_macro: 1.0,
            n_sub: 1,
            epoch: EpochClass::BiosphericQuiescent,
        };
        let run = ages_engine::RunCtx {
            seed: 0xC0A1,
            draw_schema_version: 1,
            macro_tick: tick,
        };
        match ages_engine::step_with(ws, &schedule, &set, run) {
            Ok(out) => out,
            Err(e) => panic!("step closes: {e:?}"),
        }
    }

    fn collapse_cause(evs: &[ages_world::Event]) -> Option<u16> {
        evs.iter().find_map(|e| match e {
            ages_world::Event::Beat(b)
                if b.archetype_label == super::super::CIV_COLLAPSE_BEAT_LABEL =>
            {
                Some(b.cause)
            }
            _ => None,
        })
    }

    #[test]
    fn a_completed_streak_collapses_through_the_existing_path() {
        let mut ws = healthy_world(|l| l.collapse_depopulation_years = f64::from(STREAK));
        ws.civ_clock[0].depopulation = 10;

        let (early, evs) = step_once(&ws, u64::from(10 + STREAK - 1));
        assert_eq!(
            early.civ_state[0].phase,
            CivPhase::Mature,
            "one tick short of the streak"
        );
        assert_eq!(collapse_cause(&evs), None);

        let (fell, evs) = step_once(&ws, u64::from(10 + STREAK));
        assert_eq!(fell.civ_state[0].phase, CivPhase::Collapsing);
        assert_eq!(collapse_cause(&evs), Some(CAUSE_DEPOPULATION));
        assert_ne!(
            fell.collapse[0].pressures[0],
            ages_world::PressureKind::None,
            "the ranked pressure vector is still written"
        );
        assert_ne!(
            fell.collapse[0].severity,
            ages_world::CollapseSeverity::None
        );
    }

    #[test]
    fn the_stress_cause_wins_when_both_fire() {
        let mut ws = healthy_world(|l| l.collapse_depopulation_years = f64::from(STREAK));
        ws.civ_clock[0].depopulation = 10;
        ws.civ_state[0].cohesion = CivBand::None;
        ws.civ_cohesion[0] = 0.0;
        let (fell, evs) = step_once(&ws, u64::from(10 + STREAK));
        assert_eq!(fell.civ_state[0].phase, CivPhase::Collapsing);
        assert_eq!(
            collapse_cause(&evs),
            Some(ages_world::CAUSE_COHESION_FRACTURE)
        );
    }

    #[test]
    fn neutral_levers_write_nothing() {
        let prev = world(|_| {});
        let grid = Grid::new(8, 1.0);
        let ctx = StepCtx {
            seed: 1,
            draw_schema_version: 1,
            macro_tick: 40,
            sub_step_coord: 0,
            dt: 1.0,
            grid: &grid,
        };
        let mut next = prev.clone();
        assert_eq!(collapse_reasons(&ctx, &prev, &mut next), vec![None]);
        assert_eq!(next, prev);
    }
}
