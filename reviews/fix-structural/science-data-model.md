# The Hypothesis / Knowledge Data Model

*A conceptual design for an emergent, world-bounded, LLM-free discovery engine in Ages.*

Audience: the rewrite agent who will fold this into `REQUIREMENTS.md` ("The science — discovery and being wrong" and "Tools and the shape of progress"), and any future implementer. This is a **conceptual** design: it names the kinds of things, their relationships, and the bounds on them, precisely enough to build, without committing to code, formulas, or literal data structures. Its sole job is to close the gap the red-team named as borderline-fatal: the science engine specifies a *control loop* (observe → hypothesize → test → confirm → overturn) but never says **what a hypothesis is as a representable object**. Everything here exists to make that object real, computable from the world's own quantities, and unable to cheat.

---

## The core idea, in three sentences

A **hypothesis is a candidate relation among observed variables**, where a variable is a sense-filtered, instrument-mediated *reading* of a real per-cell or temporal quantity the world already computes, and a relation is one entry from a small, **authored grammar of relation-types** (monotonic, inverse, proportional, threshold, periodic, conserved, causal-precedence, and a few more) with the specific variables it links and a handful of *qualitative* fitted parameters. Because the grammar is fixed and tiny but the *variables* are whatever a particular lineage's senses-crossed-with-world actually deliver, the **space of discoverable ideas is emergent and world-dependent while the only authored thing is the grammar of relating, never the relations themselves** — there is no catalog of laws to rediscover. Hypotheses **compose into a per-cell knowledge graph** (a "wave" account literally cannot be formed until a "periodicity" node it depends on exists), the engine **tests/scores/confirms/overturns** these graph nodes using only observations and a complexity penalty, and the whole search is a deterministic function of held observations, the worldview prior, and seed-addressed tie-breaks — so a different sense or a different world yields genuinely different knowledge, and technology is just the capabilities those graph nodes unlock crossed with what the body can manipulate and the world can supply.

---

## Definitions

These are the nouns of the model. Each is given as: what it *is*, what it is *made of*, what it may *not* do, and how it is *bounded*.

### 1. Quantity (truth-side; never touched by the model)

A **quantity** is a true per-cell or temporal value the lower-half engines already compute: temperature, insolation, pressure, a volatile stock, tidal phase, orbital phase, a population density, a nutrient stock, a surface radiation dose, and so on. Quantities are the **simulation's private ground truth**. They live entirely on the truth side of the model–truth separation. The knowledge engine **never reads a quantity**. It is named here only so that the next definition can be tied to it by a stated, lossy mapping — and so that an auditor can confirm the mapping is the *only* bridge.

### 2. Observation (the perceptual gate's output; the only thing the model ever sees)

An **observation** is a single derived reading produced by passing a quantity (or a simple, world-computed combination of quantities — e.g. a difference between two cells, a value at a phase of a cycle) through the **perceptual gate**: the lineage's realized sense modalities, extended by its instruments, limited to the phenomena its cells actually produce. An observation is therefore:

- **Lossy and biased relative to the quantity.** The gate applies a modality's *response shape* (a threshold below which nothing registers; a saturating ceiling; a coarse, banded resolution; a lag; a directional sign), so an observation is a degraded, possibly monotone-distorted, possibly delayed image of the truth. This loss is *what makes being wrong possible*: the model fits observations, and observations are not the truth.
- **Attributed to an observed-variable channel** (next definition) and **time/phase-stamped** within the world's own clocks (tick, diurnal phase, seasonal phase, effective-solar-day phase) — but **only** for clocks the lineage can actually perceive. A lineage with no cyclical sense gets no phase stamp, only a tick stamp, which is the mechanical root of "no wave without a cyclical sense."
- **Group/institution-level, per-cell, aggregate.** Observations are not per-scholar percepts; they are the held observational record of the *people* in a cell, an aggregate stock like any other, spread cell-to-cell along contact links.

**Bound:** each cell-civilization keeps a **bounded rolling observational summary**, not an ever-growing log. Per observed-variable channel it retains a small fixed budget of *summary statistics* (running qualitative descriptors: typical level, spread, trend sign, and per-perceived-phase typical level — enough to test every relation-type in the grammar) plus a tiny ring of recent exemplars for anomaly detection. This is the single most important cost bound: **the observation set a hypothesis is scored against has fixed size and does not grow with deep time**, answering feasibility risk #2's "no cap on retained observation history."

### 3. Observed variable (the alphabet the search ranges over)

An **observed variable** is a *named channel* of observations: "the reading my dominant modality returns for the phenomenon registered as X." Crucially, observed variables are **not the world's quantities and not labelled with their true identity.** The engine knows them only as channels A, B, C… each carrying that channel's bounded summary. A lineage with a chemical sense and no light sense has a chemical-gradient channel and *no* insolation channel at all — insolation is, for it, a permanent blind spot, not a hidden-but-known variable.

The observed-variable set for a given lineage at a given time is exactly:

> **(its realized sense modalities + its built instruments) × (the phenomena its cells actually produce)**

This crossing is computed by the perceptual gate from state that already exists (Senses and minds gives the modalities; the lower-half engines give which phenomena a cell casts a signal in). It is **emergent, not authored**: nobody writes "this world has a temperature variable"; a thermal modality laid over cells that vary in temperature *produces* a thermal channel, and a world whose cells are thermally flat produces a thermal channel that carries no usable structure.

**Bound:** the channel set is capped at a small **maximum observed-variable count** per cell-civilization (a constant). When the gate would expose more channels than the cap, channels are admitted in a deterministic priority order (by signal strength / how much structured variation they carry, ties broken by seed-addressed order). This caps the *width* of the search space at the source.

### 4. Relation grammar (the ONLY authored thing)

The **relation grammar** is a small, closed, authored set of **relation-types** — qualitative shapes a relation between observed variables can take. It is the alphabet of *relating*, deliberately generic, deliberately not about any particular world. A workable starter set (the rewrite agent may trim or extend, but the set is small and fixed):

| Relation-type | Qualitative claim it makes | Fitted qualitative parameters |
|---|---|---|
| **Monotonic-up / monotonic-down** | when A is higher, B tends higher / lower | direction (sign) |
| **Proportional / inverse** | B tracks A's level / B tracks A's opposite, near-linearly over the observed range | direction; coarse strength band (weak/strong) |
| **Threshold / gated** | B changes character once A crosses a level | the crossing band; which side is "on" |
| **Periodic** | A repeats on a perceived phase clock | which clock (diurnal/seasonal/effective-day/other); coarse phase offset |
| **Co-periodic / phase-locked** | A and B share a period and a fixed phase relation | shared clock; lead/lag sign |
| **Conserved / trade-off** | when A rises, B falls so that a combination stays put | which combination is steady (from a tiny menu of combiners: sum, difference) |
| **Causal-precedence** | changes in A reliably *precede* changes in B by a lag the lineage can perceive | lag band; direction |

Three disciplines keep this from being a back-door catalog:

- **Relation-types are about *form*, never *content*.** "Monotonic-up(A,B)" carries no world knowledge; *which* A and B make it true is discovered, not authored. The grammar cannot encode "CO2 warms the planet"; it can only encode "monotonic-up," and only the search, fed real observations, can fill in the variables.
- **The fitted parameters are qualitative bands, not numbers.** A relation stores "monotonic-up, strong, lag-short," consistent with the planetary-scale qualitative bar. No regression coefficients, no real-valued constants.
- **The grammar is *generative*.** Its size is the count of relation-types (≈8), not the count of laws. The number of *expressible* hypotheses is (relation-types) × (variable tuples up to bounded arity) — emergent from the world's variables, with the grammar contributing only a constant factor.

This is the precise answer to red-team risk #1: option (a) "author-written catalog of laws" is excluded because no law is ever written; option (b) "thin token-correlation" is escaped because the grammar carries *structured relation-types* (threshold, periodic, conserved, causal-precedence) that read as explanatory shapes, not bare A-correlates-with-B.

### 5. Hypothesis (the representable object the whole engine is about)

A **hypothesis** is a single instance built from the grammar:

> **a relation-type, applied to a small ordered tuple of observed variables, carrying its fitted qualitative parameters, plus the dependency-edges to whatever lower-level hypotheses it presupposes.**

That is the entire object. "Periodic(A, on the diurnal clock, phase-offset≈0)" is a hypothesis. "Causal-precedence(B before C, lag-short)" is a hypothesis. "Co-periodic(A,B, shared diurnal clock, lead)" is a hypothesis that **depends on** two periodicity hypotheses already existing — it cannot be expressed otherwise. A hypothesis is:

- **Strictly observation-only.** Its variables are observed-variable channels; it can never name a quantity. There is no field in a hypothesis that could be set equal to a true value. (Anti-omniscience, enforced structurally rather than by a runtime check — see Guards.)
- **Scored, not flagged true.** It carries a **support level**, an **entrenchment**, and an **anomaly pressure** (see the loop). It never carries a truth bit.
- **A node in the knowledge graph** (next).

**Bounds (all constants):**
- **Maximum arity:** the variable tuple has at most a small fixed size (e.g. 3). Most relation-types are unary or binary; conserved/trade-off may use up to the cap. This bounds the combinatorics directly — risk #2's "bound on candidate-relationship arity."
- **Maximum live hypotheses per cell-civilization:** a fixed cap on retained graph nodes. New candidates compete for slots against held ones by score; losers are dropped (and may fossilize into myth on collapse, per Knowledge across the ages). Risk #2's "cap on the number of held hypotheses/knowledge nodes."

### 6. Knowledge graph (how hypotheses compose; the per-cell model stock)

The **knowledge graph** is the civilization's whole **model of the world**, held as the per-cell **knowledge/model stock** the existing text already names. It is a directed acyclic graph whose **nodes are hypotheses** and whose **edges are dependencies**: an edge from H₁ to H₂ means H₂ is only *expressible* once H₁ is held (H₂ uses a concept H₁ supplies — a shared clock, a derived combined variable, a threshold that defines a regime). The graph gives the model its **layered, ladder-but-not-scripted** structure:

- **Concepts are derived variables a confirmed hypothesis exposes.** When a periodicity hypothesis on channel A is confirmed, it *publishes a new derived channel*: "A's phase." That phase channel is now an observed-variable the search may use, enabling co-periodicity, phase-lock, and eventually a "wave"-shaped composite (periodic + propagating-precedence across neighbouring cells). **No periodicity node ⇒ no phase channel ⇒ wave is literally unrepresentable.** This is the data-model realization of "a wave concept requires a periodicity concept first," and it is what makes missing senses cascade into missing whole regions of knowledge.
- **Composition is bounded by depth and breadth.** Graph **depth** (longest dependency chain) and **out-degree** are capped by constants, so derived-variable publication cannot run away. The published-channel count counts against the same maximum observed-variable cap from §3.
- **The graph is the object that fossilizes.** On collapse, exactly this graph is partitioned (survives / corrupts / myth) by institutional breadth and infrastructure-dependence, per Knowledge across the ages — no separate "knowledge" representation is needed; the science engine's product *is* the inheritance object.

### 7. Consensus (provisional adequacy, never truth)

A **consensus** is not a special object; it is a **status a hypothesis node holds** when it is the current best-supported account in its *contested set* — the set of held hypotheses that make rival claims over the *same observed variables* (e.g. monotonic-up(A,B) versus threshold(A,B) versus no-relation). Each contested set has at most one consensus. The consensus carries:

- a **support level** (how well it predicts the held observations, net of complexity),
- an **entrenchment** (grows with how long it has been consensus and how much downstream graph / technology / institution rests on it — measured by in-graph dependents and tech unlocks), which **raises the margin a rival must beat**,
- an **anomaly pressure** (accumulating weight of recent observations it predicts poorly).

A consensus is overturned when a rival's score margin plus the consensus's anomaly pressure exceeds the consensus's entrenchment plus the worldview floor. Entrenchment decays only through overturn (keeping determinism), but anomaly pressure supplies the always-available counter-force so lock-in is escapable in principle (see Guard notes on the emergence-review ossification concern).

---

## The discovery loop, expressed over this model

Every active step, per cell-civilization, read-old/write-new from the previous committed state, the engine runs five deterministic stages. All five touch only observations, the held graph, the worldview prior, and seed-addressed tie-breaks — never a quantity.

1. **Sense.** The perceptual gate refreshes the bounded observational summaries for each held observed-variable channel (and any published derived channels) from the phenomena the cell cast this step, filtered by modality response shapes. New channels may appear (a new instrument, a newly produced phenomenon) up to the channel cap; channels that fall silent decay. *This is the only place truth enters, and it enters already gated and lossy.*

2. **Generate candidates.** From the current variable set and the grammar, enumerate a **bounded frontier** of new candidate hypotheses. The frontier is not "all relations among all variables" — it is restricted by: (i) the arity cap; (ii) **graph-locality** — candidates are preferentially formed among variables already linked or near in the graph, and from newly-published derived channels, so the search expands outward from what is known rather than re-scanning the whole space; (iii) a fixed **candidates-per-step budget**. Candidate order is canonical (variable index order, relation-type order), ties broken by seed-addressed hash. This makes generation a flat-cost, deterministic step — risk #2's combinatorial explosion is bounded by construction, not by hoping the space stays small.

3. **Worldview pre-filter (selection-weight only).** Each candidate's **qualitative compatibility with the worldview prior** multiplies into its selection weight; candidates below the **entertainment floor** (raised by dogmatism) are **dismissed before any scoring**. This touches *weight*, never the observation score, preserving anti-omniscience while letting two peoples diverge on the same evidence. Compatibility is computed structurally: the worldview is itself a small trait-frequency vector over **stances toward relation-types and variable-classes** (e.g. "favors cyclic/periodic explanations," "distrusts action-at-a-distance / precedence across non-adjacent cells," "treats certain variable-classes as inert"), so "compatibility(hypothesis, worldview)" is a defined match between a hypothesis's relation-type/variable-classes and the worldview's stances — answering red-team risk #5's "compatibility function between two undefined things."

4. **Score against held observations (Occam-penalized).** Each surviving candidate (and each held node, re-scored) gets a **predictive-adequacy** score: how well its relation-type, evaluated on the bounded observational summaries, *predicts* the observations it claims to relate — e.g. a periodic hypothesis is rewarded when per-phase summaries differ as it predicts; a threshold hypothesis when the gated summaries split as it predicts; a conserved hypothesis when the combiner's summary holds steady. From this is subtracted a **complexity penalty** rising with arity, with relation-type elaborateness, and with graph depth (a needlessly deep account is dearer) — the **qualitative Occam pressure**: a simpler account beats a more elaborate one at equal fit. Scoring reads only summaries; it cannot consult a quantity.

5. **Admit / confirm / overturn.** Candidates that clear the floor and out-score the held alternatives for their contested set are **admitted** to the graph (evicting the lowest-scoring held node if the cap is hit). The best in each contested set becomes/stays **consensus**; if it publishes a derived channel, that channel enters the variable set for next step (composition). **Anomaly pressure** on each consensus is updated from how badly it predicted this step's fresh observations. Where rival-margin + anomaly-pressure beats entrenchment + worldview-floor, the consensus is **overturned** and replaced. All of this is a pure function of previous-committed state + seed tie-breaks, so the same world reaches the same discoveries, errors, and overturnings every run.

The model stock (the graph and its scores) then **spreads cell-to-cell** along contact/dispersal links exactly as belief and HGT do: adjacent cells exchange held hypotheses and observations, so isolated clusters diverge and collapse can lose knowledge cell by cell.

---

## The four guards — and how the *model* (not just the loop) enforces each

The existing text states the guards as loop properties. The point of a data model is that the guards become **structural facts about the objects**, not behaviours an implementer must remember to add.

### Anti-authoring (no hidden catalog of laws)
- The **only authored artifact is the relation grammar** — a closed set of ~8 content-free relation-*types*. No law, no specific relation, no foundation, no "discoverable truth" is ever written down anywhere in the system.
- Hypotheses are **constructed at runtime** from (world-emergent variables) × (the grammar). The set of expressible hypotheses is therefore a *function of the world*, not a list. A world with no thermal channel can never construct any hypothesis mentioning temperature — not because temperature was omitted from a catalog, but because the variable was never produced.
- Concepts (derived channels) are **published by confirmed hypotheses**, not seeded by hand, so even the higher layers of the graph are world-grown.

### Anti-omniscience (the model can be wrong; can never read the truth)
- Enforced **by the type of the objects, not by a guard check**: a hypothesis's variables are observed-variable channels; there is no slot in any model-side object that can hold or name a quantity. The model literally cannot express "B equals the true insolation."
- The **single bridge** from truth to model is the perceptual gate, which is **lossy, biased, and unidirectional** (quantity → observation, never back). Because observations are degraded images, a perfectly-fitting model is fitting the *gate's output*, not the world — so being wrong is the default, not an exception, and is the mechanism behind "wrong-but-adequate under sparse data."
- Scoring (stage 4) consumes only observational summaries. An auditor can verify anti-omniscience by checking one thing: **that no model-side stage reads a quantity, and the gate is the sole writer of observations.**

### Anti-stall (a perceiving, surplus-bearing people always advances)
- The **anti-stall guard is structural**: as long as any observed-variable channel carries *structured variation* in its bounded summaries, stage 2 will always generate at least the low-arity candidates over it, and stage 4 will always confirm the best-supported one (the worldview floor is bounded below, so it cannot exclude *everything*). Thus a civilization that perceives anything with structure cannot sit forever at an empty graph.
- The graph's **published-channel composition** guarantees *continuing* advance, not just a first node: each confirmation can expose a new channel, opening new candidates, so the frontier keeps moving until the bounded graph is saturated for that world's perceivable structure.
- For manipulator-poor / hive / diffuse lineages (the emergence review's concern that weak experiment ⇒ frozen dogma), anti-stall is preserved by a **non-experimental anomaly channel**: passive observation alone keeps refreshing anomaly pressure on consensuses, so even a people that cannot run experiments still accumulates pressure (just more slowly) and is not structurally frozen.

### Bounded cost (flat per-step, does not grow with deep time)
Every dimension that could blow up is capped by a stated constant:
- **observed-variable channels:** capped (§3) → bounds search *width*.
- **arity:** capped (§5) → bounds tuple combinatorics.
- **candidates generated per step:** fixed budget + graph-locality (loop stage 2) → bounds *generation* cost.
- **live hypotheses / graph nodes:** capped (§5) + graph depth/out-degree capped (§6) → bounds *re-scoring* cost and memory.
- **retained observations:** bounded rolling summaries, fixed size per channel (§2) → the scored-against set **does not grow over the millennia**, which is the specific feasibility-risk-#2 hole.
- aggregation is **one model per civilization** (group-level), not per-scholar, so cost is per-cell-civilization, not per-mind.

Net per-step cost: `O(cells × civs × channel-cap × candidate-budget)` — a constant-bounded factor per cell, in the same linear-in-cells regime as the rest of the simulator.

---

## How different senses / different worlds ⇒ different knowledge (it falls out)

Nothing special is added for this; it is a consequence of the variable set being `(realized senses + instruments) × (realized phenomena)`:

- **A lineage with no cyclical sense** gets observations with no perceivable phase clock. The **periodic** and **co-periodic** relation-types have no clock to bind to, so no periodicity hypothesis can be *expressed*, so the phase derived-channel is never published, so the wave composite is never reachable. The whole "rhythm / wave / propagation" branch of the graph is absent — not suppressed, *unrepresentable*. This is the worked example the brief asks for.
- **A tide-locked world's sky never turns**, so even a lineage with a fine cyclical sense produces no diurnal signal — same outcome by a different route (missing *phenomenon* rather than missing *sense*). Different cause, identical structural consequence: no periodicity node from that source.
- **A chemical-sense world** builds its graph out of gradient, threshold, and conserved/trade-off relations among chemical channels and may go deep on reaction-precedence chemistry while never forming an optics-shaped account, because it has no light channel to relate.
- **Worldview divergence** (stage 3) means two peoples with the *same* variables can still confirm different consensuses — one favouring periodic accounts, one favouring threshold accounts — so "same evidence, different science" is delivered without any new mechanism.

Because the variable set differs by world and lineage, and the graph grows only along dependencies its confirmed nodes unlock, **there is no universal canon reached early or late** — there is a different graph per (world × senses), exactly as required.

---

## How technology rides the same graph (no named-menu authoring)

This is the direct answer to red-team risk #2: "naming the foundations *is* the privileging." The fix is to **stop naming foundations** and derive capability the same way GPP is derived from insolation.

- A **technology / capability is not an authored tree node.** It is a **capability unlocked by a knowledge-graph node crossed with body and world**: a held hypothesis (or small subgraph) that relates *manipulable* variables to *useful* outcomes, combined with **manipulator capability** (can the body act on the variables the hypothesis relates?) and **world resources** (does the cell supply the material the hypothesis's variables are realized in?). Capability `= f(graph node, manipulator capability, per-cell resources)`, all *read* from existing state.
- **"Combustion" is not a menu entry.** It is whatever capability emerges when a lineage holds a graph node relating an oxidizer channel, a fuel channel, and an ignition-precedence relation, **and** has ignition-capable manipulators, **and** sits on cells that supply the fuel/oxidizer. No node names "combustion"; the *record* later **recognizes and names the character** of the capability from the shape of the subgraph and the variables it uses (a templated naming over the graph, consistent with "prose from templates, not an LLM"). Naming is a *view over the record*, not an authored precondition.
- **"Others not yet named" stops being an admission of an open authored set** and becomes a *guarantee*: any subgraph of manipulable-variable relations a world makes discoverable, crossed with a body that can act and a cell that can supply, **is** a foundation. The set is open because the *world* is open, not because an author keeps adding rows. There is genuinely no ladder: which foundations exist is emergent from which relations a world's nature makes discoverable and which a body can act on.
- **Experiment** rides the same object: an experiment is an institution-level action, gated by manipulator capability and tools, that **deliberately produces a phenomenon** to refresh observations on a chosen channel faster — raising anomaly pressure / discrimination in stage 5. It manufactures no sense and reads no quantity; it only makes the cell *cast a signal* the existing gate then registers, strictly within modalities the lineage already has.

Because capability is derived from (graph × body × world) rather than selected from a list, **the "no single ladder" claim is mechanized, not asserted**, and the fire-and-industry arc has no privileged status — it exists only on worlds whose variables, bodies, and resources happen to make it discoverable and actionable.

---

## Exactly what new prose `REQUIREMENTS.md` needs

Bullet points the rewrite agent can apply. **"The science — discovery and being wrong"** needs, inserted where it currently jumps from "perceptual gate" to "a hypothesis is a candidate qualitative relationship":

- **Define the observation/variable layer.** State that an **observed variable** is a named channel = (a realized modality or instrument) applied to (a phenomenon the cell produces); that the variable set is `(realized senses + instruments) × (realized phenomena)`, capped at a maximum channel count; and that each channel keeps a **bounded rolling observational summary** (typical level, spread, trend, per-perceived-phase level), not a growing log.
- **Define a hypothesis as a representable object:** a **relation-type from a small authored grammar**, applied to a bounded-arity tuple of observed variables, carrying **qualitative fitted parameters** (bands/signs, never numbers), plus dependency-edges to the hypotheses it presupposes. State explicitly that variables are observation channels and **no model object can name a true quantity**.
- **Name the relation grammar as the only authored thing**, list the relation-types (monotonic, inverse/proportional, threshold/gated, periodic, co-periodic/phase-locked, conserved/trade-off, causal-precedence), and state that relation-types are **content-free forms**: the grammar can never encode a specific law; only the search filling in variables can.
- **Define the knowledge graph:** hypotheses are nodes, dependencies are edges; a **confirmed hypothesis may publish a derived variable** (e.g. periodicity publishes a phase channel), and higher concepts are only *expressible* once their dependencies exist — give the **"no periodicity node ⇒ no phase channel ⇒ no wave"** example. State depth/out-degree caps.
- **State the per-step caps explicitly** (the feasibility-risk-#2 fix): maximum channels, maximum arity, candidates-per-step budget, maximum live hypotheses, bounded observation summaries — and that generation uses **graph-locality** (expand from what is known) so cost is flat per step, not combinatorial or deep-time-growing.
- **Re-state the four guards as structural facts:** anti-authoring (only the grammar is authored), anti-omniscience (no model object can hold a quantity; the lossy perceptual gate is the sole one-way bridge), anti-stall (any structured channel yields a confirmable node; passive observation refreshes anomaly pressure even for manipulator-poor minds), bounded-cost (the caps above).
- **Make the worldview prior concrete:** the worldview is a small trait-frequency over **stances toward relation-types and variable-classes**, so "qualitative compatibility" is a defined match between a hypothesis's form/variable-classes and those stances — multiplying selection weight only, never the observation score.

**"Tools and the shape of progress"** needs:

- **Replace "menu of foundations" framing with derivation.** State that a capability is **not an authored tree node** but is unlocked by `(a knowledge-graph node relating manipulable variables to outcomes) × (manipulator capability) × (per-cell resources)` — all read from existing state. Combustion, living chemistry, fields, tides, starlight are **not entries**; each is whatever capability emerges when the matching subgraph, body, and resources coincide.
- **Move naming to the record.** The "character" of a road is **named by a template over the discovered subgraph** (a view over the canonical record), not by an authored precondition — so "others not yet named" becomes a guarantee that any discoverable-and-actionable subgraph is a foundation, with genuinely no privileged ladder.
- **Tie experiment to the same object:** an experiment makes a cell **cast a signal** on a chosen channel faster (raising stage-5 discrimination), gated by manipulators/tools, manufacturing no sense and reading no quantity.
