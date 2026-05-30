# Iteration 9 — Cross-Engine Systems / Determinism / Integrity — FINAL VERIFICATION

Reviewer role: Senior Simulation Systems Architect. Ownership: cross-engine
integrity, deterministic composition, conservation discipline, the aggregate and
cell-grid invariants, and the record/output engine. No single science domain.

## Summary

The rewrite closes every structural gap flagged in iteration 8. Deterministic
composition is now a first-class, named third discipline alongside the aggregate and
cell-grid rules: a fixed per-tick engine evaluation order, a read-old/write-new
double-buffer discipline for all cross-engine reads, and the same rule applied one
level down for multiple civilizations (stable civ index, stable contested-cell order)
together make per-engine determinism compose into "same seed + constants → same
history, exactly." Population is now genuinely conserved through social death: the
civilization engine keeps no private death ledger and returns war, zealotry, famine,
and plague mortality to the one per-cell mortality field Life owns, with displacement
moving population as a conserved cell-to-cell flux. The social spatial quantities
(influence/control, knowledge, belief) are now per-cell area-normalized stocks moved by
conservative cell-to-cell fluxes, fully on the one grid. Technology is no longer a
dangling producer — it draws the conserved mineral/nutrient stocks, pulses the carbon/
nitrogen reservoirs, and alters biomass/albedo, all balanced on the global sum. Record
reproduce (re-run from seed+constants) and re-render (regenerate tellings from the
stored record) are distinguished and cross-checked bit-for-bit; tellings are pure views
and prose is template/grammar, not an LLM. Disease has a single owner (Life) read once
by civilizations; institutions are bounded group-level aggregates. The engine graph is
coherently coupled, with no dangling producer or consumer, no per-individual leakage in
the social engines, no hidden randomness, and conservation respected throughout. Verdict:
APPROVE.

## Status of prior findings

- **SYS8-1 / C8-P0-3 — inter-engine order + read-old/write-new (P0):** Resolved — lines
  60-82 state the fixed order (star→interior→climate→geology→life→senses/minds→science→
  belief/culture→civilizations→technology→knowledge-transfer→record) as part of the
  constants, plus a read-old/write-new discipline making every mutual coupling
  order-independent.
- **SYS8-2 / C8-P1-7 — multi-civilization resolution order (P1):** Resolved — lines 73-77
  and 608-615 require a stable civilization index and stable contested-cell order, all
  read from previous-step committed state; partition is a function of prior-step stocks,
  not iteration order.
- **SYS8-3 / C8-P0-2 — social-collapse mortality conservation (P0):** Resolved — lines
  98-104, 368-376, 648-656 make the Life per-cell mortality field the single owner;
  war/zealotry/famine/plague enter as named terms, displacement is a conserved flux,
  balanced on the global population sum; "no private death ledger" stated explicitly.
- **SYS8-4 / C8-P1-3 — territory/influence per-cell stock (P1):** Resolved — lines 599-606
  define a per-cell area-normalized influence/control stock per civilization, expansion/
  contest as conservative flux, frontiers as gradients; "two peoples touch" = grid
  adjacency in that stock.
- **SYS8-5 / C8-P1-3 — knowledge/belief spatialized (P1):** Resolved — lines 55-58,
  538-540, 573-577 carry knowledge and belief as per-cell trait-frequencies propagating
  cell-to-cell along the same contact/dispersal links as organisms, mirroring HGT.
- **SYS8-6 / C8-P2-4 — record reproduce vs re-render (P1):** Resolved — lines 714-719
  separate "seed+constants alone re-run to the identical record" from "stored record
  re-renders the tellings without re-running," with the bit-identical cross-check.
- **SYS8-7 / C8-P2-1 — institutions bounded (P2):** Resolved — lines 594-597 define an
  institution as a group-level aggregate / named distribution, never an enumerated roster;
  any promotion to individual treatment counts against the notable-figures budget.
- **SYS8-8 / C8-P1-2 — technology acts back on the world (P2):** Resolved — lines 691-697
  give technology a conserving consumer/producer side: per-cell resource draw-down,
  emissions pulsing carbon/nitrogen, land-use altering biomass/albedo, all global-sum
  balanced.
- **SYS8-9 / C8-P2-5 — disease single owner (P2):** Resolved — lines 371-376 and 644-646
  state disease is owned and computed once in Life; civilizations only read its per-cell
  mortality for the plague trigger and advance no disease of their own.

## Cross-engine dependency audit (each cross-link Present / Dangling)

- star→climate (per-cell insolation flux): **Present** (130-132).
- star XUV + gravity + dynamo→escape: **Present** (93-97, 125-129, 189-194).
- star eff-temp/spectral band→life (photoautotrophy gate, light quality): **Present**
  (119-121, 306-311).
- interior heat→tectonic regime→thermostat/resources/dynamo: **Present**, bistable
  self-reinforcing fork (165-194).
- dynamo+XUV+atm column→per-cell surface radiation dose→life viability gate: **Present**,
  "read a second time" (215-224, 289-298).
- geology per-cell nutrient stock→life GPP co-limit: **Present**, mass-closed, transported
  by sediment flux (244-251, 312-317).
- climate temp/GPP→life demography (surplus, maintenance, mortality, fecundity): **Present**
  (340-351).
- impacts/LIPs→carbon/nitrogen→climate→catastrophe selection (life): **Present**, ordering
  stated (262-271).
- body size/metabolic tempo→life demography (lifespan, generation, senescent floor):
  **Present** (319-351, 405-422).
- gravity→escape + interior + biology (one value, three layers): **Present**, reconciled
  (385-386, 414-416).
- senses→science (perceptual gate / hard bound): **Present** (470-483).
- worldview→science (group-level prior, entertainment floor, selection-weight-only):
  **Present**, bidirectional (507-514, 546-557).
- world phenomena (climate/geology/sky/chem)→science: **Present**, sky catalogue completed
  (153-162, 472-475).
- life-surplus→civilization emergence (density demoted to secondary): **Present** (581-592).
- population reservoir↔civilization (people consumed; social deaths returned): **Present** —
  was Dangling-consumer (SYS8-3); now single mortality field + conserved displacement
  (648-656).
- GPP/climate→famine collapse: **Present** (640-641).
- disease→plague collapse (single Life owner, read once): **Present** — ownership now pinned
  (371-376, 644-646).
- impacts/LIPs→disaster collapse: **Present** (642-646).
- belief ossification/dogmatism→stagnation/zealotry collapse: **Present** (559-567, 640-642).
- war collapse; fracture-from-within: **Present** (617-637).
- geology minerals→technology; body/mind→technology; science→technology: **Present**
  (666-672).
- technology→world (resource draw-down/emissions/land-use): **Present** — was Dangling-
  producer (SYS8-8); now conserving consumer/producer (691-697).
- culture/belief distance + kinship + frontier resource pressure→trade vs war: **Present**
  (617-623).
- experiment (tool/manipulator-gated, modality-bounded)→anomaly pressure: **Present**
  (497-505, 699-705).
- entrenchment vs anomaly pressure→overturn/persistence: **Present** (516-531).
- collapse→knowledge loss (intact/corrupt/myth)→successor worldview: **Present**, loop
  closed (685-698, 559-560).
- influence/knowledge/belief as per-cell stock + cell-to-cell flux: **Present** — was
  Partial (SYS8-4/5); now spatialized (55-58, 599-606).
- everything→record; record→tellings as pure views; seed+constants→reproduce vs re-render:
  **Present**, semantics distinguished (701-719).

No dangling producer (output nobody consumes) or dangling consumer (input nothing
produces) remains.

## Determinism / aggregate / cell-grid / conservation / record checklist

- [x] Lower-half determinism preserved (disease, catastrophe, dispersal deterministic; "no
  new randomness").
- [x] Fixed per-tick inter-engine evaluation order stated and made part of the constants
  (66-69).
- [x] Read-old/write-new discipline stated for all cross-engine couplings; mutual couplings
  order-independent within a step (70-82).
- [x] Multi-civilization + contested-cell resolution canonical (stable civ index, stable
  cell order, prior-step committed reads) (73-77, 608-615).
- [x] No hidden randomness introduced by the upper half (deterministic functions of named
  state + worldview prior + entrenchment, all from previous-step committed state).
- [x] Aggregate invariant held: knowledge/belief/dogmatism/cohesion/complexity as
  group-level trait-frequencies; institutions bounded as aggregates; mind type a
  group-level attribute (450-452, 594-597, 533-540).
- [x] Notable figures / notable leaders bounded; no back-door to individual tracking
  (24-27, 596-597, 659-661).
- [x] Cell-grid invariant: influence/control, knowledge, belief are per-cell
  area-normalized stocks moved by conservative cell-to-cell fluxes, cell-count-independent
  (55-58, 599-606).
- [x] No per-individual leakage in the social engines (institutions, models, beliefs,
  influence all aggregate/per-cell).
- [x] Conservation: all social mortality flows through the one Life population/cohort
  reservoir; displacement is a conserved flux; nothing off-book (98-104, 648-656).
- [x] Conservation: technology's resource use tied to per-cell mineral/nutrient reservoir
  draw-down and carbon/nitrogen pulse, global-sum balanced (691-697).
- [x] Record canonical; tellings declared views; prose template/grammar, explicitly not an
  LLM (701-717).
- [x] Record reproduce (re-run from seed+constants) vs re-render (regenerate tellings from
  stored record) distinguished, both exact, bit-identical cross-check (714-719).

## Remaining findings

None. No remaining dangling link, determinism hazard, or invariant violation at the
qualitative/conceptual bar. The engine graph is coherently coupled and deterministic.
