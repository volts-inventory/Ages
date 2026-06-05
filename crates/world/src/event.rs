//! [`Event`] — the in-memory event / keyframe value the kernel emits (ARCHITECTURE §3.8, SPEC §3.4,
//! NF-4).
//!
//! The kernel emits a `Vec<Event>`; the edge (the only I/O crate) serializes it as NDJSON. The
//! stream is **sparse** — never a dense per-step dump (NF-4). FROZEN (ARCHITECTURE §3.8): the
//! enumerated variants. PROVISIONAL: the payload LAYOUT of each variant, which is versioned by the
//! header's `feed_schema_version` (a layout change bumps that axis and gates re-render only — NF-6).

/// The committed epoch class carried by a [`Keyframe`].
///
/// This MIRRORS `ages_schedule::EpochClass` (which cannot be imported here — `ages-schedule` depends
/// on `ages-world`, so importing it would be a dependency cycle, ARCHITECTURE §7). The keyframe
/// carries the *committed* class only — the render-determining classification — never the
/// scheduler's pending-integration state, so a keyframe is a re-render point, not a reproduce restart
/// point (SPEC §3.4). FROZEN variant set (matches `EpochClass`); the scheduler is the source of the
/// value.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CommittedEpochClass {
    /// Sterile, quiescent world.
    SterileQuiescent,
    /// Biospheric but quiescent.
    BiosphericQuiescent,
    /// Biospheric and active.
    BiosphericActive,
    /// Civilizational.
    Civilizational,
    /// An active catastrophe.
    CatastropheActive,
}

/// A committed keyframe: render-state at a committed macro-step transition (SPEC §3.4).
///
/// Carries the committed render-state INCLUDING the committed epoch class but EXCLUDING any
/// scheduler / pending-integration state — so it supports **re-render only**, never a reproduce
/// restart point. FROZEN: that it carries committed render-state + the committed epoch class and
/// excludes scheduler state. PROVISIONAL: the concrete render-state payload (grows with the engines;
/// versioned by `feed_schema_version`).
#[derive(Clone, PartialEq, Debug)]
pub struct Keyframe {
    /// The macro-tick this keyframe was committed at (stable render-time coordinate).
    pub macro_tick: u64,
    /// The committed epoch class at this transition (render-determining; NOT scheduler state).
    pub epoch: CommittedEpochClass,
    /// PROVISIONAL committed render-state payload (per-engine projections land in P1+; the layout is
    /// versioned by the header's `feed_schema_version`). Empty in P0.
    pub render_state: RenderState,
}

/// PROVISIONAL committed render-state payload. Empty in P0; grows per engine (feed-versioned).
#[derive(Clone, PartialEq, Debug, Default)]
pub struct RenderState {
    /// Placeholder for the committed per-cell/per-civ projections the renderer consumes. The layout
    /// is versioned by `feed_schema_version`; P0 carries none.
    pub reserved: (),
}

/// A typed beat event carrying the **core-emitted archetype label** field (SPEC §3.4, AC-P4-04).
///
/// The archetype/development-character label is emitted BY THE CORE here and printed verbatim by the
/// renderer (no renderer-side classifier — AC-P4-04). FROZEN: that the beat carries the core-emitted
/// archetype label field. PROVISIONAL: the label encoding (a small integer id here; the label table
/// is versioned).
///
/// # P3 REUSE (M5/P3, D-039 — no new variants needed)
///
/// The P3 engines' beats (Civilizations collapse / succession / capability-rung emergence / Belief
/// worldview-religion emergence / Knowledge mythologize-or-corrupt threshold crossing — M5-PLAN §2)
/// all REUSE this `Beat`: the `archetype_label` id distinguishes the event KIND (a versioned label
/// table, frozen at P4). A full figures cast REUSES [`Event::PromotionDeferred`]. So P3-SCHEMA adds NO
/// new `Event` / `BeatKind` variant — the frozen variant set already suffices (reuse preferred over a
/// schema widening that would bump the feed axis — NF-6).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BeatKind {
    /// The core-emitted development-character / archetype label, printed VERBATIM by the renderer
    /// (AC-P4-04 — an unrecognized label still prints verbatim). PROVISIONAL encoding (label id).
    pub archetype_label: u16,
}

/// A structured diagnostic the edge consumes (no in-kernel logging — NF-7). PROVISIONAL payload.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Diagnostic {
    /// A structured diagnostic code (PROVISIONAL encoding).
    pub code: u16,
}

/// The cause an aborted run carries, rendered by the edge as a `RunAborted` (ARCHITECTURE §3.8,
/// NF-7). FROZEN.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AbortCause {
    /// A committed transition's conservation closure exceeded tolerance.
    ConservationResidual,
    /// The scheduler reached the step-floor still inadmissible.
    AdmissibilityExhaustion,
    /// A panic was caught at the edge's `catch_unwind` boundary (rendered, never propagated).
    PanicUnwind,
}

/// The in-memory event / keyframe value (engine 12's output value — ARCHITECTURE §3.8, SPEC §3.4).
///
/// Sparse (NF-4): the kernel emits these in emit order; the edge serializes them as NDJSON with the
/// header leading. FROZEN variant set (ARCHITECTURE §3.8); PROVISIONAL payload layouts (versioned by
/// `feed_schema_version`).
#[derive(Clone, PartialEq, Debug)]
pub enum Event {
    /// Committed render-state incl. committed epoch class; EXCLUDES scheduler/pending-integration
    /// state ⇒ re-render only (SPEC §3.4).
    Keyframe(Keyframe),
    /// A typed beat event carrying the core-emitted archetype label field.
    Beat(BeatKind),
    /// The figures cast is full ⇒ a promotion was blocked and DEFERRED (recorded, never silent — §6).
    PromotionDeferred {
        /// The civilization whose promotion was deferred.
        civ: u16,
    },
    /// A structured diagnostic channel the edge consumes (no in-kernel logging — NF-7).
    Diagnostic(Diagnostic),
    /// A clean end of run.
    RunEnd,
    /// An aborted run; the edge renders this from a returned [`crate::StepError`] (NF-7).
    RunAborted(AbortCause),
}
