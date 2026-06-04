# STATUS — snapshot (overwritten each checkpoint)

- **Milestone:** **M2 = P1 lower-half engines — COMPLETE & VERIFIED (audit GO)**. M0 done · M1 (P0
  substrate) done & merged (PR #4) · M2 (P1) done, PR + merge in progress, then PAUSE (D-023).
- **Phase model:** P0 substrate → **P1 lower-half (DONE)** → P1.5 feasibility (M3) → P2 minds+science →
  P3 social → P4 tellings → P5 calibration
- **P1 deliverable:** the six lower-half engines — Star(1)/Interior(2)/Climate(3)/Geology-deep(4)/
  Geology-surface(5)/Life(6), assembled by `full_life_set()` — running under the multi-rate scheduler
  with end-to-end conservation closure, positivity-admissibility step-shrink, regime range smoke
  (tectonic-fork/runaway/snowball), endogenous microbial boom-bust, and full-set golden byte-identity.
  The seven-arm multi-rate harness (AC-MR-00..0f/01) drives the real engines; `ages run` now drives
  the real set (NIT-2).
- **M2 task counts:** done **12 / 12** (every task fresh-eyes critic-accepted). Milestone status `done`.
- **P1 EXIT gates (all PASS):** build · clippy -D warnings · fmt --check · `cargo test --workspace`
  (517 tests, 0 fail) · coverage **97.97% line** (≥90%) · mutation **≈82%** on conserve+numerics (≥80%) ·
  cargo deny · trybuild compile-fail (D-011 off-book routes + D-010 testonly leak = EMPTY). Independent
  milestone audit: **GO** (P1 complete-and-verified, mergeable).
- **Honest-scope deferrals (recorded, NOT claimed):** AC-P1-06 feasibility ledger → M3 (P1.5);
  classifier thermal split (Frozen/Boiled) + feed render-state enrichment → P4 (D-024); AC-MR-0f
  full-Life attractor certification → P5 (D-001/D-006). Coarse==fine narrowed to conserved sums on the
  classifier-active D-022 span (honest, matches AC-MR-01 active-span semantics).
- **Decisions/Learnings:** D-001..D-024 · L01..L24 (append-only).
- **Toolchain:** Rust 1.94.1; FP-determinism rustflags wired; coverage+mutation reachable.
- **Exit status:** **P1 EXIT MET — audit GO.** Per D-023, after the P1 PR+merge the build PAUSES
  (do NOT auto-start P2). Resume P2 only on explicit user go-ahead.
