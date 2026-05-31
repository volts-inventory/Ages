# Ages TUI / Storyteller — Coherence Recheck

Rechecked document: `/home/user/Ages_V2/REQUIREMENTS-TUI.md` (revised)
Against prior audit: `/home/user/Ages_V2/reviews/tui-audit/tui-coherence.md`
Auditor lens: terminal-UI / TUI engineering, doc treated purely as a buildable terminal app.

---

## Bottom line

The revision closes the P0 and nearly all of the P1/P2 findings cleanly and without introducing
contradictions in the interaction or threading model: the new focus model (K-11) de-conflicts the
arrow/PgUp/PgDn triple-claim, the composed-clock model (T-6) makes the three cadences coherent, the
shutdown protocol (T-4) is now deadlock-free by construction, and the empty/dead-world, palette-overflow,
legend, density-composition, color-degradation, single-step, and non-tty cadence gaps are all addressed
with concrete requirements. One P1 (glyph display width, TUI-2) is only **partially** resolved: M-6 now
asserts each map cell resolves to a single width-1 glyph, but the doc still does not mandate vetting the
glyph alphabets to display-width 1, forbid emoji-presentation/variation-selector glyphs, provide an ASCII
fallback alphabet, or address the width-2-prone `⚔` in S-3. One newly-introduced **P2** wording conflict:
L-5's "re-rasterizing the map onto the resized display canvas" sits uneasily against M-1's "projection is
computed once and stays stable across a run" / C-12's fixed projection target. Neither is buildable-blocking
the way the original P0 was, but TUI-2's residual gap is the one real open P1. **MOSTLY.**

---

## Finding-by-finding

- **TUI-1 (P0) — resize/SIGWINCH + smaller-than-frame — Resolved.** L-5 (query at startup + on every
  SIGWINCH/crossterm resize, recompose against live dims, debounce drag-resize) and L-6 (compact/portrait
  below a width threshold, else clip/letterbox + "terminal too small (need ≥74x30)" banner; behavior defined
  for every size). Req IDs: **L-5, L-6**.

- **TUI-2 (P1) — glyph display width for wide/combining glyphs — Partial.** **M-6** adds "Every combination
  resolves to a single width-1 glyph," which covers the map fill/overlay cell. But the doc still does not
  require the terrain/overlay alphabets to be vetted to terminal display width 1, does not forbid
  emoji-presentation / variation-selector glyphs, gives no ASCII-only fallback alphabet, and leaves `⚔`
  (U+2694, frequently width-2 / emoji-presentation) in the S-3 war label unaddressed. The grid-corruption
  risk on slow/mobile SSH terminals (the original concern) is asserted-away for map cells but not enforced
  at the alphabet level. Req ID: **M-6** (partial).

- **TUI-3 (P1) — focus model; arrows no longer triple-claimed — Resolved.** **K-11** adds an explicit
  focus model (default focused pane per tab, visible indicator, focus-cycle key). **K-4** ("Left/Right always
  drive speed, in every view", focus-independent), **K-5** (Up/Down civ-select only when sidebar focused),
  **K-9** (PgUp/PgDn/Home/End scroll the focused region), and **E-4** (log scroll only when log holds focus)
  are consistent; "No key is claimed by two actions at once" (K-11). Req IDs: **K-11, K-4, K-5, K-9, E-4**.

- **TUI-4 (P1) — three timing knobs composed — Resolved.** **T-6** declares the ~30fps poll the sole paint
  loop (input/clock redraws independent of sim progress), frame-every-ticks as a data-freshness snapshot
  throttle only, tick-rate-ms as sim pacing only. **C-6/C-7** revised to point at T-6. Req IDs: **T-6, C-6, C-7**.

- **TUI-5 (P1) — shutdown/drain cannot deadlock — Resolved.** **T-4** now specifies: set quit/abort; switch
  channel to drain/discard (or close receiver); sim send path is a select over (channel-has-space,
  quit-observed) so it wakes on quit, emits final RunEnd, disconnects; join only after channel observed
  closed. "Cannot deadlock against backpressure (T-3)." Req ID: **T-4**.

- **TUI-6 (P1) — >24-civ palette + >26 capital overflow — Resolved.** **M-5**: hue = civ-index mod 24 with
  no two same-hue civs simultaneously adjacent (brightness/secondary tiebreak), sidebar always carries a
  non-color identifier (S-1); capitals past 26 reuse with civ color as disambiguator / double letters where
  budget allows; capital glyph never the sole identifier. Req ID: **M-5**.

- **TUI-7 (P1) — empty-sidebar + dead-world states — Resolved.** **M-9** (no-civ → terrain+biome+nomad only;
  sterile/dead → lifeless, never blank/broken), **P-4** ("no inhabitants arose" line over planet/biosphere
  state), **S-5** ("No civilizations yet" placeholder, civ-select/pagination no-ops, page math defined for 0
  and 1 civ — no off-by-one / div-by-zero). Req IDs: **M-9, P-4, S-5**.

- **TUI-8 (P1) — transient UI state excluded from log/narration — Resolved.** **D-3**: all transient display
  state (scroll, selected civ, tab, density, color, temp unit, projection size) is display-only and MUST NOT
  influence the NDJSON feed, narration, or run; NDJSON byte-identical whether watched/piped/narrated; frame
  is a pure function of mirrored event state + view state. Req ID: **D-3**.

- **TUI-9 (P1) — one canonical narrator — Resolved.** **N-10**: `narration.rs` is the ONE canonical ruleset
  (label tables N-4, suppression N-6/E-2, naming, dedup/coalesce E-3); `narrate.py` conforms, reads the same
  header/metadata, cannot diverge on event selection / names / causal links (though prose formatting differs,
  not bit-identical). **N-7** marks narrate.py explicitly non-canonical (N-10). Req IDs: **N-10, N-7**.

- **TUI-10 (P2) — legend phase updates — Resolved.** **S-4**: legend recomputed from current surface phase
  each frame, includes active overlay keys (civ colors/`#`, nomad gray, digit-fill-vs-density per K-8), and
  on mixed-phase maps shows all glyphs currently on screen. Req ID: **S-4**.

- **TUI-11 (P2) — density × fill × overlay precedence — Resolved.** **M-6** gives the composition precedence:
  digit-fill mode → population digit in civ color, capital letter at capital, `#` at contested; density mode →
  terrain glyph shaded by fill + civ tint, capital/`#` as above; nomad neutral gray in both; every combination
  a single width-1 glyph. Req ID: **M-6**.

- **TUI-12 (P2) — color degradation beyond no-color — Resolved.** **C-9** (auto-detect truecolor/256/16/mono,
  degrade to nearest ramp, below 16 → mono) and **E-5** (identity by shape not color alone; mono loses hue but
  never civ/cell identity; below 256 degrades ramps rather than rendering an unreadable 256-color path).
  Req IDs: **C-9, E-5**.

- **TUI-13 (P2) — single-step redraw vs frame cadence — Resolved.** **K-3**: a single step forces an
  immediate frame re-render regardless of `--frame-every-ticks`. **K-10** forces redraw on every interactive
  action. Consistent with T-6 (forced snapshot+paint). Req IDs: **K-3, K-10**.

- **TUI-14 (P2) — non-tty cadence vs unbounded output — Resolved.** **F-1**: coarser, capped cadence (default
  one frame per snapshot interval, with a final-frame-only option) to bound output; relationship to `--out`
  stated (NDJSON is canonical machine record, F-1 dump is a human-readable progress artifact). Req ID: **F-1**.

---

## Remaining / newly-introduced issues

- **TUI-2 residual (P1, open):** glyph-width safety is asserted only at the map-cell composition level (M-6),
  not enforced at the alphabet level — no width-1 vetting mandate, no emoji-presentation/variation-selector
  ban, no ASCII fallback alphabet, and the `⚔` glyph in S-3 is unaddressed. This is the single open P1.

- **L-5 vs M-1/C-12 (P2, newly introduced):** L-5 says resize "re-rasteriz[es] the map onto the resized
  display canvas," but M-1 says the projection "is computed once and stays stable across a run" and C-12
  fixes the projection target (changed only by `--grid-width/--grid-height`, never mid-run). The L-6 path
  (clip/letterbox/compact) is M-1-consistent and well-defined, so this is a wording conflict rather than a
  build blocker: either L-5 should clarify that resize re-places/clips the fixed 36x30 projection within the
  recomposed frame (M-1-consistent), or M-1 should permit projection recomputation on a canvas-size change.

- No other cross-conflicts found. The focus model (K-11/K-4/K-5/K-9/E-4), the composed-clock model
  (T-6/C-6/C-7/K-3/K-10), and the shutdown protocol (T-4/T-3) are mutually consistent.

---

## Severity tally (still open)

- P0: 0
- P1: 1 (TUI-2 glyph display width — Partial)
- P2: 1 newly introduced (L-5 vs M-1/C-12 wording conflict)

**TUI-SOUND: MOSTLY**
