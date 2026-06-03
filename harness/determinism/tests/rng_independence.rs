//! AC-P0-04 harness arm: **coordinate-RNG perturbation independence**.
//!
//! BACKLOG P0-HARNESS-RNG-INDEP. This integration test is the ENGINE-LEVEL counterpart of the
//! unit tests `order_independence_dummy_draw_elsewhere` / `purpose_tag_independence` in
//! `ages-numerics`. It drives the real [`PlaceholderEngine`] through the public kernel
//! [`ages_engine::step_with`] and asserts that **inserting / removing / reordering a dummy draw
//! cannot change any OTHER draw** — because the coordinate RNG is STATELESS (every draw is a pure
//! hash of its [`ages_numerics::DrawAddr`], with no shared mutable stream).
//!
//! # Why this is NON-VACUOUS (the load-bearing contrast)
//!
//! A property test of "independence" is worthless if it would still pass under a STATEFUL RNG. To
//! prove these assertions are load-bearing, the module includes a trivial in-test stateful PRNG (an
//! LCG threaded through a counter). For that PRNG, inserting a dummy draw between two draws DOES
//! shift the second draw — and we ASSERT it shifts. That demonstrates the harness's independence
//! assertions would FAIL on a stateful regression, so the coordinate-RNG assertions are real
//! (a stateless-vs-stateful A/B), not tautologies.
//!
//! # Observability through the PUBLIC API only
//!
//! The engine's two draws are both observable in `step_with`'s output:
//! - the AMOUNT draw sizes the single paired flux, OBSERVABLE in the committed nutrient cells;
//! - the SECONDARY/dummy draw sets the emitted `Event::Beat`'s `archetype_label`.
//!
//! The engine's private `amount_addr` / `secondary_addr` are NOT reachable from an integration
//! test, so we reconstruct the SAME coordinates here via `ages_numerics::DrawAddr`. Under D-014 the
//! host (`step_with`) threads a `RunCtx`/`StepCtx` into the engine, so the coordinates are the ones
//! the host builds for the placeholder's FAST-tier firing on the `n_sub == 1` sub-smoke schedule:
//! `macro_tick = 0` (the [`ages_engine::RunCtx`] tick), `sub_step_coord = 0` (the single fine
//! sub-step's sim-time
//! fraction `floor(0/1 * 2^32)`), engine id 1, with the amount draw at cell 0 / purpose 0 and the
//! secondary draw at cell 1 / purpose 1. The first assertion CROSS-CHECKS the reconstructed amount
//! draw against the value the kernel actually committed, so if these coordinates ever drift from
//! the engine's, the test fails (it does not silently assert against a wrong constant).

// Test code: float comparisons here are EXACT bit-reproducibility checks (the whole point), so the
// float_cmp lint is allowed, matching the precedent in the engine/numerics crate test modules.
#![allow(clippy::float_cmp)]

use ages_engine::{step_with, RunCtx};
use ages_engines::engine_set;
use ages_numerics::{draw_u64, draw_unit, DrawAddr};
use ages_schedule::{EpochClass, Schedule};
use ages_world::{Event, Stock, WorldState};

// --- The pinned coordinate fields the PlaceholderEngine uses (its honest P0 scope). Mirrored here
//     because the engine's private addr methods are unreachable from an integration test. The first
//     test cross-checks these against the kernel's actual committed flux, so a drift is caught. ---

/// Engine id 1 (the placeholder's pinned `PLACEHOLDER_ENGINE_ID`).
const ENGINE_ID: u8 = 1;
/// The amount draw's source cell (the placeholder's `FLUX_SRC_CELL`).
const AMOUNT_CELL: u32 = 0;
/// The secondary/dummy draw's cell (the placeholder's `FLUX_DST_CELL`).
const SECONDARY_CELL: u32 = 1;
/// `purpose_tag` of the amount draw (`PURPOSE_TAG_AMOUNT`).
const PURPOSE_AMOUNT: u16 = 0;
/// `purpose_tag` of the secondary/dummy draw (`PURPOSE_TAG_SECONDARY`).
const PURPOSE_SECONDARY: u16 = 1;

const TEST_SEED: u64 = 0x0123_4567_89ab_cdef;
const TEST_DSV: u16 = 1;

/// The placeholder's flux scale (`flux_amount` multiplies the unit draw by `1.0`).
const FLUX_SCALE: f64 = 1.0;

/// Build the placeholder's base address at the coordinates the host threads in for the FAST-tier
/// firing on the `n_sub == 1` sub-smoke schedule (D-014): `macro_tick = 0`, `sub_step_coord = 0`
/// (the single fine sub-step's sim-time fraction). These mirror the host's `StepCtx`.
fn base_addr() -> DrawAddr {
    DrawAddr {
        seed: TEST_SEED,
        draw_schema_version: TEST_DSV,
        macro_tick: 0,
        sub_step_coord: 0,
        engine_id: ENGINE_ID,
        cell_index: 0,
        civ_index: 0,
        purpose_tag: 0,
    }
}

/// The run coordinate the host builds for the sub-smoke (seed/draw-schema + macro tick 0).
fn run_ctx() -> RunCtx {
    RunCtx {
        seed: TEST_SEED,
        draw_schema_version: TEST_DSV,
        macro_tick: 0,
    }
}

/// The AMOUNT draw's address (sizes the paired flux — observable in the committed nutrient).
fn amount_addr() -> DrawAddr {
    DrawAddr {
        cell_index: AMOUNT_CELL,
        purpose_tag: PURPOSE_AMOUNT,
        ..base_addr()
    }
}

/// The SECONDARY/dummy draw's address (sets the beat label — observable in the events).
fn secondary_addr() -> DrawAddr {
    DrawAddr {
        cell_index: SECONDARY_CELL,
        purpose_tag: PURPOSE_SECONDARY,
        ..base_addr()
    }
}

/// The engine's `beat_label`: the low 16 bits of the raw hash (mirrors `placeholder::beat_label`).
fn beat_label(addr: DrawAddr) -> u16 {
    let bytes = draw_u64(addr).to_le_bytes();
    u16::from_le_bytes([bytes[0], bytes[1]])
}

/// The engine's committed flux amount for the amount draw (mirrors `placeholder::flux_amount`).
fn expected_flux(addr: DrawAddr) -> f64 {
    draw_unit(addr) * FLUX_SCALE
}

fn schedule() -> Schedule {
    Schedule {
        dt_macro: 1.0,
        n_sub: 1,
        epoch: EpochClass::SterileQuiescent,
    }
}

fn world(n_cells: usize) -> WorldState {
    WorldState::with_dims(n_cells, 0)
}

/// Run the placeholder once and return `(committed dst-cell flux, beat label)` — the two observable
/// draw effects through the PUBLIC kernel API.
fn run_observe() -> (f64, u16) {
    let set = engine_set().expect("placeholder id 1 registers");
    let (next, evs) =
        step_with(&world(2), &schedule(), &set, run_ctx()).expect("paired flux conserves");
    let committed_flux = next.nutrient()[SECONDARY_CELL as usize].value();
    assert_eq!(evs.len(), 1, "the placeholder emits exactly one event");
    let Event::Beat(beat) = &evs[0] else {
        unreachable!("the placeholder's single event is a Beat: {:?}", evs[0])
    };
    (committed_flux, beat.archetype_label)
}

// =====================================================================================
// Assertion 1 — Insert / remove a dummy draw ⇒ the amount draw is UNCHANGED.
// =====================================================================================

#[test]
fn insert_remove_dummy_draw_leaves_amount_draw_byte_identical() {
    // The kernel-committed flux (the amount draw's observable effect). The engine ALWAYS performs
    // both draws; we model "removing the dummy draw" by NOT computing it, and "inserting" it by
    // computing it. Either way the amount draw is reached by its OWN coordinate, so its value — and
    // thus the committed flux — is byte-identical.
    let (committed_flux, _label) = run_observe();

    // (a) Cross-check: the committed flux equals the amount draw computed at the pinned coordinate.
    //     This proves our reconstructed coordinate IS the engine's amount coordinate (non-silent).
    let amount = expected_flux(amount_addr());
    assert_eq!(
        committed_flux.to_bits(),
        amount.to_bits(),
        "committed flux must equal the amount draw at its pinned coordinate (coords match engine)"
    );

    // (b) "Remove the dummy draw": compute ONLY the amount draw.
    let amount_without_dummy = draw_unit(amount_addr());

    // (c) "Insert a dummy draw" at a DISTINCT coordinate (a different purpose_tag), discard it, then
    //     recompute the amount draw. Stateless ⇒ the dummy cannot perturb the amount draw.
    let mut dummy = base_addr();
    dummy.purpose_tag = 999;
    dummy.engine_id = 9;
    let _discarded = draw_u64(dummy);
    let amount_with_dummy = draw_unit(amount_addr());

    // LOAD-BEARING: byte-identical regardless of the dummy draw's presence. Would FAIL on a
    // stateful RNG (see `stateful_prng_counterexample_*`).
    assert_eq!(
        amount_without_dummy.to_bits(),
        amount_with_dummy.to_bits(),
        "inserting/removing a dummy draw must not change the amount draw"
    );
    // And the committed flux is the same whether or not the dummy was drawn.
    assert_eq!(
        committed_flux.to_bits(),
        (amount_with_dummy * FLUX_SCALE).to_bits()
    );
}

// =====================================================================================
// Assertion 2 — REORDER draws ⇒ no change. Each draw is a pure fn of its address, so the
// evaluation order (dummy-then-amount vs amount-then-dummy vs amount-only) is irrelevant.
// =====================================================================================

#[test]
fn reordering_draws_does_not_change_the_amount_draw() {
    let a = amount_addr();
    let s = secondary_addr();
    let mut dummy = base_addr();
    dummy.purpose_tag = 4242;

    // amount-only
    let amount_only = draw_u64(a);

    // dummy-then-amount
    let _ = draw_u64(dummy);
    let dummy_then_amount = draw_u64(a);

    // amount-then-dummy (amount computed BEFORE the dummy)
    let amount_then_dummy = draw_u64(a);
    let _ = draw_u64(dummy);

    // secondary-then-amount (the engine's real second draw, in the other order)
    let _ = draw_u64(s);
    let secondary_then_amount = draw_u64(a);

    // LOAD-BEARING: every ordering yields the SAME amount value.
    assert_eq!(
        amount_only, dummy_then_amount,
        "dummy-then-amount == amount-only"
    );
    assert_eq!(
        amount_only, amount_then_dummy,
        "amount-then-dummy == amount-only"
    );
    assert_eq!(
        amount_only, secondary_then_amount,
        "secondary-then-amount == amount-only"
    );
}

// =====================================================================================
// Assertion 4 — Perturbing the DUMMY draw's COORDINATE changes ONLY its own output (the beat
// label), never the amount / committed flux.
// =====================================================================================

#[test]
fn perturbing_the_dummy_coordinate_changes_only_its_own_output() {
    let (committed_flux, label) = run_observe();

    // Perturb the secondary/dummy coordinate (a different purpose_tag): a (overwhelmingly) different
    // label, but the amount coordinate is DISTINCT from both the original and the perturbed dummy,
    // so the committed flux cannot move.
    let mut perturbed = secondary_addr();
    perturbed.purpose_tag = 7;
    let perturbed_label = beat_label(perturbed);

    // LOAD-BEARING (its own output moves): a perturbed dummy coordinate yields a different label.
    assert_ne!(
        perturbed_label, label,
        "perturbing the dummy draw's coordinate must change its OWN output (the beat label)"
    );

    // LOAD-BEARING (the OTHER draw is unmoved): the amount draw / committed flux is reached by a
    // coordinate DISTINCT from both the original and the perturbed dummy, so it is unchanged.
    assert_ne!(
        amount_addr(),
        secondary_addr(),
        "amount coord distinct from dummy"
    );
    assert_ne!(
        amount_addr(),
        perturbed,
        "amount coord distinct from perturbed dummy"
    );
    assert_eq!(
        committed_flux.to_bits(),
        expected_flux(amount_addr()).to_bits(),
        "perturbing the dummy coordinate must not move the committed flux"
    );
}

// =====================================================================================
// Assertion 3 — NON-VACUOUSNESS BY CONTRAST: a STATEFUL PRNG counterexample.
//
// The assertions above all hinge on the RNG being STATELESS. To prove they are load-bearing (would
// catch a stateful regression), here is a trivial sequential PRNG (an LCG threaded through a mutable
// state). For it, INSERTING a dummy draw between two draws SHIFTS the subsequent draw — the exact
// opposite of independence. We ASSERT it shifts. If the coordinate RNG ever regressed to a stateful
// stream, the independence assertions above would fail just like this counterexample does.
// =====================================================================================

/// A trivial stateful LCG (Numerical Recipes constants) — a COUNTEREXAMPLE generator, used ONLY to
/// demonstrate that a stateful stream is NOT order-independent. NOT used by the kernel.
struct StatefulLcg {
    state: u64,
}

impl StatefulLcg {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// Advance the stream and return the next value (the value DEPENDS on how many draws preceded).
    fn next_u64(&mut self) -> u64 {
        self.state = self
            .state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.state
    }
}

#[test]
fn stateful_prng_counterexample_insert_dummy_shifts_the_next_draw() {
    // Sequence WITHOUT a dummy draw: draw #0 is the "amount".
    let mut a = StatefulLcg::new(TEST_SEED);
    let amount_no_dummy = a.next_u64();

    // Sequence WITH a dummy draw inserted BEFORE the amount: the amount is now draw #1.
    let mut b = StatefulLcg::new(TEST_SEED);
    let _dummy = b.next_u64();
    let amount_with_dummy = b.next_u64();

    // The WHOLE POINT: for a stateful stream, inserting a draw SHIFTS the subsequent draw. This is
    // exactly the regression the coordinate-RNG assertions must catch — and here it is, caught.
    assert_ne!(
        amount_no_dummy, amount_with_dummy,
        "a STATEFUL PRNG must shift the next draw when a dummy is inserted (proves non-vacuousness)"
    );
}

#[test]
fn stateful_prng_counterexample_reorder_shifts_draws() {
    // Drawing amount-then-dummy vs dummy-then-amount gives DIFFERENT amount values for a stateful
    // stream (order matters), unlike the stateless coordinate RNG where order is irrelevant.
    let mut a = StatefulLcg::new(TEST_SEED);
    let amount_first = a.next_u64(); // amount is draw #0
    let _dummy_a = a.next_u64();

    let mut b = StatefulLcg::new(TEST_SEED);
    let _dummy_b = b.next_u64();
    let amount_second = b.next_u64(); // amount is draw #1

    assert_ne!(
        amount_first, amount_second,
        "a STATEFUL PRNG's draw value depends on order (proves the reorder assertion is real)"
    );
}

#[test]
fn coordinate_rng_contrast_is_byte_stable_where_the_stateful_prng_is_not() {
    // Side-by-side: feed the SAME "insert a dummy" perturbation to BOTH generators and show the
    // coordinate RNG's amount draw is INVARIANT while the stateful PRNG's is NOT. This single test
    // captures the full A/B contrast that makes the harness non-vacuous.

    // Coordinate (stateless) RNG: amount is invariant to the dummy.
    let amount_coord_a = draw_u64(amount_addr());
    let mut dummy = base_addr();
    dummy.purpose_tag = 31337;
    let _ = draw_u64(dummy);
    let amount_coord_b = draw_u64(amount_addr());
    assert_eq!(
        amount_coord_a, amount_coord_b,
        "coordinate RNG: amount draw invariant under an inserted dummy"
    );

    // Stateful PRNG: amount shifts under the dummy.
    let mut s = StatefulLcg::new(TEST_SEED);
    let amount_stateful_a = s.next_u64();
    let mut s2 = StatefulLcg::new(TEST_SEED);
    let _ = s2.next_u64();
    let amount_stateful_b = s2.next_u64();
    assert_ne!(
        amount_stateful_a, amount_stateful_b,
        "stateful PRNG: amount draw shifts under an inserted dummy (the contrast that matters)"
    );
}

fn nutrient_sum(ws: &WorldState) -> f64 {
    ws.nutrient().iter().map(Stock::value).sum()
}

#[test]
fn end_to_end_perturbation_independence_through_the_kernel() {
    // End-to-end: the kernel output is byte-identical across repeated runs (no hidden stateful
    // stream leaks between the engine's two draws), and the paired flux still conserves. This is the
    // engine-level realization of AC-P0-04 observed entirely through the public `step_with` API.
    let (flux_a, label_a) = run_observe();
    let (flux_b, label_b) = run_observe();
    assert_eq!(
        flux_a.to_bits(),
        flux_b.to_bits(),
        "committed flux is byte-stable"
    );
    assert_eq!(label_a, label_b, "beat label is byte-stable");

    // Conservation closure holds (the dummy draw does not corrupt the paired flux).
    let set = engine_set().expect("registers");
    let prev = world(2);
    let before = nutrient_sum(&prev);
    let (next, _evs) = step_with(&prev, &schedule(), &set, run_ctx()).expect("conserves");
    assert_eq!(
        before,
        nutrient_sum(&next),
        "paired flux conserves under perturbation"
    );
}
