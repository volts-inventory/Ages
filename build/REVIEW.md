# REVIEW — append-only critic ledger

Each wave's critic findings + resolution (fixed | dismissed-with-rationale). Objective tool-gate
results are recorded in PROGRESS.md; this file is the MODEL-CRITIC ledger.

## M1 / Wave 0 — P0-CONST (`ages-constants`)
Objective gates (orchestrator-verified): build ✓ · clippy -D warnings (exit 0) ✓ · fmt --check
(exit 0) ✓ · 15 unit tests pass ✓ · coverage 100% line/region/fn ✓ · cargo deny ok ✓.
Critic (fresh; EX-RUST/EX-REC/EX-SEC + code review): verdict CLEAN — no BLOCKER/MAJOR. Findings:
- **F1 [MINOR]** `fnv1a_64` was `pub`, widening the cross-cutting crate's API beyond the contract
  (consumers call the `ConstantsTable::constants_content_fingerprint` method). → **FIXED**: made
  module-private `fn fnv1a_64`; tests (same module) still pass; gates re-green.
- **F2 [MINOR]** `CURRENT_SCHEMA_VERSION` doc did not warn that changing `N_EPOCHS`/`N_GATE_BANDS`
  silently changes the `canonical_bytes` layout with no compiler signal. → **FIXED**: expanded the
  doc comment to mandate a version bump on array-length changes.
- **F3 [NIT]** LEARNINGS L09 said "158 bytes"; actual canonical length is 222. → **FIXED** in L09.
Round outcome: **CLEAN** (all findings MINOR/NIT, resolved inline per DECISIONS D-009; deterministic
gates re-verified green). P0-CONST accepted → done.
