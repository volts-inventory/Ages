# TUI / Storyteller Consistency RECHECK

> Re-audit of `REQUIREMENTS-TUI.md` (revised) against `REQUIREMENTS.md` (now carrying the
> "### The render feed — what the simulation exposes to its tellings" subsection, l.1015-1081).
> Verifies the 1 FATAL + 4 SERIOUS issues from the prior audit (`reviews/tui-audit/consistency.md`).
> Date: 2026-05-31.

## Bottom line

All five previously-flagged issues are genuinely closed, and the two docs now agree where they used
to contradict. The core spec gained a render-feed contract that explicitly anchors every TUI fix:
it pins the simulated cell count as a run constant in the header while declaring any viewport/canvas
size display-only (l.1037-1040), names sim-time + multi-rate epoch stepping as the feed's clock
(l.1063-1068), requires any serialized feed to carry the seed + all run constants + version/build/
platform fingerprint + keyframes (l.1025-1031, l.1070-1074), and casts the exposed data as
group-level aggregates and after-the-fact templated naming with a single bounded notable-figures
exception (l.1043-1061). The TUI doc was reframed to consume exactly that contract — `--grid-width/
--grid-height` is now display-only (C-12) under a blanket no-display-flag-alters-the-world rule
(G-7); the map is a deterministic projection of the equal-area tessellation keyed on stable cell
index with multi-cell→glyph collapse defined (G-3, M-1); the clock reads sim-time from feed
timestamps with epoch fast-forward (C-2/C-3/C-17); the feed is a header-bearing projection of the
canonical record with a keyframe index and per-build determinism (C-5/C-15, D-1/D-2/N-3); and
"tech tier"/cosmology-religion axes/names are explicitly renderer-side templated views over
aggregates with the figures cast bounded (N-9, S-1/S-2/P-3/E-1). No new contradiction was
introduced. The one residual is a non-blocking documentation nit (see below), not a conflict.

## The 5 issues

| # | Prior severity | Ruling | One line | Refs |
|---|----------------|--------|----------|------|
| 1 | FATAL | **Resolved** | `--grid-width/--grid-height` is now Display-only and "MUST NOT change the sim's cell count or the world"; the simulated cell count is a run-determining constant read from the header, and G-7 makes no display flag (projection size included) alter run state — anchored core-side by the render feed's "simulated cell count is a run constant carried in the header, while any viewport/canvas size … is display-only." | TUI C-12, G-7, D-2, D-3; spec render-feed l.1033-1041 |
| 2 | SERIOUS | **Resolved** | TUI map is now a "fixed, deterministic PROJECTION of the sim's equal-area cell tessellation onto the display character grid, keyed on each cell's stable cell index," with multi-cell→glyph collapse defined (lowest stable index, population/territory tiebreak) and "never assumes one sim cell per glyph"; G-3 declares the 36x30 a render canvas, NOT the cell count or a lat-long rectangle — matching the spec's equal-area grid and "viewport is a projection of the equal-area cell grid." | TUI G-3, M-1, C-12; spec "How it's modeled" l.77-84, render-feed l.1038-1039 |
| 3 | SERIOUS | **Resolved** | C-2/C-3 are now run-length targets in sim-time honored by the core scheduler, explicitly "not a fixed 1-tick = 1-month rate"; C-17 reads the clock's sim-time from the feed timestamps and shows epoch class, with large per-frame leaps during sterile fast-forward and slow advance in active epochs — mirroring the spec's "Time in the feed is sim-time, consistent with multi-rate epoch stepping." Tick-rate/frame-every remain display pacing only (C-6/C-7, T-6). | TUI C-2, C-3, C-17, C-6, C-7; spec render-feed l.1063-1068, "How it's modeled" l.109-138 |
| 4 | SERIOUS | **Resolved** | The feed is now defined as a faithful NDJSON projection of the canonical record (C-5, D-1) that MUST carry the header as a leading record — seed, ALL run constants incl. simulated cell count, version/build/platform fingerprint, plus the keyframe index (D-2); replay reads it (C-15) and determinism is scoped per build/platform/version (N-3, N-8) — exactly the spec's "any streamed or serialized form of the feed carries the record header … a bare stream with its header stripped is not a faithful projection" plus periodic keyframes. | TUI C-5, C-15, D-1, D-2, N-3, N-8; spec render-feed l.1025-1031, l.1070-1074 |
| 5 | SERIOUS→MINOR | **Resolved** | "Tech tier," the cosmology/religion axes, archetype/tier names, and entity names are now declared renderer-side templated views over the core's group-level aggregates and after-the-fact naming, NOT discrete typed kernel facts (N-9, S-1, S-2, P-3); the figures stream is bound to the core's BOUNDED notable-figures cast, not a free per-birth stream (E-1, N-5, N-9) — matching the spec's "views and derivations over the aggregate engine state … everything is a group-level aggregate fact, with the single exception of the bounded notable-figures cast" and after-the-fact templated naming. | TUI N-9, S-1, S-2, P-3, E-1, N-5; spec render-feed l.1043-1061, Tools l.910-924, "How it's modeled" l.25 |

## Cross-consistency of the new core subsection with the TUI doc

No new contradiction. The two docs now agree on all five reconciliation axes:

- **Equal-area cell grid** — spec l.77-84 + render-feed l.1038-1039 (viewport is a projection of
  the equal-area grid) ↔ TUI G-3/M-1 (projection keyed on stable cell index, canvas ≠ cell count).
- **Epoch sim-time** — spec l.1063-1068 ↔ TUI C-2/C-3/C-17 (sim-time clock, epoch class, fast-forward).
- **Header-carrying feed** — spec l.1025-1031, l.1070-1074 ↔ TUI D-1/D-2/C-15 (leading header
  record + keyframe index; bare events insufficient).
- **Run-determining vs display-only inputs** — spec l.1033-1041 ↔ TUI G-7/D-3 (seed + run constants
  only; all viewport/pacing/color/unit knobs display-only).
- **Aggregate / bounded-figures vocabulary** — spec l.1043-1061 ↔ TUI N-9/S-1/S-2/P-3/E-1.

The prior audit's two non-flagged tensions are also now explicitly handled rather than left implied:
the dual-narrator parity risk (old point 8) is pinned by N-10 making Rust `narration.rs` the one
canonical ruleset and `narrate.py` a conforming non-canonical summary (cannot diverge in event
selection, names, or causal links), and the pure-view/no-LLM invariants remain intact (G-1, G-2, D-1,
D-3 ↔ render-feed l.1017-1023, l.1043-1044).

## Remaining issue

- **MINOR (documentation nit, non-blocking).** TUI C-12's self-reference reads "(including the
  simulated cell count, C-12)" in D-2 while C-12 is itself the *display* flag; the simulated cell
  count is "set by a separate run parameter," but that run parameter is never given an ID anywhere
  in the TUI doc (C-1 covers only `--seed`). This does not contradict the core — the spec puts the
  cell count in the header as a run constant — but the TUI doc leaves the run-side knob that sets it
  unnamed, so a reader could mistake the D-2 cross-ref as pointing at the display flag. Tightening
  is editorial only; the determinism/pure-view contract is correct as written.

## Verification note

This recheck reads the revised `REQUIREMENTS-TUI.md` in full and the new `REQUIREMENTS.md`
render-feed subsection (l.1015-1081) plus the surrounding "What you get out of it" (l.981-1013),
"How it's modeled" grid/stepping (l.77-138), Tools after-the-fact-naming (l.890-924), and the
bounded notable-figures rule (l.25, l.884-886). No source code for `narration.rs`/`narrate.py`
exists yet; point-5/narrator parity is assessed from doc intent, as in the prior audit.
