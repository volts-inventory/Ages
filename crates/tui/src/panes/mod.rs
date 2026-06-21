//! `panes` — the per-region content renderers (M8.3–M8.5). Each pane is a pure deterministic view over
//! the mirrored feed state (G-1 / D-3) that produces the `Vec<String>` lines the
//! [`crate::compositor::FrameContent`] blits into its region; no pane owns sim logic or mutates a
//! `WorldState`. The interaction/focus wiring (which pane is engaged, scroll offset) lands in the later
//! INPUT-FOCUS / PACE-CLOCK tasks; these modules render content only.
//!
//! Wave-4 fan-out (each authored by a separate implementer over the shared `FrameContent` contract):
//! - World map (§4): [`map`] (M-1a projection blit) + [`map_overlay`] (M-6 overlay precedence).
//! - Planet / species cards (§5): [`planet_card`] (P-1) + [`species_card`] (P-2..P-4).
//! - Per-civ sidebar (§6): [`sidebar`] (S-1..S-5) + [`civ_detail`] (S-6).
//! - Event log (§7): [`log`] (E-1 selection) + [`log_dedup`] (E-3 coalescing).

pub mod civ_detail;
pub mod legend;
pub mod log;
pub mod log_dedup;
pub mod map;
// The live narration panel (§11 N-1/N-4/N-6): the World tab's bottom region renders the run's
// significant beats as a year-prefixed prose chronicle alongside the live map, reusing the log pane's
// E-1/E-3 selection + dedup + verbatim labels.
pub mod narration;
pub mod map_overlay;
pub mod planet_card;
pub mod sidebar;
pub mod species_card;
pub mod territory;
