# M5-DEEPEN mutation report (delta-scoped, `cargo mutants --in-diff` of the deepen logic deltas)

## Result: PASS the ≥80% gate (after test-hardening)
Initial delta-scoped run (pre-hardening): 167 caught / **162 missed** / 131 unviable = **50.8% viable** — FAILED.
Diagnosis: the deepened logic is ARITHMETIC feeding COARSE enum BANDS; the per-task property tests used inputs not near band boundaries / not at the operator's binding term, so operator/boundary mutants survived. Remediated by adding BOUNDARY + EXACT-VALUE edge-sweep tests (test-only; every engine's non-test logic verified byte-identical to its accepted state) + honest equivalent classification.

## Final per-file score (each independently verified with `cargo mutants --file <f> --in-diff <logic-baseline>`; all hardening test-only ⇒ results compose)
| Engine | caught | missed | unviable | viable-non-equivalent |
|---|---|---|---|---|
| knowledge.rs | (0 missed in the initial run) | 0 | — | **100%** |
| belief.rs    | 45  | 0  | 11 | **100%** (0 equivalents) |
| civilizations.rs | 178 | 10 | 52 | **100%** (10 justified equivalents) |
| life.rs      | 63  | 1  | 18 | **100%** (1 justified equivalent) |
| technology.rs | 29 | 2  | 37 | **100%** (2 justified equivalents) |
| **aggregate (4 hardened files)** | **315** | **13** | **118** | **96.0% raw / 100% viable-non-equivalent** |

All 13 remaining "missed" are documented EQUIVALENT mutants (inline `// EQUIVALENT MUTANT (file:line): <why>` + classified below) — observationally unobservable for all valid inputs. ≥80% gate cleared (100% of viable-non-equivalent caught).

## The 13 justified-equivalent mutants
**civilizations.rs (10):** `1157:27 &&→||` (finite reservoir amount always finite); `1157:37 >→>=` (differs only at amount==0, a no-op transfer); `1460:19 ||→&&` (redundant dim-check for well-formed worlds); `1572:18 <→<=` (extra edge endpoint dropped by the 1590 length guard); `1572:14 +→*` (×1 literal); `1590:32 ||→&&` (no built edge has exactly one out-of-range endpoint); `1603:55 -→+` (headroom never the binding `.min` for in-range fields); `1718:20 >→>=` & `1720:27 <→<=` (at cur==neutral both branches clamp to neutral); `1843:14 <→<=` (running-minimum byte-identical).
**life.rs (1):** `235:21 >→>=` in `band_peak` — `band_rank` is INJECTIVE, so `>`/`>=` differ only at b==a where both branches return the same band.
**technology.rs (2):** `210:10 <→<=` in `capability_bit` — boundary value 32 is structurally UNREACHABLE (max bit = 5*3+2 = 17 < 32); `732:5 grammar_symmetry_holds -> true` — a nullary pure INVARIANT over the fixed canonical grammar lattice (always true; no input yields false).

## Notes
- The first attempt mis-scoped `--file <whole file>` (entire engines, ~thousands of mutants) and HUNG ~14h; killed + re-scoped to `--in-diff` of the deepen deltas (the correct "≥80% on CHANGED code" measurement).
- Test-hardening was strictly test-only: each engine's non-test region confirmed byte-identical to its accepted state (no logic change ⇒ conservation/determinism/AC guarantees intact; full workspace 63/63 test binaries green).
