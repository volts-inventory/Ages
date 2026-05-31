# Sanity-Recheck — Cross-Engine Systems / Determinism Regression Pass

Reviewer role: Simulation Systems Architect (same scope as iter-9: cross-engine
integrity, deterministic composition, conservation, aggregate and cell-grid
invariants). Subject: the five SANITY-CHECK fixes (A science data model, B tech on
the knowledge graph, C outcome-distribution mechanism, D multi-rate stepping,
E determinism scoping) checked for regressions against the iter-9 APPROVE baseline.

## Bottom line

No regression. The five fixes are mutually coherent and each is written *as an
extension of* the two composition disciplines I previously approved rather than a
replacement for them: multi-rate stepping explicitly re-applies the fixed
inter-engine order and read-old/write-new recursively within sub-steps and still
treats each macro-step as one committed transition; the coordinate-addressed RNG is
named as "the natural completion of read-old/write-new extended to randomness," so
no engine assumes a global stream; the new soft-gate and seed-prior draws are
explicitly routed through that same coordinate-addressed RNG with "no new global
randomness"; conservation is re-derived to be invariant to step size via
integrated paired debit/credit plus a step-shrink (never clamp) admissibility rule;
and the science knowledge graph remains a per-cell area-normalized stock spreading
by conservative cell-to-cell flux with every dimension capped, introducing no
per-individual tracking and no new dangling producer or consumer. The graph still
composes deterministically, conserves on the global sum, and respects the aggregate
and cell-grid invariants.

## Regression checklist

- **Stepping composition (D):** Pass — macro-step is one ordered committed transition
  the record/conservation check sees (111-113); fixed order + read-old/write-new
  apply at the macro boundary and recursively inside fine sub-steps "exactly as they
  already nest one level down" (121-123); slow state legitimately held constant
  across sub-steps (118-121), so no engine reads another's half-updated state at any
  rate tier. Composes with the previously-approved order and double-buffer.
- **Coordinate-addressed RNG (E):** Pass — stateless generator keyed by address tuple
  (seed, version, tick/sub-step, engine, cell/civ, purpose-tag); no shared global
  mutable stream (140-145); adding/removing/reordering a draw in one engine perturbs
  no other engine. No engine left assuming a global stream.
- **Soft-gate + seed draws (C):** Pass — primitive seed-prior draws are deterministic
  quantile-addressing at fixed coordinates (62-64); per-event soft-hazard draws are
  seed-addressed by event identity (world, gate, cell-cluster, epoch) and fixed at
  seed time (66-75), realized against deterministic accumulation — same RNG
  discipline as E, "no new global randomness and no order-dependence." Draws gate
  hazards only; they neither create/destroy reservoir mass nor touch the aggregate
  rule.
- **Knowledge-graph cell-grid consistency (A/B):** Pass — observations and the
  hypothesis knowledge graph are held as a per-cell group-level knowledge stock that
  spreads cell-to-cell along the same contact/dispersal links as HGT (637-638,
  657-667, 740-745); bounded channel count, rolling summary, arity, candidates/step,
  live-hypothesis cap, and graph depth keep cost flat and "do not grow with deep
  time" (676-688) — caps bound state size, they do not introduce per-individual
  tracking. Cell-grid invariant intact.
- **Conservation (C/D/B):** Pass — over a coarse step each flux is integrated over the
  longer interval and the paired debit/credit uses that same integrated amount, so
  the global sum closes regardless of step size (182-186); overshoot is handled by a
  step-admissibility condition that *shrinks the step rather than clamps state*
  (187-192); the tolerance check stays a read-only validation assertion that may
  never rescale/redistribute (189-193). Technology's world-action fluxes
  (resource draw-down, carbon/nitrogen emission pulse, land-use biomass/albedo) are
  each drawn from a named reservoir and balanced on the global sum (893-899). No new
  off-book term.
- **No new dangling producer/consumer:** Pass — every new producer has a consumer and
  vice versa: seed-prior primitives → internal-consistency derivations; soft-gate
  draws ← coordinate RNG, consumed by abiogenesis/complexity/focal/mind gates;
  observation channels ← (senses+instruments)×realized phenomena → hypothesis search →
  per-cell knowledge graph → technology, collapse-fossilization, successor worldview;
  derived/published channels are consumed only by the search that publishes them.
  Epoch classifier consumes committed aggregates and produces the step schedule the
  record replays. No half-wired link added.

## Findings

None. The sanity-check batch preserves the cross-engine coupling, deterministic
composition, conservation discipline, and the aggregate and cell-grid invariants
approved in iter-9. Each new mechanism was authored against the existing disciplines
rather than alongside them.
