# Sanity Final — Whole-Document Unification Audit

*Simulation-systems-architect final pass over `REQUIREMENTS.md` (1098 lines). Lens: is this ONE
coherent simulator, or a patchwork accumulated across many edit loops? Not re-litigating settled
science — checking that the cross-cutting disciplines hold uniformly, terminology is consistent,
data-flow has single owners, no stale prose survives a later fix, and the vision/non-goals match
the body.*

## Bottom line

Ages reads as one unified simulator, not a patchwork. The four cross-cutting disciplines —
aggregate-only bookkeeping, the equal-area cell grid, conservation via named reservoirs/fluxes/
terminal sinks with read-only global-sum validation, and the composite determinism stack
(per-build scope, coordinate-addressed RNG, fixed inter-engine order + read-old/write-new,
multi-rate epoch stepping, canonical loop order) — are stated once in "How it's modeled" /
"Conservation & contingency" and then visibly re-invoked, by name and by cross-reference, in every
downstream engine including the entire social upper half (science, belief, civilizations,
technology, knowledge-transfer). Terminology is used consistently throughout: one surface-gravity
value drives escape, interior, and biology; "viability window," "per-cell mortality field," "energy
surplus," "knowledge graph / relation-types," and "thermal regime vs temperature" each carry a
single stable meaning. Cross-engine data-flow has single owners with explicit producer→consumer
chains and no duplicate ownership: disease is owned and computed once in Life and only *read* by
Civilizations; the population reservoir is the single owner and sink of all death; surface radiation
dose is produced by Climate and read a second time by Life. The known stale-prose hazards have all
been cleaned: every "bit-identical" claim is scoped to per-build/same-machine (absolute
cross-machine is explicitly disclaimed), every decisive fork is a soft time-integrated hazard (no
residual hard pass/fail thresholds for forks), and the technology foundations are reframed as
after-the-fact labels over discovered subgraphs rather than an authored menu. The vision and
non-goals still match the body. I found no serious or minor contradictions — only a couple of
trivial wording observations that are not defects.

## Checklist — the 5 unification areas

| # | Area | Verdict | One-line |
|---|------|---------|----------|
| 1 | Consistent invariants across all engines | **Unified** | Aggregate / cell-grid / conservation / determinism are each stated once and then re-invoked by name in every engine, including the full social upper half (87-88, 184-197, 808-811, 853-861); no engine silently opts out. |
| 2 | No contradictions across edits (terminology) | **Unified** | One gravity value (505, 549-551), viability window, per-cell mortality field, energy surplus, knowledge-graph/relation-types, temperature vs thermal regime all used with a single stable meaning; no section asserts what another denies. |
| 3 | One coherent data-flow (single owners) | **Unified** | Disease owned by Life, read by Civ (490-494, 849-851); population reservoir single owner/sink of all death (195-197, 853-861); radiation dose produced by Climate, read by Life (329-335, 409-410). No dangling producers/consumers, no duplicate ownership. |
| 4 | No orphaned / stale prose | **Unified** | No absolute cross-machine "bit-identical" left (158-164, 991, 1094 all scoped); no surviving hard fork-gate (66, 389, 500, 538 all soft); no authored foundation menu (888-905 reframed as after-the-fact labels). |
| 5 | Vision & non-goals match body | **Unified** | No AI/LLM (prose from templates, 975-977, 1083-1084), no network, terminal-only, one planet/one species, qualitative scale, determinism — each non-goal (1081-1098) is honored in the body it governs. |

## Inconsistencies / stale prose found

None at serious or minor severity. The following are trivial observations, recorded for honesty; none
is a contradiction or a defect.

- **TRIVIAL — descriptive qualifiers on the one mortality field.** The single per-cell mortality
  field is sometimes named with an inline qualifier — "environment-and-trait mortality field"
  (450, 457), "catastrophe mortality field" (480) — before the canonical statement that it "sums
  environmental, disease, senescent, and catastrophe losses" (486-487, 856). These are descriptors of
  the same one field, not competing fields, and the single-owner statement (490, 853-861) removes any
  ambiguity. No action needed; could be tightened to one phrase if desired.

- **TRIVIAL — two distinct legitimate uses of the word "hard."** "Hard" appears for the conservation
  *constraint* (180-181), the perceptual *gate* as a hard epistemic bound (617), and is explicitly
  *denied* for every decisive *fork* (66, 245, 389). These are three different referents, all correct;
  a reader skimming for "hard gate" stale prose will see line 617 and must confirm it is the
  perceptual gate (an intended permanent blind-spot bound), not a resurrected fork threshold. It is the
  former. No action needed.

- **TRIVIAL — engine count.** CONVERGENCE.md calls it a "twelve-engine" / "twelve-engine simulation";
  the fixed per-tick order lists star, interior, climate, geology, life, senses-and-minds, science,
  belief-and-culture, civilizations, technology, knowledge-transfer, record = 12 entries (96-99).
  Consistent; noted only because the doc never states the count "12" in prose, so the ordering list is
  the sole source of truth for it.

## Cross-check on the prior sanity-final residuals

- The emergence-census review's one flagged minor risk — a missing **complex-life-without-minds**
  census row — has been closed: it now appears as its own named outcome class with its own target band
  (1004-1006).
- The science-tools review's residual — an authored foundation enum reintroducible in isolation — is
  closed: foundations are a graph-node gate with after-the-fact templated labels (880-905).

Both prior PASS residuals are resolved in the body; nothing was left dangling between the sub-reviews
and the unified whole.

---

**UNIFIED: YES** — one coherent simulator; invariants applied uniformly, single-owner data-flow,
no contradictions, no stale prose; only trivial wording observations remain.
