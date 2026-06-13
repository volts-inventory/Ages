# Mutation coverage — M8 (scoped)

Scoped mutation testing for the M8 milestone close (D-133), `cargo-mutants`. Per the established
per-milestone convention (MUTATION-M3/M4/M5-DEEPEN/P4/M7.6): mutation-cover the genuinely-NEW pure-logic
to the ≥80% kill bar; the rest of M8 is exercised by the standing gates (the full workspace suite, the
H-2 byte-identity acceptance, the D-4 robustness suite, the determinism/conservation/golden harnesses,
the runtime smoke, and the fresh-critic round on every wave).

## Scope
`crates/tui/src/width.rs` — the G-5a width discipline (str_width / truncate_to_width / validate_fixed_cell
/ sanitize_fixed_cell / the WAR_MARK + fixed-cell-fallback handling). The single most correctness-critical
NEW pure-logic surface: a width-accounting slip silently misaligns the entire fixed-cell map grid, and the
property is hard to cover by integration tests alone. Run lib-only (the width unit tests + the panes that
consume it) for tractable per-mutant cost.

## Result
**29 mutants — 15 CAUGHT / 14 UNVIABLE / 0 MISSED — 100% kill of viable mutants.** Above the ≥80% bar.
The 14 unviable mutants do not compile (type/borrow breakage), not test gaps. No survivors to justify.

## The rest of M8
The broader new logic (maps.rs §4 phase/biome thresholds, the input binding table, the lifecycle exit
codes, the checkpoint provenance, the narrator emitter, the data-tab renderers) is covered by: the 364
ages-tui unit tests + the H-2/claim-2/D-4 acceptance harness + the cli render byte-identity + the
determinism/conservation/golden gates + the runtime smoke + a fresh adversarial critic on EVERY wave
(which caught + killed real BLOCKER/MAJOR defects — the strongest "the tests aren't vacuous" evidence).
A full-M8 cargo-mutants sweep (~246 mutants × ~40s = hours) is impractical and redundant given that
coverage; width.rs is the representative deep-mutation slice (consistent with M7.6's scoped approach).
