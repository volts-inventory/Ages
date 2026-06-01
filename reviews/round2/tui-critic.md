# Round-2 TUI Critic — REQUIREMENTS-TUI.md (deep buildability + self-consistency)

> Fresh adversarial pass over `/home/user/Ages_V2/REQUIREMENTS-TUI.md`, whole doc.
> Goal: find what the two audit rounds + follow-ups (`reviews/tui-audit/*`) and the
> round-2 seam critic (`reviews/round2/seam-critic.md`) MISSED. Settled items
> (grid-as-projection, resize/L-5/L-6, focus model K-11, composed clocks T-6,
> shutdown T-4, palette overflow M-5, empty/dead world M-9/P-4/S-5, glyph width
> G-5a, narrator-canonical N-10, alliances/trade-routes/moon-count seam gaps,
> the unnamed run-side cell-count knob) are NOT re-flagged.
> Date: 2026-06-01.

## Bottom line

The doc is genuinely solid where the prior rounds hammered it, but those rounds
audited the *prose claims* and stopped short of arithmetic and state-transition
closure. Two real holes survive that block or mar a build:

1. **The row budget does not add up at the default size.** The map *canvas* is 30
   rows tall (G-3), yet L-6's own banner promises the whole frame fits in **30
   rows** ("need ≥74x30"). The frame must also stack a planet card + log *above*
   the map (L-1) and carry a tab bar / clock / legend / borders. 30-row map +
   anything else > 30 rows. No requirement reconciles map-canvas height against
   total frame height, and no row-reservation arithmetic is given (the column
   side is fine; the row side is unbudgeted). **This is the new P0.**

2. **E-5's "civ/cell identity survives in mono" is FALSE for the default
   (digit-fill) map mode.** In digit-fill mode a non-capital claimed cell is "the
   population digit in the civ color" (M-6); in mono the only discriminator —
   color — is gone, so a claimed `5`, a nomad `5` (M-7), and a plain populated
   `5` are the same glyph. Identity survives *only* at capitals and contested
   `#`. M-6 × E-5 contradict for the majority of claimed cells.

Beyond those: the selected-civ pointer has no defined behavior when the selected
civ dies; the focus-cycle key (K-11) is named but bound to nothing; and there is
**no feed-contract requirement at all** for unrecognized/future events, gap or
out-of-order timestamps, a build-mismatched header, or a truncated/empty record —
a whole class the prior rounds never opened. Narrator determinism is pinned for
selection/names/links but **not for number/unit/locale formatting**, the one place
a Python vs Rust split actually bites.

Counts: **P0 = 1, P1 = 4, P2 = 4.** All genuinely new.

---

## Findings (ranked)

### R2-1 — Row budget unbudgeted: 30-row map canvas + stacked card/log/chrome cannot fit in 30 rows — **P0** — NEW
- **Conflict:** G-3 fixes the map canvas at **36x30** (30 rows). L-1 stacks
  region (a) planet card + log *above* region (b) map + sidebar, and the frame
  has borders + a tab bar (L-4) + clock (C-17) + legend (S-4). L-6's banner is
  literally **"need ≥74x30"** — i.e. the *entire* frame is asserted to fit in 30
  rows, while the map alone needs 30. The column budget closes (map ~40 + rule 1
  + sidebar ~30 + borders ≈ 74, L-2); the **row budget is never stated** and
  cannot close as written.
- **Why prior rounds missed it:** the coherence rounds checked that resize/clip
  behavior *exists* (L-5/L-6) and that columns sum to ~74; nobody summed rows or
  noticed the map-canvas height equals the whole-frame height.
- **Fix (one line):** state the row budget explicitly — either the map canvas is
  the *middle region only* and the design minimum is taller (e.g. "need ≥74x40":
  tab row + planet card N rows + map 30 + log L rows + borders), or the default
  canvas height is reduced (e.g. 36x22) so card+log+chrome fit within 30. Pick
  one and make G-3, L-6, and C-16's "3 log lines" consistent with it.
- **IDs:** G-3, L-1, L-2, L-4, L-6, C-8, C-16, S-4, C-17.

### R2-2 — Digit-fill mode loses civ/cell identity in mono, contradicting E-5 — **P1** — NEW
- **Conflict:** E-5: "mono mode … never [loses] civ/cell identity," resting on
  "capital letters and the contested `#` already carry civ identity without
  color." But M-6's **default** (digit-fill) mode renders an ordinary claimed
  cell as a population digit whose civ identity is *carried only by color*. In
  mono, that digit is indistinguishable from a nomad-gray digit (M-7, also a
  digit) and from any unclaimed populated cell. Capitals/`#` are the only
  surviving carriers — a small minority of a civ's cells. Density mode has the
  same defect (civ tint stripped → claimed shaded glyph == unclaimed shaded
  glyph).
- **Fix (one line):** either narrow E-5 to "civ identity survives in mono at
  capitals and contested cells; interior claimed cells are not individually
  attributable without color," or give interior claimed cells a shape carrier in
  mono (e.g. a per-civ low-glyph overlay, or border/fill characters), so the
  no-loss claim holds.
- **IDs:** E-5, M-6, M-7, R-3 (the mono report inherits the same gap).

### R2-3 — Selected-civ pointer undefined when the selected civ dies — **P1** — NEW
- **Hole:** S-5 defines selection/page math only for **0 and 1 civ**. The live
  case is a civ collapsing (E-1, N-5) *while it is the selected/detail-focused
  civ* in the Civilizations tab. Nothing says where selection goes: clamp to
  next index, jump to previous, fall to "no selection," or freeze on a dead-civ
  detail card. The detail pane, the population-trend arrow (S-1), and war status
  (S-3) for a now-nonexistent civ are all undefined. Pagination index can also
  now point past the shrunk list.
- **Fix (one line):** define on selected-civ death: re-clamp selection to the
  same position in the *new* active list (or to None if the list is now empty),
  re-clamp the page index, and either show a brief "‹civ› collapsed" tombstone
  in the detail pane for one beat or drop to the next civ; never render a
  detail pane for a civ no longer in the active set.
- **IDs:** S-1, S-3, S-5, K-5, K-6, E-1.

### R2-4 — No feed-contract requirement for unknown/future events, gaps/out-of-order, build-mismatch, or truncated/empty records — **P1** — NEW (class entirely unopened)
- **Hole:** the whole doc treats the feed as well-formed. There is **no**
  requirement covering: (a) an event type the renderer doesn't recognize
  (forward-compat with a newer sim) — skip-and-continue vs abort is undefined;
  (b) timestamps that go backward or jump (C-17 allows large leaps but not
  *non-monotonic* time — the clock/log ordering behavior is undefined);
  (c) a header whose fingerprint != the running build on `--replay-narration`
  (D-2 says a record "is re-renderable … only under the build that produced it,"
  but never says what the TUI *does* on mismatch — refuse? warn-and-best-effort?);
  (d) a truncated/corrupt NDJSON line mid-replay; (e) a record with a valid
  header but **zero subsequent events** (distinct from M-9's dead-world, which
  still has planetary beats — a truncated/empty feed has none).
- **Why it matters:** D-1 promises the NDJSON is a faithful projection, but the
  TUI/`narrate.py` will in practice meet partial, future, or corrupt files
  (replay of an in-progress run, version skew, interrupted write). Undefined
  here means crash-or-garbage in exactly the replay path N-3 calls deterministic.
- **Fix (one line):** add a §12 requirement: unknown event types are skipped (log
  a one-line notice), the feed is treated as append-only/monotonic and a
  backward/duplicate timestamp is clamped-not-crashed, a build-fingerprint
  mismatch on replay prints an explicit "recorded under build X, running Y;
  re-render not guaranteed" banner and either refuses or proceeds best-effort
  (state which), a truncated final line is dropped, and a header-only/empty feed
  renders the startup frame with an "empty record" notice rather than blank.
- **IDs:** D-1, D-2, C-15, N-3, N-4 ("sane defaults for older logs" implies
  forward-compat but never states the rule), M-9.

### R2-5 — Focus-cycle key named but never bound; `[`/`]` pagination focus-gating unstated — **P1** — NEW
- **Hole:** K-11's focus model hinges on "a focus-cycle key moves focus," but no
  key in K-1..K-10 is assigned to it. Tab/Shift-Tab is consumed by view-switch
  (K-7). With multiple scroll regions per tab (Civilizations → sidebar list +
  detail pane), the user cannot move focus between them — the entire K-9/K-11
  focused-region model is unreachable without this binding. Separately, K-6
  (`[`/`]` page the civ list) is **not** focus-gated the way K-5 (civ-select) is,
  so whether paging works from the World/Planet tabs or only with the sidebar
  focused is undefined, and `[`/`]` could collide with nothing now but the gating
  asymmetry vs K-5 is a latent inconsistency.
- **Fix (one line):** bind a concrete focus-cycle key (e.g. `Tab` cycles focus
  *within* a tab and `1/2/3` switch tabs, or reserve a distinct chord), and state
  K-6's focus scope to match K-5 (active only when the civ list is focused, or
  explicitly focus-independent).
- **IDs:** K-11, K-5, K-6, K-7, K-9, E-4.

### R2-6 — Narrator determinism unpinned for number / unit / locale formatting across the Rust↔Python split — **P1** — NEW
- **Hole:** N-10 makes `narration.rs` canonical for label tables, suppression,
  naming, and dedup, and explicitly tolerates prose-formatting divergence in
  `narrate.py`. But it never pins **number formatting** (sim-year, cohesion `%`
  S-3, life-expectancy years, populations, temperatures in C-13's unit), **unit
  rendering** (f/c/k symbol, thousands separators), or **locale**. Rust's
  `format!` and Python's `str`/`f-strings` default differently (locale-sensitive
  grouping, float rounding, `%` placement), and `narrate.py` runs under whatever
  locale the host sets. N-10's carve-out ("event SELECTION, entity NAMES, causal
  LINKS … cannot diverge") leaves *the actual numbers in the prose* free to
  differ — which is exactly the kind of drift a reader notices and the kind a
  "deterministic narration" promise (N-8) implies is closed.
- **Fix (one line):** extend N-10 to require both implementations to use the same
  fixed number/unit formatting (locale-independent, C-locale, explicit rounding
  and `%`/unit rendering) so figures match even though prose phrasing differs;
  state `narrate.py` must force a fixed locale.
- **IDs:** N-8, N-10, N-4, S-3, C-13, M-6.

### R2-7 — Legend correctness in mono and the digit-fill/density indicator are color-dependent — **P2** — NEW
- **Hole:** S-4's legend "include[s] the active overlay keys (civ colors /
  contested `#`, nomad gray, and the digit-fill-vs-density indicator)." In mono
  (C-9), "civ colors" and "nomad gray" are not distinguishable legend entries —
  the legend would list color swatches that all render identically. The legend
  must degrade with the map (label by shape/letter, not swatch) or it
  mis-describes what's on screen, undercutting E-5's shape-not-color principle at
  exactly the accessibility tier that needs it.
- **Fix (one line):** require the legend to degrade in lockstep with the map
  palette tier — in mono it lists only the shape-carried distinctions (capital
  letters, `#`, digit ranges, density bands) and drops or annotates color-only
  rows as "color unavailable."
- **IDs:** S-4, C-9, E-5, M-5, M-7.

### R2-8 — Nomad gray vs a civ whose hue resolves to gray is undefined — **P2** — NEW
- **Hole:** M-7 reserves "dim neutral gray … distinct from civ colors" for
  nomads. M-5's 24-hue palette plus the mod-24 overflow and the
  brightness/secondary-attribute disambiguator (added for >24 civs) can land a
  civ's rendered color on a dim/desaturated near-gray, colliding with the
  reserved nomad gray — especially on 16-color terminals (C-9) where the palette
  collapses to ~8 distinct hues + bright/dim. Nothing forbids the civ palette
  from intruding on the reserved nomad slot after degradation.
- **Fix (one line):** state that the nomad-gray slot is excluded from the civ
  hue/brightness space at every color tier (and in 16-color/mono, nomad cells are
  shape-distinguished — e.g. lowercase/dim digit — not gray-distinguished).
- **IDs:** M-5, M-7, C-9, E-5.

### R2-9 — Density-mode "dim/normal/bold" collides with color-tier degradation and the dim-nomad convention — **P2** — NEW
- **Hole:** M-6 density mode encodes fill as terrain-glyph weight
  (dim/normal/bold) *and* tints by civ color; M-7 also uses **dim** to mark
  nomads. So a "dim" cell is ambiguous between low-fill (density) and nomad
  (M-7). On terminals without bold/faint SGR support (common on the slow/mobile
  SSH targets of G-5), the three-band density weight collapses and density mode
  conveys no fill at all — with no fallback stated. The composition matrix in M-6
  assumes dim/normal/bold are always available and always mean fill.
- **Fix (one line):** disambiguate dim (reserve a non-weight carrier for nomads,
  or state nomad-dim and low-fill-dim never co-occur on one cell) and define a
  density fallback when faint/bold SGR is unavailable (degrade to digit-fill, or
  to a two-band light/dark).
- **IDs:** M-6, M-7, C-9, E-5, G-5.

### R2-10 — Tab/focus/scroll state persistence across view switches and resize is undefined — **P2** — NEW
- **Hole:** K-7 switches views and K-11 defines a *default* focused pane per tab,
  but not whether focus, scroll offset, and selection **persist** when you leave
  and return to a tab, or are reset to default each entry. On resize (L-5) the
  log/detail scroll offset can now point past the new shorter region — E-4 makes
  the log scrollable but no requirement re-clamps scroll on resize or on log
  truncation (when the bounded log E-1 drops old lines while the user is scrolled
  up, the scroll anchor's meaning is undefined: stick to line content or to
  offset?). Two related undefined transitions: (i) tab-return focus/selection,
  (ii) scroll-offset clamp on resize and on log roll-off.
- **Fix (one line):** state that switching away preserves per-tab focus +
  scroll + selection and returns to them (or explicitly resets — pick one), that
  scroll offsets are re-clamped to valid range on every resize and on log
  truncation, and that a log scrolled to a now-evicted line snaps to the nearest
  live line (or to End).
- **IDs:** K-7, K-11, K-9, E-1, E-4, L-5, S-5.

---

## Checked and found SOLID

- **Column budget at default size.** map ~40 + vertical rule 1 + sidebar ~30 +
  frame borders ≈ 74 (L-2); the 36-col canvas inside a ~40-col map area leaves a
  sane border. Columns close; only rows (R2-1) don't.
- **Composed-clock model (T-6) and its three knobs (C-6/C-7/T-5).** Genuinely
  coherent: 30fps poll is the sole paint loop, frame-every-ticks gates snapshot
  freshness, tick-rate paces the sim. Single-step (K-3) and forced-redraw (K-10)
  fit without conflict. No residual issue.
- **Shutdown/backpressure (T-3/T-4/G-6).** The select-over-(space, quit) +
  drain-then-join protocol is deadlock-free as written; nothing to add.
- **Run-vs-display isolation (G-7/D-3).** The list of display-only knobs is
  complete and the "byte-identical feed whether watched/piped/narrated" invariant
  holds; no transient state leaks into the run.
- **Glyph width discipline (G-5a).** The fixed-cell alphabets (M-1/M-4/M-8) are
  all genuinely width-1; `⚔` (S-3) is correctly confined to free-flowing text
  with column accounting. Closed.
- **Palette/letter overflow MECHANISM (M-5).** The mod-24 hue + no-adjacent-same-
  hue + non-color identifier + capital-letter-overflow rules are internally
  consistent *as a color mechanism* (the mono/gray-collision edges are R2-2/R2-8,
  not flaws in the mechanism itself).
- **Empty/dead-world non-emptiness (M-9/P-4/S-5).** Well-defined for 0/1 civ and
  for a dead world *with* planetary beats; the only gap is selected-civ-death
  (R2-3) and the truly empty/truncated feed (R2-4), which are different cases.
- **Pure-view + no-LLM + header-bearing feed (G-1/G-2/D-1/D-2).** Consistent with
  the core's render-feed contract; the seam critic verified the term-for-term
  alignment and I found no additional drift.

---

## Verification note

Read the whole TUI doc and all five prior `tui-audit` reviews plus the round-2
seam critic. No `narration.rs`/`narrate.py` source exists yet, so R2-6 is assessed
from doc intent. The row-budget (R2-1) and mono-digit (R2-2) findings are derived
directly from the doc's own stated numbers (36x30, "need ≥74x30", "digit in the
civ color") and need no external reference.
