//! The ONE shared projection: committed [`Header`] / [`Event`] values → edge-local serializable
//! DTOs, serialized as a single NDJSON line by `serde_json` (ARCHITECTURE §3.9, AC-P0-07, NF-6).
//!
//! # Why edge-local DTOs (the serde boundary)
//!
//! `ages-world` owns the FROZEN `Header` / `Event` types and is a determinism-critical kernel
//! dependency; it must NOT gain a `serde` dependency (that would push serde into the kernel surface).
//! So the serializable shapes live HERE as `#[derive(serde::Serialize)]` DTOs, and a single
//! projection function maps each frozen value to its DTO. The live feed and the on-disk record use
//! the SAME projection fn → there is no dual-write / no divergent serialization path (the
//! "one shared projection" the architecture mandates).
//!
//! # Determinism of the byte stream (AC-P0-01 / AC-P0-07)
//!
//! Each DTO is a plain `#[derive(Serialize)]` STRUCT, so `serde_json` emits fields in *declaration
//! order* — a stable, source-pinned key order. We deliberately use NO `serde_json::Map` / `HashMap`
//! anywhere (those reorder keys by hash and would break byte-stability). Every value projected is an
//! integer or a small enum tag string; there are no floats in the P0 event stream, so there is no
//! float-formatting determinism concern at the event layer. The header DOES carry floats
//! (`planet_radius`, `step_floor`); `serde_json` formats `f64` via `ryu` (shortest round-trip),
//! which is a deterministic pure function of the bit pattern — identical across runs of the same
//! build, exactly the per-build/platform determinism contract (NF-1).
//!
//! # Feed schema versioning (NF-6)
//!
//! The JSON shape below IS the normative feed format; it is versioned by the header's
//! `feed_schema_version` (carried on the header line as `feed_schema_version`). Any change to a DTO's
//! field set / layout is a `feed_schema_version` bump (a re-render gate move, NOT a reproduce gate
//! move — NF-6). The variant tag strings below are part of that frozen-per-version contract.

use ages_world::{
    AbortCause, BeatKind, CommittedEpochClass, Diagnostic, Event, Header, Keyframe, RenderState,
};

/// The serializable projection of a run [`Header`] — the LEADING NDJSON line (ARCHITECTURE §3.9).
///
/// A flat struct so `serde_json` emits keys in declaration order (byte-stable). The `record` tag
/// discriminates the header line from event lines for a streaming reader. All four identity axes are
/// projected verbatim so a stored record is self-describing for both gate keys (reproduce + render).
#[derive(serde::Serialize)]
pub struct HeaderLine {
    /// Line discriminator: always `"header"` (lets a reader tell the leading line from events).
    pub record: &'static str,
    /// `Header::header_schema_version` — versions the header line layout itself.
    pub header_schema_version: u16,
    /// The single run seed (the addressing primitive for the coordinate RNG).
    pub seed: u64,
    /// Grid cell count `N_cells`.
    pub n_cells: u32,
    /// Planet radius (length units).
    pub planet_radius: f64,
    /// The macro step-floor `Δt` pinned for this run.
    pub step_floor: f64,
    /// FIXED header-recorded parallel-reduction partition count (NOT detected CPU count — AC-P0-05).
    pub reduction_partition_count: u32,
    /// The fixed engine + nesting order version tag (run-determining).
    pub engine_order_version: u16,
    /// Identity axis 1 (reproduce): RNG draw-schema version.
    pub draw_schema_version: u16,
    /// Identity axis 2 (reproduce): constants-content fingerprint.
    pub constants_content_fp: u64,
    /// Identity axis 3 (reproduce): build/platform fingerprint.
    pub build_platform_fp: u64,
    /// Identity axis 4 (re-render ONLY): event-field / keyframe-layout version (NF-6).
    pub feed_schema_version: u16,
}

/// Project a frozen [`Header`] onto its serializable [`HeaderLine`] DTO (the single projection).
///
/// Total / pure / no-panic (NF-7): a plain field copy. This is the ONLY place the header shape is
/// defined for the feed; both sinks (live + on-disk) serialize this same DTO.
#[must_use]
pub fn project_header(h: &Header) -> HeaderLine {
    HeaderLine {
        record: "header",
        header_schema_version: h.header_schema_version,
        seed: h.seed,
        n_cells: h.grid.n_cells,
        planet_radius: h.grid.planet_radius,
        step_floor: h.schedule.step_floor,
        reduction_partition_count: h.reduction_partition_count,
        engine_order_version: h.engine_order.order_version,
        draw_schema_version: h.draw_schema_version,
        constants_content_fp: h.constants_content_fp,
        build_platform_fp: h.build_platform_fp,
        feed_schema_version: h.feed_schema_version,
    }
}

/// The serializable projection of an [`Event`] — ONE per NDJSON line, in emit order (sparse, NF-4).
///
/// An internally-tagged enum: `serde_json` emits a `"type"` discriminator field plus the variant's
/// payload fields, in declaration order (byte-stable). The tag strings are part of the
/// feed-schema-versioned contract. Floats are absent from every variant (P0 event payloads are
/// integer / enum-tag only), so the event stream has no float-formatting determinism surface.
#[derive(serde::Serialize)]
#[serde(tag = "type")]
pub enum EventLine {
    /// A committed keyframe (re-render anchor) — committed epoch class + committed render-state.
    Keyframe {
        /// The macro-tick this keyframe committed at.
        macro_tick: u64,
        /// The committed epoch class (a stable tag string — see [`epoch_tag`]).
        epoch: &'static str,
        /// PROVISIONAL committed render-state payload (empty in P0).
        render_state: RenderStateLine,
    },
    /// A typed beat carrying the core-emitted archetype label (printed verbatim by the renderer).
    Beat {
        /// The core-emitted development-character / archetype label (carried VERBATIM).
        archetype_label: u16,
    },
    /// A promotion was blocked and DEFERRED (recorded, never silent).
    PromotionDeferred {
        /// The civilization whose promotion was deferred.
        civ: u16,
    },
    /// A structured diagnostic the edge consumes (no in-kernel logging).
    Diagnostic {
        /// The structured diagnostic code.
        code: u16,
    },
    /// A clean end of run.
    RunEnd,
    /// An aborted run — the terminal line; carries the cause (see [`abort_cause_tag`]).
    RunAborted {
        /// The abort cause tag string.
        cause: &'static str,
    },
}

/// The serializable projection of the committed render-state payload (empty in P0).
///
/// A struct (not a unit) so the JSON shape is a stable object `{}` that can grow fields under a
/// `feed_schema_version` bump without changing the surrounding line's shape.
#[derive(serde::Serialize)]
pub struct RenderStateLine {}

/// Project a frozen [`Event`] onto its serializable [`EventLine`] DTO (the single projection).
///
/// Total / pure / no-panic (NF-7). The SAME fn feeds both the live feed and the on-disk record (no
/// dual-write). Enum tags and field order here ARE the normative, feed-versioned JSON shape.
#[must_use]
pub fn project_event(e: &Event) -> EventLine {
    match e {
        Event::Keyframe(Keyframe {
            macro_tick,
            epoch,
            render_state,
        }) => EventLine::Keyframe {
            macro_tick: *macro_tick,
            epoch: epoch_tag(*epoch),
            render_state: project_render_state(render_state),
        },
        Event::Beat(BeatKind { archetype_label }) => EventLine::Beat {
            archetype_label: *archetype_label,
        },
        Event::PromotionDeferred { civ } => EventLine::PromotionDeferred { civ: *civ },
        Event::Diagnostic(Diagnostic { code }) => EventLine::Diagnostic { code: *code },
        Event::RunEnd => EventLine::RunEnd,
        Event::RunAborted(cause) => EventLine::RunAborted {
            cause: abort_cause_tag(*cause),
        },
    }
}

/// Project the committed render-state payload (empty in P0). Total / pure.
#[must_use]
fn project_render_state(_rs: &RenderState) -> RenderStateLine {
    RenderStateLine {}
}

/// The stable feed tag string for a committed epoch class (part of the feed-versioned contract).
#[must_use]
fn epoch_tag(e: CommittedEpochClass) -> &'static str {
    match e {
        CommittedEpochClass::SterileQuiescent => "sterile_quiescent",
        CommittedEpochClass::BiosphericQuiescent => "biospheric_quiescent",
        CommittedEpochClass::BiosphericActive => "biospheric_active",
        CommittedEpochClass::Civilizational => "civilizational",
        CommittedEpochClass::CatastropheActive => "catastrophe_active",
    }
}

/// The stable feed tag string for an abort cause (part of the feed-versioned contract).
#[must_use]
fn abort_cause_tag(c: AbortCause) -> &'static str {
    match c {
        AbortCause::ConservationResidual => "conservation_residual",
        AbortCause::AdmissibilityExhaustion => "admissibility_exhaustion",
        AbortCause::PanicUnwind => "panic_unwind",
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::float_cmp)]
mod tests {
    use super::*;
    use ages_constants::ConstantsTable;

    fn to_value<T: serde::Serialize>(v: &T) -> serde_json::Value {
        serde_json::to_value(v).expect("serializes")
    }

    #[test]
    fn header_projection_carries_every_axis_with_a_header_tag() {
        let h = Header::new(0xDEAD_BEEF, ConstantsTable::provisional(), 6.371e6);
        let j = to_value(&project_header(&h));
        assert_eq!(j["record"], "header");
        assert_eq!(j["seed"], 0xDEAD_BEEF_u64);
        assert_eq!(j["n_cells"], u64::from(h.grid.n_cells));
        // The four identity axes are all projected verbatim (self-describing record).
        assert_eq!(j["draw_schema_version"], u64::from(h.draw_schema_version));
        assert_eq!(j["constants_content_fp"], h.constants_content_fp);
        assert_eq!(j["build_platform_fp"], h.build_platform_fp);
        assert_eq!(j["feed_schema_version"], u64::from(h.feed_schema_version));
    }

    #[test]
    fn keyframe_projection_carries_committed_epoch_and_empty_render_state() {
        // The Keyframe variant (not exercised by the run-driver tests) projects its committed epoch
        // class as a stable tag and an empty render-state object (re-render anchor — SPEC §3.4).
        let kf = Event::Keyframe(Keyframe {
            macro_tick: 42,
            epoch: CommittedEpochClass::Civilizational,
            render_state: RenderState::default(),
        });
        let j = to_value(&project_event(&kf));
        assert_eq!(j["type"], "Keyframe");
        assert_eq!(j["macro_tick"], 42);
        assert_eq!(j["epoch"], "civilizational");
        assert!(j["render_state"].is_object(), "render_state is an object");
        assert_eq!(
            j["render_state"].as_object().expect("object").len(),
            0,
            "P0 render-state is empty"
        );
    }

    #[test]
    fn every_epoch_tag_is_stable() {
        let cases = [
            (CommittedEpochClass::SterileQuiescent, "sterile_quiescent"),
            (
                CommittedEpochClass::BiosphericQuiescent,
                "biospheric_quiescent",
            ),
            (CommittedEpochClass::BiosphericActive, "biospheric_active"),
            (CommittedEpochClass::Civilizational, "civilizational"),
            (CommittedEpochClass::CatastropheActive, "catastrophe_active"),
        ];
        for (epoch, tag) in cases {
            assert_eq!(epoch_tag(epoch), tag);
        }
    }

    #[test]
    fn every_abort_cause_tag_is_stable() {
        let cases = [
            (AbortCause::ConservationResidual, "conservation_residual"),
            (
                AbortCause::AdmissibilityExhaustion,
                "admissibility_exhaustion",
            ),
            (AbortCause::PanicUnwind, "panic_unwind"),
        ];
        for (cause, tag) in cases {
            assert_eq!(abort_cause_tag(cause), tag);
            let j = to_value(&project_event(&Event::RunAborted(cause)));
            assert_eq!(j["type"], "RunAborted");
            assert_eq!(j["cause"], tag);
        }
    }

    #[test]
    fn projection_is_a_pure_function_same_input_same_bytes() {
        // The single projection is deterministic: serializing the same value twice is byte-identical.
        let e = Event::Beat(BeatKind {
            archetype_label: 0xBEEF,
        });
        let a = serde_json::to_vec(&project_event(&e)).expect("a");
        let b = serde_json::to_vec(&project_event(&e)).expect("b");
        assert_eq!(a, b);
    }
}
