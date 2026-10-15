//! Multi-tick wars and alliance stance terms (V1 civ-detail port, D-136).
//!
//! Every `war_period_years` (converted to macro ticks via `civ_years_per_tick`) each active civ pair in
//! contact is assessed against `prev` with V1's drive / kinship / belligerence model; a pair at peace
//! declares at `>= war_declare_threshold`, a pair at war makes peace below `war_end_threshold` or once
//! no contested cell remains ([`WorldState::civ_war_since`], [`WorldState::civ_grudge`]).
//!
//! * Casualties route ONLY through the `social_mortality` carrier: [`casualty_field`] is a pure function
//!   of `prev` that both `advance` and `propose_fluxes` add into `social_mortality_rate`, so the carrier
//!   and the admissibility flux (dt-shrink) describe the same deaths. Population is never moved here.
//! * A contested cell flips to the winner once its standing cohort falls under
//!   `war_cell_flip_floor_frac` of the cell's carrying capacity (`gpp · CAPACITY_SCALE`, the level Life
//!   relaxes the cohort toward in peace — V2 keeps no per-cell pre-war snapshot). Flips are queued as
//!   [`Conquest`] entries with `flip = true` and applied as an order-independent batch.
//! * Alliances follow V2's single-stance rule: no alliance state. V1's formation criterion becomes a
//!   warming term and its dissolution criterion a cooling term on `standing_relations`
//!   ([`affinity_encounter`]).
//!
//! The war lever (`war_period_years`) and the alliance levers (`alliance_*_gap`) at 0 make every entry
//! point inert, reproducing the pre-D-136 run byte-identically.

use ages_engine::{Grid, StepCtx};
use ages_world::{
    BeatKind, BeliefIntensity, CivBand, CivPhase, Event, SurplusReserveBand, WorldState,
    CAUSE_NONE, CAUSE_WAR, INFLUENCE_LEVEL_MAX, NO_CIV_PARENT, NO_SUBJECT_CIV, SINCE_INACTIVE,
};

use super::{
    arena_idx, band_rank, civ_tech_breadth, f64_to_count, finite_nonneg, home_cell,
    small_count_to_f64, standing_at, standing_idx, Conquest, Encounter, CIV_BATTLE_BEAT_LABEL,
    CIV_PEACE_BEAT_LABEL, CIV_WAR_DECLARED_BEAT_LABEL,
};

/// V1 drive weights (pressure / opportunity / dominance, sum 1).
const DRIVE_W_PRESSURE: f64 = 0.45;
const DRIVE_W_OPPORTUNITY: f64 = 0.25;
const DRIVE_W_DOMINANCE: f64 = 0.30;
/// V1 capacity headroom: a civ exactly at capacity reads `pressure = 0.8`, not 1.
const PRESSURE_HEADROOM: f64 = 1.25;
/// `belligerence = drive · (1 − KINSHIP_DAMPENER · kinship)` (V1).
const KINSHIP_DAMPENER: f64 = 0.1;
/// V1 kinship weights (hierarchy / cosmology / literacy / religion, sum 1).
const KINSHIP_W_HIER: f64 = 0.10;
const KINSHIP_W_COSMO: f64 = 0.15;
const KINSHIP_W_TECH: f64 = 0.15;
const KINSHIP_W_RELIGION: f64 = 0.60;
/// Lineage-generation kinship scale: V1's `exp(-d/8)` becomes the rational `1/(1 + d/8)` (NF-1).
const GENERATION_KIN_DECAY: f64 = 8.0;
/// V1 hierarchical-strength channel weights (institutions / religious authority / cohesion / economy).
const HIER_W_INSTITUTIONS: f64 = 0.40;
const HIER_W_DOGMATISM: f64 = 0.20;
const HIER_W_COHESION: f64 = 0.25;
const HIER_W_ECONOMIC: f64 = 0.15;
/// War-strength gain per realized tech capability (V1's per-tool +0.05..0.10), and the ratio cap V1
/// clamps the winner/loser tech multiplier to.
const TECH_WAR_PER_CAPABILITY: f64 = 0.05;
const TECH_WAR_RATIO_CAP: f64 = 4.0;
/// V1 casualty terms: base loss, hierarchy bonus (gated by size), tech-gap gain.
const WAR_MIN_LOSS: f64 = 0.10;
const WAR_HIERARCHY_BONUS: f64 = 0.30;
const WAR_TECH_GAP_GAIN: f64 = 0.10;
/// Size factor `(cells − 1)/(cells + 9)`: a rational stand-in for V1's `log10(cells)/2` (0 at 1 cell,
/// ≈0.5 at 10, ≈0.9 at 100) with no transcendental (NF-1).
const SIZE_FACTOR_OFFSET: f64 = 9.0;
/// Grudges are stored in hundredths (V1: loser +0.10, winner +0.05 per round, ceiling 0.60).
const GRUDGE_SCALE: f64 = 100.0;
const GRUDGE_BUMP_LOSER: u8 = 10;
const GRUDGE_BUMP_WINNER: u8 = 5;
const GRUDGE_CEILING: u8 = 60;
/// V1's slower (loser-memory) grudge decay, 0.0005/tick at 12 ticks/yr, in hundredths per civ-year.
const GRUDGE_DECAY_PER_YEAR: f64 = 0.6;
/// Mirror of `belief.rs`'s `WORLDVIEW_LEVEL_MAX` (the worldview byte ceiling).
const WORLDVIEW_LEVEL_MAX: f64 = 4.0;

/// The war period in macro ticks (`round(war_period_years / civ_years_per_tick)`, at least 1), or
/// `None` while wars are off (either lever non-positive / non-finite).
fn period_ticks(prev: &WorldState) -> Option<u64> {
    let span = period_span(prev)?;
    u64::try_from(f64_to_count(span.round()).max(1)).ok()
}

/// The war period in sim time units (one macro tick = `DT_MACRO_BASE` = 1.0): the window one
/// `loss_frac` is spread over by the casualty rate. `None` while wars are off.
fn period_span(prev: &WorldState) -> Option<f64> {
    let l = &prev.civ_levers;
    let years = l.war_period_years;
    let per_tick = l.civ_years_per_tick;
    if !(years.is_finite() && per_tick.is_finite() && years > 0.0 && per_tick > 0.0) {
        return None;
    }
    Some(years / per_tick)
}

/// True iff the pair `(a, b)` is at war in `s` (a set start stamp in either directed slot).
pub(super) fn at_war(s: &WorldState, a: usize, b: usize) -> bool {
    let n = s.n_civ;
    [standing_idx(a, b, n), standing_idx(b, a, n)]
        .into_iter()
        .flatten()
        .any(|i| s.civ_war_since.get(i).is_some_and(|&t| t != SINCE_INACTIVE))
}

fn is_active(prev: &WorldState, civ: usize) -> bool {
    prev.civ_state
        .get(civ)
        .is_some_and(|s| matches!(s.phase, CivPhase::Rising | CivPhase::Mature))
}

fn claims(prev: &WorldState, cell: usize, civ: usize) -> bool {
    arena_idx(cell, civ, prev.n_cells, prev.n_civ)
        .and_then(|i| prev.influence.get(i).copied())
        .unwrap_or(0)
        > 0
}

/// Life's productivity-set carrying capacity at `cell` (`gpp · CAPACITY_SCALE`).
fn capacity_at(prev: &WorldState, cell: usize) -> f64 {
    finite_nonneg(prev.gpp.get(cell).copied().unwrap_or(0.0)) * crate::life::CAPACITY_SCALE
}

fn clamp01(x: f64) -> f64 {
    if x.is_finite() {
        x.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn band_unit(b: CivBand) -> f64 {
    f64::from(band_rank(b)) / 3.0
}

/// The per-civ war inputs, all read from committed `prev`.
#[derive(Clone, Copy, Default)]
struct Profile {
    /// Standing live cohort summed over the civ's claimed cells.
    pop: f64,
    /// Carrying capacity summed over the civ's claimed cells.
    capacity: f64,
    /// Number of claimed cells.
    cells: usize,
    /// V1 composite hierarchical strength in `[0, 1]`.
    hier: f64,
    /// Literacy proxy in `[0, 1]` (the complexity band).
    literacy: f64,
    /// Tech war multiplier `1 + 0.05 · capability breadth`.
    tech_mult: f64,
    /// Institutions + complexity band ranks (the dominance read).
    development: u8,
    /// `pop · (1 + literacy) · (1 + hier/2) · tech_mult`.
    strength: f64,
}

fn profile(prev: &WorldState, civ: usize) -> Profile {
    let n_cells = prev.n_cells;
    let n_civ = prev.n_civ;
    let Some(state) = prev.civ_state.get(civ) else {
        return Profile::default();
    };
    let mut pop = 0.0;
    let mut capacity = 0.0;
    let mut cells = 0usize;
    for cell in 0..n_cells {
        if claims(prev, cell, civ) {
            pop += standing_at(prev, cell);
            capacity += capacity_at(prev, cell);
            cells += 1;
        }
    }
    let dogmatism = home_cell(&prev.civ_home_cell, civ, n_cells)
        .and_then(|h| prev.belief.get(h * n_civ + civ))
        .map_or(0.0, |b| match b.dogmatism {
            BeliefIntensity::None => 0.0,
            BeliefIntensity::Low => 1.0 / 3.0,
            BeliefIntensity::Moderate => 2.0 / 3.0,
            BeliefIntensity::High => 1.0,
        });
    let economic = match state.surplus_reserve {
        SurplusReserveBand::Surplus => 1.0,
        SurplusReserveBand::Stable => 0.5,
        SurplusReserveBand::Deficit | SurplusReserveBand::Exhausted => 0.0,
    };
    let hier = clamp01(
        HIER_W_INSTITUTIONS * band_unit(state.institutions)
            + HIER_W_DOGMATISM * dogmatism
            + HIER_W_COHESION * band_unit(state.cohesion)
            + HIER_W_ECONOMIC * economic,
    );
    let literacy = band_unit(state.complexity);
    let tech_mult =
        1.0 + TECH_WAR_PER_CAPABILITY * f64::from(civ_tech_breadth(prev, civ, n_cells, n_civ));
    let strength = finite_nonneg(pop * (1.0 + literacy) * (1.0 + hier / 2.0) * tech_mult);
    Profile {
        pop,
        capacity,
        cells,
        hier,
        literacy,
        tech_mult,
        development: band_rank(state.institutions) + band_rank(state.complexity),
        strength,
    }
}

/// Cells within one grid step of `civ`'s claim (its claimed cells plus their neighbours).
fn reach(prev: &WorldState, grid: &Grid, civ: usize) -> Vec<bool> {
    let n_cells = prev.n_cells;
    let mut out = vec![false; n_cells];
    for cell in 0..n_cells {
        if !claims(prev, cell, civ) {
            continue;
        }
        out[cell] = true;
        for &nb in grid.neighbors(u32::try_from(cell).unwrap_or(u32::MAX)) {
            if let Some(slot) = usize::try_from(nb).ok().and_then(|i| out.get_mut(i)) {
                *slot = true;
            }
        }
    }
    out
}

/// The loser's claimed cells inside the winner's reach — overlapping or adjacent territory.
fn contested(prev: &WorldState, winner_reach: &[bool], loser: usize) -> Vec<usize> {
    (0..prev.n_cells)
        .filter(|&c| winner_reach.get(c).copied().unwrap_or(false) && claims(prev, c, loser))
        .collect()
}

/// `(winner, loser)` for `a < b`: the stronger side wins; an exact tie goes to the lower index (V1).
fn winner_loser(pa: &Profile, pb: &Profile, a: usize, b: usize) -> (usize, usize) {
    if pb.strength > pa.strength {
        (b, a)
    } else {
        (a, b)
    }
}

/// V1 per-period loss fraction inflicted on the loser, capped at `war_loss_max`.
fn loss_frac(prev: &WorldState, w: &Profile, l: &Profile) -> f64 {
    let n = small_count_to_f64(w.cells.max(1));
    let size = clamp01((n - 1.0) / (n + SIZE_FACTOR_OFFSET));
    let ratio = if l.tech_mult > 0.0 {
        (w.tech_mult / l.tech_mult).clamp(1.0, TECH_WAR_RATIO_CAP)
    } else {
        TECH_WAR_RATIO_CAP
    };
    let raw =
        WAR_MIN_LOSS + WAR_HIERARCHY_BONUS * w.hier * size + WAR_TECH_GAP_GAIN * (ratio - 1.0);
    raw.min(finite_nonneg(prev.civ_levers.war_loss_max))
        .max(0.0)
}

fn drive(a: &Profile, b: &Profile) -> f64 {
    let pressure = if a.capacity > 0.0 {
        clamp01(a.pop / (a.capacity * PRESSURE_HEADROOM))
    } else {
        0.0
    };
    let total = a.strength + b.strength;
    let opportunity = if total > 0.0 {
        clamp01(a.strength / total)
    } else {
        0.5
    };
    let dominance = clamp01(0.5 + (f64::from(a.development) - f64::from(b.development)) / 12.0);
    clamp01(
        DRIVE_W_PRESSURE * pressure
            + DRIVE_W_OPPORTUNITY * opportunity
            + DRIVE_W_DOMINANCE * dominance,
    )
}

/// The home-cell worldview gap in `[0, 1]` (mean absolute level difference) and whether the two civs
/// hold the same religion id.
fn belief_gap(prev: &WorldState, a: usize, b: usize) -> (f64, bool) {
    let n_cells = prev.n_cells;
    let n_civ = prev.n_civ;
    let read = |civ: usize| {
        home_cell(&prev.civ_home_cell, civ, n_cells)
            .and_then(|h| prev.belief.get(h * n_civ + civ))
            .copied()
    };
    let (Some(ba), Some(bb)) = (read(a), read(b)) else {
        return (0.0, true);
    };
    let sum: u32 = ba
        .worldview
        .iter()
        .zip(bb.worldview.iter())
        .map(|(&x, &y)| u32::from(x.abs_diff(y)))
        .sum();
    let width = small_count_to_f64(ba.worldview.len().max(1));
    (
        clamp01(f64::from(sum) / (width * WORLDVIEW_LEVEL_MAX)),
        ba.religion == bb.religion,
    )
}

/// Breakaway-lineage depth (hops along `civ_parent`, bounded by `n_civ` so a cycle cannot spin).
fn lineage_depth(prev: &WorldState, civ: usize) -> usize {
    let mut depth = 0;
    let mut cur = civ;
    while depth < prev.n_civ {
        match prev.civ_parent.get(cur).copied() {
            Some(p) if p != NO_CIV_PARENT => {
                cur = usize::from(p);
                depth += 1;
            }
            _ => break,
        }
    }
    depth
}

fn grudge(prev: &WorldState, a: usize, b: usize) -> f64 {
    standing_idx(a, b, prev.n_civ)
        .and_then(|i| prev.civ_grudge.get(i).copied())
        .map_or(0.0, |g| f64::from(g) / GRUDGE_SCALE)
}

/// V1 kinship in `[0, 1]`: weighted belief / institution / literacy closeness, scaled by lineage
/// closeness `1/(1 + d/8)`, minus the pair's mean grudge.
fn kinship(prev: &WorldState, a: usize, b: usize, pa: &Profile, pb: &Profile) -> f64 {
    let (cosmo_gap, same_religion) = belief_gap(prev, a, b);
    let religion_gap = if same_religion { 0.0 } else { 1.0 };
    let inst = |c: usize| {
        prev.civ_state
            .get(c)
            .map_or(0, |s| band_rank(s.institutions))
    };
    let hier_gap = f64::from(inst(a).abs_diff(inst(b))) / 3.0;
    let tech_gap = clamp01((pa.literacy - pb.literacy).abs());
    let base = KINSHIP_W_HIER * (1.0 - hier_gap)
        + KINSHIP_W_COSMO * (1.0 - cosmo_gap)
        + KINSHIP_W_TECH * (1.0 - tech_gap)
        + KINSHIP_W_RELIGION * (1.0 - religion_gap);
    let gen = small_count_to_f64(lineage_depth(prev, a).abs_diff(lineage_depth(prev, b)));
    let closeness = 1.0 / (1.0 + gen / GENERATION_KIN_DECAY);
    let grudge_avg = f64::midpoint(grudge(prev, a, b), grudge(prev, b, a));
    clamp01(base * closeness - grudge_avg)
}

/// `(belligerence, aggressor, defender)` for `a < b`: the higher-belligerence direction leads; a tie
/// goes to the lower index.
fn assess(
    prev: &WorldState,
    a: usize,
    b: usize,
    pa: &Profile,
    pb: &Profile,
) -> (f64, usize, usize) {
    let damp = (1.0 - KINSHIP_DAMPENER * kinship(prev, a, b, pa, pb)).max(0.0);
    let bell_ab = drive(pa, pb) * damp;
    let bell_ba = drive(pb, pa) * damp;
    if bell_ba > bell_ab {
        (bell_ba, b, a)
    } else {
        (bell_ab, a, b)
    }
}

/// The per-cell war death FRACTION per unit time (`loss_frac / war period`) for every cell a losing
/// side holds inside its enemy's reach, from the wars committed in `prev`. Empty when wars are off or
/// none is running. Pure in `prev` — `advance` (the carrier) and `propose_fluxes` (the dt-shrink flux)
/// both read it, so the two stay consistent. A cell contested in several wars takes the worst rate.
pub(super) fn casualty_field(prev: &WorldState, grid: &Grid) -> Vec<f64> {
    let Some(span) = period_span(prev) else {
        return Vec::new();
    };
    let n = prev.n_civ;
    let mut field: Vec<f64> = Vec::new();
    for a in 0..n {
        for b in (a + 1)..n {
            if !(at_war(prev, a, b) && is_active(prev, a) && is_active(prev, b)) {
                continue;
            }
            let (pa, pb) = (profile(prev, a), profile(prev, b));
            let (w, l) = winner_loser(&pa, &pb, a, b);
            let (pw, pl) = if w == a { (&pa, &pb) } else { (&pb, &pa) };
            let rate = loss_frac(prev, pw, pl) / span;
            if !(rate.is_finite() && rate > 0.0) {
                continue;
            }
            if field.is_empty() {
                field = vec![0.0; prev.n_cells];
            }
            for cell in contested(prev, &reach(prev, grid, w), l) {
                if let Some(slot) = field.get_mut(cell) {
                    *slot = slot.max(rate);
                }
            }
        }
    }
    field
}

/// Resolve declarations, battles and peace for every civ pair against `prev`, writing `next` and
/// queueing cell flips into `conquests` (applied after the influence-field rebuild). Runs once per war
/// period, on the first sub-step only (like the elite accumulator), in ascending pair order. Every
/// write lands in a per-pair slot or an order-independent flip, so a civ-index permutation permutes the
/// result. Inert at the neutral levers.
pub(super) fn pass(
    ctx: &StepCtx,
    prev: &WorldState,
    next: &mut WorldState,
    evs: &mut Vec<Event>,
    conquests: &mut Vec<Conquest>,
) {
    let Some(ticks) = period_ticks(prev) else {
        return;
    };
    let n = prev.n_civ;
    if n < 2 || ctx.sub_step_coord != 0 || !ctx.macro_tick.is_multiple_of(ticks) {
        return;
    }
    let levers = prev.civ_levers;

    let elapsed_years =
        f64::from(u32::try_from(ticks).unwrap_or(u32::MAX)) * levers.civ_years_per_tick;
    let decay = u8::try_from(f64_to_count(
        (GRUDGE_DECAY_PER_YEAR * elapsed_years).round(),
    ))
    .unwrap_or(u8::MAX);
    for (slot, &g) in next.civ_grudge.iter_mut().zip(prev.civ_grudge.iter()) {
        *slot = g.saturating_sub(decay);
    }

    let profiles: Vec<Profile> = (0..n).map(|c| profile(prev, c)).collect();
    let mut reaches: Vec<Option<Vec<bool>>> = vec![None; n];
    let stamp = u32::try_from(ctx.macro_tick)
        .unwrap_or(SINCE_INACTIVE - 1)
        .min(SINCE_INACTIVE - 1);
    let civ_id = |c: usize| u16::try_from(c).unwrap_or(NO_SUBJECT_CIV);

    for a in 0..n {
        for b in (a + 1)..n {
            let was_at_war = at_war(prev, a, b);
            let make_peace = |next: &mut WorldState, evs: &mut Vec<Event>| {
                set_since(next, a, b, SINCE_INACTIVE);
                evs.push(Event::Beat(BeatKind::civ_pair(
                    CIV_PEACE_BEAT_LABEL,
                    ctx.macro_tick,
                    civ_id(a),
                    civ_id(b),
                    CAUSE_NONE,
                )));
            };
            if !(is_active(prev, a) && is_active(prev, b)) {
                if was_at_war {
                    make_peace(next, evs);
                }
                continue;
            }
            let (pa, pb) = (&profiles[a], &profiles[b]);
            let (w, l) = winner_loser(pa, pb, a, b);
            let front = contested(
                prev,
                reaches[w].get_or_insert_with(|| reach(prev, ctx.grid, w)),
                l,
            );
            if front.is_empty() {
                if was_at_war {
                    make_peace(next, evs);
                }
                continue;
            }
            let (bell, aggressor, defender) = assess(prev, a, b, pa, pb);
            if was_at_war {
                if bell < levers.war_end_threshold {
                    make_peace(next, evs);
                    continue;
                }
                let mut flipped = false;
                for &cell in &front {
                    let floor = levers.war_cell_flip_floor_frac * capacity_at(prev, cell);
                    if standing_at(prev, cell) < floor {
                        conquests.push(Conquest {
                            winner: w,
                            loser: l,
                            cell,
                            step: INFLUENCE_LEVEL_MAX,
                            flip: true,
                        });
                        flipped = true;
                    }
                }
                if flipped {
                    evs.push(Event::Beat(BeatKind::civ_pair(
                        CIV_BATTLE_BEAT_LABEL,
                        ctx.macro_tick,
                        civ_id(w),
                        civ_id(l),
                        CAUSE_WAR,
                    )));
                }
            } else if bell >= levers.war_declare_threshold {
                set_since(next, a, b, stamp);
                evs.push(Event::Beat(BeatKind::civ_pair(
                    CIV_WAR_DECLARED_BEAT_LABEL,
                    ctx.macro_tick,
                    civ_id(aggressor),
                    civ_id(defender),
                    CAUSE_WAR,
                )));
            } else {
                continue;
            }
            bump_grudge(next, l, w, GRUDGE_BUMP_LOSER);
            bump_grudge(next, w, l, GRUDGE_BUMP_WINNER);
        }
    }
}

fn set_since(next: &mut WorldState, a: usize, b: usize, value: u32) {
    let n = next.n_civ;
    for i in [standing_idx(a, b, n), standing_idx(b, a, n)]
        .into_iter()
        .flatten()
    {
        if let Some(slot) = next.civ_war_since.get_mut(i) {
            *slot = value;
        }
    }
}

/// Raise `holder`'s grudge against `target`, saturating at the V1 ceiling.
fn bump_grudge(next: &mut WorldState, holder: usize, target: usize, by: u8) {
    if let Some(slot) =
        standing_idx(holder, target, next.n_civ).and_then(|i| next.civ_grudge.get_mut(i))
    {
        *slot = slot.saturating_add(by).min(GRUDGE_CEILING);
    }
}

/// True iff either alliance lever is on (the dissolved-alliance beat is gated on this so the neutral
/// run emits nothing new).
pub(super) fn alliance_terms_active(prev: &WorldState) -> bool {
    let l = &prev.civ_levers;
    (l.alliance_warm_gap.is_finite() && l.alliance_warm_gap > 0.0)
        || (l.alliance_cool_gap.is_finite() && l.alliance_cool_gap > 0.0)
}

/// The alliance stance term for a pair NOT at war (V2 single-stance rule, REQUIREMENTS ~L2296): a
/// worldview gap under `alliance_warm_gap` with a shared religion (V1's formation criterion) warms the
/// stance like a trade; a gap at/over `alliance_cool_gap` (V1's dissolution criterion) cools it like a
/// war; otherwise `None`. Inert at the neutral levers.
pub(super) fn affinity_encounter(prev: &WorldState, a: usize, b: usize) -> Option<Encounter> {
    if !alliance_terms_active(prev) {
        return None;
    }
    let l = &prev.civ_levers;
    let (gap, same_religion) = belief_gap(prev, a, b);
    if same_religion && l.alliance_warm_gap > 0.0 && gap < l.alliance_warm_gap {
        Some(Encounter::Trade)
    } else if l.alliance_cool_gap > 0.0 && gap >= l.alliance_cool_gap {
        Some(Encounter::War)
    } else {
        None
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp, clippy::expect_used, clippy::panic)]
mod tests {
    use super::super::{
        advance_standing_relations, apply_territorial_conquest, engine_set, relations_allied,
        CivilizationsEngine, CIV_ALLIANCE_DISSOLVED_BEAT_LABEL, LIVE_SLOT,
    };
    use super::*;
    use ages_conserve::{admissible, Admissibility};
    use ages_engine::{step_with, Engine, RunCtx};
    use ages_schedule::{EpochClass, Schedule, DT_MACRO_BASE, R_DT_CEILING};
    use ages_world::{
        CivDetailLevers, CivState, Stock, BELIEF_DESCRIPTOR_WIDTH, K, STANDING_RELATIONS_NEUTRAL,
    };

    fn levers() -> CivDetailLevers {
        CivDetailLevers {
            war_period_years: 10.0,
            civ_years_per_tick: 10.0,
            war_declare_threshold: 0.25,
            war_end_threshold: 0.15,
            war_loss_max: 0.6,
            war_cell_flip_floor_frac: 0.5,
            alliance_warm_gap: 0.4,
            alliance_cool_gap: 0.6,
            ..CivDetailLevers::NEUTRAL
        }
    }

    fn ctx(grid: &Grid, macro_tick: u64) -> StepCtx<'_> {
        StepCtx {
            seed: 0xBA77,
            draw_schema_version: 1,
            macro_tick,
            sub_step_coord: 0,
            dt: 1.0,
            grid,
        }
    }

    fn claim(ws: &mut WorldState, cell: usize, civ: usize, level: u8) {
        let n = ws.n_civ;
        ws.influence[cell * n + civ] = level;
    }

    fn strong() -> CivState {
        CivState {
            phase: CivPhase::Mature,
            institutions: CivBand::Advanced,
            cohesion: CivBand::Developed,
            complexity: CivBand::Advanced,
            surplus_reserve: SurplusReserveBand::Surplus,
            ..CivState::EMPTY
        }
    }

    fn weak() -> CivState {
        CivState {
            phase: CivPhase::Mature,
            institutions: CivBand::Nascent,
            cohesion: CivBand::Nascent,
            complexity: CivBand::Nascent,
            ..CivState::EMPTY
        }
    }

    /// 4 cells on `Grid::new(4, _)` (0:[1,2] 1:[2,0,3] 2:[1,0,3] 3:[1,2]); civ 0 (strong) holds {0, 1},
    /// civ 1 (weak) holds {2, 3}. Every cell: standing 200, capacity 300 (gpp 10).
    fn war_world() -> WorldState {
        let mut ws = WorldState::with_dims(4, 2);
        for c in 0..4 {
            ws.seed_lineage_population(c, LIVE_SLOT, 200.0);
            ws.gpp[c] = 10.0;
        }
        ws.civ_home_cell = vec![0, 3];
        ws.civ_state[0] = strong();
        ws.civ_state[1] = weak();
        for c in [0, 1] {
            claim(&mut ws, c, 0, 3);
        }
        for c in [2, 3] {
            claim(&mut ws, c, 1, 3);
        }
        ws.civ_levers = levers();
        ws
    }

    fn run_pass(
        ws: &WorldState,
        grid: &Grid,
        tick: u64,
    ) -> (WorldState, Vec<Event>, Vec<Conquest>) {
        let mut next = ws.clone();
        let mut evs = Vec::new();
        let mut conquests = Vec::new();
        pass(&ctx(grid, tick), ws, &mut next, &mut evs, &mut conquests);
        (next, evs, conquests)
    }

    fn labels(evs: &[Event]) -> Vec<u16> {
        evs.iter()
            .filter_map(|e| match e {
                Event::Beat(b) => Some(b.archetype_label),
                _ => None,
            })
            .collect()
    }

    fn belligerence(ws: &WorldState) -> f64 {
        let (pa, pb) = (profile(ws, 0), profile(ws, 1));
        assess(ws, 0, 1, &pa, &pb).0
    }

    #[test]
    fn declare_and_end_follow_the_hysteresis_band() {
        let grid = Grid::new(4, 1.0);
        let base = war_world();
        let bell = belligerence(&base);
        assert!(
            bell > 0.0 && bell < 1.0,
            "a non-degenerate belligerence: {bell}"
        );

        let mut below = base.clone();
        below.civ_levers.war_declare_threshold = bell + 1e-9;
        let (next, evs, _) = run_pass(&below, &grid, 3);
        assert!(
            !at_war(&next, 0, 1) && labels(&evs).is_empty(),
            "below declare: peace"
        );

        let mut at = base.clone();
        at.civ_levers.war_declare_threshold = bell;
        let (next, evs, conquests) = run_pass(&at, &grid, 3);
        assert_eq!(next.civ_war_since[1], 3, "declared: since stamped");
        assert_eq!(next.civ_war_since[2], 3, "in both directed slots");
        assert_eq!(labels(&evs), vec![CIV_WAR_DECLARED_BEAT_LABEL]);
        assert!(
            conquests.is_empty(),
            "a fresh war flips nothing in its first period"
        );
        assert_eq!(
            next.civ_grudge[2], GRUDGE_BUMP_LOSER,
            "loser (civ 1) grudge"
        );
        assert_eq!(
            next.civ_grudge[1], GRUDGE_BUMP_WINNER,
            "winner (civ 0) grudge"
        );

        // At war, end <= bell < declare: the war goes on. (The new grudges lowered kinship, so re-read.)
        let bell = belligerence(&next);
        assert!(bell > belligerence(&base), "grudges raise belligerence");
        let mut band = next.clone();
        band.civ_levers.war_declare_threshold = bell + 0.05;
        band.civ_levers.war_end_threshold = bell;
        let (cont, evs, _) = run_pass(&band, &grid, 4);
        assert!(
            at_war(&cont, 0, 1),
            "inside the hysteresis band the war continues"
        );
        assert!(!labels(&evs).contains(&CIV_PEACE_BEAT_LABEL));

        band.civ_levers.war_end_threshold = bell + 1e-9;
        let (peace, evs, _) = run_pass(&band, &grid, 4);
        assert_eq!(peace.civ_war_since[1], SINCE_INACTIVE, "below end: peace");
        assert_eq!(peace.civ_war_since[2], SINCE_INACTIVE);
        assert_eq!(labels(&evs), vec![CIV_PEACE_BEAT_LABEL]);

        // No contested cell left (civ 0 holds {0}, civ 1 holds {3}; not neighbours): peace.
        let mut apart = next.clone();
        claim(&mut apart, 1, 0, 0);
        claim(&mut apart, 2, 1, 0);
        let (ended, evs, _) = run_pass(&apart, &grid, 4);
        assert!(!at_war(&ended, 0, 1));
        assert_eq!(labels(&evs), vec![CIV_PEACE_BEAT_LABEL]);
    }

    #[test]
    fn pass_runs_only_on_period_boundaries_of_the_first_sub_step() {
        let grid = Grid::new(4, 1.0);
        let mut ws = war_world();
        ws.civ_levers.civ_years_per_tick = 2.5; // period = 4 ticks
        let (next, _, _) = run_pass(&ws, &grid, 6);
        assert!(!at_war(&next, 0, 1), "off-boundary tick does nothing");
        let mut next = ws.clone();
        let mut sub = ctx(&grid, 8);
        sub.sub_step_coord = 1;
        pass(&sub, &ws, &mut next, &mut Vec::new(), &mut Vec::new());
        assert!(!at_war(&next, 0, 1), "a later sub-step does nothing");
        let (next, _, _) = run_pass(&ws, &grid, 8);
        assert!(
            at_war(&next, 0, 1),
            "a boundary tick on sub-step 0 declares"
        );
    }

    #[test]
    fn contested_cells_flip_only_under_the_floor() {
        let grid = Grid::new(4, 1.0);
        let mut ws = war_world();
        ws.civ_war_since[1] = 0;
        ws.civ_war_since[2] = 0;
        ws.civ_levers.war_end_threshold = 0.0;
        // Standing 200 >= 0.5 · 300: nothing flips.
        let (_, evs, conquests) = run_pass(&ws, &grid, 5);
        assert!(conquests.is_empty() && !labels(&evs).contains(&CIV_BATTLE_BEAT_LABEL));

        // Cell 2 bled to just under the 150 floor; cell 3 sits exactly on it.
        let mut bled = ws.clone();
        assert!(bled
            .transfer_population((2, LIVE_SLOT), (2, K - 1), 51.0)
            .is_ok());
        assert!(bled
            .transfer_population((3, LIVE_SLOT), (3, K - 1), 50.0)
            .is_ok());
        let (_, evs, conquests) = run_pass(&bled, &grid, 5);
        let cells: Vec<usize> = conquests.iter().map(|c| c.cell).collect();
        assert_eq!(
            cells,
            vec![2],
            "only the cell strictly under the floor flips"
        );
        assert!(conquests
            .iter()
            .all(|c| c.flip && c.winner == 0 && c.loser == 1));
        assert_eq!(labels(&evs), vec![CIV_BATTLE_BEAT_LABEL]);

        let mut next = bled.clone();
        apply_territorial_conquest(&mut next, &conquests, 4, 2);
        assert_eq!(next.influence[2 * 2 + 1], 0, "loser claim cleared");
        assert_eq!(next.influence[2 * 2], 3, "winner takes the seized level");
        assert_eq!(
            next.civ_state[1].cohesion, bled.civ_state[1].cohesion,
            "no cohesion cost"
        );
    }

    #[test]
    fn war_deaths_ride_only_the_carrier_and_still_shrink_dt() {
        let mut peace = war_world();
        let mut war = peace.clone();
        war.civ_war_since[1] = 0;
        war.civ_war_since[2] = 0;
        let grid = Grid::new(4, 1.0);

        let field = casualty_field(&war, &grid);
        assert_eq!(field.len(), 4);
        assert!(
            field[0] == 0.0 && field[1] == 0.0,
            "the winner's cells do not bleed"
        );
        assert!(
            field[2] > 0.0 && field[3] > 0.0,
            "the loser's contested cells bleed"
        );
        assert!(casualty_field(&peace, &grid).is_empty());

        let engines = engine_set().expect("registers");
        let run = RunCtx {
            seed: 1,
            draw_schema_version: 1,
            macro_tick: 1,
        };
        let sched = Schedule {
            dt_macro: 1.0,
            n_sub: 1,
            epoch: EpochClass::BiosphericQuiescent,
        };
        let total = |ws: &WorldState| -> f64 {
            ws.lineage_population()
                .iter()
                .flat_map(|a| a.iter().map(Stock::value))
                .sum()
        };
        let (pn, _) = step_with(&peace, &sched, &engines, run).expect("peace");
        let (wn, _) = step_with(&war, &sched, &engines, run).expect("war");
        assert!(
            wn.social_mortality[2] > pn.social_mortality[2],
            "war raises the carrier"
        );
        assert_eq!(
            wn.social_mortality[0], pn.social_mortality[0],
            "not off the front"
        );
        assert_eq!(total(&wn), total(&war), "Civ moves no Population itself");

        // A short, harsh war period: the proposed flux must force the dt-shrink.
        for w in [&mut peace, &mut war] {
            w.civ_levers.war_period_years = 1.0;
        }
        let engine = CivilizationsEngine::new();
        let c = ctx(&grid, 1);
        let fluxes = engine.propose_fluxes(&war, &c);
        let field = casualty_field(&war, &grid);
        let (rate, standing) =
            CivilizationsEngine::worst_social_mortality(&war, &field).expect("a rate");
        assert_eq!(fluxes.len(), 1);
        assert_eq!(
            fluxes[0].rate, -rate,
            "flux and carrier share the war-inclusive rate"
        );
        assert!(matches!(
            admissible(&[standing], &fluxes, DT_MACRO_BASE, R_DT_CEILING),
            Admissibility::WouldGoNegative { .. }
        ));
        let calm = engine.propose_fluxes(&peace, &c);
        assert!(admissible(&[200.0], &calm, DT_MACRO_BASE, R_DT_CEILING).is_admissible());
    }

    /// Life's social-mortality debit alone (life.rs): every Fast firing realizes `prev`'s carrier.
    struct Debit;

    impl Engine for Debit {
        const ID: u8 = 6;
        const RATE: ages_engine::RateClass = ages_engine::RateClass::Fast;
        fn advance(
            &self,
            _ctx: &StepCtx<'_>,
            prev: &WorldState,
            next: &mut WorldState,
            _arms: &mut ages_engine::Reservoirs,
            _sched: &Schedule,
            _evs: &mut Vec<Event>,
        ) -> Result<(), ages_world::StepError> {
            for (cell, &term) in prev.social_mortality.iter().enumerate() {
                crate::integrate_social_mortality_term(next, cell, term);
            }
            Ok(())
        }
    }

    /// Through the real host, which hands every Fast firing `dt = dt_macro`: the base social deaths
    /// issued over one macro tick (realized plus still pending on the carrier) match at `n_sub` = 1 / 4 /
    /// 16. A Nascent civ (stress 0.6) makes the cohesion term dominate, as in the D-136 die-off.
    #[test]
    fn base_social_deaths_are_invariant_to_host_n_sub() {
        let engines = ages_engine::EngineSet::new()
            .register(Debit)
            .and_then(|s| s.register(CivilizationsEngine::new()))
            .expect("registers");
        let mut ws = WorldState::with_dims(2, 1);
        for c in 0..2 {
            ws.seed_lineage_population(c, LIVE_SLOT, 200.0);
            ws.gpp[c] = 10.0;
            claim(&mut ws, c, 0, 3);
        }
        ws.civ_collapse_resource_gpp_scale = 2.0;
        ws.civ_home_cell = vec![0];
        ws.civ_state[0] = CivState {
            surplus_reserve: SurplusReserveBand::Stable,
            ..weak()
        };
        let run = RunCtx {
            seed: 1,
            draw_schema_version: 1,
            macro_tick: 1,
        };
        let issued = |n_sub: u32| -> f64 {
            let sched = Schedule {
                dt_macro: 1e-5,
                n_sub,
                epoch: EpochClass::BiosphericQuiescent,
            };
            let (next, _) = step_with(&ws, &sched, &engines, run).expect("step closes");
            let dead = |w: &WorldState| {
                w.lineage_population()[1]
                    .get(K - 1)
                    .map_or(0.0, Stock::value)
            };
            dead(&next) - dead(&ws) + next.social_mortality[1] - ws.social_mortality[1]
        };
        let base = issued(1);
        assert!(base > 0.0, "the claimed cell bleeds");
        for n_sub in [4, 16] {
            let got = issued(n_sub);
            assert!(
                (got - base).abs() <= 1e-3 * base,
                "n_sub {n_sub}: {got} vs {base}"
            );
        }
    }

    /// Through the real host, which hands every Fast firing `dt = dt_macro`: the war deaths issued over
    /// one macro tick (realized plus still pending on the carrier) match at `n_sub` = 1 / 4 / 16. The
    /// peace run removes the base term; a short `dt_macro` keeps the cross-term between the two
    /// negligible.
    #[test]
    fn war_deaths_are_invariant_to_host_n_sub() {
        let engines = ages_engine::EngineSet::new()
            .register(Debit)
            .and_then(|s| s.register(CivilizationsEngine::new()))
            .expect("registers");
        // Two cells both civs fully claim, homes on Stable resource: the influence field and the profiles
        // stay put across the firings, so only the war carrier is under test.
        let mut peace = WorldState::with_dims(2, 2);
        for c in 0..2 {
            peace.seed_lineage_population(c, LIVE_SLOT, 200.0);
            peace.gpp[c] = 10.0;
            claim(&mut peace, c, 0, 3);
            claim(&mut peace, c, 1, 3);
        }
        peace.civ_collapse_resource_gpp_scale = 2.0;
        peace.civ_home_cell = vec![0, 1];
        peace.civ_state[0] = CivState {
            cohesion: CivBand::Advanced,
            surplus_reserve: SurplusReserveBand::Stable,
            ..strong()
        };
        peace.civ_state[1] = CivState {
            cohesion: CivBand::Advanced,
            ..weak()
        };
        peace.civ_levers = levers();
        peace.civ_levers.war_declare_threshold = 2.0;
        peace.civ_levers.war_end_threshold = 0.0;
        let mut war = peace.clone();
        war.civ_war_since[1] = 0;
        war.civ_war_since[2] = 0;
        let run = RunCtx {
            seed: 1,
            draw_schema_version: 1,
            macro_tick: 1,
        };
        let issued = |ws: &WorldState, n_sub: u32| -> f64 {
            let sched = Schedule {
                dt_macro: 1e-5,
                n_sub,
                epoch: EpochClass::BiosphericQuiescent,
            };
            let (next, _) = step_with(ws, &sched, &engines, run).expect("step closes");
            let dead = |w: &WorldState| {
                w.lineage_population()[1]
                    .get(K - 1)
                    .map_or(0.0, Stock::value)
            };
            dead(&next) - dead(ws) + next.social_mortality[1] - ws.social_mortality[1]
        };
        let war_deaths = |n_sub| issued(&war, n_sub) - issued(&peace, n_sub);
        let base = war_deaths(1);
        assert!(base > 0.0, "the contested cell bleeds");
        for n_sub in [4, 16] {
            let got = war_deaths(n_sub);
            assert!(
                (got - base).abs() <= 1e-3 * base,
                "n_sub {n_sub}: {got} vs {base}"
            );
        }
    }

    /// Relabel civs (new index = `sigma[old]`), carrying every per-civ and per-pair column.
    fn permute(ws: &WorldState, sigma: &[usize]) -> WorldState {
        let n = ws.n_civ;
        let mut out = ws.clone();
        for old in 0..n {
            let new = sigma[old];
            out.civ_state[new] = ws.civ_state[old];
            out.civ_home_cell[new] = ws.civ_home_cell[old];
            for c in 0..ws.n_cells {
                out.influence[c * n + new] = ws.influence[c * n + old];
                out.belief[c * n + new] = ws.belief[c * n + old];
                out.tech_capability[c * n + new] = ws.tech_capability[c * n + old];
            }
            for (other, &other_new) in sigma.iter().enumerate() {
                let (i, j) = (old * n + other, new * n + other_new);
                out.civ_war_since[j] = ws.civ_war_since[i];
                out.civ_grudge[j] = ws.civ_grudge[i];
                out.standing_relations[j] = ws.standing_relations[i];
            }
        }
        out
    }

    /// 6 cells on `Grid::new(6, _)`; civ 1 sits between civ 0 and civ 2 and is at war with both.
    fn two_front_world() -> WorldState {
        let mut ws = WorldState::with_dims(6, 3);
        for (c, standing) in [100.0, 110.0, 120.0, 130.0, 140.0, 150.0]
            .into_iter()
            .enumerate()
        {
            ws.seed_lineage_population(c, LIVE_SLOT, standing);
            ws.gpp[c] = 12.0;
        }
        ws.civ_home_cell = vec![0, 2, 5];
        ws.civ_state[0] = strong();
        ws.civ_state[1] = weak();
        ws.civ_state[2] = CivState {
            institutions: CivBand::Developed,
            ..strong()
        };
        for (cell, civ, level) in [
            (0, 0, 4),
            (1, 0, 2),
            (1, 1, 3),
            (2, 1, 4),
            (3, 1, 2),
            (3, 2, 1),
            (4, 2, 3),
            (5, 2, 4),
        ] {
            claim(&mut ws, cell, civ, level);
        }
        ws.tech_capability[5 * 3 + 2].bits[0] = 0b1011;
        for (a, b) in [(0, 1), (1, 2)] {
            ws.civ_war_since[a * 3 + b] = 0;
            ws.civ_war_since[b * 3 + a] = 0;
        }
        ws.civ_grudge[1] = 7;
        ws.civ_levers = levers();
        ws.civ_levers.war_end_threshold = 0.0;
        ws.civ_levers.war_cell_flip_floor_frac = 0.4; // floor 144
        ws
    }

    #[test]
    fn a_civ_in_two_wars_resolves_invariantly_under_civ_permutation() {
        let base = two_front_world();
        let grid = Grid::new(6, 1.0);
        let run = |ws: &WorldState| {
            let (mut next, _evs, conquests) = run_pass(ws, &grid, 2);
            apply_territorial_conquest(&mut next, &conquests, 6, 3);
            (next, casualty_field(ws, &grid), conquests.len())
        };
        let (a, field_a, flips_a) = run(&base);
        assert!(flips_a >= 2, "both fronts flip cells: {flips_a}");
        assert!(field_a.iter().filter(|&&r| r > 0.0).count() >= 2);

        for sigma in [[1, 0, 2], [2, 1, 0], [1, 2, 0]] {
            let (b, field_b, flips_b) = run(&permute(&base, &sigma));
            assert_eq!(flips_a, flips_b);
            assert_eq!(
                field_a, field_b,
                "casualties are per cell, free of civ labels"
            );
            let mut inv = [0; 3];
            for (old, &new) in sigma.iter().enumerate() {
                inv[new] = old;
            }
            let back = permute(&b, &inv);
            assert_eq!(back.civ_war_since, a.civ_war_since, "sigma {sigma:?}");
            assert_eq!(back.civ_grudge, a.civ_grudge, "sigma {sigma:?}");
            assert_eq!(back.influence, a.influence, "sigma {sigma:?}");
            assert_eq!(back.civ_state, a.civ_state, "sigma {sigma:?}");
        }
    }

    #[test]
    fn neutral_levers_are_inert() {
        let grid = Grid::new(4, 1.0);
        let mut ws = war_world();
        ws.civ_levers = CivDetailLevers::NEUTRAL;
        ws.civ_war_since[1] = 0;
        ws.civ_war_since[2] = 0;
        ws.civ_grudge[1] = 9;
        let (next, evs, conquests) = run_pass(&ws, &grid, 0);
        assert_eq!(next, ws, "pass writes nothing");
        assert!(evs.is_empty() && conquests.is_empty());
        assert!(casualty_field(&ws, &grid).is_empty(), "no war term");
        assert!(affinity_encounter(&ws, 0, 1).is_none(), "no stance term");
        assert!(!alliance_terms_active(&ws));
    }

    fn stance_after(ws: &WorldState) -> (u8, Vec<u16>) {
        let mut next = ws.clone();
        let mut evs = Vec::new();
        advance_standing_relations(ws, &mut next, 1.0, 1, &mut evs);
        (next.standing_relations[1], labels(&evs))
    }

    #[test]
    fn alliance_terms_warm_like_minded_and_cool_divergent_pairs() {
        let mut ws = war_world();
        ws.standing_relations[1] = 10;
        // Identical worldview, shared religion: Lapse leaks 10→9, affinity warms +2 ⇒ 11.
        assert_eq!(stance_after(&ws).0, 11);

        let mut off = ws.clone();
        off.civ_levers = CivDetailLevers::NEUTRAL;
        assert_eq!(stance_after(&off).0, 9, "off-lever: the bare leak");

        let mut infidel = ws.clone();
        infidel.belief[3 * 2 + 1].religion = 4;
        assert_eq!(
            stance_after(&infidel).0,
            9,
            "a different religion blocks warming"
        );

        // Fully divergent worldview (gap 1 >= 0.6) cools; leaving the allied band dissolves the alliance.
        let mut divergent = ws.clone();
        divergent.belief[3 * 2 + 1].worldview = [4; BELIEF_DESCRIPTOR_WIDTH];
        divergent.standing_relations[1] = 13;
        assert!(relations_allied(13));
        let (stance, beats) = stance_after(&divergent);
        assert_eq!(stance, 10, "13 leaks to 12, cools to 10");
        assert!(beats.contains(&CIV_ALLIANCE_DISSOLVED_BEAT_LABEL));
        let mut unmet = divergent.clone();
        unmet.standing_relations[1] = STANDING_RELATIONS_NEUTRAL;
        assert_eq!(
            stance_after(&unmet).0,
            STANDING_RELATIONS_NEUTRAL,
            "pairs that never met are untouched"
        );

        let mut warring = ws.clone();
        warring.civ_war_since[1] = 0;
        warring.civ_war_since[2] = 0;
        assert_eq!(
            stance_after(&warring).0,
            8,
            "at war: cools as war, no affinity warming"
        );
    }
}
