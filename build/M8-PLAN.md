# M8 — Full interactive TUI dashboard + storyteller — PLAN

Owner: fresh planner. Status: PROPOSED (awaiting ratify). Source of truth:
`REQUIREMENTS-TUI.md` (15 sections). Stack frozen by **D-129** (ratatui 0.29
`default-features=false` features=["crossterm"] + crossterm 0.28). Deferred
kernel piece in scope: disk checkpoint-store (**D-124**).

## Architectural invariants this plan honors (do NOT re-open)
- **D-129 blit rule.** ALL deterministic frame CONTENT (M-1a map projection,
  prose, group tallies, byte-stable re-render frames) is produced UPSTREAM in
  `ages_tellings` as round-half-even string/cell generation. ratatui only
  blits pre-sized buffers + provides input/layout/scroll/focus/diff-paint. No
  ratatui `Layout` float solver ever generates the map grid (G-3 one-way
  planet→map arrow).
- **H-1 thread split.** Kernel runs on its own FP-owning thread (per-thread
  MXCSR, LEARNINGS §B). TUI runs on the UI thread, fed by a bounded channel off
  the record edge (T-1). No ratatui/crossterm code on the kernel thread.
- **H-2 byte-identity** is a FEED-path property (live NDJSON == NDJSON
  re-projected from the stored record). The render stack never touches it; the
  acceptance harness checks it (M8.10).
- **D-3 / claim-scoping.** Byte-stability is claimed only for (1) the feed and
  (2) a re-rendered telling at a FIXED canvas. The LIVE frame is a pure function
  of mirrored event state + view state and is NOT byte-identical across view
  states (terminal size / color tier / selection / density / trend window) — by
  design, never a determinism bug.
- **Read-only seam already implemented & tested** (do NOT re-plan):
  `ages_tellings::{feed_read, live, maps}` view types + windowing, and
  `ages_cli::{run_until_stop_to_writer, run_segment_to_writer, ResumePoint,
  reproduce_to_tick(_to_writer), CONTINUOUS_RUN, run_to_writer_for}`. The TUI
  CONSUMES these; M8 adds NO new kernel facts (V-1 feed-dependency clause).

## Quality bars (ARCHITECTURE §5) every task inherits
build → check → clippy(`-D warnings` + pedantic) → fmt → `cargo deny`
(crates.io-only, license allow-list — D-129 adds ratatui/crossterm/unicode-width
to the audit surface; **the bootstrap task must `cargo fetch` + `cargo deny`
the new tree before the manifest is committed**, D-129 fallback) → test +
coverage (**≥90% line on new logic**) → **mutation ≥80% on changed code per
milestone** (M8.10) → smoke. `crates/tui` is NOT a kernel crate, but holds the
same lint ruleset; `unwrap_used`/`expect_used`/`panic` are still disallowed on
the render/parse paths (feed robustness D-4 means the TUI NEVER crashes on a
malformed record). No network, no LLM (G-2, AC-P4-03).

## Collision hazards (serialize; never two parallel_safe tasks share a file)
`crates/world/src/state.rs`, `crates/world/src/event.rs`,
`crates/edge/src/projection.rs`, `crates/constants/src/lib.rs`, workspace
`Cargo.toml` (single owner = bootstrap). New `crates/tui/src/*` files are
disjoint and CAN be built in parallel when tasks own non-overlapping files over
the SAME compositor base.

---

## Phase map (sub-milestones M8.1 .. M8.10)

### M8.1 — Bootstrap + threading seam
**Goal.** Stand up `crates/tui` (member add, manifest with the D-129 stack,
lints, firewall doc), the kernel↔UI thread seam, the pace controller, and the
non-interactive fallback skeleton. Everything else depends on this.
**Requirements:** G-1, G-2, G-6, G-7, T-1, T-2, T-3, T-4, T-5, T-6, H-1, H-3
(in-process resync prefix), H-3a, H-4, H-5.
**Seam used:** `run_until_stop_to_writer` + `run_segment_to_writer` on a spawned
kernel thread; bounded channel fan-out off the record edge; the `feed_read`
view types as the mirrored-state shape on the UI side.
**Risks:** (a) the non-blocking-with-drop UI channel vs the lossless
backpressured `--out` writer must be serviced INDEPENDENTLY (T-3/H-3a) — easy to
accidentally couple them; (b) the T-4 quit protocol must be a select over
(sink-has-space, quit-observed) so a backpressured kernel always wakes, emits
final `RunEnd`, disconnects, and the join has a bounded timeout
(max(2×tick-rate, 500ms)) → force-abort + non-zero exit; (c) the H-3 resync
prefix (header + latest keyframe + events-since) is a UI-channel affordance, NOT
on the `--out` stream and OUTSIDE H-2 scope.
**Acceptance:** channel-drop under a stalled UI never blocks the `--out` write
(T-3/H-3a); clean quit joins within the timeout, wedged-sim force-aborts
non-zero (T-4); `RunAborted` beat surfaces cause + non-zero exit, panic-unwind
falls back to "end of stream (partial record)" (H-4); single-step takes the next
scheduler step only, no cadence injected (H-5/K-3).

### M8.2 — Compositor / layout / responsive frame
**Goal.** The off-screen frame compositor: region split (L-1), the exact row
budget (L-7, sums to 40) and column budget (L-8, ~74), resize/recompose (L-5)
with debounce, compact/letterbox/banner degrade order (L-6), and the G-5a
unicode-width discipline (width-1 fixed-cell alphabet, hard-truncate width-2 in
side panels). This is the BASE every pane blits onto; it must land before any
pane.
**Requirements:** G-3, G-4, G-5, G-5a, L-1..L-8, F-2.
**Seam used:** none directly — pure ratatui layout + our width accounting over
`unicode-width`; panes hand it pre-sized buffers.
**Risks:** the row/column budgets must sum EXACTLY and degrade in the fixed
order (legend 3→1→0, then log, then planet card, map+sidebar last); off-by-one
on the "divider below the middle band" vs the planet-card's own divider (L-7).
**Acceptance:** at default size the frame is exactly 74×40 and each region's
rows/cols match L-7/L-8; resize recomposes without thrash (L-5 debounce); below
60 cols compact engages, below 36 clips-to-canvas + banner (L-6); a width-2
glyph in the 30-col sidebar hard-truncates with `…` and never bleeds into the
map column (G-5a).

### M8.3 — World map tab (tab 1) + legend
**Goal.** The map pane: blit the `ages_tellings::maps` projection (M-1a) onto
the live display canvas, overlays (civ territory M-5, M-5a boundary
micro-alphabet, contested `#`, nomad gray M-7, capitals), digit-fill vs density
mode (M-6, the `d` toggle wiring lands in M8.6), biome ramp + chemistry hue
(M-3/M-4), phase alphabet (M-1) + cloud-band gas worlds (M-8), and the
phase-tracking legend (S-4, fixed ordering). Empty/sterile/dead-world fills
(M-9, D-4(e) all-unknown `·`).
**Requirements:** M-1, M-1a, M-2..M-9, S-4, E-5, R-2 (shares the M-1 projection
with the report), N-11(g) biome/digit reductions, D-4(e).
**Seam used:** `render_maps(&RecordView, MapViewport)`,
`frame_at_keyframe`/`snapshot_at_keyframe` for the canvas content; the
N-11(g) reductions are computed UPSTREAM per keyframe.
**Risks:** the renderer must NOT recompute centroids or normalize biome
per-frame (N-11(g) — fixed absolute thresholds, else byte-stability breaks); the
map glyph set must stay width-1 (G-5a) incl. the M-5a boundary glyphs
(`│ ─ ┼ ╌` only).
**Acceptance:** the live map at a fixed canvas byte-matches the report keyframe
for the same record (R-2/M-1a, claim-2); claimed vs nomad vs plain populated
cells are distinguishable in mono via the M-5a boundary (E-5); legend tracks
phase changes mid-run and is in fixed canonical order (S-4); empty record →
all-unknown `·` fill + notice, not blank (D-4(e)).
**parallel_safe with M8.4, M8.5** (disjoint files over the M8.2 base).

### M8.4 — Planet/species cards + per-civ sidebar (tabs 1 sidebar, tab 3)
**Goal.** The planet card (P-1, all scalars read from the once-per-run world
description, "moons: none" when absent), species card (P-2, "no inhabitants
arose" P-4), and the per-civ sidebar (S-1 list incl. trend arrow over W
keyframes, S-2 culture labels past deadband, S-3 cohesion/life-exp/war/standing
bands, S-5 no-civ placeholder, S-6 collapse memorial + re-clamp).
**Requirements:** P-1..P-4, S-1, S-2, S-3, S-5, S-6, N-9 (tech-tier as renderer
label), N-11(b..g) number formatting.
**Seam used:** `PlanetCardView`, `CivRenderView`, `CivStateView`,
`HeaderView`; the trend arrow reads the mirrored-history window (claim-3 view
state).
**Risks:** every card scalar is feed-read VERBATIM, never computed renderer-side
(P-1/P-3, G-1); the trend arrow's W-keyframe window makes a late-attached
viewer read "steady" until W keyframes stream (claim-3, NOT a bug); S-6
selection re-clamp must be defined for 0/1 civ (no div-by-zero in page math).
**Acceptance:** card scalars match the feed's world/species description fields
byte-for-byte (P-1/P-2/P-3); sidebar trend arrow uses the N-11(g) deadband+window
rule; collapse shows the one-beat memorial then re-clamps to the same ordinal or
None (S-6); 0-civ → "No civilizations yet", select/page no-ops (S-5).
**parallel_safe with M8.3, M8.5.**

### M8.5 — Event log (tab 1 log region)
**Goal.** The bounded scrolling log: significant-beat selection (E-1), standing-
relation stance-change bands past a deadband (E-1a), per-tick chatter
suppression (E-2), dedup/coalesce floods (E-3), and the independently scrollable
active-pane behavior shell (E-4 — the keys wire in M8.6). Non-monotonic /
unknown-event robustness notices (D-4(a)(b)(d)).
**Requirements:** E-1, E-1a, E-2, E-3, E-4, N-11(f) Oxford-comma joining, D-4(a),
D-4(b), D-4(d).
**Seam used:** `EventView`, `FeedWindow` (events/beats), `RecordView`.
**Risks:** dedup is "first-only per relation confirmation", "one line per
(winner,loser) war defeat", same-tick contacts merged (E-3) — order-sensitive;
a log entry KEEPS its raw feed-timestamp prefix even when the clock is clamped
(D-4(b)), so clock and log year may legitimately disagree.
**Acceptance:** suppression set (ticks/snapshots/territory churn) never reaches
the log (E-2); a war flood coalesces to one (winner,loser) line, same-tick
contacts merge to "A, B met C" (E-3); a stance-change band crossing logs once,
intra-band noise does not flicker (E-1a); unknown event type → one bounded
"unknown event ‹type›, skipped" notice, never abort (D-4(a)).
**parallel_safe with M8.3, M8.4.**

### M8.6 — Interaction / controls / two-level focus + clock
**Goal.** The input model: the focus-independent global keys (q/Ctrl-C/Ctrl-D,
Space, s/., d, Left/Right speed — K-11), the two-level pane-focus model (NAV vs
ENGAGED, Enter/Esc/arrows/j/k, h/l matrix columns — K-9b), tab switching
(number keys K-7, Tab/Shift-Tab K-9a), civ select/page/focal (K-5/K-6/K-6a),
active-pane page-scroll + scroll-position indicator (K-9), the mode-aware status
hint + clock (K-10/K-11/C-17), Esc precedence. Wires the `d` density toggle into
M8.3 and the log scroll into M8.5. Single-step forces a re-render (K-3).
**Requirements:** K-1..K-11, C-17 clock, T-6 (UI poll is the sole paint loop),
D-4(b) clock clamp.
**Seam used:** the pace controller (M8.1) for pause/step/speed/quit; the
mirrored render model for selection/scroll state (all D-3 view state).
**Risks:** the binding table must map each key to EXACTLY one action per focus
state (tab + highlighted pane + engaged bit) with no collision (K-11); Esc is
NEVER quit (K-1); Left/Right are ALWAYS speed even inside a matrix (K-9b); paging
is unambiguous at both levels (K-9). DEPENDS ON the panes existing (M8.3–M8.5).
**Acceptance:** an exhaustive per-focus-state binding table test shows no key
maps to two actions (K-11); Esc precedence = overlay→disengage→no-op, never quit
(K-9b/K-1); the global set fires identically in every focus state (K-11); a
single-step forces an immediate frame regardless of frame-every-ticks (K-3);
~30fps poll drives input/clock even while paused (T-5/T-6).

### M8.7 — Data tabs 4–7 (Science / Technology / Culture / Life)
**Goal.** The four live-summary tabs, each repurposing the middle band as a
list+detail content region sharing the two-level focus model (V-1 layout). Tab 4
Science (V-2), tab 5 Technology incl. the per-civ "ROAD" detail (V-3), tab 6
Culture + the scrollable N×N diplomacy matrix with h/l column nav (V-4), tab 7
Life lineage-slots + bounded notable-figures cast (V-5). Per-tab placeholders +
compact degrade (V-6), selection-lifecycle re-clamp (V-1/S-6 idiom).
**Requirements:** V-1..V-6, L-4 (tab set), K-9b (per-tab focus), K-9 (matrix
scroll indicator), N-9/N-9a (after-the-fact labels), S-6 (selection lifecycle).
**Seam used:** `KnowledgeSummaryRenderView`, `CivRenderView`/`CivStateView`,
`LineageRenderView`, `FigureView`, `CivStateView` standing-relations; all
GROUP-LEVEL aggregates the feed already exposes (V-1 feed-dependency — adds NO
new kernel facts).
**Risks:** all four tabs are renderer-side templating over aggregates — must NOT
invent typed kernel facts (V-1, G-1); the diplomacy matrix is a renderer band
over the mirrored stance value, not a reified relation (V-4/E-1a); each tab
needs its own placeholder over available state, byte-stable on a header-only
feed (V-6a/D-4(e)).
**Risks/parallelism:** the FOUR tabs are disjoint files over the M8.2 compositor
+ M8.6 focus model → **parallel_safe among themselves** once M8.6 lands. (They
depend on M8.6 for focus, so they are NOT parallel with M8.6.)
**Acceptance:** each tab renders summaries+trends, never the R-1 deep tables
(V-1); the diplomacy matrix scrolls with a visible scroll-position indicator and
h/l move the column (V-4/K-9/K-9b); Technology's ROAD detail shows DIFFERENT
roads for different civs (V-3 no-single-ladder); each tab's placeholder renders
on a header-only feed byte-stably (V-6a).

### M8.8 — Narrator (streaming + replay) + non-interactive dump + narrate.py conformance
**Goal.** The `--narration` streaming narrator (N-2) and `--replay-narration`
re-render (N-3), both via the ONE canonical `narration.rs` ruleset (N-10):
event selection, label resolution (N-4), suppression (N-6/E-2), dedup/coalesce
(E-3), the streaming-vs-replay name discipline (N-3a placeholder), and the
canonical number/unit/date formatting (N-11 a–g). The F-1 non-interactive frame
dump (one frame per snapshot interval + final, final-frame-only opt-in,
truncation floor). Audit `narrate.py` conformance to N-7/N-10/N-11/N-12 (event
selection / names / causal links / number formatting must match; prose phrasing
may differ).
**Requirements:** N-1..N-12, F-1, R-1/R-2/R-3 relationship (shares the M-1
renderer + verbatim archetype label N-9a), AC-P4-01/03/04.
**Seam used:** `render_live`/`render_live_from_record`, `render_prose`,
`render_history` in `ages_tellings`; the existing `narrate.py`.
**Risks:** streaming and replay prose must be BYTE-IDENTICAL — the streaming
narrator emits an entity's beats only once its name beat is seen OR emits the
same stable placeholder replay emits (N-3a); the archetype label is printed
VERBATIM, never classified renderer-side (N-9a/AC-P4-04); `narrate.py` forces
C/POSIX locale (N-11(a)) and must not diverge on selection/names/links (N-10).
**Acceptance:** streaming `--narration` prose == replay `--replay-narration`
prose byte-for-byte for the same record (N-2/N-3/N-8); the F-1 dump emits exactly
one frame per snapshot interval + a final frame, truncated stream → "end of
stream (partial record)" (F-1/D-4(d)); `narrate.py` and `narration.rs` agree on
event selection, entity names, causal links, and every number/unit/date
(N-10/N-11), degrading with a banner on an unknown feed schema (N-12/D-4(f)).

### M8.9 — Disk checkpoint-store (sidecar) + replay keyframe-scrub
**Goal.** Land the ONE deferred kernel piece (D-124): serde derives across the
~52 `ages-world` data types, a SIDECAR checkpoint format (full-state checkpoints
are multi-MB at production n_cells → alongside the feed, NOT inline), and the
read/write path that lets `reproduce_to_tick` resume from the nearest committed
checkpoint instead of genesis (accelerates K-12 scrub). THEN wire the replay
keyframe-seek UI (K-12): `<`/`>` step, `g`/`G` first/last, status-line k/N index,
the K-12a resync rule ("as of keyframe ‹k›"), header-mismatch + schema banners.
**Requirements:** K-12, K-12a, C-15, C-16 (replay invocation), D-124 (checkpoint
model), D-2 (header keyframe index), D-4(c) (build-mismatch badge), D-4(f).
**Seam used:** `ResumePoint`, `reproduce_to_tick_to_writer`, `snapshot_at_keyframe`,
`frame_at_keyframe`; the new sidecar reader.
**COLLISION HAZARD — NOT parallel_safe.** The serde-derive work touches
`crates/world/src/state.rs` + `crates/world/src/event.rs` (collision-hazard
files) and adds a sidecar module under `crates/cli`. The serde-store sub-task and
the scrub-UI sub-task are SEQUENCED (store before scrub). The checkpoint-store is
an EARLY-ish dependency of any replay-scrub feature but does NOT block the live
panes (M8.3–M8.7), so it runs in parallel with the live-side work and rejoins
before the scrub UI.
**Risks:** serde over `Arc` needs the `rc` feature; `FixedCap`/`KnowledgeArena`
are boxed-slice/FixedCap so tractable but large; the kernel crate is deliberately
serde-free → the derives must be feature-gated so the FP-determinism build is
unaffected and `cargo deny` sources stay crates.io-only; checkpoint capture must
reproduce the `[C,N)` slice BIT-FOR-BIT (D-124, NF-1) — a round-trip
serialize→deserialize→resume must byte-match a genesis reproduce.
**Acceptance:** a checkpoint serialized to the sidecar, read back, and resumed
from reproduces the run's `[C,N)` event lines BYTE-IDENTICAL to a genesis
reproduce (D-124/NF-1); `reproduce_to_tick` with a sidecar checkpoint ≤ target is
byte-identical to without it (acceleration only, never a different result);
`<`/`>`/`g`/`G` re-render the active view from keyframe state with NO
interpolation and never re-run (K-12), per-tab focus preserved across a seek
(K-12 view-state); a beat between keyframes shows the nearest-at-or-before
keyframe marked "as of keyframe ‹k›" (K-12a); build-mismatch shows the
re-render-not-guaranteed badge (D-4(c)).

### M8.10 — H-2 acceptance + full feed-robustness + milestone close
**Goal.** The acceptance harness: the H-2 byte-identity property (live NDJSON ==
NDJSON re-projected from the stored record) wired into `harness/render` (or a
new arm); the full D-4 feed-robustness matrix (unknown/future event, gap/
out-of-order timestamps, header mismatch, truncated/corrupt line, empty/
header-only, unrecognized feed schema) as no-crash/no-hang tests; the re-render
byte-stability of every tab at a fixed canvas (claim-2); the per-milestone
mutation run (≥80% on changed code); milestone PR+merge per D-060.
**Requirements:** H-2, D-1, D-2, D-3, D-4(a–f), R-2, all claim-2 byte-stability,
ARCHITECTURE §5 gates.
**Seam used:** the shared projection (`ages_edge::projection`) for the
re-projection side of H-2; `read_window`/`reproduce_to_tick` for the stored side.
**Risks:** H-2 must compare the EMIT-ORDER feed (the record in motion), NOT the
in-process resync prefix (H-3 is outside H-2 scope); the re-render byte-stability
is at a FIXED canvas only (D-3 claim-2), never the live frame across view states.
**Acceptance:** live-emitted NDJSON for a run is byte-identical to the NDJSON
re-projected from that run's stored record (H-2); every D-4 robustness case
renders best-effort + a bounded notice and NEVER crashes or hangs (D-4 a–f); each
tab re-rendered from a stored record at a fixed canvas is byte-stable (claim-2);
mutation ≥80% on changed code; gate order green → milestone PR+merge (D-060).

---

## Dependency graph (explicit, acyclic)

```
M8.1 BOOTSTRAP ──┬─> M8.2 COMPOSITOR ──┬─> M8.3 MAP-PANE ─────┐
                 │                     ├─> M8.4 CARDS-SIDEBAR ─┤ (parallel)
                 │                     └─> M8.5 EVENT-LOG ─────┤
                 │                                             v
                 │                                   M8.6 INTERACTION ──> M8.7 DATA-TABS{4,5,6,7} (parallel)
                 │                                             │
                 ├─> M8.8 NARRATOR (needs M8.1 seam + M8.2 for F-1 dump)
                 │
                 └─> M8.9a CHECKPOINT-STORE (world/cli serde+sidecar, NOT parallel
                          with other world/cli edits) ──> M8.9b SCRUB-UI (needs M8.6 + M8.9a)
                                                                       │
ALL ──────────────────────────────────────────────────────────────> M8.10 ACCEPTANCE + CLOSE
```

## Critical path
M8.1 → M8.2 → (M8.3/M8.4/M8.5 fan-out, longest pane) → M8.6 → M8.7 → M8.10.
The checkpoint-store (M8.9a) runs alongside the live-pane work and rejoins at
M8.9b (after M8.6); the narrator (M8.8) runs alongside after M8.2. So the
gating spine is **BOOTSTRAP → COMPOSITOR → panes → INTERACTION → DATA-TABS →
ACCEPTANCE**, with M8.9a started early to de-risk the serde-derive collision.

## Ambiguities resolved with a stated DEFAULT (ratify or convene a panel)
1. **Checkpoint cadence/placement.** D-124 leaves the sidecar cadence "driven by
   a real reader." **Default:** checkpoint at the record's existing keyframe
   cadence (reuse the header keyframe index, D-2) and write the sidecar as a
   separate `<out>.ckpt` file keyed by keyframe index — no new run-determining
   constant, display/replay-only. Rationale: K-12a already requires keyframe-dense
   coverage; reusing it avoids a second cadence knob (G-7). *Panel-worthy if a
   denser checkpoint cadence is wanted for scrub latency.*
2. **One `crates/tui` binary vs library + thin bin.** **Default:** `crates/tui`
   is a LIBRARY crate (`lib.rs` + modules) plus a thin `main.rs`/bin that wires
   args → run; the existing `ages_cli` keeps owning `--cli`/`--narration` arg
   parsing and DISPATCHES into `tui` when `--cli viewport` + tty. Rationale: keeps
   the kernel-run entrypoint single (ages_cli) and the TUI testable as a lib.
3. **Render-constants home (trend window W, memorial N=90, biome thresholds
   t1..t4, deadband δ).** These are RENDER constants (display-only, D-3), not
   run-determining. **Default:** they live in `crates/tellings` (already owns the
   N-11(g) reductions) or a small `crates/tui/src/render_constants.rs`, NOT in
   `crates/constants` (which is run-determining + a collision hazard). Rationale:
   keeps display knobs off the run-determining fingerprint (G-7/D-2).
4. **F-1 dump vs `narrate.py` ownership of "non-interactive".** **Default:** the
   F-1 plain frame-dump (the dashboard's pipe fallback) lives in `crates/tui`
   (it dumps the SAME composed frames); `narrate.py` stays the separate prose
   summary view (N-7), unchanged in ownership. They are distinct artifacts.
5. **narrate.py changes.** **Default:** M8.8 AUDITS `narrate.py` for N-10/N-11/
   N-12 conformance and patches only divergences (locale forcing, number
   formatting, schema-version banner); it does not rewrite the script. *If
   `narrate.py` predates the N-11(g) reductions it may need real work — flagged.*
6. **Map overlay precedence location.** M-6 fixes the digit/density/capital/`#`/
   nomad precedence. **Default:** this precedence is computed UPSTREAM in
   `ages_tellings::maps` (it is deterministic frame content per D-129), and the
   TUI only blits + tints — so M8.3 may need a small `maps` extension rather than
   re-deriving precedence TUI-side. Flagged as a possible `ages_tellings` touch.

## Task count
**23 tasks** across M8.1–M8.10 (see `build/_m8_tasks.json`). Within budget
(18–32). Parallel-safe clusters: {MAP-PANE, CARDS-SIDEBAR, EVENT-LOG} over the
compositor; {SCIENCE-TAB, TECH-TAB, CULTURE-TAB, LIFE-TAB} over the focus model.
