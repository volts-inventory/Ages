# Ages TUI / Storyteller — Coherence Final Re-check (narrow)

Document: `/home/user/Ages_V2/REQUIREMENTS-TUI.md`
Prior re-audit: `/home/user/Ages_V2/reviews/tui-audit/tui-coherence-recheck.md`
Scope: NARROW confirmation of the two items left open after the prior re-audit (TUI-2 glyph
display width; L-5 vs M-1/C-12 resize-vs-fixed-projection P2). No full re-audit.

---

## Bottom line

Both previously-open items are now closed. The new **G-5a** fully resolves TUI-2: it mandates
display-width-1 for every glyph in the fixed-cell regions, names M-1/M-4/M-8 and the M-6 per-cell
fill explicitly, forbids emoji-presentation/variation-selectors/combining/width-2 glyphs there,
defines a width-1 ASCII fallback, and confines width-2 marks like `⚔` (S-3) to free-flowing
sidebar/log text with column accounting — and crucially no actual map-alphabet glyph is width-2
(M-1 terrain set, M-4's hues over that same set, and M-8's `≡` are all width-1), so the rule is
both sufficient and self-consistent. The revised **M-1** reconciles with **L-5**: the projection is
now a pure deterministic function of cell set × current display-canvas size — stable per size,
recomputed by the same rule on resize, never perturbing the run — which is consistent with C-12's
target/canvas distinction, G-7, and D-3. The edit had left a dangling "It stays stable across a
run." clause that, read literally, re-introduced the old "computed once / stable across a run"
tension; this final pass removed it, so M-1 is now internally clean. No P0/P1 remain and no new
conflict stands.

## TUI-2 (glyph display width) — **Resolved**

- G-5a (lines 29-37) requires every fixed-cell-region glyph to be display-width 1; alphabets vetted
  to width-1 code points; emoji-presentation and variation selectors forbidden there; width-2/combining
  disallowed with a width-1 ASCII fallback defined.
- Coverage of cited regions confirmed: M-1 terrain alphabet (`~ ≈ ░ ▒ · △ ▲ * +`) all width-1;
  **M-4** chemistry "hues" introduce no new code points (color over the same width-1 terrain glyphs)
  and are named explicitly; **M-8** cloud band `≡` (U+2261) is width-1 and named; **M-6** fill
  (digits/capital/`#`) is ASCII width-1.
- `⚔` (S-3, U+2694, width-2/emoji-prone) is explicitly confined to free-flowing text (sidebar/log,
  where S-3 places the war status) and column-accounted by the compositor — consistent, no map cell
  ever carries it.
- Sufficient and consistent; no map-alphabet glyph is actually width-2.

## L-5 / M-1 / C-12 resize re-raster vs fixed projection (P2) — **Resolved**

- M-1 now: projection = pure deterministic function of (sim cell set × current display-canvas size);
  for a given canvas size computed once and stable; on resize (L-5) recomputed for the new size by the
  same mapping — same size ⇒ same projection; resize never changes which cell a glyph represents for a
  given size and never perturbs the run.
- This reconciles L-5's "re-rasterizing the map onto the resized display canvas" and is consistent
  with C-12 (run-determining cell count vs display projection target, never changed mid-run by viewport
  flags), G-7, and D-3 (display state cannot touch the run). Determinism holds.

## New issue

- One was found and fixed in this pass: a residual "It stays stable across a run." fragment left in
  M-1 after the prior edit contradicted the new per-size determinism wording. Removed (M-1 lines
  142-143). No other new inconsistency. After the fix: P0 = 0, P1 = 0, P2 = 0 open.

**TUI-SOUND: YES**
