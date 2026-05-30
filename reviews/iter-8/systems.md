# Iteration 8 — Cross-Engine Systems / Determinism / Integrity Review

Reviewer role: Senior Simulation Systems Architect. Ownership: cross-engine
integrity, determinism, conservation discipline, the aggregate and cell-grid
invariants, and the record/output engine. No single science domain.

## Summary

Audited as one coupled system, the six new upper-half engines (science/discovery,
belief & culture, civilizations, technology, knowledge transfer, and the record)
are conceptually strong and most headline cross-links the brief demands are
present and correctly directed: senses→science (perceptual bound), worldview→science
(bias), world-phenomena→science, life-density→civilization-emergence, the five
collapse channels (famine, war, stagnation/zealotry, plague, disaster), geology-
minerals→technology, body/mind→technology, science→technology, culture-distance→
trade/war, fracture-from-within, and collapse→knowledge-loss→myth→successor-worldview.
The record is correctly declared the canonical product, the tellings (written
history, live view, prose) are explicitly views over it, and the prose is explicitly
template/grammar-based and not an LLM — consistent with the no-AI non-goal. However
the system is **not yet coherently coupled end to end**. Three structural gaps block
a true run: (1) the new engines repeatedly assert "deterministic" but the document
never states an **inter-engine evaluation order or read-old/write-new discipline**,
and multi-civilization pairwise contact has no canonical resolution order — per-engine
determinism does not compose into system determinism without a fixed schedule; (2)
civilizations consume the Life population stock and kill people through war/zealotry/
famine/plague/disaster, but **collapse mortality is never wired back into the conserved
population/cohort reservoir**, leaving a conservation hole and a dangling consumer; and
(3) territory, influence, and knowledge/belief spread are asserted as "cell-to-cell
fluxes" or "between groups" without a named **per-cell stock** they are fluxes of, so
the cell-grid invariant the lower half enforces for heat/sediment/nutrient is dropped
in the social layer. The record's exact-replay claim also **conflates "reproduce from
seed+constants" with "re-render from the stored log,"** which makes determinism
unauditable, and "institutions" are introduced as entities without the cardinality
bound that disciplines "notable figures." These are conceptual coupling gaps, not
rewrites. Verdict: CHANGES_REQUESTED.

## Cross-engine dependency audit

Each link rated Present / Partial / Missing / Dangling, one line.

- star→climate (per-cell insolation flux): **Present** — explicit "handoff from astronomy to climate."
- star XUV + gravity + dynamo→escape: **Present** — three co-modulators, all reading the same conserved reservoirs.
- star eff-temp / spectral band→life (photoautotrophy gate + light quality): **Present**.
- interior heat→tectonic regime→thermostat / resources / dynamo: **Present** — bistable self-reinforcing fork.
- dynamo + XUV + atm column→per-cell surface radiation dose→life viability gate: **Present** — "read a second time" at the surface.
- geology per-cell nutrient stock→life GPP co-limit: **Present** — mass-closed, transported by sediment flux.
- climate temp / GPP→life demography (surplus, maintenance, mortality, fecundity): **Present**.
- impacts/LIPs→carbon/nitrogen reservoirs→climate→catastrophe selection (life): **Present** — ordering ("only after the grid and volatile budget have shifted") stated.
- body size / metabolic tempo (senses&minds)→life demography (lifespan, generation time, senescent floor): **Present**.
- gravity→escape + interior + biology (one value, three layers): **Present** — explicitly reconciled.
- senses→science (perceptual bound on the knowable): **Present** — "hard-bounded by what it can perceive."
- worldview→science (hypothesis bias): **Present** — worldview "biases the science engine above."
- world phenomena (climate/geology/sky/chem)→science (what there is to explain): **Present**.
- life-density→civilization emergence: **Present** — "density presses against carrying capacity built from GPP and nutrient."
- **population reservoir↔civilization (the conserved people a civ is made of, and the deaths it produces): Dangling-consumer** — civ reads density but collapse mortality (esp. war/zealotry) is never returned to the conserved cohort balance (SYS8-3).
- GPP/climate→famine collapse: **Present** — "when a cell's energy surplus and GPP fail."
- disease→plague collapse: **Present** but **ownership unpinned** — "the same density-dependent disease process that runs through Life," yet no single-owner statement (SYS8-9).
- impacts/LIPs→disaster collapse: **Present** — "when an impact or LIP reshapes their cells."
- belief ossification→stagnation/zealotry collapse: **Present**.
- war collapse: **Present**; fracture-from-within (cohesion loss / doctrinal split): **Present**.
- geology minerals→technology: **Present** — "what its world offers."
- body plan / manipulators / mind type→technology: **Present** — "what its body can build."
- science→technology: **Present** — "what it understands."
- culture/belief distance + kinship→trade vs war: **Present** — load-bearing, named in Belief and Civilizations.
- collapse→knowledge loss (imperfect inheritance, corruption, intact remnant): **Present**.
- knowledge loss→myth/folklore→successor worldview: **Present** — "seeding the next civilization's worldview."
- **technology→world (consumes minerals? perturbs climate/mortality?): Missing/Dangling-producer** — never stated whether tech acts back; if purely descriptive, say so; if it acts, its conservation discipline is unspecified (SYS8-8).
- **territory / influence as per-cell stock + flux: Partial** — declared "cell-to-cell fluxes" and "a set of cells," but no area-normalized per-cell control stock named (SYS8-4).
- **knowledge / belief spread across the grid: Partial** — carried as group/institution trait-frequencies (correct for aggregate) but never spatialized as per-cell stock + cell-to-cell flux, unlike HGT in Life (SYS8-5).
- everything→record: **Present** — "every stock and flux, every discovery and war and collapse."
- record→tellings (written history / live view / prose) as pure views: **Present**.
- seed+constants header→reproduce/re-render: **Present in claim** but **semantics conflated** (SYS8-6).

## Determinism / aggregate / cell-grid / conservation / record checklist

- [x] Lower-half determinism preserved (disease, catastrophe, dispersal stated deterministic; "no new randomness").
- [~] Upper-half engines each *assert* determinism (science, belief, civ, knowledge all say "deterministically").
- [ ] **Inter-engine update order for the new engines is unspecified** — no evaluation order, no read-old/write-new discipline for the mutual couplings (worldview↔science, culture-distance↔contact, disease↔plague).
- [ ] **Multi-civilization pairwise resolution order unspecified** — "side by side as rivals" implies N civs and many contested cells per step; resolution/flux order is a classic determinism hazard, unpinned.
- [x] No hidden randomness explicitly introduced by the upper half (no RNG beyond the seed).
- [~] Aggregate invariant mostly held (knowledge/belief/tech as group/trait-frequency); **"institutions" named as entities without a cardinality bound**.
- [x] Notable figures / notable leaders correctly bounded and flagged as the narrow exception.
- [~] Cell-grid invariant: territory/influence called fluxes but lack a named per-cell stock; knowledge/belief spread not expressed as per-cell stock + flux.
- [ ] **Conservation: social collapse mortality (war, zealotry, and displacement) not stated to flow through the conserved population/cohort reservoir** that Life maintains.
- [ ] **Conservation: technology's resource use (if any) not tied to the per-cell mineral reservoir** as a draw-down/sink.
- [x] Record declared canonical; tellings declared views over it.
- [x] Prose explicitly template/grammar, explicitly not LLM, consistent with the no-AI non-goal.
- [ ] **Record exact-replay semantics ambiguous** — "reproduce or re-render from the record + header" conflates re-running from seed+constants with replaying the stored log.

## Findings

### SYS8-1 — Inter-engine update ordering / mutual-read sequencing for the upper half is unspecified (P0)

**Issue.** Each upper engine declares itself deterministic ("the same world and seed
reach the same discoveries, the same errors, the same overturnings"), but the document
never states the **order in which the upper engines update within a step**, nor a
read-old/write-new (double-buffer) discipline for the mutual couplings. worldview→science
is a feedback (worldview biases science; science success/failure then drifts worldview);
culture-distance governs contact outcomes that themselves alter culture; plague reads the
same disease state Life is mutating. A "deterministic function of inputs" is only
deterministic if the inputs are read at a defined point in a defined order.

**Why it matters.** Per-engine determinism does not compose into system determinism
without a fixed schedule. With unspecified order, two faithful implementations of "same
seed + constants" can produce different histories — exactly what the foundational
determinism rule forbids. This is the single largest threat to "same seed → same history,
exactly" introduced by the new engines, and it also makes the record's reproduction claim
(SYS8-6) unverifiable.

**Fix.** State, in the scope/determinism discipline, a **fixed per-step engine evaluation
order** spanning star→interior→climate→geology→life→senses/minds→science→culture→civili-
zations→technology→knowledge-transfer→record, and require that cross-engine reads within a
step consume the **previous step's committed state** (read-old/write-new), so mutual
couplings are order-independent. Name the producer→consumer handoffs as committed-state
reads, not live mid-step reads.

### SYS8-2 — Multi-civilization resolution order is a determinism and conservation hazard (P1)

**Issue.** Civilizations may exist "side by side as rivals sharing a world," and contact
between any two is resolved by cultural/belief distance and kinship into trade or war.
With multiple civilizations and many pairwise encounters per step, the **order of
resolving those encounters** — and the order of applying territory/influence flux into
contested cells — is unspecified. Whichever civ is processed first can claim a contested
cell first.

**Why it matters.** Iteration order over an unordered set is the textbook source of
non-determinism in aggregate sims. Even with a fixed seed, an unordered loop over civs or
over contested cells yields histories that are seed-stable but implementation-unstable,
and can silently double-count or drop the conserved territory/population it moves.

**Fix.** Require a **canonical deterministic ordering** of civilizations and of contested-
cell resolutions (a stable civ index and stable cell index), and resolve all pairwise
contact and flux simultaneously from previous-step committed state per SYS8-1 — as part of
the same cell-grid flux discipline already used for sediment/nutrient/heat.

### SYS8-3 — Population reservoir is a dangling consumer for the social collapse channels (P0)

**Issue.** Civilizations "arise where density presses against carrying capacity" — they
consume the Life population state — and they collapse via famine, plague, war, disaster,
and stagnation/zealotry. The document never states that the **deaths from social collapse
flow back through the conserved population/cohort bookkeeping** (mortality field, cohort
balance, reservoirs) that Life defines so carefully. Famine, plague, and disaster point at
Life/Climate/Geology processes, but **war and zealotry mortality, and any population
displacement, have no producer link into demography**. The civilization engine reads
population but its lethal outputs are not wired back into the conserved stock.

**Why it matters.** Conservation is declared a hard constraint enforced on the global sum
each step. If a civilization can lose a war or ossify and die, and that mortality is not a
named flux/sink on the population reservoir, population is either destroyed without
accounting or not destroyed at all (people "die" in the narrative while the demographic
stock is untouched). Either breaks conservation and decouples the social story from the
biosphere it is meant to be a chapter of.

**Fix.** State that civilization-level collapse and conflict act as **mortality fluxes on
the same per-cell cohort/population reservoir Life maintains** — war and zealotry as
additional terms in the per-cell mortality field; famine via the existing energy-surplus
collapse; plague via the existing disease process; disaster via the existing catastrophe
field — and that displacement moves population as a **cell-to-cell flux**, all conserved on
the global sum. Restore the population→civilization→population loop.

### SYS8-4 — Territory and influence lack a named per-cell stock (P1)

**Issue.** The cell-grid invariant requires every spatial process to be a per-cell
area-based **stock** plus cell-to-cell **fluxes**. Civilizations hold "territory as a set
of cells" and "territory and influence move as cell-to-cell fluxes," but no per-cell
**influence/control stock** is named for those fluxes to be fluxes *of*. "A set of cells"
reads as binary membership, not the area-normalized stock the rest of the doc uses for
heat, sediment, nutrient, and biomass.

**Why it matters.** Without a per-cell influence stock, frontier advance/recede cannot be
expressed consistently with the grid discipline (which guarantees results independent of
cell count), and contested cells cannot be partitioned between rivals. This is the same
defect the lower half already resolved for every other transported quantity.

**Fix.** Define a **per-cell influence/control stock** (area-normalized, per civilization),
with expansion and contest expressed as conservative cell-to-cell influence flux, exactly
mirroring sediment/nutrient transport. Frontiers become gradients in that stock.

### SYS8-5 — Knowledge / belief spread is not expressed as per-cell stock + flux (P1)

**Issue.** Knowledge transfer across the ages, and culture distance between adjacent
peoples, are carried at "group and institution level" as trait-frequencies — correct for
the aggregate invariant — but the **spatial** expression is absent. The brief requires
"knowledge spread" as per-cell stocks and cell-to-cell fluxes consistent with the rest of
the doc, and the document never spatializes how knowledge or belief propagates across the
grid. Horizontal gene transfer in Life *is* spatialized as cross-population trait-frequency
exchange along dispersal links; its cultural analogue is not. "Two peoples touch"
presupposes a grid adjacency that is never tied to the grid.

**Why it matters.** If knowledge and belief diffusion are aspatial while territory,
disease, and dispersal are per-cell fluxes, the social layer silently leaves the cell grid
and the "grid is the world's only geography" claim breaks for the upper half. Contact
outcomes (trade/war) that depend on who-touches-whom then have no grid-anchored definition.

**Fix.** State that group-level knowledge/belief trait-frequencies are carried **per cell
(or per-territory) and propagate as cell-to-cell fluxes along the same contact and
dispersal links** that carry organisms and influence, mirroring HGT in Life, and tie "two
peoples touch" to grid adjacency in the influence stock of SYS8-4.

### SYS8-6 — Record "reproduce" vs "re-render" semantics are conflated (P1)

**Issue.** The record section says "the record together with its header — the seed and the
constants — is sufficient to reproduce or re-render the entire story." But the record is
also "a faithful record of everything that happened … every stock and flux," i.e. a large
log produced *during* the run. "Reproduce from seed+constants" and "re-render from the
stored record" are two different guarantees: the first re-runs the simulation (needing only
the header; the stored log is then redundant), the second replays a stored artifact
(needing the full record, not just the header).

**Why it matters.** The canonical-product claim is load-bearing for determinism. If replay
quietly depends on the stored log rather than re-running from seed+constants, the
determinism guarantee is only as good as the serialization, and a divergence between
"re-run" and "stored log" would go undetected. Distinguishing the two is what makes
determinism *auditable* — and ties directly to SYS8-1, which the reproduction path relies
on.

**Fix.** Distinguish the two explicitly: **seed + constants alone re-run the simulation to
the identical record** (the strong determinism guarantee and canonical reproduction path),
while the **stored record enables fast re-rendering of the tellings without re-running**.
State that a stored record must be bit-identical to the one produced by re-running from its
header, making determinism checkable.

### SYS8-7 — "Institutions" introduced as entities without a cardinality bound (P2)

**Issue.** The aggregate rule bounds individual treatment to a small "notable figures"
cast. Knowledge and belief are correctly carried at "group and institution level" as
trait-frequencies, and notable *leaders* are flagged as the bounded exception — but
"institutions" (schools, orders) are named as things a civilization *holds* and are never
bounded or defined as group-level aggregates rather than enumerated entities.

**Why it matters.** The aggregate invariant is "populations/cohorts/trait-frequencies as
the unit; individuals untracked except a bounded set." An unbounded roster of named
institutions is a back-door to individual-like tracking and undermines the same scaling
discipline the cohort model protects.

**Fix.** State that an "institution" is a **group-level aggregate / trait-frequency holder**
(a named distribution, not an enumerated entity), and that any institution or leader
promoted to individual treatment falls under — and counts against — the same **bounded
notable-figures budget**.

### SYS8-8 — Technology is a near-dangling producer: no stated action back on the world (P2)

**Issue.** Technology is produced from science + body/mind + minerals, and its "character"
is named in the record. But the document never states whether technology **consumes the
per-cell mineral reservoir, perturbs climate, or alters mortality / carrying capacity**. As
written it is an output that only feeds the record (a dangling producer), or it acts back
on the world through paths whose conservation discipline is unspecified.

**Why it matters.** If technology is purely descriptive, the science→tech chain adds no
system coupling and the "what its world offers" mineral input is consumed with no sink. If
it does act back (extraction, environmental change), it must obey the reservoir/flux/sink
discipline like every other agent or it becomes a conservation hole. Any world-altering
technology must also respect the non-collapse requirement — it must not privilege a
fire-and-industry arc, which the Tools section already guards.

**Fix.** State technology's **consumer side** explicitly: either (a) it is descriptive and
feeds only the record (acceptable, but say so), or (b) it draws the per-cell mineral stock
as a conserved draw-down and may perturb named climate/biosphere reservoirs through proper
fluxes and sinks. Name the technology→world producer→consumer link accordingly.

### SYS8-9 — Disease/plague is read by two engines with no single owner stated (P2)

**Issue.** The density-dependent disease process is defined under Life, and plague-collapse
under Civilizations is "the same density-dependent disease process that runs through Life."
Good intent — but it is now read/acted-on by both Life (per-cell epidemics) and
Civilizations (plague collapse), and the document never states that it has a **single
producer** whose output both consume, versus two engines each independently advancing
disease.

**Why it matters.** If both engines independently advance disease state, mortality is
applied twice or in an order-dependent way, breaking conservation (SYS8-3) and determinism
(SYS8-1). The intent is clearly one process read twice, but it must be stated.

**Fix.** State that disease is a **single Life-owned per-cell process**; the civilization
engine **reads** its per-cell mortality output as the plague-collapse trigger and applies no
separate mortality — mirroring how the surface radiation dose is produced by climate and
"read a second time" by biology.

## Producer/consumer ledger of remaining concerns (one line each)

- population reservoir: produced by Life — consumed by civ emergence; **collapse mortality not returned** (SYS8-3).
- territory/influence: declared a flux — **no per-cell stock producer** (SYS8-4).
- knowledge/belief diffusion: produced as trait-frequency — **not spatialized to the grid** (SYS8-5).
- technology: produced from science/body/minerals — **consumer/world-action side missing** (SYS8-8).
- disease state: produced by Life — **ownership for the plague-collapse read not pinned** (SYS8-9).
- upper-engine schedule: **no producer of a fixed evaluation order / mutual-read discipline** (SYS8-1, SYS8-2).
- record replay: **reproduce-from-header vs re-render-from-log not distinguished** (SYS8-6).
- institutions: named as entities — **no cardinality bound vs notable figures** (SYS8-7).
