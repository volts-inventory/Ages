# M5-DEEPEN mutation report (delta-scoped, `cargo mutants --in-diff` of the deepen deltas vs pre-deepen baseline `aecc2e2`)

## Result (FAILS the ≥80% gate — remediation in progress)
460 mutants tested (12m): **167 caught, 162 missed, 131 unviable, 0 timeout**.
Score on VIABLE mutants = 167 / (167+162) = **50.8%** — BELOW the §I ≥80% gate. M5 does NOT close until this is remediated.

Scope note: a first attempt ran `--file <whole file>` (entire 5 engines, ~thousands of mutants) and HUNG; re-scoped to `--in-diff` of the deepen deltas (the correct "≥80% on CHANGED code" measurement).

## Missed per file (the deepen-delta surviving mutants)
- `civilizations.rs` ~70 — assess_collapse / collapse_scalar_of band logic, gradient_flux, step_standing, is_war, standing_idx/arena_idx, advance_influence_field, flow_knowledge_nodes.
- `belief.rs` ~24 — per_capita_surplus_band edges, advance_dogmatism boolean/arith, dogmatism_level.
- `life.rs` ~20 — integrate_cohort capacity/disease/hazard arith, cell_survival_lift / cell_belief_disposition folds, disposition_modulated_births, band_peak.
- `technology.rs` ~16 — capability_bit / depth_band band math, advance bit math, grammar_symmetry_holds.

## Diagnosis
The deepened logic is dominated by ARITHMETIC feeding COARSE enum BAND classifications; the per-task tests assert band PROPERTIES with inputs NOT near band boundaries, so operator swaps (`* → +`, `> → >=`) and boundary shifts survive. Remediation = add BOUNDARY / EXACT-VALUE tests at each band edge (verbatim-mirror) to kill the killable mutants, and classify genuine EQUIVALENT mutants (e.g. `grammar_symmetry_holds -> true` where the canonical grammar invariant always holds) with honest justification. Tracked as test-hardening follow-ups per engine; re-run delta mutation to confirm ≥80% before the milestone audit.
