# Round-2 TUI Recheck — REQUIREMENTS-TUI.md

> Narrow verification pass confirming round-2 findings R2-1..R2-9 plus the seam
> extension are genuinely closed and the row-budget numbers literally add up.
> Sources: `reviews/round2/tui-critic.md` (findings), `REQUIREMENTS-TUI.md` (revised doc).
> Date: 2026-06-01.

## Bottom line

All seven items in scope (R2-1, R2-2, R2-3, R2-4, R2-5, R2-6, and the three-part
seam extension) are RESOLVED. The row budget (the P0) now adds up exactly: the
itemized rows sum to 40 and every cross-referenced number (G-3 / L-2 / L-6 /
C-8 / C-16) agrees. No new conflicts with retained requirements. No remaining
open issue found. The doc also resolved the out-of-scope P2s R2-7/R2-8/R2-9
(via S-4 legend-degrade, M-7 nomad-slot reservation, M-6 disambiguation) as a
side effect of the M-5a/E-5 rewrite, though those were not the assigned scope.

---

## Findings + status

### R2-1 — Row budget — RESOLVED — IDs L-7, G-3, L-1, L-2, L-4, L-6, C-8, C-16, S-4, C-17

The new L-7 ROW BUDGET itemizes the 40 default rows. I added them up by hand:

```
  1   top border
  1   tab bar (L-4) + clock (C-17)
  6   planet-card region (P-1)
 22   middle band = map canvas (G-3) = sidebar height (L-2)
  1   divider below middle band
  4   scrolling log (C-8/C-16 default 3 lines + 1 header/border row)
  3   legend (S-4)
  1   status / key-hint line
  1   bottom border
 ----
 40   total
```

Computed total: 1+1+6+22+1+4+3+1+1 = **40**, which equals the stated frame height.
The budget closes.

Cross-number consistency (the part the old doc failed):
- G-3 map canvas = **22 rows** (was 30). Matches the 22-row middle band in L-7.
- L-2 framed height = **40 rows**. Matches L-7 total.
- L-6 banner = **"need ≥74x40"** (was the buggy "need ≥74x30"). Matches L-2/L-7.
- C-8/C-16 log = **3 lines**; L-7 books 4 rows (3 + 1 header/border). Consistent.
- C-17 clock lives in the tab-bar row. Consistent.

Same numbers everywhere (22 / 40 / 74x40 / 3). The prior contradiction
(30-row map asserted to fit a 30-row frame) is gone. Closed arithmetically.

### R2-2 — Mono/digit-fill identity vs E-5 — RESOLVED — IDs E-5, M-5a, M-6, M-7, R-3

A genuine non-color discriminator now exists in the default digit-fill map mode:
M-5a (new) requires a per-civ territory BOUNDARY/hatch (width-1 per G-5a) around
claimed cells, with the capital letter anchoring the interior, and an explicit
fallback (per-civ low-glyph overlay) where the boundary cannot be drawn; "the
digit-in-civ-color is never the SOLE claimed-cell discriminator." E-5 is rewritten
to claim only that claimed/nomad/unclaimed STATUS plus capital/contested identity
survive in mono, and HONESTLY scopes the loss ("loses ... full per-civ attribution
of interior cells"). So a claimed `5`, nomad `5`, and plain `5` are no longer the
same glyph. Both arms of the fix (carrier added AND claim scoped) are present.

### R2-3 — Selected-civ pointer on death — RESOLVED — IDs S-6, S-1, S-3, S-5, K-5, K-6, K-9, E-1

S-6 (new) defines the transition for BOTH live and replay: (a) one-beat read-only
"‹civ› collapsed in ‹year›" memorial reading final committed state (never a live
detail pane / trend arrow / war status for a dead civ); (b) selection re-clamps to
the same ordinal in the new active list, or None → falls to the S-5 path; (c) page
index (K-6) and focused-scroll offset (K-9) re-clamped. Replay fires at the tick
the collapse beat is read, deterministically. Fully closed.

### R2-4 — Feed-contract edges — RESOLVED — ID D-4

D-4 (new, §12) covers every named edge: (a) unknown/future events ignored-and-
logged, never abort; (b) gap/out-of-order timestamps clamped-monotonic with a note,
forward gaps rendered as normal leaps; (c) header build-mismatch on replay renders
best-effort with a persistent "recorded under build X, running Y" badge and flags
determinism-not-guaranteed; (d) truncated/corrupt line dropped (final) or skipped-
and-logged (interior) with an end-of-stream banner; (e) empty/header-only feed
renders the startup frame with an "empty record" notice. All five defined.

### R2-5 — Focus-cycle binding / key collisions — RESOLVED — IDs K-9a, K-5, K-6, K-7, K-9, K-11, L-4

Focus-cycle is now bound to exactly one key: Tab/Shift-Tab (K-9a, new). View-switch
moved to number-only 1/2/3 (K-7, L-4), so Tab is freed and no longer double-bound.
Walked the full table — no key claimed by two actions, focus-cycle bound to exactly
one key, no collision with tab-switch (1/2/3) or arrows/PgUp:

| Key | Action | Focus scope |
|---|---|---|
| q/Esc/Ctrl-C/Ctrl-D | quit (K-1) | any |
| Space | pause/resume (K-2) | any |
| s / . | single-step (K-3) | any |
| Left/Right (+/-) | speed (K-4) | focus-independent |
| Down/Up (j/k) | civ-select (K-5) | sidebar focus only |
| [ / ] | page civ list (K-6) | sidebar focus only |
| 1 / 2 / 3 | switch view (K-7) | any |
| d | density toggle (K-8) | any |
| PgUp/PgDn/Home/End | scroll focused region (K-9) | focused region |
| Tab/Shift-Tab | cycle focus (K-9a) | current tab |

K-6 is now focus-gated to match K-5 (both "sidebar holds focus"), closing the
gating asymmetry. K-11 restates the invariant ("each key maps to exactly one
action per focus, and no action has two keys in a given focus"). No residual
collision.

### R2-6 — Canonical number/unit/locale/date formatting — RESOLVED — IDs N-11, N-8, N-10, N-4, S-3, C-13

N-11 (new) pins ONE fixed convention both narrators follow: (a) C/POSIX locale,
`narrate.py` forces it explicitly; (b) integers grouped with ASCII `,`; (c) fixed
rounding (whole-percent `%`, whole years, round-half-to-even fractions); (d)
temperatures as whole number + bare C-13 unit letter, same symbol both sides; (e)
one shared large-year scaling rule; (f) Oxford-comma list joining. Explicitly
closes the carve-out N-10 left open. Resolved.

### Seam extension (three parts) — ALL RESOLVED

1. **Alliance/rivalry/trade-partner/trade-route as renderer-side bands** — RESOLVED
   — IDs E-1a, S-3, N-5, G-1. E-1a (new) declares these are NOT standalone typed
   kernel facts but renderer-side named BANDS over the core's mirrored standing-
   relations leaky-accumulator STANCE value (consumed from the feed), with deadband
   so noise doesn't flicker, "TRADE ROUTE" being just the renderer's name for the
   trade-partner band — explicitly "satisfying G-1." S-3 and N-5 both reworded to
   match (stance read after-the-fact, not typed relation facts). Consistent across
   sidebar (S-3), log (E-1a), and narrator (N-5).

2. **Moon count sourced from core world description** — RESOLVED — IDs P-1, G-1, P-3.
   P-1 now reads moon count/characteristics from the core's once-per-run WORLD/PLANET
   description in the feed ("the core promotes moons into that description"), NOT
   assumed/invented by the renderer (G-1); shares the source of day length / orbital
   period / axial tilt; "moons: none" when absent rather than omitting the field.

3. **Run-side cell-count CLI has its own ID; C-12/D-2 cross-refs point at it** —
   RESOLVED — IDs C-1a, C-12, D-2. C-1a (new) is `--cells <u64>`, run-determining,
   carried in the header, distinct from the display-only --grid-width/--grid-height.
   C-12 explicitly defers ("set by --cells, C-1a, never by this viewport flag") and
   D-2 carries "the simulated cell count set by --cells, C-1a." Both cross-refs land
   on C-1a.

---

## Conflict checks with retained requirements

- **Row budget vs --no-planet-card (C-10) / --viewport-log-lines (C-8) / --grid-
  height (C-12) knobs.** No conflict. L-7 defines a fixed most-droppable-first
  degrade order (legend → log → planet card; middle band last, never below one
  line) and states the minimum after a knob set is the sum of regions still present;
  L-6's banner threshold "tracks that reduced minimum." The 40 is the default-
  settings minimum, not a floor the knobs violate.
- **Focus-cycle key vs L-4 tab switching.** No conflict. L-4 now reserves Tab/Shift-
  Tab for focus-cycle (K-9a) and routes view-switch through 1/2/3 (K-7). Tab is no
  longer double-bound.
- **Standing-relations bands vs M-5 / E-5.** No conflict. M-5/E-5 govern map
  color/shape civ identity; E-1a/S-3/N-5 govern diplomatic stance bands — disjoint
  concerns. The "after-the-fact naming over aggregates" idiom (N-9) is applied
  consistently to both tech-tier and stance bands.

---

## Remaining / newly introduced issues

None found in scope. The row budget closes exactly (40 = 40), every cross-
referenced number agrees, no key is double-bound, and the seam items are all
sourced from the feed/core. No new contradiction was introduced by the edits.

(Note: R2-7/R2-8/R2-9/R2-10 from the critic — out of this recheck's assigned
scope — also appear addressed by the same M-5a/E-5/M-6/M-7/S-4 rewrites and S-6,
but were not arithmetically/exhaustively re-verified here.)

## Bottom line: TUI-R2-RECHECK: CLEAN
