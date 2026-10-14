//! Breakaway (V1 civ-detail port, D-136). A civ held in the breakaway cohesion band for
//! `breakaway_window_years` splits: a child is founded via `emerge_civilization` on a parent border
//! cell and receives the nearest parent cells until it holds `breakaway_share` (dogmatic parent:
//! `breakaway_dogmatic_share`) of the territory population. Influence handoff only — no Population
//! moves. Global cooldown `breakaway_cooldown_years` from [`WorldState::last_breakaway_tick`].
//!
//! V1 also required a charismatic figure (charisma ≥ 0.7). V2's analogue is a live notable figure of
//! the parent at Regional or Epochal prominence in the committed figures cast.
//!
//! Both paths also need a parent founded at least `breakaway_window_years` ago and a child share that
//! clears half the nomad founding floor at the child's seed (V1: half `founding_min_population`). The
//! dogmatic path needs dogmatism held above the trigger for `breakaway_window_years` (a V2 addition;
//! V1 split the first dogmatic civ at once).

use std::collections::VecDeque;

use ages_engine::{Grid, StepCtx};
use ages_world::{
    BeatKind, CivBand, CivClock, CivPhase, CivState, Event, FigureProminence, FigureSlot,
    WorldState, CAUSE_COHESION_FRACTURE, CAUSE_CULTURAL_LOCK, CIV_CEILING, FOUNDING_TICK_UNFOUNDED,
    NO_CIV_PARENT, SINCE_INACTIVE,
};

use crate::life::nomads::CapEnv;

use super::cohesion::{self, band_of, dogmatism, tempo, DEVELOPED_FLOOR, NASCENT_FLOOR};
use super::lifecycle::{elapsed, stamp, streak_ticks};
use super::{arena_idx, band_up, finite_nonneg, home_cell, standing_at, CIV_BREAKAWAY_BEAT_LABEL};

/// V1 `COHESION_BREAKAWAY_INITIAL`.
const CHILD_COHESION: f64 = 0.85;
/// V1 `COHESION_PARENT_RECOVERY`.
const PARENT_RECOVERY: f64 = 0.15;
/// V1 dogmatic-schism trigger (`dogmatism > 7/10`).
const DOGMATIC_TRIGGER: f64 = 0.7;
/// V1 founding cohesion for a dogmatic schism (only the cohesion breakaway resets to 0.85).
const SCHISM_COHESION: f64 = 1.0;

fn enabled(ws: &WorldState) -> bool {
    let l = ws.civ_levers;
    [
        l.breakaway_share,
        l.breakaway_window_years,
        l.civ_years_per_tick,
    ]
    .iter()
    .all(|v| v.is_finite() && *v > 0.0)
}

fn developing(prev: &WorldState, civ: usize) -> bool {
    prev.civ_state
        .get(civ)
        .is_some_and(|s| matches!(s.phase, CivPhase::Rising | CivPhase::Mature))
}

fn has_leader(prev: &WorldState, civ: usize) -> bool {
    prev.figures.iter().any(|slot| {
        matches!(slot, FigureSlot::Live(f)
            if usize::from(f.civ) == civ
                && matches!(f.prominence, FigureProminence::Regional | FigureProminence::Epochal))
    })
}

fn cooled_down(prev: &WorldState, tick: u32) -> bool {
    let l = prev.civ_levers;
    let cooldown = streak_ticks(l.breakaway_cooldown_years, l.civ_years_per_tick, 1.0);
    let last = prev.last_breakaway_tick;
    cooldown.is_none() || last == SINCE_INACTIVE || elapsed(last, tick, cooldown)
}

/// Advance every civ's breakaway-window stamp and split at most one parent this macro tick: the civ
/// whose window has been held longest (lowest index on a tie), else V1's dogmatic fallback (the civ
/// held dogmatic for the window, most dogmatic first). Fires only on the first sub-step so the rate is
/// independent of `n_sub`. Inert at the neutral levers.
pub(super) fn pass(ctx: &StepCtx, prev: &WorldState, next: &mut WorldState, evs: &mut Vec<Event>) {
    if !enabled(prev) || ctx.sub_step_coord != 0 {
        return;
    }
    let l = prev.civ_levers;
    let tick = u32::try_from(ctx.macro_tick).unwrap_or(SINCE_INACTIVE - 1);
    let n_civ = prev.n_civ.min(prev.civ_state.len());
    let cohesive = cohesion::enabled(prev);
    let mut longest: Option<(u32, usize)> = None;
    let mut dogmatic: Option<(f64, u32, usize)> = None;
    for civ in 0..n_civ {
        let was = prev
            .civ_clock
            .get(civ)
            .copied()
            .unwrap_or(CivClock::INACTIVE);
        let c = prev.civ_cohesion.get(civ).copied().unwrap_or(0.0);
        let live = developing(prev, civ);
        let holds = cohesive && live && (NASCENT_FLOOR..DEVELOPED_FLOOR).contains(&c);
        let since = stamp(was.breakaway_window, holds, tick);
        let d = dogmatism(prev, civ);
        let dogma_since = stamp(was.dogmatic_window, live && d > DOGMATIC_TRIGGER, tick);
        if let Some(clock) = next.civ_clock.get_mut(civ) {
            clock.breakaway_window = since;
            clock.dogmatic_window = dogma_since;
        }
        let window = streak_ticks(
            l.breakaway_window_years,
            l.civ_years_per_tick,
            tempo(prev, civ),
        );
        let founded = prev
            .civ_state
            .get(civ)
            .map_or(FOUNDING_TICK_UNFOUNDED, |s| s.founding_tick);
        if !(elapsed(founded, tick, window) && has_leader(prev, civ)) {
            continue;
        }
        if elapsed(since, tick, window) && longest.is_none_or(|(s, _)| since < s) {
            longest = Some((since, civ));
        }
        // The most dogmatic, then the earliest founded, then the lowest index: free of civ labels.
        let beats = dogmatic.is_none_or(|(bd, bf, _)| {
            d.total_cmp(&bd).then(bf.cmp(&founded)) == std::cmp::Ordering::Greater
        });
        if elapsed(dogma_since, tick, window) && beats {
            dogmatic = Some((d, founded, civ));
        }
    }
    if next.n_civ >= CIV_CEILING || !cooled_down(prev, tick) {
        return;
    }
    let pick = longest
        .map(|(_, civ)| (civ, l.breakaway_share, CAUSE_COHESION_FRACTURE))
        .or_else(|| {
            if !(l.breakaway_dogmatic_share.is_finite() && l.breakaway_dogmatic_share > 0.0) {
                return None;
            }
            dogmatic.map(|(_, _, civ)| (civ, l.breakaway_dogmatic_share, CAUSE_CULTURAL_LOCK))
        });
    if let Some((parent, share, cause)) = pick {
        split(ctx, prev, next, evs, parent, share, cause);
    }
}

/// Grid hop distance from `from` over cells `allowed` admits (`u32::MAX` = unreachable). BFS in the
/// grid's stable neighbour order.
fn hops(grid: &Grid, n_cells: usize, from: usize, allowed: impl Fn(usize) -> bool) -> Vec<u32> {
    let mut dist = vec![u32::MAX; n_cells];
    if from >= n_cells {
        return dist;
    }
    dist[from] = 0;
    let mut queue = VecDeque::from([from]);
    while let Some(cell) = queue.pop_front() {
        let d = dist[cell].saturating_add(1);
        for &nb in grid.neighbors(u32::try_from(cell).unwrap_or(u32::MAX)) {
            let nb = nb as usize;
            if nb < n_cells && dist[nb] == u32::MAX && allowed(nb) {
                dist[nb] = d;
                queue.push_back(nb);
            }
        }
    }
    dist
}

/// The parent's claimed cells in `next` (the just-resolved field) and the border seed: a claimed cell
/// with a non-parent neighbour, never any civ's home cell, farthest (grid hops) from the parent's
/// capital, lowest index on a tie. Cell-index only, so free of civ labels.
fn border_seed(
    grid: &Grid,
    next: &WorldState,
    territory: &[bool],
    capital: usize,
) -> Option<usize> {
    let n_cells = territory.len();
    let from_capital = hops(grid, n_cells, capital, |_| true);
    let mut best: Option<(u32, usize)> = None;
    for cell in (0..n_cells).filter(|&c| territory[c]) {
        let border = grid
            .neighbors(u32::try_from(cell).unwrap_or(u32::MAX))
            .iter()
            .any(|&nb| !territory.get(nb as usize).copied().unwrap_or(false));
        if !border || next.civ_home_cell.contains(&cell) {
            continue;
        }
        let d = match from_capital[cell] {
            u32::MAX => 0,
            d => d,
        };
        if best.is_none_or(|(bd, _)| d > bd) {
            best = Some((d, cell));
        }
    }
    best.map(|(_, cell)| cell)
}

/// The child's seed cell and the parent cells it takes (nearest the seed first, by in-territory grid
/// hops then cell index; never the capital) until they hold `share` of the territory's live population.
/// `None` when no border seed exists or the share cannot be met without the capital.
fn plan(
    grid: &Grid,
    prev: &WorldState,
    next: &WorldState,
    parent: usize,
    share: f64,
) -> Option<(usize, Vec<usize>)> {
    let n_cells = prev.n_cells.min(next.n_cells);
    let territory: Vec<bool> = (0..n_cells)
        .map(|c| level(next, n_cells, c, parent) > 0)
        .collect();
    let capital = home_cell(&prev.civ_home_cell, parent, n_cells)?;
    let seed = border_seed(grid, next, &territory, capital)?;
    let total: f64 = (0..n_cells)
        .filter(|&c| territory[c])
        .map(|c| standing_at(prev, c))
        .sum();
    if total <= 0.0 {
        return None;
    }
    let dist = hops(grid, n_cells, seed, |c| territory[c] && c != capital);
    let mut nearest: Vec<usize> = (0..n_cells).filter(|&c| dist[c] != u32::MAX).collect();
    nearest.sort_by_key(|&c| (dist[c], c));
    let target = share * total;
    let mut held = 0.0;
    let mut taken = Vec::new();
    for cell in nearest {
        if held >= target {
            break;
        }
        held += standing_at(prev, cell);
        taken.push(cell);
    }
    (held >= target && held >= founding_floor(prev, seed)).then_some((seed, taken))
}

/// V1's breakaway floor: half the founding population. V2 founds where nomads reach
/// `nomad_found_cap_frac` of the cell's nomad cap, so the floor is half that at the child's seed.
fn founding_floor(prev: &WorldState, seed: usize) -> f64 {
    0.5 * finite_nonneg(prev.civ_levers.nomad_found_cap_frac) * CapEnv::of(prev).cap(prev, seed)
}

fn level(ws: &WorldState, n_cells: usize, cell: usize, civ: usize) -> u8 {
    arena_idx(cell, civ, n_cells, ws.n_civ)
        .and_then(|i| ws.influence.get(i).copied())
        .unwrap_or(0)
}

/// Found the child and hand it the planned cells' parent influence (each cell's level moves whole from
/// the parent's column to the child's, so no cell's total claim changes) plus a copy of the parent's
/// knowledge arenas; set lineage, cohesion and the cooldown stamp; emit the breakaway beat.
fn split(
    ctx: &StepCtx,
    prev: &WorldState,
    next: &mut WorldState,
    evs: &mut Vec<Event>,
    parent: usize,
    share: f64,
    cause: u16,
) {
    let Some((seed, taken)) = plan(ctx.grid, prev, next, parent, share) else {
        return;
    };
    let n_cells = prev.n_cells.min(next.n_cells);
    let Some(child) = next.emerge_civilization(seed) else {
        return;
    };
    let n_civ = next.n_civ;
    let mut peak = 0u8;
    for &cell in &taken {
        let (Some(pi), Some(ci)) = (
            arena_idx(cell, parent, n_cells, n_civ),
            arena_idx(cell, child, n_cells, n_civ),
        ) else {
            continue;
        };
        let moved = next.influence.get(pi).copied().unwrap_or(0);
        if let Some(slot) = next.influence.get_mut(pi) {
            *slot = 0;
        }
        if let Some(slot) = next.influence.get_mut(ci) {
            *slot = moved;
        }
        peak = peak.max(moved);
    }
    for cell in 0..n_cells {
        if let (Some(pi), Some(ci)) = (
            arena_idx(cell, parent, n_cells, n_civ),
            arena_idx(cell, child, n_cells, n_civ),
        ) {
            if let Some(arena) = next.knowledge.get(pi).cloned() {
                if let Some(slot) = next.knowledge.get_mut(ci) {
                    *slot = arena;
                }
            }
        }
    }
    let parent_peak = (0..n_cells)
        .map(|c| level(next, n_cells, c, parent))
        .max()
        .unwrap_or(0);
    let tick = u32::try_from(ctx.macro_tick).unwrap_or(SINCE_INACTIVE - 1);
    let cohesive = cohesion::enabled(prev);
    let by_cohesion = cause == CAUSE_COHESION_FRACTURE;
    let child_cohesion = if by_cohesion {
        CHILD_COHESION
    } else {
        SCHISM_COHESION
    };
    if let Some(s) = next.civ_state.get_mut(child) {
        *s = CivState {
            phase: CivPhase::Rising,
            institutions: band_up(CivBand::None),
            cohesion: band_of(child_cohesion),
            influence_level: peak,
            founding_tick: tick,
            ..CivState::EMPTY
        };
    }
    if cohesive {
        if let Some(c) = next.civ_cohesion.get_mut(child) {
            *c = child_cohesion;
        }
    }
    if let Some(p) = next.civ_parent.get_mut(child) {
        *p = u16::try_from(parent).unwrap_or(NO_CIV_PARENT);
    }
    if by_cohesion && cohesive {
        let recovered = next
            .civ_cohesion
            .get(parent)
            .map_or(0.0, |c| (c + PARENT_RECOVERY).min(1.0));
        if let Some(c) = next.civ_cohesion.get_mut(parent) {
            *c = recovered;
        }
        if let Some(s) = next.civ_state.get_mut(parent) {
            s.cohesion = band_of(recovered);
        }
    }
    if let Some(s) = next.civ_state.get_mut(parent) {
        s.influence_level = parent_peak;
    }
    if let Some(clock) = next.civ_clock.get_mut(parent) {
        clock.breakaway_window = SINCE_INACTIVE;
        clock.dogmatic_window = SINCE_INACTIVE;
    }
    next.last_breakaway_tick = tick;
    evs.push(Event::Beat(BeatKind::civ_pair(
        CIV_BREAKAWAY_BEAT_LABEL,
        ctx.macro_tick,
        u16::try_from(child).unwrap_or(u16::MAX),
        u16::try_from(parent).unwrap_or(u16::MAX),
        cause,
    )));
}

#[cfg(test)]
#[allow(clippy::float_cmp, clippy::expect_used, clippy::panic)]
mod tests {
    use super::super::{engine_set, LIVE_SLOT};
    use super::*;
    use ages_engine::{step_with, RunCtx};
    use ages_schedule::{EpochClass, Schedule};
    use ages_world::{CivDetailLevers, FigureState, Invariant, Stock, DOGMATISM_ACCUMULATOR_MAX};

    const N_CELLS: usize = 12;
    const TICK: u64 = 10;

    fn levers() -> CivDetailLevers {
        CivDetailLevers {
            cohesion_drift_rate: 0.06,
            breakaway_cooldown_years: 500.0,
            breakaway_window_years: 40.0,
            breakaway_share: 0.30,
            breakaway_dogmatic_share: 0.50,
            civ_years_per_tick: 10.0,
            ..CivDetailLevers::NEUTRAL
        }
    }

    fn leader(ws: &mut WorldState, slot: usize, civ: usize) {
        ws.figures.set(
            slot,
            FigureSlot::Live(FigureState {
                civ: u16::try_from(civ).expect("civ"),
                prominence: FigureProminence::Regional,
                ..FigureState::default()
            }),
        );
    }

    /// `n_civ` slots; civ `parent` is a Mature civ in the breakaway band (window open since tick 0) with
    /// a Regional leader, homed at cell 0 and claiming cells 0..=8 at level 4. Each cell's standing
    /// cohort is `100 + cell`. Every other civ is a dormant bystander homed at cell 11.
    fn world(n_civ: usize, parent: usize) -> WorldState {
        sized_world(N_CELLS, n_civ, parent)
    }

    fn sized_world(n_cells: usize, n_civ: usize, parent: usize) -> WorldState {
        let mut ws = WorldState::with_dims(n_cells, n_civ);
        ws.civ_levers = levers();
        for (c, standing) in (0..n_cells).zip((100u32..).map(f64::from)) {
            ws.seed_lineage_population(c, LIVE_SLOT, standing);
        }
        ws.civ_home_cell = vec![n_cells - 1; n_civ];
        ws.civ_home_cell[parent] = 0;
        ws.civ_state[parent] = CivState {
            phase: CivPhase::Mature,
            cohesion: CivBand::Nascent,
            institutions: CivBand::Developed,
            founding_tick: 0,
            ..CivState::EMPTY
        };
        ws.civ_cohesion[parent] = 0.2;
        ws.civ_clock[parent].breakaway_window = 0;
        for c in 0..=8 {
            ws.influence[c * n_civ + parent] = 4;
        }
        leader(&mut ws, 0, parent);
        ws
    }

    fn ctx(grid: &Grid, macro_tick: u64) -> StepCtx<'_> {
        StepCtx {
            seed: 0xB4EA,
            draw_schema_version: 1,
            macro_tick,
            sub_step_coord: 0,
            dt: 1.0,
            grid,
        }
    }

    fn run(prev: &WorldState, tick: u64) -> (WorldState, Vec<Event>) {
        let grid = Grid::new(prev.n_cells, 1.0);
        let mut next = prev.clone();
        let mut evs = Vec::new();
        pass(&ctx(&grid, tick), prev, &mut next, &mut evs);
        (next, evs)
    }

    fn claimed(ws: &WorldState, civ: usize) -> Vec<usize> {
        (0..ws.n_cells)
            .filter(|&c| ws.influence[c * ws.n_civ + civ] > 0)
            .collect()
    }

    fn pop(ws: &WorldState, cells: &[usize]) -> f64 {
        cells.iter().map(|&c| standing_at(ws, c)).sum()
    }

    fn breakaways(evs: &[Event]) -> Vec<(u64, u16, u16, u16)> {
        evs.iter()
            .filter_map(|e| match e {
                Event::Beat(b) if b.archetype_label == CIV_BREAKAWAY_BEAT_LABEL => {
                    Some((b.tick, b.subject_civ, b.object_civ, b.cause))
                }
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_child_takes_the_share_of_territory_population_by_influence_alone() {
        let prev = world(1, 0);
        let (next, evs) = run(&prev, TICK);
        assert_eq!(next.n_civ, 2);
        assert_eq!(
            breakaways(&evs),
            vec![(TICK, 1, 0, CAUSE_COHESION_FRACTURE)]
        );
        let child = claimed(&next, 1);
        assert!(
            pop(&next, &child) >= 0.30 * pop(&prev, &claimed(&prev, 0)),
            "child holds ≥ 30%: {child:?}"
        );
        assert!(
            child.contains(&next.civ_home_cell[1]),
            "the seed is the child's home"
        );
        assert!(!child.contains(&0), "the capital stays with the parent");
        assert!(claimed(&next, 0).contains(&0));
        for c in 0..N_CELLS {
            let after = u32::from(next.influence[c * 2]) + u32::from(next.influence[c * 2 + 1]);
            assert_eq!(
                u32::from(prev.influence[c]),
                after,
                "cell {c}: the claim changes hands, never size"
            );
        }
        assert_eq!(next.civ_parent[1], 0);
        assert_eq!(next.civ_state[1].phase, CivPhase::Rising);
        assert_eq!(next.civ_state[1].founding_tick, 10);
        assert_eq!(next.civ_cohesion[1], CHILD_COHESION);
        assert_eq!(next.civ_state[1].cohesion, band_of(CHILD_COHESION));
        assert!((next.civ_cohesion[0] - 0.35).abs() < 1e-12, "parent +0.15");
        assert_eq!(next.last_breakaway_tick, 10);
        assert_eq!(next.civ_clock[0].breakaway_window, SINCE_INACTIVE);
    }

    #[test]
    fn population_and_every_conserved_arm_are_untouched() {
        let prev = world(1, 0);
        let (next, evs) = run(&prev, TICK);
        assert_eq!(breakaways(&evs).len(), 1);
        assert_eq!(next.lineage_population(), prev.lineage_population());
        let bits = |ws: &WorldState| -> Vec<(Invariant, Vec<u64>)> {
            ws.conserved_arm_magnitudes()
                .into_iter()
                .map(|(i, v)| (i, v.into_iter().map(f64::to_bits).collect()))
                .collect()
        };
        assert_eq!(bits(&next), bits(&prev));
        let total = |ws: &WorldState| -> f64 {
            ws.lineage_population()
                .iter()
                .flat_map(|a| a.iter().map(Stock::value))
                .sum()
        };
        assert_eq!(total(&next).to_bits(), total(&prev).to_bits());
    }

    #[test]
    fn the_window_must_be_held_in_full() {
        let mut prev = world(1, 0);
        prev.civ_clock[0].breakaway_window = 7; // 40 years at 10/tick = 4 ticks; 3 held
        let (next, evs) = run(&prev, TICK);
        assert!(evs.is_empty() && next.n_civ == 1);
        assert_eq!(next.civ_clock[0].breakaway_window, 7);
        let (_, evs) = run(&prev, TICK + 1);
        assert_eq!(breakaways(&evs).len(), 1);

        prev.civ_cohesion[0] = 0.5;
        let (next, evs) = run(&prev, TICK + 1);
        assert!(evs.is_empty());
        assert_eq!(
            next.civ_clock[0].breakaway_window, SINCE_INACTIVE,
            "out of band closes it"
        );
    }

    #[test]
    fn the_cooldown_blocks_a_second_breakaway() {
        let prev = world(1, 0);
        let (mut after, evs) = run(&prev, TICK);
        assert_eq!(breakaways(&evs).len(), 1);
        after.civ_cohesion[0] = 0.2;
        after.civ_state[0].cohesion = CivBand::Nascent;
        after.civ_clock[0].breakaway_window = 0;
        let cooldown = 50; // 500 years at 10/tick
        let (blocked, evs) = run(&after, TICK + cooldown - 1);
        assert!(breakaways(&evs).is_empty());
        assert_eq!(blocked.n_civ, 2);
        let (_, evs) = run(&after, TICK + cooldown);
        assert_eq!(breakaways(&evs).len(), 1, "the cooldown lapses");
    }

    #[test]
    fn no_op_at_the_civ_ceiling() {
        let prev = world(CIV_CEILING, 0);
        let (next, evs) = run(&prev, TICK);
        assert!(evs.is_empty());
        assert_eq!(next.n_civ, CIV_CEILING);
        assert_eq!(next.influence, prev.influence);
        assert_eq!(next.civ_cohesion, prev.civ_cohesion);
        assert_eq!(next.last_breakaway_tick, SINCE_INACTIVE);
    }

    #[test]
    fn no_leader_no_breakaway() {
        let mut prev = world(1, 0);
        prev.figures.set(0, FigureSlot::Empty);
        assert!(run(&prev, TICK).1.is_empty());
        leader(&mut prev, 3, 0);
        if let Some(FigureSlot::Live(f)) = prev.figures.get_mut(3) {
            f.prominence = FigureProminence::Local;
        }
        assert!(
            run(&prev, TICK).1.is_empty(),
            "a local figure leads no secession"
        );
    }

    #[test]
    fn the_longest_held_window_splits_first() {
        let mut prev = world(2, 0);
        prev.civ_state[1] = prev.civ_state[0];
        prev.civ_cohesion[1] = 0.2;
        for c in 9..N_CELLS {
            prev.influence[c * 2 + 1] = 4;
        }
        leader(&mut prev, 1, 1);
        prev.civ_clock[0].breakaway_window = 4;
        prev.civ_clock[1].breakaway_window = 2;
        let (_, evs) = run(&prev, TICK);
        assert_eq!(
            breakaways(&evs),
            vec![(TICK, 2, 1, CAUSE_COHESION_FRACTURE)]
        );
    }

    #[test]
    fn the_split_is_free_of_civ_labels() {
        let base = world(3, 0);
        let (a, evs_a) = run(&base, TICK);
        assert_eq!(breakaways(&evs_a).len(), 1);
        for parent in [1, 2] {
            let (b, evs_b) = run(&world(3, parent), TICK);
            let parent_u16 = u16::try_from(parent).expect("p");
            assert_eq!(
                breakaways(&evs_b),
                vec![(TICK, 3, parent_u16, CAUSE_COHESION_FRACTURE)]
            );
            assert_eq!(claimed(&b, 3), claimed(&a, 3), "parent {parent}");
            assert_eq!(b.civ_home_cell[3], a.civ_home_cell[3]);
            assert_eq!(claimed(&b, parent), claimed(&a, 0));
        }

        // Dogmatic fallback with two qualifying civs: `x` (home 0) and `y` (home 11). The pick follows
        // dogmatism, then founding tick, never the label.
        let near_max = DOGMATISM_ACCUMULATOR_MAX - DOGMATISM_ACCUMULATOR_MAX / 10;
        let dogmatic = |x: usize, y: usize, acc_y: u8, founded_y: u32| {
            let mut ws = world(3, x);
            ws.civ_state[y] = ws.civ_state[x];
            for c in 9..N_CELLS {
                ws.influence[c * 3 + y] = 4;
            }
            leader(&mut ws, 1, y);
            for (civ, home, acc, founded) in [
                (x, 0, DOGMATISM_ACCUMULATOR_MAX, 5),
                (y, N_CELLS - 1, acc_y, founded_y),
            ] {
                ws.civ_cohesion[civ] = 0.8;
                ws.civ_state[civ].cohesion = CivBand::Advanced;
                ws.civ_state[civ].founding_tick = founded;
                ws.civ_clock[civ].breakaway_window = SINCE_INACTIVE;
                ws.civ_clock[civ].dogmatic_window = 0;
                ws.dogmatism_accumulator[home * 3 + civ] = acc;
            }
            let (next, evs) = run(&ws, TICK);
            let parent = breakaways(&evs)
                .first()
                .map(|&(_, _, p, cause)| (usize::from(p), cause));
            (parent, claimed(&next, 3))
        };
        for (x, y) in [(0, 1), (1, 0), (2, 1), (0, 2)] {
            let (tie, tie_child) = dogmatic(x, y, DOGMATISM_ACCUMULATOR_MAX, 1);
            assert_eq!(tie, Some((y, CAUSE_CULTURAL_LOCK)), "earlier founding wins");
            assert_eq!(tie_child, dogmatic(0, 1, DOGMATISM_ACCUMULATOR_MAX, 1).1);
            let (more, _) = dogmatic(x, y, near_max, 1);
            assert_eq!(more, Some((x, CAUSE_CULTURAL_LOCK)), "more dogmatic wins");
        }
    }

    fn dogmatic_world() -> WorldState {
        let mut prev = world(1, 0);
        prev.civ_cohesion[0] = 0.8;
        prev.civ_state[0].cohesion = CivBand::Advanced;
        prev.civ_clock[0].breakaway_window = SINCE_INACTIVE;
        prev.civ_clock[0].dogmatic_window = 0;
        prev.dogmatism_accumulator[0] = DOGMATISM_ACCUMULATOR_MAX;
        prev
    }

    #[test]
    fn dogmatism_must_be_sustained_for_the_window() {
        let mut prev = dogmatic_world();
        prev.civ_clock[0].dogmatic_window = 7; // 4-tick window, 3 held
        let (next, evs) = run(&prev, TICK);
        assert!(evs.is_empty() && next.n_civ == 1);
        assert_eq!(next.civ_clock[0].dogmatic_window, 7);
        let (next, evs) = run(&prev, TICK + 1);
        assert_eq!(
            breakaways(&evs),
            vec![(TICK + 1, 1, 0, CAUSE_CULTURAL_LOCK)]
        );
        assert_eq!(next.civ_clock[0].dogmatic_window, SINCE_INACTIVE);

        prev.dogmatism_accumulator[0] = 0;
        let (next, evs) = run(&prev, TICK + 1);
        assert!(evs.is_empty());
        assert_eq!(
            next.civ_clock[0].dogmatic_window, SINCE_INACTIVE,
            "dogmatism lapsing closes it"
        );
    }

    #[test]
    fn a_young_civ_cannot_split() {
        for mut prev in [world(1, 0), dogmatic_world()] {
            prev.civ_state[0].founding_tick = 7; // 4-tick window, 3 ticks old
            let (next, evs) = run(&prev, TICK);
            assert!(evs.is_empty() && next.n_civ == 1);
            assert_eq!(breakaways(&run(&prev, TICK + 1).1).len(), 1);
        }
    }

    #[test]
    fn a_share_below_half_the_founding_floor_cannot_split() {
        for mut prev in [world(1, 0), dogmatic_world()] {
            prev.civ_levers.nomad_cap_fraction = 1.0;
            prev.civ_levers.nomad_found_cap_frac = 0.8;
            // Floor = 0.5 · 0.8 · gpp · 30; the child's 30%/50% share is ≥ 280.
            prev.gpp.fill(100.0);
            let (next, evs) = run(&prev, TICK);
            assert!(evs.is_empty() && next.n_civ == 1, "floor 1200");
            assert_eq!(next.last_breakaway_tick, SINCE_INACTIVE);
            prev.gpp.fill(10.0);
            assert_eq!(breakaways(&run(&prev, TICK).1).len(), 1, "floor 120");
        }
    }

    #[test]
    fn the_dogmatic_fallback_takes_half() {
        let prev = dogmatic_world();
        let (next, evs) = run(&prev, TICK);
        assert_eq!(breakaways(&evs), vec![(TICK, 1, 0, CAUSE_CULTURAL_LOCK)]);
        assert!(pop(&next, &claimed(&next, 1)) >= 0.5 * pop(&prev, &claimed(&prev, 0)));
        assert_eq!(
            next.civ_cohesion[0], 0.8,
            "only a cohesion breakaway restores the parent"
        );
        assert_eq!(next.civ_cohesion[1], SCHISM_COHESION);
    }

    #[test]
    fn the_lever_at_zero_is_inert() {
        let offs: [fn(&mut CivDetailLevers); 2] = [
            |l| l.breakaway_share = 0.0,
            |l| l.breakaway_window_years = 0.0,
        ];
        for off in offs {
            let mut prev = world(1, 0);
            off(&mut prev.civ_levers);
            prev.dogmatism_accumulator[0] = DOGMATISM_ACCUMULATOR_MAX;
            let (next, evs) = run(&prev, TICK);
            assert!(evs.is_empty());
            assert_eq!(next, prev);
        }
    }

    #[test]
    fn host_sub_steps_split_once_and_identically() {
        // A Stable-resource parent (no influence seed, no collapse displacement) holding level 1, so the
        // field step that precedes the pass cannot spread its nine claim units over the 48-cell grid.
        let mut prev = sized_world(48, 1, 0);
        prev.civ_collapse_resource_gpp_scale = 100.0;
        prev.gpp.fill(0.3);
        for c in 0..=8 {
            prev.influence[c] = 1;
        }
        let set = engine_set().expect("civ set");
        let mut outcomes = Vec::new();
        for n_sub in [1, 4, 16] {
            let sched = Schedule {
                dt_macro: 1.0,
                n_sub,
                epoch: EpochClass::BiosphericQuiescent,
            };
            let run = RunCtx {
                seed: 0xB4EA,
                draw_schema_version: 1,
                macro_tick: TICK,
            };
            let (next, evs) = step_with(&prev, &sched, &set, run).expect("step closes");
            assert_eq!(next.lineage_population(), prev.lineage_population());
            outcomes.push((
                breakaways(&evs),
                next.n_civ,
                next.civ_parent.clone(),
                next.civ_home_cell.clone(),
                next.last_breakaway_tick,
            ));
        }
        assert_eq!(outcomes[0].0.len(), 1, "{outcomes:?}");
        assert!(outcomes.iter().all(|o| *o == outcomes[0]), "{outcomes:?}");
    }
}
