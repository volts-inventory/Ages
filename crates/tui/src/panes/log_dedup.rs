//! `panes::log_dedup` — the E-3 COALESCING / DEDUP fold for the scrolling event log (REQUIREMENTS-TUI.md
//! §7 E-1/E-1a/E-2/E-3, §11 N-6, G-7).
//!
//! The event log is a TAIL over the mirror's recent BEATS, but a raw beat stream is FLOODY: a war
//! erupts as a burst of `civilization: war` beats, a relation oscillates across a band edge, a cluster
//! of contacts lands in one tick. Surfacing every beat would bury the significant ones (E-2/N-6) and
//! flicker the log. This module is the PURE, DETERMINISTIC fold that coalesces those floods BEFORE the
//! log pane renders them — display-only (G-7): it reads the mirror's bytes, it NEVER feeds anything
//! back into the run.
//!
//! # The E-3 dedup rules implemented
//!
//! Each rule keys on the beat's archetype label id (the core-emitted classification, read VERBATIM —
//! never re-derived) plus the keyframe macro-tick the beat fell under (its "same-tick" bucket):
//!
//! * **War flood → ONE line.** A run of `civilization: war` beats (label [`CIV_WAR`]) coalesces to a
//!   SINGLE kept line carrying the coalesced COUNT (E-3 "one line per (winner,loser) war defeat" — the
//!   mirror's beats carry no pair identity, so the renderer-side fold coalesces the war FLOOD to one
//!   line, the faithful bounded surfacing of the available signal).
//! * **Relation confirmations FIRST-ONLY.** A knowledge / relation confirmation or overturn (labels
//!   [`KNOWLEDGE_CONFIRMED`] / [`KNOWLEDGE_OVERTURNED`]) logs the FIRST occurrence of its kind and
//!   SUPPRESSES every repeat (E-3 "first-only per relation/template confirmation/falsification/lapse").
//! * **Same-tick contacts MERGE.** Repeated contact-class beats (knowledge-trade, label
//!   [`CIV_KNOWLEDGE_TRADE`]) within the SAME keyframe macro-tick merge into one line carrying the
//!   merged count (E-3 "same-tick contacts merged"); a contact in a LATER tick starts a fresh line.
//! * **Stance change on a BAND CROSSING only.** A standing-relation stance beat (warm [`CIV_WARM`] /
//!   cool [`CIV_COOL`]) logs ONLY when it CROSSES a band boundary — i.e. the stance band DIFFERS from
//!   the last logged stance band. A repeat of the SAME band is intra-band leaky-accumulator wobble
//!   (E-1a deadband) and does NOT log (N-6 quiet on per-tick noise).
//!
//! Every other beat is kept as-is (the E-1 significant-beat set the [`super::log`] pane selects from);
//! per-tick chatter never reaches this fold at all (the mirror only retains typed events, and the log
//! pane's E-1 selection drops the non-significant ones — E-2/N-6).
//!
//! # Determinism (G-7 / D-3)
//!
//! The fold is a pure function of the input event slice IN FEED ORDER: no clock, no `HashMap` (a small
//! fixed-field state, never a hash iteration), no RNG. Folding the same events twice yields the same
//! [`FoldedBeat`] sequence, so a re-render is byte-stable (D-3).
#![allow(clippy::doc_markdown)]
// Match the kernel robustness posture (D-4): no unwrap/expect/panic/todo in non-test code. Set at the
// module file head so the policy holds regardless of the crate-root attributes (the orchestrator adds
// the `pub mod` declaration — L137 wave pattern).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use ages_tellings::feed_read::EventView;

use crate::mirror::MirrorEvent;

// --- The archetype label ids this fold keys its dedup rules on (TRANSCRIBED from the canonical P4 label
//     table `ages_tellings::labels`; the label is read VERBATIM, never re-classified — N-9a). Pinned by
//     the `#[cfg(test)]` audit against `archetype_label_text` so a table change is caught. ---

/// `civilization: war` (civilizations.rs `CIV_WAR_BEAT_LABEL`) — the war-flood beat coalesced to ONE
/// line (E-3).
pub const CIV_WAR: u16 = 0x5104;
/// `civilization: knowledge-trade` (civilizations.rs `CIV_KNOWLEDGE_TRADE_BEAT_LABEL`) — the
/// contact-class beat merged within a single keyframe macro-tick (E-3 same-tick contacts).
pub const CIV_KNOWLEDGE_TRADE: u16 = 0x5105;
/// `civilization: standing relations warm` (civilizations.rs `CIV_RELATIONS_WARM_BEAT_LABEL`) — the
/// WARM stance band; a beat logs only when it CROSSES into this band (E-1a deadband).
pub const CIV_WARM: u16 = 0x5106;
/// `civilization: standing relations cool` (civilizations.rs `CIV_RELATIONS_COOL_BEAT_LABEL`) — the
/// COOL stance band; a beat logs only when it CROSSES into this band (E-1a deadband).
pub const CIV_COOL: u16 = 0x5107;
/// `knowledge: hypothesis confirmed` (science.rs `KNOWLEDGE_CONFIRMED_BEAT_LABEL`) — a relation/
/// knowledge confirmation, surfaced FIRST-ONLY (E-3).
pub const KNOWLEDGE_CONFIRMED: u16 = 0x0701;
/// `knowledge: confirmation overturned` (science.rs `KNOWLEDGE_OVERTURNED_BEAT_LABEL`) — a confirmation
/// retraction, surfaced FIRST-ONLY (E-3).
pub const KNOWLEDGE_OVERTURNED: u16 = 0x0702;

/// The renderer-side stance BAND a stance beat names (E-1a). The TUI does NOT treat these as typed
/// kernel facts — they are after-the-fact NAMED bands over the mirrored stance value, so the deadband
/// (log only on a CROSSING) is a renderer templating choice (E-1a / G-1).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum StanceBand {
    /// The WARM band (peace / alliance / trade-partner — the [`CIV_WARM`] crossing).
    Warm,
    /// The COOL band (souring into hostility — the [`CIV_COOL`] crossing).
    Cool,
}

impl StanceBand {
    /// The stance band a beat label names, or `None` if the label is not a stance beat.
    const fn of_label(label: u16) -> Option<Self> {
        match label {
            CIV_WARM => Some(Self::Warm),
            CIV_COOL => Some(Self::Cool),
            _ => None,
        }
    }
}

/// One folded beat the [`super::log`] pane renders — the survivor of the E-3 dedup, in feed order.
///
/// A folded beat carries the archetype label (so the pane can resolve its display text VERBATIM via
/// `ages_tellings::labels::archetype_label_text`), the keyframe macro-tick it fell under (the
/// year/anchor prefix the log shows — E-1), and the COALESCED count (`> 1` only for a war flood or a
/// merged same-tick contact cluster, so the pane can render "×N").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoldedBeat {
    /// The core-emitted archetype label id (read VERBATIM — N-9a). The pane resolves its display text.
    pub label: u16,
    /// The keyframe macro-tick this beat fell under (the most recent keyframe at the beat's position) —
    /// the year/anchor prefix the log surfaces (E-1). `0` before any keyframe.
    pub macro_tick: u64,
    /// How many raw beats this folded line COALESCED (`1` for an ordinary kept beat; `> 1` for a war
    /// flood or a merged same-tick contact cluster). The pane renders a "×N" suffix when `> 1`.
    pub count: u64,
}

/// The bounded, mutable state of the E-3 fold (one per fold pass — a small fixed-field struct, never a
/// hash map, so the fold stays deterministic and O(1) in state — G-7 / D-3).
#[derive(Clone, Debug, Default)]
struct FoldState {
    /// Whether a `civilization: war` flood is currently OPEN — the index into the output of the single
    /// kept war line whose count is being accumulated. `None` between war floods. A non-war beat closes
    /// the open flood, AND a keyframe that advances the macro-tick closes it too (so the flood never
    /// spans a tick boundary — it stays anchored to its own tick, mirroring the same-tick contact rule),
    /// so a LATER war erupts as a fresh line anchored to the new tick.
    open_war: Option<usize>,
    /// Whether a same-tick contact cluster is currently OPEN, as `(macro_tick, output_index)` — the tick
    /// the cluster belongs to and the kept line whose count is accumulated. A contact in a DIFFERENT
    /// tick closes it and starts a fresh line (E-3 same-tick merge).
    open_contact: Option<(u64, usize)>,
    /// Whether a `knowledge: hypothesis confirmed` has already been logged (first-only — E-3).
    seen_confirmed: bool,
    /// Whether a `knowledge: confirmation overturned` has already been logged (first-only — E-3).
    seen_overturned: bool,
    /// The last stance BAND logged, or `None` before any stance beat. A stance beat logs only when its
    /// band DIFFERS from this (a band crossing — E-1a deadband); a same-band repeat is suppressed.
    last_stance_band: Option<StanceBand>,
}

/// Fold a feed-order slice of mirror EVENTS into the deduplicated [`FoldedBeat`] sequence the log pane
/// renders (the E-3 coalescing/dedup). Pure and deterministic (G-7 / D-3): same input → same output.
///
/// Only [`EventView::Beat`] events participate; every other event view (run-end/abort,
/// promotion-deferred, diagnostics, unknowns) is IGNORED here, and the non-beat surfacing (D-4 notices,
/// the unknown-event notice) is the [`super::log`] pane's job, not this fold's. A keyframe UPDATES the
/// running macro-tick the folded beats are tagged with (the year prefix) AND, when it advances the
/// tick, CLOSES the open war flood so a war flood never coalesces across a tick boundary (it stays
/// anchored to its own tick — symmetric with the tick-keyed same-tick contact rule).
///
/// The dedup rules are applied in feed order (E-3): a war flood coalesces to one counted line; a
/// same-tick contact cluster merges into one counted line; the first confirmation/overturn of each kind
/// is kept and the rest dropped; a stance beat is kept only when it crosses a band boundary.
#[must_use]
pub fn fold_beats(events: &[MirrorEvent]) -> Vec<FoldedBeat> {
    let mut out: Vec<FoldedBeat> = Vec::new();
    let mut state = FoldState::default();
    // The macro-tick the CURRENT beat falls under — the most recent keyframe seen so far (E-1 year
    // prefix). `0` until the first keyframe (the D-4(e) header-only / pre-keyframe state).
    let mut current_tick: u64 = 0;

    for ev in events {
        match &ev.event {
            EventView::Keyframe { macro_tick, .. } => {
                // A keyframe that ADVANCES the tick closes the open war flood (mirror the same-tick
                // contact rule, which keys its cluster on the tick and splits on a new one). Without
                // this, `war@k100, keyframe→200, war@k200` would mis-merge into ONE `@k100 ×2` line
                // spanning two ticks' defeats (an E-3 anchoring bug). The contact cluster is ALREADY
                // tick-keyed (`open_contact` carries its tick), so it splits correctly on its own; the
                // war flood carries no tick, so we close it here on any tick change.
                if *macro_tick != current_tick {
                    state.open_war = None;
                }
                current_tick = *macro_tick;
            }
            EventView::Beat { archetype_label } => {
                fold_one_beat(&mut out, &mut state, *archetype_label, current_tick);
            }
            // Non-beat events do not reach the log via this fold (D-4 notices are the pane's job).
            EventView::PromotionDeferred { .. }
            | EventView::Diagnostic { .. }
            | EventView::RunEnd
            | EventView::RunAborted { .. }
            | EventView::Unknown => {}
        }
    }
    out
}

/// Apply the E-3 dedup rules to ONE beat, mutating the running output + fold state. Split out so the
/// per-rule branching is testable and the [`fold_beats`] driver stays a thin loop.
fn fold_one_beat(out: &mut Vec<FoldedBeat>, state: &mut FoldState, label: u16, macro_tick: u64) {
    // Any non-contact beat closes an OPEN same-tick contact cluster (a contact run is only merged while
    // it is contiguous within one tick); any non-war beat closes an OPEN war flood. We compute the
    // "closes" effects first, then apply this beat's own rule.
    if label != CIV_KNOWLEDGE_TRADE {
        state.open_contact = None;
    }
    if label != CIV_WAR {
        state.open_war = None;
    }

    match label {
        CIV_WAR => {
            // War flood → ONE counted line: extend the open flood if any, else open a new one.
            if let Some(idx) = state.open_war {
                if let Some(line) = out.get_mut(idx) {
                    line.count = line.count.saturating_add(1);
                } else {
                    // Defensive (the index is always valid by construction); keep the fold total.
                    push_kept(out, label, macro_tick);
                }
            } else {
                let idx = push_kept(out, label, macro_tick);
                state.open_war = Some(idx);
            }
        }
        CIV_KNOWLEDGE_TRADE => {
            // Same-tick contact cluster → merge while the tick matches; a new tick starts a fresh line.
            match state.open_contact {
                Some((tick, idx)) if tick == macro_tick => {
                    if let Some(line) = out.get_mut(idx) {
                        line.count = line.count.saturating_add(1);
                    } else {
                        push_kept(out, label, macro_tick);
                    }
                }
                _ => {
                    let idx = push_kept(out, label, macro_tick);
                    state.open_contact = Some((macro_tick, idx));
                }
            }
        }
        KNOWLEDGE_CONFIRMED => {
            // First-only per kind (E-3): keep the first, drop every repeat.
            if !state.seen_confirmed {
                state.seen_confirmed = true;
                push_kept(out, label, macro_tick);
            }
        }
        KNOWLEDGE_OVERTURNED => {
            if !state.seen_overturned {
                state.seen_overturned = true;
                push_kept(out, label, macro_tick);
            }
        }
        _ => {
            // A stance beat (warm/cool) logs only on a band CROSSING (E-1a deadband); every other
            // significant beat is kept as-is.
            if let Some(band) = StanceBand::of_label(label) {
                if state.last_stance_band != Some(band) {
                    state.last_stance_band = Some(band);
                    push_kept(out, label, macro_tick);
                }
                // Same band again ⇒ intra-band wobble ⇒ suppressed (N-6).
            } else {
                push_kept(out, label, macro_tick);
            }
        }
    }
}

/// Push a freshly-KEPT folded beat (count 1) and return its index in `out`. The caller wires any
/// war/contact "open" tracker to this index when the beat opens a flood/cluster.
fn push_kept(out: &mut Vec<FoldedBeat>, label: u16, macro_tick: u64) -> usize {
    out.push(FoldedBeat {
        label,
        macro_tick,
        count: 1,
    });
    out.len() - 1
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use ages_tellings::feed_read::parse_record;
    use ages_tellings::labels::archetype_label_text;

    /// Build a beat mirror-event at a given feed seq.
    fn beat(seq: u64, label: u16) -> MirrorEvent {
        MirrorEvent {
            seq,
            event: EventView::Beat {
                archetype_label: label,
            },
        }
    }

    /// Build a KEYFRAME mirror-event at a given feed seq + macro-tick. A real `EventView::Keyframe`
    /// needs a full `RenderStateView`, so we parse a minimal (empty-biosphere) keyframe NDJSON line
    /// through `ages_tellings::feed_read::parse_record` (the same reader the live mirror uses) rather
    /// than hand-constructing the snapshot — only the `macro_tick` matters to this fold.
    fn keyframe(seq: u64, macro_tick: u64) -> MirrorEvent {
        let header = r#"{"record":"header","header_schema_version":1,"seed":7,"n_cells":0,"planet_radius":6371000.0,"step_floor":1.0,"reduction_partition_count":1,"engine_order_version":1,"draw_schema_version":1,"constants_content_fp":123,"build_platform_fp":456,"feed_schema_version":5}"#;
        let kf = format!(
            r#"{{"type":"Keyframe","macro_tick":{macro_tick},"epoch":"civilizational","render_state":{{"global":{{"activity":0.0,"catastrophe_open":false,"tectonic_mode":"mobile","climate_mode":"temperate","dynamo_state":"off","n_civ":0,"n_cells":0,"atmosphere":{{"atmospheric_volatile":0.0,"free_oxygen":0.0,"atmospheric_co2":0.0,"mean_pressure":0.0}},"planet_card":{{"modeled":true,"moon_count":1,"axial_obliquity_deg":23.5,"day_length":24.0,"orbital_period":365.0}}}},"map":{{"surface_temp":[],"albedo":[],"pressure":[],"sea_level":[],"continental_area":[],"radiation_dose":[],"mineral_stocks":[],"nutrient":[],"gpp":[],"population":[],"carrying_capacity":[],"influence_peak":[],"mortality":[]}},"biosphere":[],"civs":[],"standing_relations":[],"knowledge":[],"figures":[]}}}}"#
        );
        let record = format!("{header}\n{kf}\n");
        let view = parse_record(&record).expect("keyframe record parses");
        let event = view
            .events
            .into_iter()
            .next()
            .expect("the record carries the keyframe event");
        MirrorEvent { seq, event }
    }

    /// AUDIT: the dedup-rule label consts match the canonical P4 label table (a table change is caught).
    #[test]
    fn dedup_label_consts_match_canonical_table() {
        assert_eq!(archetype_label_text(CIV_WAR), "civilization: war");
        assert_eq!(
            archetype_label_text(CIV_KNOWLEDGE_TRADE),
            "civilization: knowledge-trade"
        );
        assert_eq!(
            archetype_label_text(CIV_WARM),
            "civilization: standing relations warm to peace / alliance"
        );
        assert_eq!(
            archetype_label_text(CIV_COOL),
            "civilization: standing relations cool to hostility"
        );
        assert_eq!(
            archetype_label_text(KNOWLEDGE_CONFIRMED),
            "knowledge: hypothesis confirmed"
        );
        assert_eq!(
            archetype_label_text(KNOWLEDGE_OVERTURNED),
            "knowledge: confirmation overturned"
        );
    }

    #[test]
    fn war_flood_coalesces_to_one_counted_line() {
        // E-3: a burst of five war beats → ONE kept line carrying count 5.
        let events: Vec<MirrorEvent> = (0..5).map(|i| beat(i + 1, CIV_WAR)).collect();
        let folded = fold_beats(&events);
        assert_eq!(folded.len(), 1, "a war flood coalesces to one line");
        assert_eq!(folded[0].label, CIV_WAR);
        assert_eq!(folded[0].count, 5);
    }

    #[test]
    fn a_non_war_beat_closes_a_war_flood_so_a_later_war_is_a_fresh_line() {
        // war, war, development (closes), war, war → TWO war lines (counts 2 and 2).
        let events = vec![
            beat(1, CIV_WAR),
            beat(2, CIV_WAR),
            beat(3, 0x5100), // development — a different significant beat, kept, closes the flood
            beat(4, CIV_WAR),
            beat(5, CIV_WAR),
        ];
        let folded = fold_beats(&events);
        // war(×2), development(×1), war(×2)
        assert_eq!(folded.len(), 3);
        assert_eq!((folded[0].label, folded[0].count), (CIV_WAR, 2));
        assert_eq!((folded[1].label, folded[1].count), (0x5100, 1));
        assert_eq!((folded[2].label, folded[2].count), (CIV_WAR, 2));
    }

    #[test]
    fn a_keyframe_tick_change_closes_a_war_flood_so_each_tick_anchors_its_own_line() {
        // E-3 regression (war flood across a keyframe boundary): `keyframe→100, war, war,
        // keyframe→200, war, war` must render TWO war lines anchored to their RESPECTIVE ticks (k100×2
        // and k200×2), NOT one mis-anchored `@k100 ×4` line spanning both ticks. This mirrors the
        // same-tick contact rule (which already splits on a new tick); the war flood carries no tick, so
        // an advancing keyframe closes it.
        let events = vec![
            keyframe(1, 100),
            beat(2, CIV_WAR),
            beat(3, CIV_WAR),
            keyframe(4, 200),
            beat(5, CIV_WAR),
            beat(6, CIV_WAR),
        ];
        let folded = fold_beats(&events);
        assert_eq!(
            folded.len(),
            2,
            "a war flood across a keyframe boundary is TWO lines: {folded:?}"
        );
        assert_eq!(
            (folded[0].label, folded[0].count, folded[0].macro_tick),
            (CIV_WAR, 2, 100)
        );
        assert_eq!(
            (folded[1].label, folded[1].count, folded[1].macro_tick),
            (CIV_WAR, 2, 200)
        );
    }

    #[test]
    fn a_keyframe_with_the_same_tick_does_not_split_a_war_flood() {
        // A keyframe that does NOT advance the tick (a re-emitted anchor at the SAME macro-tick) must
        // NOT split the flood — the close fires only on a tick CHANGE, so a single tick's defeats stay
        // one coalesced line (no spurious split).
        let events = vec![
            keyframe(1, 100),
            beat(2, CIV_WAR),
            keyframe(3, 100),
            beat(4, CIV_WAR),
        ];
        let folded = fold_beats(&events);
        assert_eq!(
            folded.len(),
            1,
            "same-tick keyframe keeps one line: {folded:?}"
        );
        assert_eq!((folded[0].count, folded[0].macro_tick), (2, 100));
    }

    #[test]
    fn relation_confirmation_is_first_only() {
        // E-3 first-only: three confirmations + two overturns → ONE confirmed + ONE overturned.
        let events = vec![
            beat(1, KNOWLEDGE_CONFIRMED),
            beat(2, KNOWLEDGE_CONFIRMED),
            beat(3, KNOWLEDGE_OVERTURNED),
            beat(4, KNOWLEDGE_CONFIRMED),
            beat(5, KNOWLEDGE_OVERTURNED),
        ];
        let folded = fold_beats(&events);
        assert_eq!(folded.len(), 2);
        assert_eq!(folded[0].label, KNOWLEDGE_CONFIRMED);
        assert_eq!(folded[1].label, KNOWLEDGE_OVERTURNED);
    }

    #[test]
    fn same_tick_contacts_merge_but_a_new_tick_starts_a_fresh_line() {
        // All five knowledge-trade beats fall under macro_tick 0 (no keyframe seen) → ONE merged line
        // (count 5). A keyframe-driven tick change is exercised in the `log` pane tests; here we assert
        // the same-tick merge via the default tick 0 bucket.
        let events: Vec<MirrorEvent> = (0..5).map(|i| beat(i + 1, CIV_KNOWLEDGE_TRADE)).collect();
        let folded = fold_beats(&events);
        assert_eq!(folded.len(), 1, "same-tick contacts merge to one line");
        assert_eq!(folded[0].count, 5);
        assert_eq!(folded[0].label, CIV_KNOWLEDGE_TRADE);
    }

    #[test]
    fn intra_band_stance_wobble_does_not_log_but_a_crossing_does() {
        // warm, warm (same band — wobble, suppressed), cool (crossing — logs), cool (wobble), warm
        // (crossing — logs). → warm, cool, warm  (3 kept lines).
        let events = vec![
            beat(1, CIV_WARM),
            beat(2, CIV_WARM), // same band — intra-band wobble, NOT logged
            beat(3, CIV_COOL), // crosses to cool — logged
            beat(4, CIV_COOL), // same band — wobble, NOT logged
            beat(5, CIV_WARM), // crosses back to warm — logged
        ];
        let folded = fold_beats(&events);
        assert_eq!(folded.len(), 3, "only band CROSSINGS log");
        assert_eq!(folded[0].label, CIV_WARM);
        assert_eq!(folded[1].label, CIV_COOL);
        assert_eq!(folded[2].label, CIV_WARM);
    }

    #[test]
    fn ordinary_significant_beats_pass_through_unchanged() {
        // A mix of distinct significant beats with no dedup rule each pass through, in order, count 1.
        let events = vec![
            beat(1, 0x5101), // collapse
            beat(2, 0x0D01), // oxygenation
            beat(3, 0x5103), // promotion
        ];
        let folded = fold_beats(&events);
        assert_eq!(folded.len(), 3);
        assert!(folded.iter().all(|b| b.count == 1));
        assert_eq!(
            folded.iter().map(|b| b.label).collect::<Vec<_>>(),
            vec![0x5101, 0x0D01, 0x5103]
        );
    }

    #[test]
    fn fold_is_deterministic() {
        // D-3: folding the same events twice yields the identical sequence.
        let events = vec![
            beat(1, CIV_WAR),
            beat(2, CIV_WAR),
            beat(3, CIV_WARM),
            beat(4, KNOWLEDGE_CONFIRMED),
            beat(5, KNOWLEDGE_CONFIRMED),
        ];
        assert_eq!(fold_beats(&events), fold_beats(&events));
    }
}
