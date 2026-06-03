//! `ages-classifier` — the trivial, PURE record -> outcome-class reader (P0, AC-P0-07).
//!
//! # What this is
//!
//! A pure, total, deterministic VIEW over the **committed record value only**: it reads the
//! sequence of [`Event`]s the kernel committed (the same in-memory `Vec<Event>` stream the edge
//! serializes as NDJSON) and labels the world's outcome class as one of
//! [`OutcomeClass::Dead`] / [`OutcomeClass::Frozen`] / [`OutcomeClass::Boiled`] /
//! [`OutcomeClass::Microbial`] (SPEC §7.1, lines 247-249).
//!
//! # Why it is a record-only view (the separation is the point)
//!
//! Like the renderer, the classifier depends ONLY on the committed record / keyframe values
//! (`ages_world::Event` / [`Keyframe`] / [`CommittedEpochClass`]) — NEVER on live
//! simulation-model internals, the step kernel, or any FP-chaos surface. The separation is
//! **API-structural**: this crate's only dependency is `ages-record` (which re-exports the
//! committed `Event`/`Keyframe` value types), so no model / scheduler / kernel / numerics *API* is
//! reachable from this crate — there is no code path that calls into `WorldState`, the scheduler, or
//! a numerics function. (Note: `ages-world` necessarily owns the `Event` types and transitively
//! links `ages-conserve`/`ages-numerics` into the artifact; the guarantee is that none of that is
//! *callable* here, not that those crates are absent from the link tree.) Because it is a pure
//! function of the persisted record, it cannot perturb determinism (AC-P0-01): it is read-only over
//! already-committed values.
//! No I/O, no clock, no global mutable state, no unwrap/expect/panic/indexing-that-can-panic in
//! non-test paths (NF-7); every failure-ish case is handled as a returned value.
//!
//! # P0 scope honesty (D-001 — never over-claim)
//!
//! The [`OutcomeClass`] enum and the classifier SHAPE are COMPLETE. Two axes:
//!
//! - **Life axis (microbial vs not) — COMPLETE in P0.** It is fully determinable from the
//!   committed [`CommittedEpochClass`]: a biospheric/civilizational committed class ⇒ life present
//!   ⇒ [`OutcomeClass::Microbial`]; a sterile / pure-catastrophe committed class ⇒ no committed
//!   life signal ⇒ a lifeless world. This mapping is total over all five `CommittedEpochClass`
//!   values and is tested exhaustively.
//!
//! - **Thermal sub-classification of a lifeless world (`Dead` / `Frozen` / `Boiled`) — P1-DEFERRED
//!   (option (a)).** Disambiguating a lifeless world into frozen-vs-boiled-vs-otherwise needs a
//!   committed surface-temperature aggregate. The P0 [`RenderState`] payload is empty
//!   (`reserved: ()`); the Climate engine populates it in P1 (event.rs §49-55). We therefore do
//!   NOT invent a temperature or reach into other crates: in P0 a lifeless committed world maps to
//!   the single defensible default [`OutcomeClass::Dead`]. The thermal read is isolated in
//!   [`classify_lifeless_thermal`] so adding it in P1 is a localized, single-function change.
//!
//! So: the enum is final, the life axis is real and tested; only the lifeless thermal split is
//! honestly deferred to P1.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

// Consume the committed record types via `ages-record`'s canonical re-export path (the record
// crate owns the emission/record contract and re-exports the FROZEN `ages-world` event/keyframe
// types so downstream readers build against ONE path — see `ages_record` docs). We depend ONLY on
// committed record values; never on the model/kernel.
use ages_record::{CommittedEpochClass, Event, Keyframe, RenderState};

/// The world's committed outcome class (SPEC §7.1, lines 247-249). FROZEN 4-class shape.
///
/// This is the label the trivial classifier assigns to a completed (or partial) record. It is a
/// pure function of committed record values.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum OutcomeClass {
    /// A lifeless world with no committed life signal. In P0 this is also the default for any
    /// lifeless world (the `Frozen`/`Boiled` thermal split is P1-deferred — see module docs).
    Dead,
    /// A lifeless, frozen world (committed surface temperature below the freezing aggregate).
    /// P1-DEFERRED: not produced in P0 (no committed temperature aggregate yet).
    Frozen,
    /// A lifeless, boiled world (committed surface temperature above the boiling aggregate).
    /// P1-DEFERRED: not produced in P0 (no committed temperature aggregate yet).
    Boiled,
    /// A world carrying a committed life signal (biospheric or civilizational).
    Microbial,
}

/// Whether a committed epoch class carries a committed *life* signal (the life axis).
///
/// Total over all five [`CommittedEpochClass`] variants:
/// - `BiosphericQuiescent` / `BiosphericActive` / `Civilizational` ⇒ life present.
/// - `SterileQuiescent` ⇒ no life.
/// - `CatastropheActive` ⇒ no *committed life* signal: a catastrophe epoch commits no biospheric
///   class, so on the record alone it carries no life. It falls to the lifeless (thermal) branch.
///
/// This is the only place the life axis is decided; it is exhaustively matched so adding a future
/// `CommittedEpochClass` variant is a compile error here (no silent default).
#[must_use]
fn epoch_has_life(epoch: CommittedEpochClass) -> bool {
    match epoch {
        CommittedEpochClass::BiosphericQuiescent
        | CommittedEpochClass::BiosphericActive
        | CommittedEpochClass::Civilizational => true,
        CommittedEpochClass::SterileQuiescent | CommittedEpochClass::CatastropheActive => false,
    }
}

/// Thermal sub-classification of a *lifeless* committed world (`Dead` / `Frozen` / `Boiled`).
///
/// P0 (option (a), see module docs): the committed [`RenderState`] carries no surface-temperature
/// aggregate yet (`reserved: ()`), so every lifeless world maps to the single defensible default
/// [`OutcomeClass::Dead`]. The `_render_state` argument is threaded through NOW so the P1 change —
/// reading the committed temperature aggregate the Climate engine will add to `RenderState` and
/// returning `Frozen` / `Boiled` / `Dead` — is a localized edit to this one function with no
/// signature change at the call site.
#[must_use]
fn classify_lifeless_thermal(_render_state: &RenderState) -> OutcomeClass {
    // P1-DEFERRED: read `_render_state`'s committed temperature aggregate here and split into
    // Frozen / Boiled / Dead. P0 carries no such field (event.rs §49-55).
    OutcomeClass::Dead
}

/// Classify a single committed [`Keyframe`] into its [`OutcomeClass`] (pure, total).
///
/// The keyframe is the unit that carries a committed [`CommittedEpochClass`] + committed
/// [`RenderState`]. Reads ONLY those committed values.
#[must_use]
pub fn classify_keyframe(keyframe: &Keyframe) -> OutcomeClass {
    if epoch_has_life(keyframe.epoch) {
        OutcomeClass::Microbial
    } else {
        classify_lifeless_thermal(&keyframe.render_state)
    }
}

/// Classify a committed record (the in-memory `Vec<Event>` stream / `&[Event]` the edge
/// serializes) into a single [`OutcomeClass`] (pure, total, deterministic).
///
/// # Mapping
///
/// The outcome class reflects the world's **final committed state**, taken from the **last
/// committed [`Keyframe`]** in the record (keyframes are the only events carrying a committed epoch
/// class). Non-keyframe events (beats, diagnostics, promotion-deferrals, `RunEnd`, `RunAborted`)
/// carry no committed outcome signal in P0 and are skipped for classification purposes.
///
/// # Totality on edge records
///
/// A record with **no keyframe at all** (empty record, a `RunAborted`-only record, a beats-only
/// record, …) carries no committed life-or-thermal signal, so it maps to the single defensible
/// lifeless default [`OutcomeClass::Dead`] — the same default a lifeless committed world takes.
/// This is total: there is no input `&[Event]` for which this function fails or panics.
#[must_use]
pub fn classify_record(record: &[Event]) -> OutcomeClass {
    match last_keyframe(record) {
        Some(keyframe) => classify_keyframe(keyframe),
        // No committed keyframe ⇒ no committed outcome signal ⇒ lifeless default.
        None => OutcomeClass::Dead,
    }
}

/// The last committed [`Keyframe`] in the record, if any. Pure, no panics, no indexing.
///
/// "Last" is by **stream position**, which equals "latest committed `macro_tick`" because
/// `ages-record` appends keyframes in monotonic `macro_tick` order (one committed transition at a
/// time) — so position order IS commit order for any legitimately-produced record. A hand-built
/// out-of-order `&[Event]` would not satisfy that, but no producer emits one.
#[must_use]
fn last_keyframe(record: &[Event]) -> Option<&Keyframe> {
    record.iter().rev().find_map(|event| match event {
        Event::Keyframe(keyframe) => Some(keyframe),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ages_record::{AbortCause, BeatKind, Diagnostic};

    fn keyframe(epoch: CommittedEpochClass) -> Keyframe {
        Keyframe {
            macro_tick: 0,
            epoch,
            render_state: RenderState::default(),
        }
    }

    const ALL_EPOCHS: [CommittedEpochClass; 5] = [
        CommittedEpochClass::SterileQuiescent,
        CommittedEpochClass::BiosphericQuiescent,
        CommittedEpochClass::BiosphericActive,
        CommittedEpochClass::Civilizational,
        CommittedEpochClass::CatastropheActive,
    ];

    // (c) Life-axis mapping for ALL FIVE committed epoch classes.
    #[test]
    fn life_axis_covers_all_five_epoch_classes() {
        assert!(!epoch_has_life(CommittedEpochClass::SterileQuiescent));
        assert!(epoch_has_life(CommittedEpochClass::BiosphericQuiescent));
        assert!(epoch_has_life(CommittedEpochClass::BiosphericActive));
        assert!(epoch_has_life(CommittedEpochClass::Civilizational));
        assert!(!epoch_has_life(CommittedEpochClass::CatastropheActive));
    }

    #[test]
    fn biospheric_and_civilizational_keyframes_are_microbial() {
        assert_eq!(
            classify_keyframe(&keyframe(CommittedEpochClass::BiosphericQuiescent)),
            OutcomeClass::Microbial
        );
        assert_eq!(
            classify_keyframe(&keyframe(CommittedEpochClass::BiosphericActive)),
            OutcomeClass::Microbial
        );
        assert_eq!(
            classify_keyframe(&keyframe(CommittedEpochClass::Civilizational)),
            OutcomeClass::Microbial
        );
    }

    #[test]
    fn lifeless_keyframes_default_to_dead_in_p0() {
        assert_eq!(
            classify_keyframe(&keyframe(CommittedEpochClass::SterileQuiescent)),
            OutcomeClass::Dead
        );
        assert_eq!(
            classify_keyframe(&keyframe(CommittedEpochClass::CatastropheActive)),
            OutcomeClass::Dead
        );
    }

    // (c) Every OutcomeClass variant the P0 mapping CAN produce is covered: Dead + Microbial.
    // Frozen / Boiled are P1-deferred and are intentionally NOT produced by the P0 mapping; this
    // test documents/locks that.
    #[test]
    fn p0_mapping_produces_only_dead_and_microbial() {
        let produced: Vec<OutcomeClass> = ALL_EPOCHS
            .iter()
            .map(|&e| classify_keyframe(&keyframe(e)))
            .collect();
        assert!(produced.contains(&OutcomeClass::Dead));
        assert!(produced.contains(&OutcomeClass::Microbial));
        assert!(!produced.contains(&OutcomeClass::Frozen));
        assert!(!produced.contains(&OutcomeClass::Boiled));
    }

    // The classifier reflects the LAST committed keyframe (final committed state).
    #[test]
    fn record_uses_last_keyframe() {
        let record = vec![
            Event::Keyframe(keyframe(CommittedEpochClass::SterileQuiescent)),
            Event::Beat(BeatKind { archetype_label: 7 }),
            Event::Keyframe(keyframe(CommittedEpochClass::Civilizational)),
        ];
        assert_eq!(classify_record(&record), OutcomeClass::Microbial);

        let record2 = vec![
            Event::Keyframe(keyframe(CommittedEpochClass::Civilizational)),
            Event::Keyframe(keyframe(CommittedEpochClass::SterileQuiescent)),
            Event::RunEnd,
        ];
        assert_eq!(classify_record(&record2), OutcomeClass::Dead);
    }

    #[test]
    fn non_keyframe_events_are_skipped() {
        let record = vec![
            Event::Beat(BeatKind { archetype_label: 1 }),
            Event::Keyframe(keyframe(CommittedEpochClass::BiosphericActive)),
            Event::Diagnostic(Diagnostic { code: 3 }),
            Event::PromotionDeferred { civ: 2 },
            Event::RunEnd,
        ];
        assert_eq!(classify_record(&record), OutcomeClass::Microbial);
    }

    // (d) Totality on edge records.
    #[test]
    fn empty_record_is_dead() {
        assert_eq!(classify_record(&[]), OutcomeClass::Dead);
    }

    #[test]
    fn run_aborted_only_record_is_dead() {
        let record = vec![Event::RunAborted(AbortCause::PanicUnwind)];
        assert_eq!(classify_record(&record), OutcomeClass::Dead);
    }

    #[test]
    fn beats_and_diagnostics_only_record_is_dead() {
        let record = vec![
            Event::Beat(BeatKind { archetype_label: 9 }),
            Event::Diagnostic(Diagnostic { code: 1 }),
            Event::PromotionDeferred { civ: 0 },
        ];
        assert_eq!(classify_record(&record), OutcomeClass::Dead);
    }

    // (a) PURITY / determinism: same record ⇒ same OutcomeClass, twice.
    #[test]
    fn classify_record_is_deterministic() {
        for &epoch in &ALL_EPOCHS {
            let record = vec![
                Event::Keyframe(keyframe(epoch)),
                Event::Beat(BeatKind { archetype_label: 4 }),
                Event::RunEnd,
            ];
            let first = classify_record(&record);
            let second = classify_record(&record);
            assert_eq!(first, second);
        }
    }

    #[test]
    fn classify_keyframe_is_deterministic() {
        for &epoch in &ALL_EPOCHS {
            let kf = keyframe(epoch);
            assert_eq!(classify_keyframe(&kf), classify_keyframe(&kf));
        }
    }

    // (b) Reads ONLY the record: records are constructed directly here — no WorldState, no
    // scheduler, no kernel stepping is involved anywhere in this crate (enforced by the absence of
    // those deps in Cargo.toml). This test exercises the full classifier against hand-built records.
    #[test]
    fn classifies_directly_built_records_without_model() {
        let microbial = vec![Event::Keyframe(keyframe(
            CommittedEpochClass::BiosphericQuiescent,
        ))];
        let dead = vec![Event::Keyframe(keyframe(
            CommittedEpochClass::SterileQuiescent,
        ))];
        assert_eq!(classify_record(&microbial), OutcomeClass::Microbial);
        assert_eq!(classify_record(&dead), OutcomeClass::Dead);
    }

    // The thermal helper returns the P0 default regardless of the (empty) render_state.
    #[test]
    fn lifeless_thermal_defaults_to_dead_in_p0() {
        assert_eq!(
            classify_lifeless_thermal(&RenderState::default()),
            OutcomeClass::Dead
        );
    }
}
