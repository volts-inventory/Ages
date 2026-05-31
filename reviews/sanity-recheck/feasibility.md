# Feasibility / Sanity Re-check — Ages_V2 Simulator

Scope: re-verifying the two top runnability risks from the prior sanity check
(`reviews/sanity-check/feasibility.md`) against the revised `REQUIREMENTS.md` and the conceptual
fixes in `reviews/fix-structural/timestepping-determinism.md` and `science-data-model.md`. The
question is narrow: is the simulator now plausibly runnable in sane wall-clock across deep time
*without skipping content*, and does anything still hide an unbounded cost.

## Bottom line

Both top risks are now closed. The revision specifies a genuine multi-rate, epoch-aware stepping
scheme on a single master clock — slow engines (stellar/interior/tectonics/dynamo) take coarse
macro-steps, intermediate engines (climate/surface) sub-step only when life or civilizations exist,
and fast engines (populations/disease/science/belief/civilizations) nest fine sub-steps strictly
inside the macro-step — driven by an epoch classifier over committed state
(sterile-quiescent / biospheric / civilizational / catastrophe-active) so sterile deep time
fast-forwards while interesting and tipping epochs are forced to fine resolution. Crucially the
fast-forward is *content-preserving by construction*: the exact conditions that constitute
interesting content (live fast entities, open catastrophes, tipping crossings, reservoir overshoot)
are precisely the admissibility conditions that forbid a coarse step, so deep time is skipped only
where, by definition, nothing happens. The scheme stays deterministic (step size is a pure function
of committed state plus versioned constants with hysteresis, never wall-clock or load — so the step
schedule is itself a reproducible artifact) and conserving (fluxes integrated over the interval as
paired debit/credit, closing the global sum exactly regardless of step size; overshoot shrinks the
step rather than clamping state). The science engine now has explicit stated caps on every blow-up
dimension — channels, arity, candidates-per-step, live hypotheses, graph depth/out-degree — and,
the load-bearing one for deep time, a bounded rolling observation summary per channel that does not
grow with elapsed time. Net per-step cost is flat and linear in cells. I find no remaining hidden
unbounded cost in the two areas I flagged.

## Checklist

| Item | Status | Note |
|---|---|---|
| Multi-rate / epoch stepping | **Resolved** | Single master clock; slow/intermediate/fast rate classes mapped to named engines; epoch classifier (sterile-quiescent/biospheric/civilizational/catastrophe-active) over committed state picks step size; sterile spans coarse, active/tipping spans fine. Spec lines ~109–138. |
| Determinism of stepping | **Resolved** | (Δt_macro, N_sub) is a pure function of committed state + versioned constants with hysteresis bands, never wall-clock/load; classifier uses stable thresholds; fixed engine order + read-old/write-new apply at macro boundary and recursively in sub-steps; schedule replayable from header. Spec lines ~131–138, 109–123. |
| Conservation under coarse steps | **Resolved** | Flux integrated over the interval, paired debit/credit uses the same integrated amount → global sum closes exactly regardless of step size; step-admissibility shrinks the step rather than clamping when an integrated draw would drive a reservoir negative or jump a tipping threshold; tolerance check stays read-only validation, never renormalizes. Spec lines ~181–197, 134–138. |
| Science cost caps | **Resolved** | Stated caps on channels, arity, candidates-per-step, live hypotheses (LRU-evict lowest-scoring), graph depth/out-degree; bounded rolling observation summaries (fixed budget per channel) that do not grow with deep time; graph-locality keeps generation flat. Spec lines ~633–688. |

## Remaining risks

Nothing in the two areas I owned is left unmitigated. For completeness, the residual items below are
minor and do not threaten runnability or hide unbounded cost:

- **Other entity-growth dimensions (out of my two flagged risks, but worth a glance).** Prior risk #3
  (branching populations / distinct lineages / per-cell knowledge nodes) is mitigated by the
  fixed-dimension trait-frequency framing and the explicit knowledge-node cap; the population/lineage
  representation reads as fixed-dimension trait-frequency vectors throughout (Life, branching "as
  branching populations" with trait-frequency exchange), so it is bounded, though the spec still does
  not state a single hard integer cap on simultaneously-distinct lineages as bluntly as it caps
  knowledge nodes. Not a blocker; the representation is the bounding mechanism.

- **Coarse-step accuracy vs. determinism, not cost.** Step size is admissibility-bounded for
  positivity and tipping crossings, which protects conservation and content. It does not promise that
  a coarse macro-step reproduces the *fine-stepped trajectory* to any numerical tolerance on
  near-linear quiescent spans — the claim is only "same committed trajectory to within
  conservation/FP tolerance." That is acceptable for a qualitative planetary-scale sim and is
  internally consistent (the run is defined by its own schedule, which is itself deterministic), but
  it means "coarse == fine" is an asserted near-linearity assumption, not a proven bound. This is a
  fidelity nuance, not a runnability or unbounded-cost risk.

- **Record/output volume over deep time** was prior risk #5 (manageable) and is further helped by
  fast-forward producing event-sparse dead aeons; still worth an explicit "persisted record is
  event/keyframe-based, not dense per-step" statement, but it is outside the two risks under re-check
  and does not gate runnability.

## Verdict

The simulator is now plausibly runnable in sane wall-clock across deep time without skipping content,
and I find no hidden unbounded cost in the multi-rate stepping or the science search. The two risks I
escalated as my top unmitigated concerns are closed by explicit, deterministic, conservation-safe
mechanisms. **SANITY: PASS.**
