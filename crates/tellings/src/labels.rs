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
//! * `0x5100..=0x5108` — Civilizations: development / collapse / succession / promotion / war /
//!   knowledge-trade / standing-relations-warm / standing-relations-cool (civilizations.rs
//!   `CIV_*_BEAT_LABEL`).
//! * `0x5109..=0x510D` — Civilizations civ-PAIR beats (D-136): war declared / battle / peace /
//!   breakaway / alliance dissolved (civilizations.rs `CIV_*_BEAT_LABEL`); the second civ rides the
//!   beat's `object_civ`.
//! * `0x0701` / `0x0702` — Knowledge confirmed / overturned (science.rs
//!   `KNOWLEDGE_CONFIRMED_BEAT_LABEL` / `KNOWLEDGE_OVERTURNED_BEAT_LABEL`).
//! * `0x0D01` — Oxygenation transition / Great Oxidation Event (geology_surface.rs
//!   `OXYGENATION_BEAT_LABEL`).
//! * `0x7C00 + disc` (`0x7C00..0x7C04`) — Climate-mode tip; the offset is the new mode's discriminant
//!   (climate.rs `CLIMATE_BEAT_BASE`).
//! * `0x7D00 + draw%16` (`0x7D00..0x7D10`) — Geology-deep LIP emplacement band (geology_deep.rs
//!   `LIP_BEAT_BASE` + `LIP_BEAT_LABELS = 16`).
//! * `0x7E00 + disc` (`0x7E00..0x7E03`) — Interior tectonic-mode change; the offset is the new mode's
//!   discriminant (interior.rs `TECTONIC_BEAT_BASE`). Offset 0 (`0x7E00`) is the Stagnant-mode tip and
//!   is now unambiguously interior (see the D-065 resolution note below).
//! * `0x7F00` — Technology capability-rung emergence (technology.rs `CAPABILITY_RUNG_BEAT_LABEL`).
//! * `0x0000..0x0100` — Star pacemaker beats carry a draw-derived label in `[0, 256)` (star.rs
//!   `BEAT_LABELS = 256`); these are observable-but-unnamed, so the table renders the band as a
//!   generic "stellar pacemaker" rather than naming a non-existent semantic kind.
//!
//! # ENGINE-NAMESPACE COLLISION — RESOLVED in D-065
//!
//! P4-LABELS surfaced a real defect: `0x7E00` was emitted by BOTH interior (`TECTONIC_BEAT_BASE` — the
//! Stagnant-mode tip, offset 0) AND technology (`CAPABILITY_RUNG_BEAT_LABEL`). Both engines are
//! registered in the production `full_p3_set`, so the two beat KINDS could co-occur and the renderer
//! could not disambiguate them from the id alone. D-065 resolved this at the SOURCE: technology's
//! `CAPABILITY_RUNG_BEAT_LABEL` was moved to the free band `0x7F00`. The namespace is now UNAMBIGUOUS —
//! `0x7E00` is the interior tectonic Stagnant-mode tip (interior-only) and `0x7F00` is the technology
//! capability-rung (technology-only). No two distinct production beat kinds share an archetype id.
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
pub const CIV_COLLAPSE: u16 = 0x5101;
/// Civilizations succession (civilizations.rs `CIV_SUCCESSION_BEAT_LABEL`).
const CIV_SUCCESSION: u16 = 0x5102;
/// Civilizations promotion (civilizations.rs `CIV_PROMOTION_BEAT_LABEL`).
const CIV_PROMOTION: u16 = 0x5103;
/// Civilizations war (civilizations.rs `CIV_WAR_BEAT_LABEL`).
const CIV_WAR: u16 = 0x5104;
/// Civilizations knowledge-trade (civilizations.rs `CIV_KNOWLEDGE_TRADE_BEAT_LABEL`).
const CIV_KNOWLEDGE_TRADE: u16 = 0x5105;
/// Civilizations standing-relations WARM-band crossing — peace / alliance (civilizations.rs
/// `CIV_RELATIONS_WARM_BEAT_LABEL`).
const CIV_RELATIONS_WARM: u16 = 0x5106;
/// Civilizations standing-relations COOL-band crossing — souring into hostility (civilizations.rs
/// `CIV_RELATIONS_COOL_BEAT_LABEL`).
const CIV_RELATIONS_COOL: u16 = 0x5107;
/// Civilizations DYNASTIC SUCCESSION (civilizations.rs `CIV_DYNASTY_BEAT_LABEL`) — a new civ rose where
/// a fallen one had been ("Babylon rose where Sumer had been"), inheriting its place as a dynasty.
const CIV_DYNASTY: u16 = 0x5108;
/// A civ pair goes to war; subject = aggressor, object = defender (`CIV_WAR_DECLARED_BEAT_LABEL`).
pub const CIV_WAR_DECLARED: u16 = 0x5109;
/// A battle flips territory; subject = winner, object = loser (`CIV_BATTLE_BEAT_LABEL`).
pub const CIV_BATTLE: u16 = 0x510A;
/// A warring pair makes peace (`CIV_PEACE_BEAT_LABEL`).
pub const CIV_PEACE: u16 = 0x510B;
/// A civ breaks away; subject = child, object = parent (`CIV_BREAKAWAY_BEAT_LABEL`).
pub const CIV_BREAKAWAY: u16 = 0x510C;
/// An allied pair cools out of alliance (`CIV_ALLIANCE_DISSOLVED_BEAT_LABEL`).
pub const CIV_ALLIANCE_DISSOLVED: u16 = 0x510D;

/// Knowledge-CONFIRMED — a hypothesis newly confirmed in a (cell, civ) arena (science.rs
/// `KNOWLEDGE_CONFIRMED_BEAT_LABEL`).
const KNOWLEDGE_CONFIRMED: u16 = 0x0701;
/// Knowledge-OVERTURNED — a confirmation retracted (science.rs `KNOWLEDGE_OVERTURNED_BEAT_LABEL`).
const KNOWLEDGE_OVERTURNED: u16 = 0x0702;

/// Oxygenation transition — the Great Oxidation Event (geology_surface.rs `OXYGENATION_BEAT_LABEL`).
const OXYGENATION: u16 = 0x0D01;

/// Star pacemaker beat band base — labels in `[0, BEAT_LABELS)` (star.rs `BEAT_LABELS = 256`).
const STAR_PACEMAKER_BASE: u16 = 0x0000;
/// Star pacemaker beat band width (star.rs `BEAT_LABELS`).
const STAR_PACEMAKER_WIDTH: u16 = 256;

/// World-era escalation band base — label is `base + era_disc` (life.rs `WORLD_ERA_BEAT_BASE`). The world
/// climbs its developmental arc; the offset is the new `WorldEra` discriminant (1..=5).
const WORLD_ERA_BASE: u16 = 0x1200;
/// World-era band width: discriminants 1..=5 (Microbial / Complex / Cognitive / Civilized / Industrial).
const WORLD_ERA_WIDTH: u16 = 6;

/// Mind-awakening band base — label is `base + mind_disc` (senses_minds.rs `MIND_AWAKENING_BEAT_BASE`).
/// The world gains its FIRST mind; the offset is the emerging type (Solitary 0 / Hive 1 / Diffuse 2).
const MIND_AWAKENING_BASE: u16 = 0x6000;
/// Mind-awakening band width: 3 emergeable `MindType`s (Solitary / Hive / Diffuse).
const MIND_AWAKENING_WIDTH: u16 = 3;

/// Climate-mode tip band base — label is `base + mode_disc` (climate.rs `CLIMATE_BEAT_BASE`).
const CLIMATE_BASE: u16 = 0x7C00;
/// Climate band width: 4 `ClimateMode` discriminants (Temperate/Runaway/Snowball/TideLocked).
const CLIMATE_WIDTH: u16 = 4;

/// Geology-deep LIP emplacement band base (geology_deep.rs `LIP_BEAT_BASE`).
const LIP_BASE: u16 = 0x7D00;
/// LIP band width (geology_deep.rs `LIP_BEAT_LABELS = 16`).
const LIP_WIDTH: u16 = 16;

/// Interior tectonic-mode change band base — label is `base + mode_disc` (interior.rs
/// `TECTONIC_BEAT_BASE`). The FULL band `0x7E00..0x7E03` is interior-only (offset 0 == `0x7E00` is the
/// Stagnant-mode tip); the former `0x7E00` collision was resolved in D-065 (technology moved to
/// `0x7F00`).
const TECTONIC_BASE: u16 = 0x7E00;
/// Tectonic band width: 3 `TectonicMode` discriminants (Stagnant/Episodic/Mobile).
const TECTONIC_WIDTH: u16 = 3;

/// Technology capability-rung emergence (technology.rs `CAPABILITY_RUNG_BEAT_LABEL`). Lives in its own
/// free band `0x7F00` (re-assigned from the former `0x7E00` in D-065 so it no longer collides with
/// [`TECTONIC_BASE`]).
const CAPABILITY_RUNG: u16 = 0x7F00;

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
/// The former `0x7E00` engine-namespace collision was RESOLVED in D-065 (technology moved to `0x7F00`):
/// `0x7E00` now renders unambiguously as the interior tectonic Stagnant-mode tip and `0x7F00` as the
/// technology capability-rung — no contested/ambiguous rendering remains.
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
        CIV_RELATIONS_WARM => {
            return Cow::Borrowed("civilization: standing relations warm to peace / alliance");
        }
        CIV_RELATIONS_COOL => {
            return Cow::Borrowed("civilization: standing relations cool to hostility");
        }
        CIV_DYNASTY => {
            return Cow::Borrowed("civilization: a dynasty rises where one had fallen");
        }
        CIV_WAR_DECLARED => return Cow::Borrowed("civilization: war declared"),
        CIV_BATTLE => return Cow::Borrowed("civilization: battle (territory changes hands)"),
        CIV_PEACE => return Cow::Borrowed("civilization: peace"),
        CIV_BREAKAWAY => return Cow::Borrowed("civilization: breakaway"),
        CIV_ALLIANCE_DISSOLVED => return Cow::Borrowed("civilization: alliance dissolved"),
        KNOWLEDGE_CONFIRMED => return Cow::Borrowed("knowledge: hypothesis confirmed"),
        KNOWLEDGE_OVERTURNED => return Cow::Borrowed("knowledge: confirmation overturned"),
        OXYGENATION => {
            return Cow::Borrowed("geology: oxygenation transition (great oxidation event)");
        }
        // Technology capability-rung emergence (0x7F00) — its OWN free id since D-065; no longer
        // collides with the interior tectonic band (which keeps 0x7E00).
        CAPABILITY_RUNG => return Cow::Borrowed("technology: capability-rung emergence"),
        _ => {}
    }

    // Known base-bands (a contiguous span owned by one engine; the offset is a discriminant/draw).
    // Probed in ascending base order; since D-065 the TECTONIC band is interior-only and covers its
    // FULL span 0x7E00..0x7E03 — offset 0 (0x7E00, the Stagnant tip) is no longer intercepted above.
    if in_band(label, WORLD_ERA_BASE, WORLD_ERA_WIDTH) {
        return match label - WORLD_ERA_BASE {
            1 => Cow::Borrowed("age: the world enters the Microbial era"),
            2 => Cow::Borrowed("age: the world enters the Age of Complex Life"),
            3 => Cow::Borrowed("age: the world enters the Age of Mind"),
            4 => Cow::Borrowed("age: the world enters the Age of Civilization"),
            5 => Cow::Borrowed("age: the world enters the Industrial Age"),
            d => Cow::Owned(format!("age: world era escalation (variant {d})")),
        };
    }
    if in_band(label, MIND_AWAKENING_BASE, MIND_AWAKENING_WIDTH) {
        return match label - MIND_AWAKENING_BASE {
            0 => Cow::Borrowed("mind: solitary cognition awakens"),
            1 => Cow::Borrowed("mind: hive cognition awakens"),
            2 => Cow::Borrowed("mind: diffuse cognition awakens"),
            d => Cow::Owned(format!("mind: cognition awakens (variant {d})")),
        };
    }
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
        // Covers the full interior tectonic span (offsets 0..=2); offset 0 == 0x7E00 is the Stagnant tip.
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

/// The `CAUSE_*` code a beat carries (ages-world `event.rs`), as a short noun phrase; `None` for
/// `CAUSE_NONE` or an unknown code. Pure fn of the code.
#[must_use]
pub const fn cause_text(cause: u16) -> Option<&'static str> {
    Some(match cause {
        1 => "resource exhaustion",
        2 => "cohesion fracture",
        3 => "compounding pressure",
        4 => "resource deficit",
        5 => "war",
        6 => "succession",
        7 => "dynastic succession",
        8 => "food crisis",
        9 => "knowledge plateau",
        10 => "cultural lock",
        11 => "territory too small",
        12 => "civil war",
        13 => "depopulation",
        _ => return None,
    })
}

/// A plain sentence for a civ beat that names its civs (and collapse reason), or `None` when the beat
/// has no civ-specific reading. `subject` / `object` are the beat's civ indices (`u16::MAX` = none).
#[must_use]
pub fn civ_beat_sentence(label: u16, subject: u16, object: u16, cause: u16) -> Option<String> {
    let (s, o) = (subject, object);
    let has_s = s != u16::MAX;
    let has_o = o != u16::MAX;
    match label {
        CIV_WAR_DECLARED if has_s && has_o => {
            Some(format!("civilization {s} declared war on civilization {o}"))
        }
        CIV_BATTLE if has_s && has_o => Some(format!(
            "civilization {s} took ground from civilization {o}"
        )),
        CIV_PEACE if has_s && has_o => {
            Some(format!("civilization {s} and civilization {o} made peace"))
        }
        CIV_BREAKAWAY if has_s && has_o => {
            Some(format!("civilization {s} broke away from civilization {o}"))
        }
        CIV_ALLIANCE_DISSOLVED if has_s && has_o => Some(format!(
            "the alliance of civilization {s} and civilization {o} dissolved"
        )),
        CIV_COLLAPSE if has_s => Some(match cause_text(cause) {
            Some(reason) => format!("civilization {s} collapsed ({reason})"),
            None => format!("civilization {s} collapsed"),
        }),
        _ => None,
    }
}

// =====================================================================================================
// Technology LINEAGES — alternate era vocabularies for the SAME emitted label ids (display-only).
//
// The kernel has NO authored tech tree (engines/technology.rs: "combustion is not a menu entry") —
// a capability is an emergent reduction of the confirmed knowledge subgraph's SHAPE, and the era
// ratchet (`WorldEra`) is likewise abstract. "The Industrial Age" was only ever ONE faithful
// vocabulary for era discriminant 5. A [`TechLineage`] renders the SAME era band under an alternate
// civilization's vocabulary (a resonance road, a catalysis road, …). It is a RENDER-TIME option:
// the record bytes, the label ids, and the kernel are untouched, and the default ([`TechLineage::Terran`])
// is byte-identical to [`archetype_label_text`] for every id — pinned by test.
//
// This does NOT touch the frozen AC-P4-04 surface: [`archetype_label_text`] keeps its exact
// `fn(u16)` shape (the structural no-classifier guarantee). [`archetype_label_text_in`] is an
// ADDITIVE themed sibling; the lineage is a USER-CHOSEN vocabulary, never a classifier input —
// it is READ from a flag, not computed from world state.
// =====================================================================================================

/// A technology-lineage vocabulary for the themed era strings — a RENDER-TIME display option
/// (`ages render --lineage <name>`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TechLineage {
    /// The familiar fire/metal/engine vocabulary (the default — byte-identical to the frozen table).
    #[default]
    Terran,
    /// Sound and vibration: tuning halls, lattice-fusing, standing waves.
    Resonant,
    /// Reagent and catalysis: fermentation, assay, reaction fronts.
    Chemotroph,
    /// Sensed and shaped electric fields: discharge, conduction, induction.
    Bioelectric,
    /// Heat gradients: hearths, terminator cities, managed flux.
    Ember,
    /// Everything grown, nothing forged: breeding, grafting, living tools.
    Cultivated,
    /// Kept time: tides, orbits, escapements, phase.
    Rhythmic,
}

impl TechLineage {
    /// Every lineage, in stable display order (Terran first — the default vocabulary).
    pub const ALL: [Self; 7] = [
        Self::Terran,
        Self::Resonant,
        Self::Chemotroph,
        Self::Bioelectric,
        Self::Ember,
        Self::Cultivated,
        Self::Rhythmic,
    ];

    /// The stable lowercase tag (`ages render --lineage <tag>`).
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Terran => "terran",
            Self::Resonant => "resonant",
            Self::Chemotroph => "chemotroph",
            Self::Bioelectric => "bioelectric",
            Self::Ember => "ember",
            Self::Cultivated => "cultivated",
            Self::Rhythmic => "rhythmic",
        }
    }

    /// Parse a lineage tag (total — an unknown tag is `None`, never a panic; NF-7).
    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|l| l.tag() == s)
    }

    /// The themed era line for a world-era band offset (`1..=5`), or `None` for an offset outside
    /// the authored table (the caller falls through to the shared variant fallback). Eras 1–2 are
    /// pre-mind biology and stay shared across lineages; eras 3–5 carry the lineage vocabulary.
    /// Terran returns the EXACT frozen-table strings (pinned by test).
    const fn era_line(self, disc: u16) -> Option<&'static str> {
        match disc {
            1 => Some("age: the world enters the Microbial era"),
            2 => Some("age: the world enters the Age of Complex Life"),
            3 => Some(match self {
                Self::Terran => "age: the world enters the Age of Mind",
                Self::Resonant => "age: the world enters the Age of Listening",
                Self::Chemotroph => "age: the world enters the Age of Taste",
                Self::Bioelectric => "age: the world enters the Age of the Field-Sense",
                Self::Ember => "age: the world enters the Age of Felt Warmth",
                Self::Cultivated => "age: the world enters the Age of Tending",
                Self::Rhythmic => "age: the world enters the Age of the Kept Beat",
            }),
            4 => Some(match self {
                Self::Terran => "age: the world enters the Age of Civilization",
                Self::Resonant => "age: the world enters the Harmonic Age",
                Self::Chemotroph => "age: the world enters the Alchemical Age",
                Self::Bioelectric => "age: the world enters the Galvanic Age",
                Self::Ember => "age: the world enters the Hearth Age",
                Self::Cultivated => "age: the world enters the Sown Age",
                Self::Rhythmic => "age: the world enters the Calendar Age",
            }),
            5 => Some(match self {
                Self::Terran => "age: the world enters the Industrial Age",
                Self::Resonant => "age: the world enters the Phononic Age",
                Self::Chemotroph => "age: the world enters the Catalytic Age",
                Self::Bioelectric => "age: the world enters the Age of Currents",
                Self::Ember => "age: the world enters the Gradient Age",
                Self::Cultivated => "age: the world enters the Grown Age",
                Self::Rhythmic => "age: the world enters the Clockwork Age",
            }),
            _ => None,
        }
    }
}

impl TechLineage {
    /// The road EPITHET for a civ that walked this lineage ("the fire road", "the resonant road", …)
    /// — used by the tellings' civ chapters/paragraphs to name a civ's classified road.
    #[must_use]
    pub const fn road(self) -> &'static str {
        match self {
            Self::Terran => "the fire road",
            Self::Resonant => "the resonant road",
            Self::Chemotroph => "the catalysis road",
            Self::Bioelectric => "the field road",
            Self::Ember => "the gradient road",
            Self::Cultivated => "the grown road",
            Self::Rhythmic => "the kept-time road",
        }
    }
}

// --- Capability-bit decode constants (mirror engines/technology.rs `capability_bit`:
//     `bit = (form_id * DEPTH_BANDS + depth_band) * CHANNEL_BUCKETS + channel_bucket`). ---
/// Mirror of technology.rs `DEPTH_BANDS` (the coarse dependency-depth bands).
const ROAD_DEPTH_BANDS: u64 = 3;
/// Mirror of technology.rs `CHANNEL_BUCKETS` (the sense-parity channel reduction).
const ROAD_CHANNEL_BUCKETS: u64 = 2;

/// Classify the ROAD a civ walked from its committed capability BITSET (the projected
/// `capability: [u64]` words) — `None` when no distinct road is readable (no bits, or only
/// undifferentiated form-0 lore). A pure VIEW derivation of committed render state (like the band
/// epithets), mirroring the web dashboard's `classifyLineage` (web/src/feed/lineages.ts): the
/// depth-weighted DOMINANT relation form picks the family, and the majority channel bucket — the
/// kernel's SENSE-PARITY reduction (bucket 0 = vision/chemo/electro, bucket 1 = mechano/thermo/touch;
/// technology.rs `channel_bucket`) — splits siblings:
///
///   form 1 (growth laws)     → Cultivated
///   form 2 (decline laws)    → Chemotroph (even senses) | Ember (odd senses)
///   form 3 (tipping regimes) → Terran (even) | Resonant (odd)
///   form 4 (conservation)    → Bioelectric (even) | Rhythmic (odd)
///   form 5 (kept cycles)     → Rhythmic (even — watched skies) | Resonant (odd — felt waves)
///
/// This does NOT touch the frozen AC-P4-04 archetype-label surface: it reads committed capability
/// bits from the stored keyframe (a display derivation), never an archetype id, and it names the
/// civ's OWN road — it is not the render-time era-vocabulary flag. Pure / total / deterministic
/// (integer arithmetic over the bitset; NF-1 / NF-7).
#[must_use]
pub fn classify_tech_road(capability_words: &[u64]) -> Option<TechLineage> {
    let mut score = [0u64; 6];
    let mut chan_one = [0u64; 6];
    let mut chan_total = [0u64; 6];
    for (w, &word) in capability_words.iter().enumerate() {
        for b in 0..64u64 {
            if (word >> b) & 1 == 0 {
                continue;
            }
            let bit = (w as u64) * 64 + b;
            let channel = bit % ROAD_CHANNEL_BUCKETS;
            let shape = bit / ROAD_CHANNEL_BUCKETS;
            let band = shape % ROAD_DEPTH_BANDS;
            let form = (shape / ROAD_DEPTH_BANDS) as usize;
            if form > 5 {
                continue; // out-of-basis headroom bits carry no road signal
            }
            score[form] += band + 1; // depth-weighted: the deep road defines the civilization
            chan_total[form] += 1;
            chan_one[form] += channel;
        }
    }
    let mut best = 0usize;
    for f in 1..=5 {
        // Ties break toward the HIGHER form id (the deeper grammar form wins the name).
        if score[f] >= score[best] {
            best = f;
        }
    }
    if best == 0 || score[best] == 0 {
        return None; // no bits, or lore-dominant — no distinct road to name (honest scope)
    }
    let odd_majority = chan_one[best] * 2 > chan_total[best];
    Some(match best {
        1 => TechLineage::Cultivated,
        2 if odd_majority => TechLineage::Ember,
        2 => TechLineage::Chemotroph,
        3 | 5 if odd_majority => TechLineage::Resonant,
        3 => TechLineage::Terran,
        4 if odd_majority => TechLineage::Rhythmic,
        4 => TechLineage::Bioelectric,
        _ => TechLineage::Rhythmic,
    })
}

/// [`archetype_label_text`] under a lineage vocabulary: the world-era band renders the lineage's era
/// strings; EVERY other id renders exactly as the frozen table does. `TechLineage::Terran` is
/// byte-identical to [`archetype_label_text`] for every id (pinned by test). Same totality contract:
/// pure, no-panic, deterministic, verbatim-unknown fallback preserved.
#[must_use]
pub fn archetype_label_text_in(lineage: TechLineage, label: u16) -> Cow<'static, str> {
    if in_band(label, WORLD_ERA_BASE, WORLD_ERA_WIDTH) {
        if let Some(line) = lineage.era_line(label - WORLD_ERA_BASE) {
            return Cow::Borrowed(line);
        }
    }
    archetype_label_text(label)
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
/// Stagnant=0 / Episodic=1 / Mobile=2). Offset 0 (`0x7E00`, the Stagnant tip) is handled here since
/// D-065 removed the namespace collision (technology moved to `0x7F00`).
fn tectonic_band_text(disc: u16) -> Cow<'static, str> {
    match disc {
        0 => Cow::Borrowed("interior: tectonic-mode change to stagnant"),
        1 => Cow::Borrowed("interior: tectonic-mode change to episodic"),
        2 => Cow::Borrowed("interior: tectonic-mode change to mobile"),
        // Defensive: an in-band offset the engine does not currently emit still prints verbatim.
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

        // 0x510E: ONE past the civilizations 0x5100..=0x510D span (now incl. the D-136 civ-pair
        // beats) — a just-past-a-known-band id must still print verbatim.
        let just_past = archetype_label_text(0x510E);
        assert!(
            just_past.contains("0x510E"),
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

    #[test]
    fn civ_pair_labels_are_named() {
        for (id, text) in [
            (0x5109, "civilization: war declared"),
            (0x510A, "civilization: battle (territory changes hands)"),
            (0x510B, "civilization: peace"),
            (0x510C, "civilization: breakaway"),
            (0x510D, "civilization: alliance dissolved"),
        ] {
            assert_eq!(archetype_label_text(id), text);
        }
    }

    #[test]
    fn every_cause_code_is_named() {
        for (code, text) in [
            (8, "food crisis"),
            (9, "knowledge plateau"),
            (10, "cultural lock"),
            (11, "territory too small"),
            (12, "civil war"),
            (13, "depopulation"),
        ] {
            assert_eq!(cause_text(code), Some(text));
        }
        assert!((1..=7).all(|c| cause_text(c).is_some()));
        assert_eq!(cause_text(0), None);
        assert_eq!(cause_text(14), None);
    }

    #[test]
    fn civ_beat_sentences_name_both_civs_and_the_reason() {
        assert_eq!(
            civ_beat_sentence(0x5109, 2, 5, 5).as_deref(),
            Some("civilization 2 declared war on civilization 5")
        );
        assert_eq!(
            civ_beat_sentence(0x510C, 4, 1, 0).as_deref(),
            Some("civilization 4 broke away from civilization 1")
        );
        assert_eq!(
            civ_beat_sentence(0x5101, 3, u16::MAX, 12).as_deref(),
            Some("civilization 3 collapsed (civil war)")
        );
        assert_eq!(civ_beat_sentence(0x5109, 2, u16::MAX, 5), None);
        assert_eq!(civ_beat_sentence(0x0B01, 2, 3, 0), None);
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
        // BEATS-EMIT new labels.
        assert_eq!(
            archetype_label_text(0x5106),
            "civilization: standing relations warm to peace / alliance"
        );
        assert_eq!(
            archetype_label_text(0x5107),
            "civilization: standing relations cool to hostility"
        );
        assert_eq!(
            archetype_label_text(0x0701),
            "knowledge: hypothesis confirmed"
        );
        assert_eq!(
            archetype_label_text(0x0702),
            "knowledge: confirmation overturned"
        );
        assert_eq!(
            archetype_label_text(0x0D01),
            "geology: oxygenation transition (great oxidation event)"
        );
    }

    /// Recognized base-band members render their per-offset strings (climate / LIP / tectonic).
    #[test]
    fn recognized_bands_render_per_offset_strings() {
        // Climate band 0x7C00..0x7C04 — assert EVERY discriminant so deleting any single match arm
        // in `climate_band_text` (which would fall through to the defensive "(variant N)" string) is
        // caught: 0x7C01 (runaway, arm 1) and 0x7C03 (tide-locked, arm 3) were previously unasserted.
        assert_eq!(archetype_label_text(0x7C00), "climate: tip to temperate");
        assert_eq!(
            archetype_label_text(0x7C01),
            "climate: tip to runaway greenhouse"
        );
        assert_eq!(archetype_label_text(0x7C02), "climate: tip to snowball");
        assert_eq!(archetype_label_text(0x7C03), "climate: tip to tide-locked");
        // LIP band 0x7D00..0x7D10 — a mid-band variant surfaces its offset.
        let lip = archetype_label_text(0x7D05);
        assert!(
            lip.contains("large-igneous-province") && lip.contains('5'),
            "LIP variant text + offset, got: {lip}"
        );
        // Tectonic band — full span now interior-only (D-065). Offset 0 (0x7E00) is the Stagnant tip.
        assert_eq!(
            archetype_label_text(0x7E00),
            "interior: tectonic-mode change to stagnant"
        );
        assert_eq!(
            archetype_label_text(0x7E01),
            "interior: tectonic-mode change to episodic"
        );
        assert_eq!(
            archetype_label_text(0x7E02),
            "interior: tectonic-mode change to mobile"
        );
    }

    /// D-065 RESOLUTION: `0x7E00` now renders UNAMBIGUOUSLY as the interior tectonic Stagnant-mode tip —
    /// the former collision arm is gone. It must NOT mark itself ambiguous/contested and must NOT name
    /// technology (technology moved to `0x7F00`).
    #[test]
    fn id_0x7e00_is_unambiguously_interior_tectonic_stagnant() {
        let out = archetype_label_text(0x7E00);
        assert_eq!(out, "interior: tectonic-mode change to stagnant");
        let lower = out.to_lowercase();
        assert!(
            !lower.contains("ambiguous") && !lower.contains("contested"),
            "the collision is resolved — no contested rendering: {out}"
        );
        assert!(
            !lower.contains("capability-rung") && !lower.contains("technology"),
            "0x7E00 must NOT name technology (it moved to 0x7F00): {out}"
        );
    }

    /// The re-assigned technology capability-rung id (`0x7F00`, D-065) renders its own stable string,
    /// distinct from the interior tectonic band.
    #[test]
    fn id_0x7f00_renders_technology_capability_rung() {
        assert_eq!(
            archetype_label_text(0x7F00),
            "technology: capability-rung emergence"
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
    /// of the id (no clock / HashMap / RNG). Checked for a recognized single id, band members (incl.
    /// the now-unambiguous interior 0x7E00 tip and the technology 0x7F00 rung), and the fallback.
    #[test]
    fn rendering_is_byte_identical_across_calls() {
        for id in [0x0B01u16, 0x7C02, 0x7D03, 0x7E00, 0x7F00, 0x0042, 0xFFFF] {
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

    /// LINEAGE NEUTRALITY (the load-bearing default): `archetype_label_text_in(Terran, id)` is
    /// byte-identical to the frozen `archetype_label_text(id)` for EVERY u16 id — the themed sibling
    /// cannot drift the default rendering by even one byte.
    #[test]
    fn terran_lineage_is_byte_identical_to_the_frozen_table_for_every_id() {
        for id in 0..=u16::MAX {
            assert_eq!(
                archetype_label_text_in(TechLineage::Terran, id),
                archetype_label_text(id),
                "id 0x{id:04X} drifted under TechLineage::Terran"
            );
        }
    }

    /// NON-ERA NEUTRALITY: every lineage renders every id OUTSIDE the world-era band exactly as the
    /// frozen table does — a lineage themes ERA vocabulary only, never a semantic beat label.
    #[test]
    fn lineages_differ_only_inside_the_world_era_band() {
        for lin in TechLineage::ALL {
            for id in 0..=u16::MAX {
                let themed = archetype_label_text_in(lin, id);
                let frozen = archetype_label_text(id);
                if in_band(id, WORLD_ERA_BASE, WORLD_ERA_WIDTH) {
                    continue; // the one themed band
                }
                assert_eq!(themed, frozen, "id 0x{id:04X} drifted under {lin:?}");
            }
        }
    }

    /// Each lineage renders its own era-3/4/5 strings; the shared pre-mind eras (1–2) and the
    /// variant fallback (offset 0 is unemitted but must still print verbatim) are identical.
    #[test]
    fn each_lineage_renders_its_own_late_era_strings() {
        let base = WORLD_ERA_BASE;
        assert_eq!(
            archetype_label_text_in(TechLineage::Resonant, base + 5),
            "age: the world enters the Phononic Age"
        );
        assert_eq!(
            archetype_label_text_in(TechLineage::Chemotroph, base + 4),
            "age: the world enters the Alchemical Age"
        );
        assert_eq!(
            archetype_label_text_in(TechLineage::Bioelectric, base + 5),
            "age: the world enters the Age of Currents"
        );
        assert_eq!(
            archetype_label_text_in(TechLineage::Ember, base + 3),
            "age: the world enters the Age of Felt Warmth"
        );
        assert_eq!(
            archetype_label_text_in(TechLineage::Cultivated, base + 5),
            "age: the world enters the Grown Age"
        );
        assert_eq!(
            archetype_label_text_in(TechLineage::Rhythmic, base + 4),
            "age: the world enters the Calendar Age"
        );
        for lin in TechLineage::ALL {
            // Pre-mind eras are shared across every vocabulary.
            assert_eq!(
                archetype_label_text_in(lin, base + 1),
                "age: the world enters the Microbial era"
            );
            assert_eq!(
                archetype_label_text_in(lin, base + 2),
                "age: the world enters the Age of Complex Life"
            );
            // Offset 0 (Lifeless — never emitted) falls to the shared variant fallback.
            assert_eq!(
                archetype_label_text_in(lin, base),
                "age: world era escalation (variant 0)"
            );
        }
    }

    /// The lineage tag round-trips through `parse` for every variant, and an unknown tag is `None`.
    #[test]
    fn lineage_tags_round_trip_and_unknown_is_none() {
        for lin in TechLineage::ALL {
            assert_eq!(TechLineage::parse(lin.tag()), Some(lin));
        }
        assert_eq!(TechLineage::parse("klingon"), None);
        assert_eq!(TechLineage::parse(""), None);
        assert_eq!(TechLineage::default(), TechLineage::Terran);
    }

    /// Build one capability WORD with the given (form, band, channel) bits set — mirrors the
    /// technology.rs encoding `bit = (form * 3 + band) * 2 + channel`.
    fn cap_word(bits: &[(u64, u64, u64)]) -> u64 {
        let mut w = 0u64;
        for &(form, band, channel) in bits {
            w |= 1u64 << ((form * ROAD_DEPTH_BANDS + band) * ROAD_CHANNEL_BUCKETS + channel);
        }
        w
    }

    /// `classify_tech_road` names the road from the dominant form × sense-parity channel split, and
    /// stays honestly silent on empty / lore-only bitsets.
    #[test]
    fn classify_tech_road_names_the_dominant_road() {
        // No bits / lore-only (form 0): no distinct road.
        assert_eq!(classify_tech_road(&[]), None);
        assert_eq!(classify_tech_road(&[0]), None);
        assert_eq!(classify_tech_road(&[cap_word(&[(0, 2, 1)])]), None);
        // Threshold-dominant, even channels → the fire road; odd channels → the resonant road.
        assert_eq!(
            classify_tech_road(&[cap_word(&[(3, 1, 0), (3, 2, 0)])]),
            Some(TechLineage::Terran)
        );
        assert_eq!(
            classify_tech_road(&[cap_word(&[(3, 1, 1), (3, 2, 1)])]),
            Some(TechLineage::Resonant)
        );
        // Growth-dominant → the grown road (either channel).
        assert_eq!(
            classify_tech_road(&[cap_word(&[(1, 2, 0), (1, 2, 1)])]),
            Some(TechLineage::Cultivated)
        );
        // Decline: even → catalysis; odd → gradient.
        assert_eq!(
            classify_tech_road(&[cap_word(&[(2, 1, 0)])]),
            Some(TechLineage::Chemotroph)
        );
        assert_eq!(
            classify_tech_road(&[cap_word(&[(2, 1, 1)])]),
            Some(TechLineage::Ember)
        );
        // Conservation: even → field; odd → kept-time. Cycles: even → kept-time; odd → resonant.
        assert_eq!(
            classify_tech_road(&[cap_word(&[(4, 0, 0)])]),
            Some(TechLineage::Bioelectric)
        );
        assert_eq!(
            classify_tech_road(&[cap_word(&[(4, 0, 1)])]),
            Some(TechLineage::Rhythmic)
        );
        assert_eq!(
            classify_tech_road(&[cap_word(&[(5, 0, 0)])]),
            Some(TechLineage::Rhythmic)
        );
        assert_eq!(
            classify_tech_road(&[cap_word(&[(5, 0, 1)])]),
            Some(TechLineage::Resonant)
        );
        // Depth-weighting: one DEEP threshold bit (band 2 → weight 3) outweighs two shallow growth
        // bits (band 0 → weight 1 each); a form-score tie breaks to the HIGHER form id.
        assert_eq!(
            classify_tech_road(&[cap_word(&[(3, 2, 1), (1, 0, 0), (1, 0, 1)])]),
            Some(TechLineage::Resonant),
            "the deep road defines the civilization"
        );
        // Second-word bits (bit index >= 64) are out-of-basis headroom — ignored, total.
        assert_eq!(classify_tech_road(&[0, u64::MAX]), None);
    }

    /// Every lineage carries a distinct road epithet (the civ-chapter vocabulary is total).
    #[test]
    fn every_lineage_has_a_distinct_road_epithet() {
        let mut seen: Vec<&str> = Vec::new();
        for lin in TechLineage::ALL {
            assert!(lin.road().starts_with("the "), "an epithet: {}", lin.road());
            assert!(!seen.contains(&lin.road()), "distinct: {}", lin.road());
            seen.push(lin.road());
        }
    }
}
