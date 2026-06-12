# Mutation coverage — M7.6 (scoped)

Scoped mutation testing for the M7.6 milestone close (D-128), run with `cargo-mutants`. Consistent with
the established per-milestone convention (MUTATION-M3/M4/M5-DEEPEN/P4): mutation-cover the genuinely-NEW
LOGIC functions to the ≥80% kill bar; the rest of M7.6 is exercised by the standing determinism /
conservation / acceptance gates + the full workspace suite (1458 passed / 0 failed at close).

## Scope

The genuinely-new M7.6 LOGIC with real branching/arithmetic is the bounded windowed streaming reader
(CONT-STREAMING) — `read_window` + the `FeedWindow` accessors in `crates/tellings/src/feed_read.rs`. The
other CONT-* additions are thin drivers over the existing kernel (`drive`/`run_segment_to_writer`,
`outcome_trajectory`, `long_run_report`), whose behavior is pinned by the golden-determinism + conservation
gates and the `cont_acceptance` / `cont_physics` / run-module proof tests; `profile_for` is a 2-arm map with
both arms asserted (`default_run_selects_civ_rich_profile`).

## Command

```
cargo mutants -p ages-tellings --file crates/tellings/src/feed_read.rs --re 'read_window|FeedWindow'
```

## Result

23 mutants in the windowed-reader logic.

- **First pass:** 15 caught / 5 unviable / **3 MISSED**.
  1. `FeedWindow::keyframes -> vec![]` — no test asserted `keyframes()` projects the retained set.
  2. `FeedWindow::beats -> vec![]` — no test asserted `beats()` projects the retained set.
  3. `read_window` `line_no = idx + 1` → `idx * 1` — the error line-number arithmetic was unasserted (no
     test checked a malformed event's reported `line_no`).
- **Fix (no test contortion — real assertions):**
  - Strengthened `window_larger_than_record_keeps_everything` to assert `window.keyframes() ==
    full.keyframes()` and `window.beats() == full.beats()`, each NON-VACUOUS (the real-record fixture has
    both) — kills (1) + (2).
  - Added `window_malformed_event_reports_its_one_based_line_number` — a header + a good line + a malformed
    3rd line, asserting `FeedReadError::MalformedLine { line_no: 3, .. }` — kills (3).
- **Re-run:** 18 caught / 5 unviable / **0 missed** → 100% kill on the viable mutants.

## Acceptable survivors

None. All viable mutants in the windowed-reader logic are killed; the 5 unviable are `vec![Box::leak(...)]`
/ `Some(Box::leak(...))` synthetic-default replacements that do not compile against the borrowed `&EventView`
return types (cargo-mutants reports them unviable, not survivors).
