//! The record-emission POLICY (engine 12 — ARCHITECTURE §12 / §3.8, SPEC §3.4, AC-P0-07).
//!
//! `ages-world` owns the `Event`/`Keyframe` *type/schema*; this module owns the *policy* — how and
//! when a committed `WorldState` transition is turned into the in-memory `Vec<ages_world::Event>`.
//! It does NOT redefine `Event`: it consumes [`ages_world::Event`] (and its `Keyframe`, `BeatKind`,
//! `Diagnostic`, `CommittedEpochClass`, `AbortCause`, `RenderState` payloads) and merely SEQUENCES
//! values of those frozen types.
//!
//! The edge (P0-EDGE) later serializes this in-memory stream to NDJSON — persistence is NOT this
//! crate's job (ARCHITECTURE: on-disk NDJSON is the EDGE's responsibility).
//!
//! # Properties (AC-P0-07)
//!
//! - **Deterministic / byte-stable:** every fn here is a pure function of its arguments — no I/O, no
//!   clock, no hidden state, no `HashMap` iteration. The same committed transition + same inputs
//!   yield the same Event sequence (AC-P0-01).
//! - **Sparse:** keyframes are gated by [`crate::cadence::keyframe_due`] (NF-4) — a plain macro-step
//!   emits only its beats/diagnostics, never a keyframe, so the record is event/keyframe-sparse and
//!   a deep-time run does not exhaust disk.
//! - **Re-render-only keyframes:** a [`ages_world::Keyframe`] carries the committed epoch class +
//!   committed render-state and EXCLUDES scheduler/pending-integration state (the keyframe type
//!   itself has no scheduler field — this module never fabricates one), so the record is a re-render
//!   anchor, never a reproduce restart point (SPEC §3.4).
//! - **Verbatim archetype label:** a [`ages_world::BeatKind`] carries the core-emitted
//!   development-character/archetype label field; this module emits it VERBATIM (it never computes
//!   or rewrites the label — that is a renderer-side classifier this design forbids, AC-P4-04 /
//!   REQUIREMENTS.md N-9a).
//!
//! # Feed-schema / split-version-gate plumbing (NF-6 / LEARNINGS L06)
//!
//! The in-memory Event VALUE layout is versioned by the header's `feed_schema_version`. Re-render
//! gates on `Header::render_key()` (= `feed_schema_version`) ONLY; reproduce gates on the FULL
//! header. This module RESPECTS that split — it reads the feed version from the header for an
//! emission context and never folds any reproduce axis (draw-schema / constants-content /
//! build-platform) into a keyframe (those are reproduce-only). The actual gate LOGIC lives in
//! `ages_world::Header::render_key`; this module only ensures the emitted layout is the one the
//! header's feed version names.

use ages_world::{
    AbortCause, BeatKind, CommittedEpochClass, Diagnostic, Event, Header, Keyframe, RenderState,
    StepError,
};

use crate::cadence::keyframe_due;

/// The committed render-state of a macro-step transition, as the emission policy sees it.
///
/// This is the policy's INPUT view of a committed `WorldState` transition (prev → next). It carries
/// ONLY committed, render-determining state — the macro-tick coordinate, the committed epoch class,
/// and the committed render-state payload — and DELIBERATELY excludes scheduler / pending-integration
/// state (sub-step indices, proposed Δt, admissibility margins). That exclusion is what makes the
/// emitted keyframe re-render-only (SPEC §3.4). The kernel builds this from the committed `next`
/// `WorldState`; the record never reads scheduler internals.
#[derive(Clone, PartialEq, Debug)]
pub struct CommittedTransition {
    /// The macro-tick this transition committed at (the stable render-time coordinate).
    pub macro_tick: u64,
    /// The committed epoch class of the PREVIOUS committed state (used to detect an epoch
    /// transition for the cadence; render-determining, NOT scheduler state).
    pub prev_epoch: CommittedEpochClass,
    /// The committed epoch class of THIS (next) committed state.
    pub next_epoch: CommittedEpochClass,
    /// The committed render-state payload to carry in a keyframe (committed projections; empty in
    /// P0). Versioned by the header's `feed_schema_version`.
    pub render_state: RenderState,
    /// Whether this transition changed the committed render projection in a DISCRETE, panel-significant
    /// way vs the PREVIOUS committed state (a tool/tech unlock, a civ founding/collapse, a territory or
    /// era shift — a diff of [`ages_world::RenderDigest`]). Drives an EXTRA within-epoch keyframe so
    /// the live panels track the chronicle between the periodic/epoch anchors. Computed by the kernel
    /// from committed state (a pure fn of `prev`/`next` `WorldState`), so it stays deterministic and
    /// re-render-only; `false` on any transition with no discrete change (continuous drift excluded).
    pub render_significant: bool,
}

impl CommittedTransition {
    /// Build a committed-transition view. Total / no-panic (NF-7) — a plain value constructor.
    #[must_use]
    pub fn new(
        macro_tick: u64,
        prev_epoch: CommittedEpochClass,
        next_epoch: CommittedEpochClass,
        render_state: RenderState,
        render_significant: bool,
    ) -> Self {
        Self {
            macro_tick,
            prev_epoch,
            next_epoch,
            render_state,
            render_significant,
        }
    }
}

/// The per-transition signals the engines produced for THIS committed macro-step.
///
/// These are the engine-returned events/diagnostics the policy weaves into the record in **emit
/// order** (the order the kernel produced them — a deterministic, append-only `Vec`, never a
/// `HashMap`). The policy does not reorder or rewrite them; it only frames them with a keyframe when
/// the cadence is due and appends a clean-end / abort terminal when applicable.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct StepSignals {
    /// Core-emitted significant beats for this transition, in emit order. Each carries the
    /// core-emitted archetype label, emitted VERBATIM (AC-P4-04).
    pub beats: Vec<BeatKind>,
    /// Structured diagnostics the edge consumes (no in-kernel logging — NF-7), in emit order.
    pub diagnostics: Vec<Diagnostic>,
    /// Civilizations whose promotion was deferred this step (figures cast full — §6), in emit
    /// order. Each becomes a `PromotionDeferred` event.
    pub promotion_deferred: Vec<u16>,
}

/// The emission context: the run-determining header this record is emitted under.
///
/// Holds the header so the policy can read the **feed schema version** that names the emitted Event
/// layout (split-version-gate plumbing, NF-6). The policy NEVER reads a reproduce axis from here for
/// a keyframe — those axes gate reproduce, not the record layout.
#[derive(Clone, Debug)]
pub struct EmissionContext<'h> {
    header: &'h Header,
}

impl<'h> EmissionContext<'h> {
    /// Build an emission context bound to a run's [`Header`].
    #[must_use]
    pub fn new(header: &'h Header) -> Self {
        Self { header }
    }

    /// The feed/projection schema version this record's Event layout is versioned by — the SAME
    /// value the re-render gate keys on (`Header::render_key`, NF-6). A renderer admits this record
    /// iff its own feed version matches this. Reproduce axes are deliberately NOT exposed here.
    #[must_use]
    pub fn feed_schema_version(&self) -> u16 {
        self.header.render_key()
    }

    /// Emit the in-memory [`Event`] sequence for ONE committed macro-step transition (the
    /// record-emission policy — AC-P0-07).
    ///
    /// Deterministic and byte-stable (pure fn of the arguments; no I/O/clock/hidden state). The
    /// produced order is:
    ///
    /// 1. a [`Event::Keyframe`] FIRST iff [`keyframe_due`] for this transition (sparse — NF-4); the
    ///    keyframe carries the committed epoch class + committed render-state, EXCLUDING scheduler
    ///    state (re-render-only — SPEC §3.4),
    /// 2. then the engine-emitted [`Event::Beat`]s in emit order (each carrying the core-emitted
    ///    archetype label VERBATIM — AC-P4-04),
    /// 3. then [`Event::PromotionDeferred`] for each deferred civilization in emit order (§6),
    /// 4. then [`Event::Diagnostic`]s in emit order (NF-7).
    ///
    /// No `RunEnd`/`RunAborted` here — those are run-terminal and produced by [`Self::emit_run_end`]
    /// / [`Self::emit_run_aborted`] (a transition is not a terminal).
    #[must_use]
    pub fn emit_transition(
        &self,
        transition: &CommittedTransition,
        signals: &StepSignals,
    ) -> Vec<Event> {
        // Evaluate the cadence ONCE (pure fn of committed state) and reuse for both the capacity
        // hint and the emit guard, so the two can never drift.
        let due = keyframe_due(
            transition.prev_epoch,
            transition.next_epoch,
            transition.macro_tick,
            transition.render_significant,
        );
        let mut out = Vec::with_capacity(
            usize::from(due)
                + signals.beats.len()
                + signals.promotion_deferred.len()
                + signals.diagnostics.len(),
        );

        // 1. Keyframe FIRST, only when the cadence is due (sparsity — NF-4). The keyframe carries
        //    committed render-state + committed epoch class; the `Keyframe` type has no scheduler
        //    field, so it is structurally re-render-only (SPEC §3.4).
        if due {
            out.push(Event::Keyframe(Keyframe {
                macro_tick: transition.macro_tick,
                epoch: transition.next_epoch,
                render_state: transition.render_state.clone(),
            }));
        }

        // 2. Beats in emit order; the archetype label is carried VERBATIM (never recomputed here).
        for beat in &signals.beats {
            out.push(Event::Beat(*beat));
        }

        // 3. Deferred promotions in emit order (§6 — recorded, never silent).
        for &civ in &signals.promotion_deferred {
            out.push(Event::PromotionDeferred { civ });
        }

        // 4. Diagnostics in emit order (the structured channel the edge consumes — NF-7).
        for diag in &signals.diagnostics {
            out.push(Event::Diagnostic(*diag));
        }

        out
    }

    /// Emit the clean run-terminal event (a clean end of run — NF-7). Always a single
    /// [`Event::RunEnd`].
    #[must_use]
    pub fn emit_run_end(&self) -> Event {
        Event::RunEnd
    }

    /// Emit the aborted run-terminal event from a returned [`StepError`] (NF-7).
    ///
    /// Maps the kernel's failure-VALUE to the record's [`AbortCause`] the edge renders (the kernel
    /// never panics or logs — failures are values). Pure, total, deterministic.
    #[must_use]
    pub fn emit_run_aborted(&self, error: &StepError) -> Event {
        Event::RunAborted(abort_cause_of(error))
    }
}

/// Map a returned [`StepError`] to the record [`AbortCause`] (NF-7). Total / pure.
///
/// - a conservation residual past tolerance ⇒ [`AbortCause::ConservationResidual`],
/// - step-floor reached still inadmissible ⇒ [`AbortCause::AdmissibilityExhaustion`],
/// - a schema mismatch ⇒ [`AbortCause::ConservationResidual`] is WRONG; a schema error is a
///   distinct failure but `AbortCause` (FROZEN, ARCHITECTURE §3.8) has only three causes, none of
///   which is "schema". A schema mismatch is a determinism/identity failure, NOT a panic and NOT a
///   conservation/admissibility failure, so it is surfaced as the panic-unwind-class terminal the
///   edge renders as an aborted run — `AbortCause::PanicUnwind` is the closest FROZEN cause for an
///   unexpected internal abort. (Documented contract resolution; see crate docs.)
#[must_use]
pub fn abort_cause_of(error: &StepError) -> AbortCause {
    match error {
        StepError::ConservationResidual { .. } => AbortCause::ConservationResidual,
        StepError::AdmissibilityExhausted { .. } => AbortCause::AdmissibilityExhaustion,
        StepError::Schema(_) => AbortCause::PanicUnwind,
    }
}

#[cfg(test)]
#[allow(clippy::panic)] // match-arm assertions in tests; the crate-level deny applies to lib code.
mod tests {
    use super::*;
    use ages_constants::ConstantsTable;
    use ages_world::{
        ClimateMode, DynamoState, Invariant, SchemaError, TechCapabilitySet, TectonicMode,
        WorldState,
    };

    use crate::cadence::KEYFRAME_CADENCE;

    const Q: CommittedEpochClass = CommittedEpochClass::BiosphericQuiescent;
    const A: CommittedEpochClass = CommittedEpochClass::BiosphericActive;

    fn header() -> Header {
        Header::new(0xABCD, ConstantsTable::provisional(), 1.0)
    }

    fn beat(label: u16) -> BeatKind {
        BeatKind::at(label, 0)
    }

    fn transition(
        tick: u64,
        prev: CommittedEpochClass,
        next: CommittedEpochClass,
    ) -> CommittedTransition {
        CommittedTransition::new(tick, prev, next, RenderState::default(), false)
    }

    /// A NON-EMPTY committed render-state for the byte-stable-payload tests.
    ///
    /// Built via the SHIPPED public surface only — `WorldState::with_dims` + plain `pub` scalar/SoA
    /// field writes + `RenderState::from_committed` (all default-feature public; NO `testonly` /
    /// `#[cfg(test)]`-gated seeder). So the record crate populates a fat payload WITHOUT enabling the
    /// `ages-world` `testonly` feature — the off-book firewall stays sealed (`cargo tree -p ages-cli
    /// -e features | grep testonly` stays EMPTY). The resulting `RenderState` is verifiably non-empty
    /// (asserted in [`populated_render_state_helper_is_non_empty`]) so the carry-verbatim assertions
    /// are non-vacuous (a dropped/recomputed/`default()`ed payload would FAIL `== input`).
    fn populated_render_state() -> RenderState {
        let mut w = WorldState::with_dims(4, 2);
        // Global aggregate scalars (mirrored verbatim into RenderState.global).
        w.activity = 0.625;
        // D-092: catastrophe_open is DERIVED — the Snowball climate mode below drives the accessor
        // (mirrored verbatim into RenderState.global.catastrophe_open); no stored flag.
        w.tectonic_mode = TectonicMode::Mobile;
        w.climate_mode = ClimateMode::Snowball;
        w.dynamo_state = DynamoState::On;
        // Per-cell SoA map fields (cloned verbatim into RenderState.map).
        w.surface_temp = vec![280.0, 290.0, 300.0, 310.0];
        w.albedo = vec![0.1, 0.2, 0.3, 0.4];
        w.pressure = vec![1.0, 1.1, 1.2, 1.3];
        w.gpp = vec![0.5, 0.6, 0.7, 0.8];
        // Per-(cell,civ) committed state the per-civ projection aggregates (capability union over
        // claimed cells) — exercises a populated `civs`/`knowledge` sub-tree, not just the map.
        w.influence[1] = 3; // (cell 0, civ 1) claimed
        w.tech_capability[1] = TechCapabilitySet { bits: [0b1011] };
        RenderState::from_committed(&w)
    }

    #[test]
    fn emission_is_deterministic_byte_stable() {
        // AC-P0-01 / AC-P0-07: same committed transition + signals ⇒ identical Event sequence.
        let h = header();
        let ctx = EmissionContext::new(&h);
        let t = transition(KEYFRAME_CADENCE, Q, Q);
        let sig = StepSignals {
            beats: vec![beat(3), beat(9)],
            diagnostics: vec![Diagnostic { code: 1 }],
            promotion_deferred: vec![5],
        };
        let a = ctx.emit_transition(&t, &sig);
        let b = ctx.emit_transition(&t, &sig);
        assert_eq!(a, b, "same inputs ⇒ same Event sequence");
        // And the exact expected sequence (keyframe-due tick): keyframe, beats, promotion, diag.
        assert_eq!(
            a,
            vec![
                Event::Keyframe(Keyframe {
                    macro_tick: KEYFRAME_CADENCE,
                    epoch: Q,
                    render_state: RenderState::default(),
                }),
                Event::Beat(beat(3)),
                Event::Beat(beat(9)),
                Event::PromotionDeferred { civ: 5 },
                Event::Diagnostic(Diagnostic { code: 1 }),
            ]
        );
    }

    #[test]
    fn populated_render_state_helper_is_non_empty() {
        // Guards NON-VACUITY of the carry-verbatim tests: the helper payload is genuinely fat (it is
        // NOT `RenderState::default()`), so `assert_eq!(kf.render_state, populated)` actually proves
        // the policy carried the GROWN payload, not an empty one it could have silently dropped.
        let rs = populated_render_state();
        assert_ne!(
            rs,
            RenderState::default(),
            "fixture must be a non-empty payload"
        );
        assert_eq!(rs.map.surface_temp, vec![280.0, 290.0, 300.0, 310.0]);
        assert_eq!(rs.civs.len(), 2);
        // The per-(cell,civ) aggregation landed: civ 1 claims cell 0, so its capability union is set.
        assert_eq!(rs.civs[1].capability[0], 0b1011);
        assert!(rs.global.catastrophe_open);
    }

    #[test]
    fn populated_render_state_carried_verbatim_and_byte_stable() {
        // AC-P0-07 + the carry contract: a keyframe-due transition whose RenderState is NON-EMPTY must
        // carry that GROWN payload into the emitted Keyframe VERBATIM (not dropped / recomputed /
        // re-defaulted), and emitting the SAME transition twice must yield a byte-identical Vec<Event>
        // INCLUDING the fat payload (determinism is orthogonal to payload size).
        let h = header();
        let ctx = EmissionContext::new(&h);
        let populated = populated_render_state();
        let t = CommittedTransition::new(KEYFRAME_CADENCE, Q, Q, populated.clone(), false);
        let sig = StepSignals {
            beats: vec![beat(3), beat(9)],
            diagnostics: vec![Diagnostic { code: 1 }],
            promotion_deferred: vec![5],
        };
        let a = ctx.emit_transition(&t, &sig);
        let b = ctx.emit_transition(&t, &sig);
        // (b) Determinism: identical Vec<Event> on repeat, fat payload and all (AC-P0-07).
        assert_eq!(
            a, b,
            "same inputs ⇒ byte-identical Event sequence incl. grown payload"
        );
        // (a) Carry-verbatim: the keyframe's render_state EQUALS the input payload exactly — the
        // policy moved it through unchanged (it is NOT RenderState::default(), proving non-drop).
        match &a[0] {
            Event::Keyframe(kf) => {
                assert_eq!(
                    kf.render_state, populated,
                    "payload carried verbatim, not recomputed"
                );
                assert_ne!(
                    kf.render_state,
                    RenderState::default(),
                    "the carried payload is the fat one, not an empty default"
                );
            }
            other => panic!("expected a keyframe first, got {other:?}"),
        }
    }

    #[test]
    fn keyframe_cadence_unchanged_by_payload_size() {
        // NF-4 (the key AC): the GROWN payload must NOT change the keyframe CADENCE. Run the SAME
        // multi-step span twice — once with an empty RenderState, once with the fat one — and assert
        // the keyframe COUNT is IDENTICAL (and equals the cadence-determined count). Only the
        // per-keyframe SIZE grew; the discriminator is `keyframe_due`, never the payload.
        let h = header();
        let ctx = EmissionContext::new(&h);
        let steps: u64 = KEYFRAME_CADENCE * 20 + 5; // not a clean multiple
        let populated = populated_render_state();

        let count_keyframes = |rs: &RenderState| -> u64 {
            let mut n = 0u64;
            for tick in 0..steps {
                // Perfectly quiescent (no epoch transitions): keyframes fire ONLY at genesis +
                // cadence multiples — the SAME gate regardless of how fat `rs` is.
                let t = CommittedTransition::new(tick, Q, Q, rs.clone(), false);
                let evs = ctx.emit_transition(&t, &StepSignals::default());
                n += evs
                    .iter()
                    .filter(|e| matches!(e, Event::Keyframe(_)))
                    .count() as u64;
            }
            n
        };

        let empty_count = count_keyframes(&RenderState::default());
        let fat_count = count_keyframes(&populated);
        // The cadence-determined count: genesis (tick 0) + one per cadence multiple in [1, steps).
        let expected = 1 + (steps - 1) / KEYFRAME_CADENCE;
        assert_eq!(
            empty_count, expected,
            "empty-payload cadence is the gate count"
        );
        assert_eq!(
            fat_count, empty_count,
            "the fat payload must NOT change the keyframe count — cadence is payload-independent (NF-4)"
        );
        // Sub-linear: still far fewer keyframes than steps even with the fat payload (sparsity holds).
        assert!(
            fat_count * 2 < steps,
            "keyframes ({fat_count}) must be << steps ({steps}) — sparsity is unaffected by size"
        );
    }

    #[test]
    fn plain_step_emits_no_keyframe_only_beats() {
        // A non-cadence, non-transition tick emits NO keyframe — the record stays sparse (NF-4).
        let h = header();
        let ctx = EmissionContext::new(&h);
        let t = transition(1, Q, Q); // tick 1 is neither genesis, transition, nor a cadence multiple
        let sig = StepSignals {
            beats: vec![beat(7)],
            ..StepSignals::default()
        };
        let evs = ctx.emit_transition(&t, &sig);
        assert!(!evs.iter().any(|e| matches!(e, Event::Keyframe(_))));
        assert_eq!(evs, vec![Event::Beat(beat(7))]);
    }

    #[test]
    fn keyframe_sparsity_grows_sublinearly() {
        // AC-P0-07: over a long synthetic QUIESCENT run the keyframe count grows at the cadence,
        // NOT one-per-step. Assert the exact cadence count.
        let h = header();
        let ctx = EmissionContext::new(&h);
        let steps: u64 = KEYFRAME_CADENCE * 100 + 7; // not a clean multiple
        let mut keyframes = 0u64;
        for tick in 0..steps {
            // A perfectly quiescent run: no epoch transitions, so ONLY genesis + periodic anchors.
            let t = transition(tick, Q, Q);
            let evs = ctx.emit_transition(&t, &StepSignals::default());
            keyframes += evs
                .iter()
                .filter(|e| matches!(e, Event::Keyframe(_)))
                .count() as u64;
        }
        // Expected: genesis (tick 0) + one per cadence multiple in 1..steps.
        // tick 0 is genesis; cadence multiples in [1, steps) are KEYFRAME_CADENCE, 2C, ... .
        let periodic = (steps - 1) / KEYFRAME_CADENCE; // multiples of C that are < steps and > 0
        let expected = 1 + periodic;
        assert_eq!(keyframes, expected);
        // Sub-linear: far fewer keyframes than steps (the sparsity guarantee, NF-4).
        assert!(
            keyframes * 2 < steps,
            "keyframes ({keyframes}) must be << steps ({steps})"
        );
    }

    #[test]
    fn epoch_transitions_add_anchors_but_run_stays_sparse() {
        // Even with periodic epoch transitions the keyframe count stays well below one-per-step.
        let h = header();
        let ctx = EmissionContext::new(&h);
        let steps: u64 = KEYFRAME_CADENCE * 10;
        let mut keyframes = 0u64;
        let mut prev = Q;
        for tick in 0..steps {
            // Flip the epoch every 5 ticks → bounded extra anchors, still sparse.
            let next = if tick % 5 == 0 && tick != 0 {
                if prev == Q {
                    A
                } else {
                    Q
                }
            } else {
                prev
            };
            let t = transition(tick, prev, next);
            let evs = ctx.emit_transition(&t, &StepSignals::default());
            keyframes += evs
                .iter()
                .filter(|e| matches!(e, Event::Keyframe(_)))
                .count() as u64;
            prev = next;
        }
        // Still strictly sub-linear (well under one per step).
        assert!(keyframes < steps);
    }

    #[test]
    fn keyframe_carries_committed_state_excludes_scheduler() {
        // SPEC §3.4: the keyframe carries the committed epoch class + committed render-state and has
        // NO scheduler/pending-integration field (re-render-only). Proven structurally: a Keyframe
        // is built ONLY from committed inputs and the type exposes only macro_tick/epoch/render_state.
        let h = header();
        let ctx = EmissionContext::new(&h);
        let t = transition(0, Q, A); // genesis ⇒ keyframe; carries the NEXT committed epoch (A)
        let evs = ctx.emit_transition(&t, &StepSignals::default());
        match &evs[0] {
            Event::Keyframe(kf) => {
                assert_eq!(kf.macro_tick, 0);
                assert_eq!(kf.epoch, A); // the COMMITTED (next) epoch class
                assert_eq!(kf.render_state, RenderState::default());
                // There is no scheduler field to read — the type itself excludes it (compile-time
                // guarantee). This test documents the contract; absence is enforced by the schema.
            }
            other => panic!("expected a keyframe first, got {other:?}"),
        }
    }

    #[test]
    fn archetype_label_is_carried_verbatim() {
        // AC-P4-04 / N-9a: the archetype label is emitted VERBATIM — even an unrecognized label is
        // carried through unchanged (the policy never computes/rewrites it).
        let h = header();
        let ctx = EmissionContext::new(&h);
        let t = transition(1, Q, Q); // no keyframe, just the beat
        let weird_label = 0xBEEF; // an "unrecognized" label id
        let sig = StepSignals {
            beats: vec![beat(weird_label)],
            ..StepSignals::default()
        };
        let evs = ctx.emit_transition(&t, &sig);
        assert_eq!(evs, vec![Event::Beat(beat(weird_label))]);
        match &evs[0] {
            Event::Beat(b) => assert_eq!(b.archetype_label, weird_label, "label carried verbatim"),
            other => panic!("expected a beat, got {other:?}"),
        }
    }

    #[test]
    fn archetype_label_carried_verbatim_alongside_a_fat_keyframe() {
        // AC-P4-04 producer side, hardened: even when the SAME transition also emits a FAT keyframe,
        // the policy still carries the core-emitted archetype label VERBATIM (it never recomputes /
        // rewrites it). The grown render-state payload is orthogonal to the verbatim-label guarantee.
        let h = header();
        let ctx = EmissionContext::new(&h);
        let t = CommittedTransition::new(KEYFRAME_CADENCE, Q, Q, populated_render_state(), false);
        let weird_label = 0xBEEF; // an "unrecognized" label id — must still pass through unchanged
        let sig = StepSignals {
            beats: vec![beat(weird_label), beat(1)],
            ..StepSignals::default()
        };
        let evs = ctx.emit_transition(&t, &sig);
        // Keyframe first (fat payload), then the beats in emit order with labels carried verbatim.
        assert!(matches!(evs[0], Event::Keyframe(_)), "fat keyframe leads");
        assert_eq!(
            evs[1],
            Event::Beat(beat(weird_label)),
            "label carried verbatim"
        );
        assert_eq!(evs[2], Event::Beat(beat(1)));
        match &evs[1] {
            Event::Beat(b) => assert_eq!(b.archetype_label, weird_label),
            other => panic!("expected a beat, got {other:?}"),
        }
    }

    #[test]
    fn emit_order_is_keyframe_beats_promotions_diagnostics() {
        // The deterministic emit order, with everything present at a cadence tick.
        let h = header();
        let ctx = EmissionContext::new(&h);
        let t = transition(KEYFRAME_CADENCE * 2, Q, Q);
        let sig = StepSignals {
            beats: vec![beat(1), beat(2)],
            diagnostics: vec![Diagnostic { code: 7 }, Diagnostic { code: 8 }],
            promotion_deferred: vec![10, 11],
        };
        let evs = ctx.emit_transition(&t, &sig);
        let kinds: Vec<&str> = evs
            .iter()
            .map(|e| match e {
                Event::Keyframe(_) => "kf",
                Event::Beat(_) => "beat",
                Event::PromotionDeferred { .. } => "promo",
                Event::Diagnostic(_) => "diag",
                Event::RunEnd => "end",
                Event::RunAborted(_) => "abort",
            })
            .collect();
        assert_eq!(
            kinds,
            vec!["kf", "beat", "beat", "promo", "promo", "diag", "diag"]
        );
    }

    #[test]
    fn promotion_deferred_emitted_per_civ_in_order() {
        let h = header();
        let ctx = EmissionContext::new(&h);
        let t = transition(3, Q, Q);
        let sig = StepSignals {
            promotion_deferred: vec![2, 0, 9],
            ..StepSignals::default()
        };
        let evs = ctx.emit_transition(&t, &sig);
        assert_eq!(
            evs,
            vec![
                Event::PromotionDeferred { civ: 2 },
                Event::PromotionDeferred { civ: 0 },
                Event::PromotionDeferred { civ: 9 },
            ]
        );
    }

    #[test]
    fn run_end_is_a_single_clean_terminal() {
        let h = header();
        let ctx = EmissionContext::new(&h);
        assert_eq!(ctx.emit_run_end(), Event::RunEnd);
    }

    #[test]
    fn run_aborted_maps_each_step_error_cause() {
        let h = header();
        let ctx = EmissionContext::new(&h);
        let conservation = StepError::ConservationResidual {
            inv: Invariant::Carbon,
            residual: 1.0,
            tol: 0.0,
        };
        let admiss = StepError::AdmissibilityExhausted {
            arm: ages_world::ArmId::reservoir(Invariant::Population, 0),
        };
        let schema = StepError::Schema(SchemaError::UnsupportedHeaderSchema { found: 99 });
        assert_eq!(
            ctx.emit_run_aborted(&conservation),
            Event::RunAborted(AbortCause::ConservationResidual)
        );
        assert_eq!(
            ctx.emit_run_aborted(&admiss),
            Event::RunAborted(AbortCause::AdmissibilityExhaustion)
        );
        assert_eq!(
            ctx.emit_run_aborted(&schema),
            Event::RunAborted(AbortCause::PanicUnwind)
        );
        // The pure mapping fn agrees.
        assert_eq!(
            abort_cause_of(&conservation),
            AbortCause::ConservationResidual
        );
    }

    #[test]
    fn feed_schema_version_is_the_render_key_not_a_reproduce_axis() {
        // NF-6: the emission context exposes the FEED schema version (the re-render gate key) and
        // NOT any reproduce axis. It must equal Header::render_key exactly.
        let h = header();
        let ctx = EmissionContext::new(&h);
        assert_eq!(ctx.feed_schema_version(), h.render_key());
        // A feed bump moves the exposed version; a reproduce-axis change does NOT.
        let mut h2 = header();
        h2.feed_schema_version = h2.feed_schema_version.wrapping_add(1);
        let ctx2 = EmissionContext::new(&h2);
        assert_ne!(ctx2.feed_schema_version(), ctx.feed_schema_version());

        let mut h3 = header();
        h3.draw_schema_version = h3.draw_schema_version.wrapping_add(1);
        let ctx3 = EmissionContext::new(&h3);
        assert_eq!(
            ctx3.feed_schema_version(),
            ctx.feed_schema_version(),
            "a reproduce-axis (draw-schema) bump must NOT move the feed/render key (NF-6)"
        );
    }

    #[test]
    fn committed_transition_constructor_round_trips() {
        let t = CommittedTransition::new(42, Q, A, RenderState::default(), false);
        assert_eq!(t.macro_tick, 42);
        assert_eq!(t.prev_epoch, Q);
        assert_eq!(t.next_epoch, A);
        assert!(!t.render_significant);
        assert_eq!(t, t.clone());
    }

    #[test]
    fn empty_signals_at_plain_step_emit_nothing() {
        // A plain step with no signals and no keyframe due ⇒ an empty Event vec (maximally sparse).
        let h = header();
        let ctx = EmissionContext::new(&h);
        let t = transition(1, Q, Q);
        assert!(ctx.emit_transition(&t, &StepSignals::default()).is_empty());
    }
}
