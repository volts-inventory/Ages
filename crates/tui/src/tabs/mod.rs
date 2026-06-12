//! `tabs` — the live data-tab content renderers (M8.7, §15 V-2..V-5). Tabs 4–7 (Science / Technology /
//! Culture / Life) are LIVE SUMMARY views (V-1): each is a pure deterministic view over the mirrored
//! GROUP-LEVEL aggregates that repurposes the middle band as a left LIST pane + a right DETAIL pane,
//! rendering scannable summaries + trends — never the post-run report's deep tables, never new kernel
//! facts (after-the-fact labels only, N-9/N-9a). Each returns `(list_lines, detail_lines)` the loop
//! blits into the data-tab layout; selection/scroll are display-only view state (D-3 / G-7).

pub mod common;
pub mod culture;
pub mod diplomacy_matrix;
pub mod life;
pub mod science;
pub mod tab_bar;
pub mod technology;
