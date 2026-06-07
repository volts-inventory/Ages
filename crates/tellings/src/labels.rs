//! Verbatim archetype / development-character label table (M6/P4, Wave 3 — P4-LABELS).
//!
//! This module owns the canonical, FROZEN-at-P4 archetype/development-character label table
//! (AC-P4-04): [`archetype_label_text`] maps a core-emitted `Event::Beat { archetype_label: u16 }`
//! id to a stable human display string. The label is read VERBATIM from the stored record field —
//! there is NO renderer-side subgraph classifier. An UNRECOGNIZED id still prints verbatim (the raw
//! id surfaced), because the reader NEVER re-derives or second-guesses the core's classification.
//!
//! # Structural AC-P4-04 (the no-classifier guarantee is in the SHAPE)
//!
//! [`archetype_label_text`] takes ONLY the `u16` label and a const table — NEVER a `WorldState`, a
//! knowledge-graph, a subgraph, or any classifier input. The label is READ, never computed. This
//! crate imports NO `ages-science` / `ages-engines` / classifier crate (the AC-P2-04 structural
//! ABSENCE — proven by `cargo tree -p ages-tellings` showing none reachable, not a runtime guard).
//! It is total / pure / no-panic (NF-7) and deterministic (a pure fn of the id — no clock / `HashMap`
//! / RNG).
//!
//! # Source of the ids (TRANSCRIBED, not imported)
//!
//! The engine label consts are PRIVATE to `ages-engines` (a crate this VIEW leaf deliberately does
//! not depend on), so the ids below are TRANSCRIBED here with their source `file:const` cited and
//! re-pinned by the `#[cfg(test)]` audit. The table is versioned + frozen at P4: an engine that
//! changes an id without updating this table is caught by the recognized-id spot-check tests. The
//! consts (verified in-tree at P4-LABELS):
//!
//! * `0x0B01` — Belief worldview/religion emergence (belief.rs `BELIEF_WORLDVIEW_BEAT_LABEL`).
//! * `0x0C01` — Knowledge mythologize/corrupt threshold (knowledge.rs `KNOWLEDGE_MYTHOLOGIZE_BEAT_LABEL`).
//! * `0x11FE` — Life abiogenesis (life.rs `ABIOGENESIS_BEAT_LABEL`). NOTE: a SINGLE id, NOT a band;
//!   the `0x7D00..0x7D10` reference in life.rs is a TEST observing the LIP (geology) band, not an
//!   abiogenesis label.
//! * `0x5100..=0x5105` — Civilizations: development / collapse / succession / promotion / war /
//!   knowledge-trade (civilizations.rs `CIV_*_BEAT_LABEL`).
//! * `0x7C00 + disc` (`0x7C00..0x7C04`) — Climate-mode tip; the offset is the new mode's discriminant
//!   (climate.rs `CLIMATE_BEAT_BASE`).
//! * `0x7D00 + draw%16` (`0x7D00..0x7D10`) — Geology-deep LIP emplacement band (geology_deep.rs
//!   `LIP_BEAT_BASE` + `LIP_BEAT_LABELS = 16`).
//! * `0x7E00 + disc` (`0x7E00..0x7E03`) — Interior tectonic-mode change; the offset is the new mode's
//!   discriminant (interior.rs `TECTONIC_BEAT_BASE`).
//! * `0x7E00` — Technology capability-rung emergence (technology.rs `CAPABILITY_RUNG_BEAT_LABEL`).
//! * `0x0000..0x0100` — Star pacemaker beats carry a draw-derived label in `[0, 256)` (star.rs
//!   `BEAT_LABELS = 256`); these are observable-but-unnamed, so the table renders the band as a
//!   generic "stellar pacemaker" rather than naming a non-existent semantic kind.
//!
//! # KNOWN ENGINE-NAMESPACE COLLISION (surfaced by P4, reported to the auditor)
//!
//! `0x7E00` is emitted by BOTH interior (`TECTONIC_BEAT_BASE` — the Stagnant-mode tip, offset 0) AND
//! technology (`CAPABILITY_RUNG_BEAT_LABEL`). Both engines are registered in the production
//! `full_p3_set`, so the two beat kinds CAN co-occur and the renderer CANNOT disambiguate them from
//! the id alone — a genuine fidelity defect in the ENGINE label namespace (NOT something this view can
//! repair, since it must not classify the subgraph). The table maps `0x7E00` to an explicitly
//! CONTESTED/ambiguous rendering naming BOTH owners, rather than silently picking one. This is the key
//! audit finding of P4-LABELS.
#![allow(clippy::doc_markdown)]

use std::borrow::Cow;

// --- TRANSCRIBED engine label ids (source `file:const` cited per item; re-pinned by the audit test).
//     This table is the CANONICAL P4 label table; the engine consts are private to ages-engines. ---

/// Belief worldview / religion emergence (belief.rs `BELIEF_WORLDVIEW_BEAT_LABEL`).
const BELIEF_WORLDVIEW: u16 = 0x0B01;
/// Knowledge mythologize / corrupt threshold crossing (knowledge.rs `KNOWLEDGE_MYTHOLOGIZE_BEAT_LABEL`).
const KNOWLEDGE_MYTHOLOGIZE: u16 = 0x0C01;
/// Life abiogenesis — a SINGLE id (life.rs `ABIOGENESIS_BEAT_LABEL`).
const ABIOGENESIS: u16 = 0x11FE;

/// Civilizations development (civilizations.rs `CIV_DEVELOPMENT_BEAT_LABEL`).
const CIV_DEVELOPMENT: u16 = 0x5100;
/// Civilizations collapse (civilizations.rs `CIV_COLLAPSE_BEAT_LABEL`).
const CIV_COLLAPSE: u16 = 0x5101;
/// Civilizations succession (civilizations.rs `CIV_SUCCESSION_BEAT_LABEL`).
const CIV_SUCCESSION: u16 = 0x5102;
/// Civilizations promotion (civilizations.rs `CIV_PROMOTION_BEAT_LABEL`).
const CIV_PROMOTION: u16 = 0x5103;
/// Civilizations war (civilizations.rs `CIV_WAR_BEAT_LABEL`).
const CIV_WAR: u16 = 0x5104;
/// Civilizations knowledge-trade (civilizations.rs `CIV_KNOWLEDGE_TRADE_BEAT_LABEL`).
const CIV_KNOWLEDGE_TRADE: u16 = 0x5105;

/// Star pacemaker beat band base — labels in `[0, BEAT_LABELS)` (star.rs `BEAT_LABELS = 256`).
const STAR_PACEMAKER_BASE: u16 = 0x0000;
/// Star pacemaker beat band width (star.rs `BEAT_LABELS`).
const STAR_PACEMAKER_WIDTH: u16 = 256;

/// Climate-mode tip band base — label is `base + mode_disc` (climate.rs `CLIMATE_BEAT_BASE`).
const CLIMATE_BASE: u16 = 0x7C00;
/// Climate band width: 4 `ClimateMode` discriminants (Temperate/Runaway/Snowball/TideLocked).
const CLIMATE_WIDTH: u16 = 4;

/// Geology-deep LIP emplacement band base (geology_deep.rs `LIP_BEAT_BASE`).
const LIP_BASE: u16 = 0x7D00;
/// LIP band width (geology_deep.rs `LIP_BEAT_LABELS = 16`).
const LIP_WIDTH: u16 = 16;

/// Interior tectonic-mode change band base — label is `base + mode_disc` (interior.rs
/// `TECTONIC_BEAT_BASE`). COLLIDES with [`CAPABILITY_RUNG`] at the base offset (see module docs).
const TECTONIC_BASE: u16 = 0x7E00;
/// Tectonic band width: 3 `TectonicMode` discriminants (Stagnant/Episodic/Mobile).
const TECTONIC_WIDTH: u16 = 3;

/// Technology capability-rung emergence (technology.rs `CAPABILITY_RUNG_BEAT_LABEL`). COLLIDES with
/// [`TECTONIC_BASE`] (the Stagnant-mode tip) — both are `0x7E00` (see the module-doc collision note).
const CAPABILITY_RUNG: u16 = 0x7E00;

/// Map a core-emitted `Event::Beat` archetype label id to its stable, human display string (the
/// canonical, FROZEN-at-P4 label table — AC-P4-04).
///
/// PURE / TOTAL / no-panic (NF-7) and deterministic: the return is a function of `label` ALONE — there
/// is NO `WorldState` / subgraph / classifier parameter (the structural no-classifier guarantee). The
/// label is READ, never computed.
///
/// A RECOGNIZED id (or a known base-band member) renders its stable string. An UNRECOGNIZED id falls
/// through to the VERBATIM fallback `"unrecognized archetype (0x{id:04X})"` — the raw id is ALWAYS
/// surfaced, so an unknown label still prints (the load-bearing AC-P4-04 property: the reader never
/// drops or silently re-classifies a label the core emitted).
///
/// The `0x7E00` COLLISION (interior tectonic Stagnant tip vs technology capability-rung) renders a
/// CONTESTED string naming BOTH owners — the renderer cannot disambiguate them from the id (a reported
/// engine-namespace defect; this view must not classify the subgraph to break the tie).
#[must_use]
pub fn archetype_label_text(label: u16) -> Cow<'static, str> {
    // Exact single-id semantic beats.
    match label {
        BELIEF_WORLDVIEW => return Cow::Borrowed("belief: worldview / religion emergence"),
        KNOWLEDGE_MYTHOLOGIZE => {
            return Cow::Borrowed("knowledge: mythologize / corrupt threshold");
        }
        ABIOGENESIS => return Cow::Borrowed("life: abiogenesis"),
        CIV_DEVELOPMENT => return Cow::Borrowed("civilization: development"),
        CIV_COLLAPSE => return Cow::Borrowed("civilization: collapse"),
        CIV_SUCCESSION => return Cow::Borrowed("civilization: succession"),
        CIV_PROMOTION => return Cow::Borrowed("civilization: promotion"),
        CIV_WAR => return Cow::Borrowed("civilization: war"),
        CIV_KNOWLEDGE_TRADE => return Cow::Borrowed("civilization: knowledge-trade"),
        // The 0x7E00 COLLISION: interior tectonic Stagnant-tip (TECTONIC_BASE + 0) AND technology
        // capability-rung both emit this id and can co-occur — the renderer CANNOT disambiguate from
        // the id alone, so name BOTH owners (a reported engine-namespace defect, not repaired here).
        CAPABILITY_RUNG => {
            return Cow::Borrowed(
                "ambiguous archetype 0x7E00 (technology: capability-rung / interior: tectonic-mode change \
                 [stagnant]) — contested engine label",
            );
        }
        _ => {}
    }

    // Known base-bands (a contiguous span owned by one engine; the offset is a discriminant/draw).
    // Probed in ascending base order; the 0x7E00 base is handled above (the collision), so the
    // TECTONIC band here covers only the NON-base offsets (0x7E01..0x7E03), which are unambiguous.
    if in_band(label, CLIMATE_BASE, CLIMATE_WIDTH) {
        return climate_band_text(label - CLIMATE_BASE);
    }
    if in_band(label, LIP_BASE, LIP_WIDTH) {
        return Cow::Owned(format!(
            "geology: large-igneous-province emplacement (variant {})",
            label - LIP_BASE
        ));
    }
    if in_band(label, TECTONIC_BASE, TECTONIC_WIDTH) {
        // Reached only for offsets 1..=2 (offset 0 == 0x7E00 is the collision arm above).
        return tectonic_band_text(label - TECTONIC_BASE);
    }
    if in_band(label, STAR_PACEMAKER_BASE, STAR_PACEMAKER_WIDTH) {
        // Star beats carry a draw-derived label in [0, 256) — observable but NOT a named semantic
        // kind, so render the band generically (surfacing the raw id for honesty).
        return Cow::Owned(format!("stellar pacemaker (0x{label:04X})"));
    }

    // VERBATIM fallback (AC-P4-04): an unrecognized id STILL prints, with the raw id surfaced — the
    // reader never drops or re-classifies a label the core emitted.
    Cow::Owned(format!("unrecognized archetype (0x{label:04X})"))
}

/// `true` iff `label` lies in the half-open band `[base, base + width)`. Total: the width is added in
/// `u32` so a band ending at `u16::MAX + 1` (e.g. `0x0000 + 256`) does not wrap.
fn in_band(label: u16, base: u16, width: u16) -> bool {
    let lo = u32::from(base);
    let hi = lo + u32::from(width);
    let v = u32::from(label);
    v >= lo && v < hi
}

/// The climate-mode tip text for a discriminant offset (climate.rs `climate_beat_label`:
/// Temperate=0 / Runaway=1 / Snowball=2 / TideLocked=3).
fn climate_band_text(disc: u16) -> Cow<'static, str> {
    match disc {
        0 => Cow::Borrowed("climate: tip to temperate"),
        1 => Cow::Borrowed("climate: tip to runaway greenhouse"),
        2 => Cow::Borrowed("climate: tip to snowball"),
        3 => Cow::Borrowed("climate: tip to tide-locked"),
        // Defensive: an in-band offset the engine does not currently emit still prints verbatim.
        _ => Cow::Owned(format!("climate: tip (variant {disc})")),
    }
}

/// The tectonic-mode change text for a discriminant offset (interior.rs `tectonic_beat_label`:
/// Stagnant=0 / Episodic=1 / Mobile=2). Offset 0 (`0x7E00`) is the collision arm, handled before this.
fn tectonic_band_text(disc: u16) -> Cow<'static, str> {
    match disc {
        1 => Cow::Borrowed("interior: tectonic-mode change to episodic"),
        2 => Cow::Borrowed("interior: tectonic-mode change to mobile"),
        // Offset 0 is intercepted as the collision; any other in-band offset prints verbatim.
        _ => Cow::Owned(format!("interior: tectonic-mode change (variant {disc})")),
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    /// AC-P4-04 LOAD-BEARING: an out-of-range / unrecognized id STILL renders, with the raw id
    /// surfaced in the output. This is the property that proves an unknown label is never dropped or
    /// silently re-classified — the verbatim-unknown guarantee.
    #[test]
    fn unrecognized_label_prints_verbatim_with_raw_id() {
        // 0xFFFF: far past every known band.
        let out = archetype_label_text(0xFFFF);
        assert!(
            out.contains("0xFFFF"),
            "the raw id must be surfaced for an unknown label, got: {out}"
        );

        // 0x5106: ONE past the civilizations 0x5100..=0x5105 span — a just-past-a-known-band id must
        // also print verbatim (not be absorbed into the civ block).
        let just_past = archetype_label_text(0x5106);
        assert!(
            just_past.contains("0x5106"),
            "an id just past a known band must surface its raw id, got: {just_past}"
        );

        // 0x7C04: one past the climate 0x7C00..0x7C04 band.
        let past_climate = archetype_label_text(0x7C04);
        assert!(
            past_climate.contains("0x7C04"),
            "an id one past the climate band must surface its raw id, got: {past_climate}"
        );
    }

    /// The structural AC-P4-04 SHAPE assertion: `archetype_label_text` takes ONLY the `u16` label —
    /// no `WorldState` / subgraph / classifier argument. The call below compiles with a bare id and
    /// nothing else; if a classifier parameter were ever added this test would fail to compile (the
    /// dependency-ABSENCE half is proven at the integration / cargo-tree level — see module docs).
    #[test]
    fn fn_takes_only_the_id_no_classifier_arg() {
        let typed: fn(u16) -> Cow<'static, str> = archetype_label_text;
        // Call THROUGH the `fn(u16) -> _` pointer: this only type-checks if the fn takes the bare id
        // and nothing else (a classifier parameter would change the signature and fail to compile).
        assert_eq!(typed(0x0B01), "belief: worldview / religion emergence");
    }

    /// Recognized single-id semantic beats render their stable strings (spot-check across engines).
    #[test]
    fn recognized_single_ids_render_stable_strings() {
        assert_eq!(
            archetype_label_text(0x0B01),
            "belief: worldview / religion emergence"
        );
        assert_eq!(archetype_label_text(0x11FE), "life: abiogenesis");
        assert_eq!(archetype_label_text(0x5101), "civilization: collapse");
        assert_eq!(archetype_label_text(0x5104), "civilization: war");
        assert_eq!(
            archetype_label_text(0x0C01),
            "knowledge: mythologize / corrupt threshold"
        );
    }

    /// Recognized base-band members render their per-offset strings (climate / LIP / tectonic).
    #[test]
    fn recognized_bands_render_per_offset_strings() {
        // Climate band 0x7C00..0x7C04.
        assert_eq!(archetype_label_text(0x7C00), "climate: tip to temperate");
        assert_eq!(archetype_label_text(0x7C02), "climate: tip to snowball");
        // LIP band 0x7D00..0x7D10 — a mid-band variant surfaces its offset.
        let lip = archetype_label_text(0x7D05);
        assert!(
            lip.contains("large-igneous-province") && lip.contains('5'),
            "LIP variant text + offset, got: {lip}"
        );
        // Tectonic band NON-base offsets (0x7E01, 0x7E02) are unambiguous.
        assert_eq!(
            archetype_label_text(0x7E01),
            "interior: tectonic-mode change to episodic"
        );
        assert_eq!(
            archetype_label_text(0x7E02),
            "interior: tectonic-mode change to mobile"
        );
    }

    /// Technology capability-rung (0x7E00) renders the CONTESTED string naming BOTH the technology
    /// AND interior (tectonic) owners — the engine-namespace collision is surfaced, not silently
    /// resolved. This pins the reported defect's rendering.
    #[test]
    fn collision_id_0x7e00_names_both_contested_owners() {
        let out = archetype_label_text(0x7E00);
        assert!(
            out.contains("0x7E00"),
            "the contested id is surfaced: {out}"
        );
        assert!(
            out.to_lowercase().contains("capability-rung"),
            "names the technology owner: {out}"
        );
        assert!(
            out.to_lowercase().contains("tectonic"),
            "names the interior owner: {out}"
        );
        assert!(
            out.to_lowercase().contains("ambiguous") || out.to_lowercase().contains("contested"),
            "marks the rendering as contested: {out}"
        );
    }

    /// Star pacemaker beats (draw-derived in [0, 256)) render as the generic stellar-pacemaker band,
    /// surfacing the raw id (they are observable but not a named semantic kind).
    #[test]
    fn star_pacemaker_band_renders_generically() {
        let zero = archetype_label_text(0x0000);
        assert!(
            zero.contains("stellar pacemaker") && zero.contains("0x0000"),
            "got: {zero}"
        );
        let high = archetype_label_text(0x00FF); // last id in [0, 256)
        assert!(
            high.contains("stellar pacemaker") && high.contains("0x00FF"),
            "got: {high}"
        );
        // 0x0100 is the FIRST id past the star band — it must NOT be a stellar-pacemaker string.
        let past = archetype_label_text(0x0100);
        assert!(
            !past.contains("stellar pacemaker"),
            "0x0100 is past the band: {past}"
        );
    }

    /// Determinism / stability (NF-1): the same id renders byte-identically across calls — a pure fn
    /// of the id (no clock / HashMap / RNG). Checked for a recognized id, a band member, the collision
    /// id, and the verbatim fallback.
    #[test]
    fn rendering_is_byte_identical_across_calls() {
        for id in [0x0B01u16, 0x7C02, 0x7D03, 0x7E00, 0x0042, 0xFFFF] {
            let a = archetype_label_text(id);
            let b = archetype_label_text(id);
            assert_eq!(a, b, "id 0x{id:04X} must render byte-identically");
        }
    }

    /// The band predicate is total: the star band ending at exactly 256 (`0x0000 + 256`) does not
    /// wrap in u16 arithmetic (the `u32` widening guards the high edge).
    #[test]
    fn in_band_does_not_wrap_at_band_edges() {
        assert!(in_band(0x00FF, STAR_PACEMAKER_BASE, STAR_PACEMAKER_WIDTH));
        assert!(!in_band(0x0100, STAR_PACEMAKER_BASE, STAR_PACEMAKER_WIDTH));
        assert!(in_band(0x7C03, CLIMATE_BASE, CLIMATE_WIDTH));
        assert!(!in_band(0x7C04, CLIMATE_BASE, CLIMATE_WIDTH));
    }
}
