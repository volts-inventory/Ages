//! The P0 placeholder [`PlaceholderEngine`] (BACKLOG P0-ENGINE-PLACEHOLDER, AC-P0-02).
//!
//! A single engine that exercises the substrate end-to-end with one paired flux per committed
//! transition. It draws via the coordinate RNG ([`DrawAddr`]), moves one paired flux via the
//! transfer-mediated reservoir handle (writing its owned disjoint `next` arrays via `&mut`), emits
//! one [`Event::Beat`] whose archetype label carries a SECOND independent draw, and NEVER panics. It
//! is the engine the P0 sub-smoke runs twice for byte-identity (AC-P0-01) + conservation closure
//! (AC-P0-02), and the engine the RNG-independence harness (AC-P0-04) perturbs.
//!
//! (The P0 placeholder sizes its flux purely from the coordinate-RNG draw, so it reads no committed
//! `prev`/`next` nutrient — a real P1 engine would read `prev`. This keeps the placeholder a minimal,
//! state-independent exercise of the paired-transfer + closure substrate.)
//!
//! # Time-addressed draws read from `StepCtx` (D-014 enrichment)
//!
//! P0 had the placeholder HOLD the run seed and pin `macro_tick = 0` because the frozen
//! `Engine::advance` passed no tick / sub-step coordinate. P1's D-014 amendment threads a
//! [`StepCtx`] into `advance`, so the placeholder is now a ZERO-SIZED engine that reads
//! `ctx.seed` / `ctx.draw_schema_version` / `ctx.macro_tick` / `ctx.sub_step_coord` from the host
//! and addresses its draws with the REAL per-firing coordinate. The host (`step_with`) holds the
//! seed/draw-schema (from the [`Header`]) and the macro tick (from its committed loop) — the engine
//! no longer holds them.
//!
//! Determinism (AC-P0-01) still holds: each draw is a pure function of `(build, ctx-coordinate,
//! engine fields)`, so two runs on the same build with the same `RunCtx` produce byte-identical
//! draws, flux, and beats. AC-P0-04 still holds: each draw is reached by its OWN distinct coordinate
//! (distinct `purpose_tag`), so inserting/removing/reordering one draw perturbs no other.

use ages_engine::{Engine, EngineSet, EngineSetError, RateClass, Reservoirs, StepCtx};
use ages_numerics::{draw_u64, draw_unit, DrawAddr};
use ages_schedule::Schedule;
use ages_world::{BeatKind, Event, StepError, WorldState};

/// The engine number (`1..=12`) chosen for the placeholder. We pin `1`: it is the lowest free engine
/// number, and no real engine has claimed it at P0 (the Star..Knowledge engines land in P1+ and will
/// take their own numbers). The ID is BOTH the engine number and the canonical intra-tier ordering
/// key; pinning a single explicit value keeps the host's firing order a pure function of the IDs
/// present.
const PLACEHOLDER_ENGINE_ID: u8 = 1;

/// `purpose_tag` for the draw that SIZES the paired flux amount.
const PURPOSE_TAG_AMOUNT: u16 = 0;
/// `purpose_tag` for the SECOND, independent draw (proves AC-P0-04 readiness: ≥2 distinct-address
/// draws). It is reached by its own coordinate, so it neither inherits nor perturbs the amount draw.
const PURPOSE_TAG_SECONDARY: u16 = 1;

/// The fixed source / destination nutrient cells the single paired flux moves between. Cells `0` and
/// `1` are distinct and in range whenever the world has `>= 2` cells; the `< 2` case is a total
/// no-op (see [`PlaceholderEngine::advance`]). Typed `u32` so they double as the draw `cell_index`
/// coordinate (a `u32` field) with no lossy cast; widened to `usize` for the transfer indices.
const FLUX_SRC_CELL: u32 = 0;
/// The destination cell of the single paired flux (see [`FLUX_SRC_CELL`]).
const FLUX_DST_CELL: u32 = 1;

/// The placeholder engine (BACKLOG P0-ENGINE-PLACEHOLDER). It is ZERO-SIZED: the run seed +
/// draw-schema version + macro tick + sub-step coordinate all arrive per-firing in the [`StepCtx`]
/// the host threads into [`Engine::advance`] (D-014), so the engine HOLDS no run state.
///
/// Build one with [`PlaceholderEngine::new`], then register it into a host [`EngineSet`] (directly,
/// or via [`engine_set`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct PlaceholderEngine;

impl PlaceholderEngine {
    /// Build the placeholder engine (zero-sized — all run coordinates arrive via [`StepCtx`]).
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// The pinned base [`DrawAddr`] for this engine's draws, built from the per-firing [`StepCtx`]:
    /// the host-supplied seed + draw-schema version + macro tick + sub-step coordinate, with this
    /// engine's id and cell/civ 0. Callers vary `purpose_tag` / `cell_index` from here to reach
    /// DISTINCT coordinates.
    fn base_addr(ctx: &StepCtx) -> DrawAddr {
        DrawAddr {
            seed: ctx.seed,
            draw_schema_version: ctx.draw_schema_version,
            macro_tick: ctx.macro_tick,
            sub_step_coord: ctx.sub_step_coord,
            engine_id: Self::ID,
            cell_index: 0,
            civ_index: 0,
            purpose_tag: 0,
        }
    }

    /// The [`DrawAddr`] sizing the paired flux amount (the source cell + the amount purpose tag).
    fn amount_addr(ctx: &StepCtx) -> DrawAddr {
        DrawAddr {
            cell_index: FLUX_SRC_CELL,
            purpose_tag: PURPOSE_TAG_AMOUNT,
            ..Self::base_addr(ctx)
        }
    }

    /// The SECOND, independent draw's [`DrawAddr`] (distinct `purpose_tag` — AC-P0-04 readiness).
    fn secondary_addr(ctx: &StepCtx) -> DrawAddr {
        DrawAddr {
            cell_index: FLUX_DST_CELL,
            purpose_tag: PURPOSE_TAG_SECONDARY,
            ..Self::base_addr(ctx)
        }
    }
}

impl Engine for PlaceholderEngine {
    /// Engine number `1` (the lowest free engine number at P0 — see [`PLACEHOLDER_ENGINE_ID`]).
    const ID: u8 = PLACEHOLDER_ENGINE_ID;
    /// Fast tier. On the sterile-quiescent sub-smoke `n_sub == 1`, so any tier fires exactly once; we
    /// pin Fast as a defensible default (the fine-tier phase nearest the committed transition).
    const RATE: RateClass = RateClass::Fast;

    /// Advance one (sub-)step: make ≥2 distinct-address coordinate draws (addressed from `ctx`), move
    /// ONE paired flux that conserves by construction, and emit one [`Event::Beat`]. NEVER panics.
    ///
    /// # The paired flux
    ///
    /// Exactly ONE [`Reservoirs::transfer_cells`] from [`FLUX_SRC_CELL`] to [`FLUX_DST_CELL`], sized
    /// by `amount` (below). A paired transfer debits and credits the identical bit pattern, so the
    /// global nutrient sum is conserved BY CONSTRUCTION — the engine does NOT run its own closure
    /// check (the host runs it after the committed macro transition).
    ///
    /// # The ≥2 distinct-address draws (both OBSERVABLE)
    ///
    /// Two draws at coordinates differing in `purpose_tag` (and `cell_index`): one (`draw_unit`) sizes
    /// the flux `amount` (a small, finite, non-negative scalar — OBSERVABLE in the committed nutrient),
    /// the other (`draw_u64`) sets the emitted beat's `archetype_label` (OBSERVABLE in `evs`). Both
    /// effects are observable in `advance`'s output, so the AC-P0-04 harness can insert/remove/reorder
    /// either draw and observe that the OTHER is unchanged (the coordinate RNG is stateless, so each
    /// draw is a pure function of its OWN address — independent of any other draw's presence/order).
    ///
    /// # Totality (the degenerate cases, handled as VALUES — never a panic)
    ///
    /// If the world has `< 2` cells, or `transfer_cells` returns ANY [`ages_world::CellTransferError`],
    /// the engine performs a NO-OP for the flux and still returns `Ok(())`: a placeholder that cannot
    /// place its flux must not fail the run. A `CellTransferError` is NOT a kernel failure ("nothing to
    /// move"), so it is deliberately NOT propagated as a [`StepError`]. The beat is still emitted.
    ///
    /// # Mid-advance read rule (Mi2)
    ///
    /// We never read `next.nutrient()` here (it is detached/empty inside the host's `with_reservoirs`
    /// scope). The flux amount is derived purely from the coordinate RNG draw, not from committed
    /// nutrient, so no `prev`/`arms` read is even required.
    fn advance(
        &self,
        ctx: &StepCtx,
        _prev: &WorldState,
        _next: &mut WorldState,
        arms: &mut Reservoirs,
        _sched: &Schedule,
        evs: &mut Vec<Event>,
    ) -> Result<(), StepError> {
        // Two draws at DISTINCT per-firing coordinates (distinct purpose_tag + cell_index), both
        // OBSERVABLE in advance's output (AC-P0-04 readiness): the amount draw -> the flux, the
        // secondary draw -> the beat's archetype label. Both are always computed, regardless of
        // whether the flux can be placed.
        let amount_draw = draw_unit(Self::amount_addr(ctx));
        let archetype_label = beat_label(Self::secondary_addr(ctx));

        // Size the paired flux from the amount draw: `draw_unit` is in [0, 1), so this is finite and
        // non-negative by construction (the only inputs `transfer` refuses are non-finite/negative).
        let amount = flux_amount(amount_draw);

        // Move ONE paired flux 0 -> 1 if there are >= 2 cells. The transfer conserves by construction.
        // Degenerate cases (< 2 cells, or any CellTransferError) are a TOTAL no-op, NOT a StepError:
        // a placeholder that cannot place its flux must not fail the run ("nothing to move").
        if arms.n_cells() >= 2 {
            // `u32 as usize` is a widening cast (lossless on every supported target).
            let _ = arms.transfer_cells(FLUX_SRC_CELL as usize, FLUX_DST_CELL as usize, amount);
        }

        // Emit exactly one Beat per transition; its archetype label carries the SECOND independent
        // draw (so that draw is observable, and a future AC-P0-04 harness can perturb it).
        evs.push(Event::Beat(BeatKind::at(archetype_label, ctx.macro_tick)));

        Ok(())
    }
}

/// Size the paired flux amount from a unit draw in `[0, 1)`.
///
/// Scales the draw to a small positive band so the flux is OBSERVABLE (moves quantity) yet stays
/// finite and non-negative — exactly the inputs the paired `transfer` accepts. Pure / deterministic:
/// the same draw yields the same amount on every build (no transcendental ops).
fn flux_amount(draw: f64) -> f64 {
    // `draw` in [0, 1) -> amount in [0, FLUX_SCALE). Finite and non-negative by construction.
    const FLUX_SCALE: f64 = 1.0;
    draw * FLUX_SCALE
}

/// Derive the emitted beat's `archetype_label` from the SECOND independent draw at `addr`.
///
/// Takes the low 16 bits of the raw `draw_u64` hash via `to_le_bytes` — a pure, total, cast-free
/// (no `as`-truncation) map from the draw to a `u16` label. This makes the second draw OBSERVABLE in
/// `advance`'s output (the beat), so AC-P0-04 perturbation is detectable, while staying byte-identical
/// across runs of the same build+seed (the draw is a pure function of its address).
fn beat_label(addr: DrawAddr) -> u16 {
    let bytes = draw_u64(addr).to_le_bytes();
    u16::from_le_bytes([bytes[0], bytes[1]])
}

/// Build a host [`EngineSet`] containing ONLY the placeholder.
///
/// The run seed / draw-schema version are no longer injected into the engine — the host supplies
/// them per-firing via [`StepCtx`] (D-014). The CLI / harness builds an [`ages_engine::RunCtx`] from
/// the [`ages_world::Header`] and threads it through `step_with`.
///
/// # Errors
///
/// Returns the [`EngineSetError`] from [`EngineSet::register`] (it cannot trigger here — the
/// placeholder's `ID` is the in-range, non-duplicated `1` — but the result is surfaced honestly
/// rather than swallowed, NF-7).
pub fn engine_set() -> Result<EngineSet, EngineSetError> {
    EngineSet::new().register(PlaceholderEngine::new())
}

#[cfg(test)]
#[allow(clippy::float_cmp, clippy::expect_used)]
mod tests {
    use super::*;
    use ages_engine::{step_with, RunCtx};
    use ages_schedule::EpochClass;
    use ages_world::Stock;

    /// A sterile-quiescent schedule with the given fine sub-step count.
    fn schedule(n_sub: u32) -> Schedule {
        Schedule {
            dt_macro: 1.0,
            n_sub,
            epoch: EpochClass::SterileQuiescent,
        }
    }

    fn world(n_cells: usize) -> WorldState {
        WorldState::with_dims(n_cells, 0)
    }

    fn nutrient_sum(ws: &WorldState) -> f64 {
        ws.nutrient().iter().map(Stock::value).sum()
    }

    const TEST_SEED: u64 = 0x0123_4567_89ab_cdef;
    const TEST_DSV: u16 = 1;

    /// The run coordinate the tests drive `step_with` with (the host's role under D-014).
    fn run_ctx(seed: u64) -> RunCtx {
        RunCtx {
            seed,
            draw_schema_version: TEST_DSV,
            macro_tick: 0,
        }
    }

    fn set() -> EngineSet {
        engine_set().expect("placeholder id 1 registers")
    }

    /// The `StepCtx` the host builds for the placeholder's FAST-tier firing on an `n_sub == 1`
    /// schedule: the single fine sub-step's coordinate is fraction `0` (`floor(0/1 * 2^32)`), dt = 1.
    /// Tests reconstruct the engine's draw coordinates against this — matching what `step_with`
    /// threads in — so a drift between the engine and the host is caught.
    /// A leaked default fixture grid for this engine's ctx-builder — Placeholder does NOT read
    /// `ctx.grid` (only `civilizations` does, D-048#4), so a single small leaked grid satisfies
    /// the `StepCtx<'g>` borrow without per-call churn.
    fn fixture_grid() -> &'static ages_engine::Grid {
        use std::sync::OnceLock;
        static GRID: OnceLock<ages_engine::Grid> = OnceLock::new();
        GRID.get_or_init(|| ages_engine::Grid::new(8, 1.0))
    }

    fn fast_ctx(seed: u64) -> StepCtx<'static> {
        StepCtx {
            seed,
            draw_schema_version: TEST_DSV,
            macro_tick: 0,
            sub_step_coord: 0,
            dt: 1.0,
            grid: fixture_grid(),
        }
    }

    #[test]
    fn ac_p0_02_step_with_conserves_and_passes_closure() {
        // AC-P0-02: a step_with run on a >= 2-cell world returns Ok and the in-kernel conservation
        // closure PASSES (the paired flux conserves). The global nutrient sum before == after.
        let prev = world(8);
        let before = nutrient_sum(&prev);
        let (next, _evs) = step_with(&prev, &schedule(1), &set(), run_ctx(TEST_SEED))
            .expect("paired flux conserves");
        let after = nutrient_sum(&next);
        assert_eq!(
            before, after,
            "paired flux must conserve the global nutrient sum"
        );
    }

    #[test]
    fn ac_p0_01_step_with_is_byte_identical_on_repeat() {
        // AC-P0-01: step_with run TWICE on the same prev+schedule+engine+RunCtx yields structurally
        // equal (WorldState, Vec<Event>), and bit-identical nutrient cell values.
        let prev = world(6);
        let sched = schedule(1);
        let a = step_with(&prev, &sched, &set(), run_ctx(TEST_SEED)).expect("a");
        let b = step_with(&prev, &sched, &set(), run_ctx(TEST_SEED)).expect("b");
        assert_eq!(a.0, b.0, "world states must be structurally equal");
        assert_eq!(a.1, b.1, "event vectors must be structurally equal");
        // Bit-identical nutrient cells (FP determinism, not just structural ==).
        for (x, y) in a.0.nutrient().iter().zip(b.0.nutrient()) {
            assert_eq!(
                x.value().to_bits(),
                y.value().to_bits(),
                "nutrient cells must be bit-identical"
            );
        }
    }

    #[test]
    fn ac_p0_02_flux_actually_moves_quantity() {
        // The paired flux is OBSERVABLE: cell 1 gains, cell 0 loses (and the pair still conserves).
        // The amount is reconstructed at the SAME coordinate the host threads in (`fast_ctx`).
        let prev = world(2);
        let (next, _evs) =
            step_with(&prev, &schedule(1), &set(), run_ctx(TEST_SEED)).expect("conserves");
        let amount = flux_amount(draw_unit(PlaceholderEngine::amount_addr(&fast_ctx(
            TEST_SEED,
        ))));
        assert!(
            amount > 0.0,
            "test seed must yield a positive flux to observe a move"
        );
        assert_eq!(
            next.nutrient()[FLUX_DST_CELL as usize].value(),
            amount,
            "dst gains the amount"
        );
        assert_eq!(
            next.nutrient()[FLUX_SRC_CELL as usize].value(),
            -amount,
            "src loses the amount"
        );
    }

    #[test]
    fn ac_p0_04_makes_two_distinct_address_reproducible_draws() {
        // AC-P0-04 readiness: the engine makes >= 2 draws at DISTINCT DrawAddr, and each value is a
        // pure function of its address (re-deriving the address reproduces the value).
        let ctx = fast_ctx(TEST_SEED);
        let a1 = PlaceholderEngine::amount_addr(&ctx);
        let a2 = PlaceholderEngine::secondary_addr(&ctx);
        assert_ne!(a1, a2, "the two draws must use DISTINCT coordinates");
        assert_ne!(a1.purpose_tag, a2.purpose_tag, "distinct purpose_tag");
        // Distinct coordinates yield distinct values (overwhelmingly), and each is reproducible.
        assert_ne!(
            draw_unit(a1),
            draw_unit(a2),
            "distinct addresses -> distinct draws"
        );
        assert_eq!(
            draw_unit(a1),
            draw_unit(PlaceholderEngine::amount_addr(&ctx)),
            "draw is a pure fn of its address"
        );
        assert_eq!(
            draw_unit(a2),
            draw_unit(PlaceholderEngine::secondary_addr(&ctx)),
            "draw is a pure fn of its address"
        );
    }

    #[test]
    fn ac_p0_04_draw_coordinates_come_from_the_step_ctx() {
        // D-014: the draw coordinates are READ from the host-supplied StepCtx (seed, macro_tick,
        // sub_step_coord), not held by the engine. A different macro_tick / sub_step_coord moves the
        // coordinate (proving the ctx fields are load-bearing).
        let ctx = fast_ctx(TEST_SEED);
        let a = PlaceholderEngine::amount_addr(&ctx);
        assert_eq!(a.macro_tick, ctx.macro_tick);
        assert_eq!(a.sub_step_coord, ctx.sub_step_coord);
        assert_eq!(a.engine_id, PlaceholderEngine::ID);
        assert_eq!(a.seed, TEST_SEED);
        assert_eq!(a.draw_schema_version, TEST_DSV);

        // A later macro tick reaches a DISTINCT coordinate -> a distinct draw (time-addressed).
        let mut later = ctx;
        later.macro_tick = 7;
        assert_ne!(
            draw_unit(a),
            draw_unit(PlaceholderEngine::amount_addr(&later)),
            "a different macro_tick must move the draw (time-addressed)"
        );
    }

    #[test]
    fn totality_zero_cell_world_is_a_noop_ok() {
        // A 0-cell world: the flux is a total no-op, the run returns Ok, never panics.
        let prev = world(0);
        let (next, evs) = step_with(&prev, &schedule(1), &set(), run_ctx(TEST_SEED))
            .expect("0-cell is a no-op Ok");
        assert_eq!(next, prev, "no cells -> no move");
        // The beat is still emitted on the single fine sub-step.
        assert_eq!(evs.len(), 1);
    }

    #[test]
    fn totality_one_cell_world_is_a_noop_ok() {
        // A 1-cell world: < 2 cells -> total no-op flux, Ok, never panics. The single cell is unchanged.
        let prev = world(1);
        let before = nutrient_sum(&prev);
        let (next, evs) = step_with(&prev, &schedule(1), &set(), run_ctx(TEST_SEED))
            .expect("1-cell is a no-op Ok");
        assert_eq!(nutrient_sum(&next), before, "no move on a single cell");
        assert_eq!(next.nutrient()[0].value(), prev.nutrient()[0].value());
        assert_eq!(evs.len(), 1);
    }

    #[test]
    fn beat_emission_emits_one_beat_carrying_the_second_draw() {
        // Beat emission: the run emits exactly one Event::Beat whose archetype label carries the
        // SECOND independent draw (now OBSERVABLE, so AC-P0-04 perturbation is detectable). The label
        // is a pure function of the secondary address, so it is reproducible.
        let (_next, evs) =
            step_with(&world(4), &schedule(1), &set(), run_ctx(TEST_SEED)).expect("conserves");
        assert_eq!(evs.len(), 1);
        let expected_label = beat_label(PlaceholderEngine::secondary_addr(&fast_ctx(TEST_SEED)));
        assert!(
            matches!(evs[0], Event::Beat(b) if b.archetype_label == expected_label),
            "the placeholder emits one Beat carrying the secondary-draw label"
        );
    }

    #[test]
    fn the_second_draw_is_observable_and_perturbing_it_does_not_change_the_flux() {
        // AC-P0-04 readiness, strengthened: the secondary draw is OBSERVABLE in the beat label, and a
        // different secondary coordinate (a "perturbed" dummy draw) changes ONLY the label, never the
        // amount draw / flux — the coordinate RNG is independent per address.
        let ctx = fast_ctx(TEST_SEED);
        let label = beat_label(PlaceholderEngine::secondary_addr(&ctx));
        // A perturbed dummy draw at a DIFFERENT coordinate yields a (overwhelmingly) different label
        // but the amount draw is addressed independently, so the flux is unchanged.
        let mut perturbed = PlaceholderEngine::secondary_addr(&ctx);
        perturbed.purpose_tag = 9;
        assert_ne!(
            beat_label(perturbed),
            label,
            "perturbing the dummy draw changes its own output"
        );
        // Independence is STRUCTURAL: the amount draw is reached by its OWN coordinate, DISTINCT from
        // both the original and the perturbed dummy address. Because the coordinate RNG is stateless
        // (each draw is a pure function of its address), a draw at a distinct address cannot be
        // affected by the dummy draw's presence/value. These `assert_ne`s are load-bearing — they
        // would fail if the amount coordinate ever collided with a dummy coordinate.
        assert_ne!(
            PlaceholderEngine::amount_addr(&ctx),
            PlaceholderEngine::secondary_addr(&ctx),
            "amount draw uses a coordinate distinct from the dummy"
        );
        assert_ne!(
            PlaceholderEngine::amount_addr(&ctx),
            perturbed,
            "amount draw uses a coordinate distinct from the perturbed dummy"
        );
    }

    #[test]
    fn different_seeds_yield_different_flux_and_draws() {
        // The flux/draws depend on the host-supplied seed: two runs with different RunCtx seeds
        // produce different committed worlds (the seed is load-bearing, threaded via StepCtx).
        let prev = world(2);
        let a = step_with(&prev, &schedule(1), &set(), run_ctx(1)).expect("a");
        let b = step_with(&prev, &schedule(1), &set(), run_ctx(2)).expect("b");
        // Overwhelmingly the two seeds yield different flux magnitudes -> different committed cells.
        assert_ne!(
            a.0.nutrient()[FLUX_DST_CELL as usize].value().to_bits(),
            b.0.nutrient()[FLUX_DST_CELL as usize].value().to_bits(),
            "distinct seeds must perturb the flux"
        );
    }

    #[test]
    fn flux_amount_is_finite_non_negative_over_the_unit_interval() {
        // flux_amount over [0, 1) is finite and non-negative (the inputs paired `transfer` accepts).
        for k in 0..1000u32 {
            let draw = f64::from(k) / 1000.0;
            let amount = flux_amount(draw);
            assert!(amount.is_finite(), "amount must be finite for draw {draw}");
            assert!(amount >= 0.0, "amount must be non-negative for draw {draw}");
        }
    }

    #[test]
    fn engine_set_drives_a_conserving_step() {
        // The convenience path builds a registerable set that drives a conserving step_with.
        let prev = world(4);
        let before = nutrient_sum(&prev);
        let es = engine_set().expect("registers");
        let (next, evs) =
            step_with(&prev, &schedule(1), &es, run_ctx(TEST_SEED)).expect("conserves");
        assert_eq!(before, nutrient_sum(&next));
        assert_eq!(evs.len(), 1);
    }

    #[test]
    fn multi_sub_step_world_still_conserves_and_beats_per_step() {
        // Defensive: even though sterile-quiescent is n_sub == 1, a finer schedule still conserves
        // (every flux is paired) and emits one beat per fired fast-tier sub-step.
        let prev = world(5);
        let before = nutrient_sum(&prev);
        let (next, evs) =
            step_with(&prev, &schedule(4), &set(), run_ctx(TEST_SEED)).expect("conserves");
        assert_eq!(before, nutrient_sum(&next), "every paired flux conserves");
        assert_eq!(evs.len(), 4, "one beat per fast-tier sub-step");
    }
}
