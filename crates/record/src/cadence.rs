//! Keyframe cadence / sparsity policy (SPEC NF-4 / §3.4, AC-P0-07).
//!
//! A keyframe is the **re-render anchor**: a renderer reconstructs committed render-state from the
//! nearest preceding keyframe plus the intervening beats. To keep the record event/keyframe-SPARSE
//! over deep time (NF-4 — a deep-time run must not exhaust disk), the policy does NOT emit one
//! keyframe per committed transition. Instead a keyframe is emitted only when [`keyframe_due`]
//! returns `true`:
//!
//! - **every [`KEYFRAME_CADENCE`] macro-steps** (the periodic baseline anchor), AND
//! - **at every committed epoch-class transition** (so a renderer always has an anchor at a
//!   render-significant boundary even if it falls between periodic anchors), AND
//! - **at macro-tick 0** (the genesis anchor — a record must open with a keyframe so a re-render has
//!   a starting render-state).
//!
//! This is a **pure function of committed state + a versioned constant** (D-006): given the same
//! `(prev_epoch, next_epoch, macro_tick)` it always returns the same decision, so the emitted Event
//! sequence is byte-stable (AC-P0-01). Over a long synthetic run the keyframe count therefore grows
//! at `≈ macro_steps / KEYFRAME_CADENCE` (plus a bounded number of epoch-transition anchors) — i.e.
//! **sub-linearly in the step count**, NOT one-per-step (the sparsity property AC-P0-07 asserts).
//!
//! The cadence constant is PROVISIONAL (D-006): it lives here as a module constant in P0; if a
//! `keyframe_cadence` field is later added to `ages_constants::ConstantsTable` it migrates there
//! (the run-determining-constant home), and the cadence becomes a pure fn of committed state + that
//! table field with no policy change.

use ages_world::CommittedEpochClass;

/// Provisional keyframe cadence (D-006): emit a periodic keyframe every `KEYFRAME_CADENCE`
/// macro-steps. Chosen `> 1` so the record is strictly sparser than a per-step dump (NF-4); the
/// concrete value is frozen at P5 calibration alongside the other constants. Must be `>= 1`.
pub const KEYFRAME_CADENCE: u64 = 64;

/// Decide whether a committed macro-step transition should emit a [`ages_world::Keyframe`].
///
/// Pure function of committed state + the versioned [`KEYFRAME_CADENCE`] constant (no I/O, no time,
/// no hidden state) — the same inputs always yield the same decision, so the emitted Event sequence
/// is deterministic and byte-stable (AC-P0-01). It gates on committed render-significant state ONLY
/// (the epoch class + the macro-tick coordinate) — NEVER on scheduler / pending-integration state —
/// so the keyframe stream stays re-render-only (SPEC §3.4).
///
/// Returns `true` iff this transition is a keyframe anchor:
/// - `macro_tick == 0` (genesis anchor — the record opens with a keyframe), OR
/// - `next_epoch != prev_epoch` (a committed epoch-class transition — a render-significant
///   boundary), OR
/// - `render_significant` (a DISCRETE within-epoch render change — a tech/tool unlock, a civ
///   founding/collapse, a territory or era shift; computed by diffing [`ages_world::RenderDigest`]).
///   This is what keeps the live panels (technology, civ roster, era, collapse) tracking the
///   chronicle INSIDE a long epoch, where beats scroll but no epoch boundary is crossed — without
///   it those panels freeze until the next periodic anchor. It gates on DISCRETE committed change
///   only, so continuous drift (temperature, smooth population, the once-per-tick stellar
///   pacemaker) never trips it and deep-time quiescent spans stay keyframe-sparse (NF-4), OR
/// - `macro_tick` is a positive multiple of [`KEYFRAME_CADENCE`] (the periodic baseline anchor).
///
/// Otherwise `false` (a plain macro-step that contributes only beats/diagnostics, keeping the
/// record sparse — NF-4).
#[must_use]
pub fn keyframe_due(
    prev_epoch: CommittedEpochClass,
    next_epoch: CommittedEpochClass,
    macro_tick: u64,
    render_significant: bool,
) -> bool {
    if macro_tick == 0 {
        // Genesis: the record must open with a keyframe so a re-render has a starting render-state.
        return true;
    }
    if next_epoch != prev_epoch {
        // A committed epoch-class transition is always a render-significant anchor.
        return true;
    }
    if render_significant {
        // A DISCRETE within-epoch render change (the panels-vs-chronicle fix) — the panels can only
        // refresh on a keyframe, so emit one the moment the discrete story moves.
        return true;
    }
    // The periodic baseline anchor. `KEYFRAME_CADENCE >= 1` by contract, so this never divides by
    // zero; `macro_tick > 0` here so the genesis tick is handled above (not double-counted).
    macro_tick.is_multiple_of(KEYFRAME_CADENCE)
}

#[cfg(test)]
mod tests {
    use super::*;

    const Q: CommittedEpochClass = CommittedEpochClass::BiosphericQuiescent;
    const A: CommittedEpochClass = CommittedEpochClass::BiosphericActive;

    #[test]
    fn cadence_constant_is_strictly_sparse() {
        // NF-4: the periodic cadence must be > 1, else the record degenerates to a per-step dump.
        const { assert!(KEYFRAME_CADENCE > 1) };
    }

    #[test]
    fn genesis_tick_is_always_a_keyframe() {
        // macro_tick 0 opens the record with an anchor regardless of epoch.
        assert!(keyframe_due(Q, Q, 0, false));
        assert!(keyframe_due(A, A, 0, false));
    }

    #[test]
    fn epoch_transition_is_always_a_keyframe() {
        // A committed epoch-class change is a render-significant boundary even off the periodic grid.
        assert!(keyframe_due(Q, A, 7, false)); // 7 is NOT a multiple of the cadence
        assert!(keyframe_due(A, Q, KEYFRAME_CADENCE + 1, false));
    }

    #[test]
    fn render_significant_change_forces_a_keyframe_within_an_epoch() {
        // A DISCRETE within-epoch render change (a tool unlock, a civ founding) emits a keyframe even
        // on a NON-transition, off-cadence tick — the panels-vs-chronicle fix.
        assert!(keyframe_due(A, A, 7, true)); // same epoch, not a cadence multiple, but significant
        assert!(keyframe_due(A, A, KEYFRAME_CADENCE + 1, true));
        // ...and it does NOT fire when nothing discrete changed on that same off-cadence tick.
        assert!(!keyframe_due(A, A, 7, false));
    }

    #[test]
    fn periodic_anchor_fires_on_multiples_only() {
        // On a quiescent (no-transition, no discrete change) span the keyframe fires ONLY at cadence
        // multiples.
        assert!(keyframe_due(Q, Q, KEYFRAME_CADENCE, false));
        assert!(keyframe_due(Q, Q, KEYFRAME_CADENCE * 3, false));
        assert!(!keyframe_due(Q, Q, 1, false));
        assert!(!keyframe_due(Q, Q, KEYFRAME_CADENCE - 1, false));
        assert!(!keyframe_due(Q, Q, KEYFRAME_CADENCE + 1, false));
    }

    #[test]
    fn decision_is_deterministic() {
        // AC-P0-01: same inputs ⇒ same decision, byte-stable.
        for tick in 0..(KEYFRAME_CADENCE * 4) {
            let a = keyframe_due(Q, Q, tick, false);
            let b = keyframe_due(Q, Q, tick, false);
            assert_eq!(a, b);
        }
    }
}
