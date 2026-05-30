# Iteration 8 — Fix Proposal (conceptual, ready for upper-half rewrite)

Every consolidated finding (C8-P0-1..3, C8-P1-1..9, C8-P2-1..6) and every theme (T-A..T-D)
has a proposed fix below. Themes first, then P0 → P1 → P2.

All fixes honor the shared framing: aggregate-only (group / cohort / institution /
trait-frequency; no per-individual except the bounded notable-figures cast); the equal-area
cell grid (per-cell stocks + cell-to-cell fluxes, cell-count-independent); determinism is
sacred (per-engine determinism must *compose*); qualitative planetary-scale prose only (no
formulas, data structures, code, equations, or engineering precision — describe WHAT must be
true and modeled); conservation via named reservoirs / fluxes / terminal sinks; no privileged
path / non-collapse; no AI/LLM, no network, terminal-only.

Section line numbers refer to the current REQUIREMENTS.md.

---

## Theme-level fixes (the four cross-cutting shapes)

### T-A — "verbs without objects": ambition stated, mechanism missing
**Fix shape.** Every named upper-half outcome (discover, be wrong, overturn, emerge, expand,
collapse, inherit) must be re-grounded as a *determined function of named state*. The
governing move, applied per finding below, is: name the **stock** the verb reads, name the
**stock** it writes, and name the **conserved quantity or invariant** it respects. No outcome
is asserted as already-present; each is produced from upstream state. The centerpiece (C8-P0-1)
supplies the master object — a held **model/knowledge stock** distinct from true state — that
most T-A findings then read or write. **Where:** touches all six new sections; no new top-level
section, but a short shared paragraph in "How it's modeled — scope & granularity" stating the
"named-state-in, named-stock-out, invariant-preserved" discipline for the social engines.

### T-B — social engines drop the cell-grid / aggregate / conservation invariants
**Fix shape.** Re-impose the lower-half discipline on the social layer: every social spatial
quantity (knowledge, belief, influence, control, territory) is a **per-cell area-normalized
stock** moved only by **conservative cell-to-cell fluxes** (C8-P1-3); all social mortality
returns to the one conserved Life population reservoir (C8-P0-2); institutions are bounded
group-level aggregates, not enumerated entities (C8-P2-1). **Where:** Civilizations, The
science, Belief and culture, Knowledge across the ages; reinforced by a sentence in
"Conservation & contingency" extending the global-sum rule explicitly to the social stocks.

### T-C — deterministic composition across engines is unspecified
**Fix shape.** State a single fixed per-tick engine evaluation order, a read-old/write-new
(double-buffer) discipline for every cross-engine coupling, a canonical deterministic
multi-civilization / contested-cell resolution order, and an unambiguous replay semantics
(reproduce vs re-render). C8-P0-3 owns the cross-engine rule; C8-P1-7 the multi-civ ordering;
C8-P2-4 the replay distinction. **Where:** a new cross-cutting subsection (see C8-P0-3) plus
edits to "What you get out of it" and Civilizations.

### T-D — technology / knowledge / capability inputs are free dials
**Fix shape.** Every capability input must be **selected from upstream world and body state**,
never set independently: a derived **manipulator capability** in Senses and minds; technology
**foundation(s)** derived from the per-cell energy-source menu, mineral inventory, solvent, and
manipulators; the **perceivable-phenomenon set** derived from realized sense modalities crossed
with realized world phenomena; the **inheritance partition** derived from stated collapse-time
state. Technology then **acts back** on the world as resource-draw / emission / land-use fluxes.
**Where:** Senses and minds, Tools and the shape of progress, The science, Knowledge across the
ages; anchored to Life, Geology, Climate, Astrophysics upstream.

---

## P0 — must fix for a coherent true run

### C8-P0-1 — Science engine: separate true state from civilization model; add a perceptual gate, an emergent generate-and-select search, and active experiment. **(CENTERPIECE)**

*Restatement:* discovery names verbs but no objects — there is no held model distinct from the
world's hidden truth, no sense-filtered observation channel, and no bounded search, so an
implementer lands on omniscience, stall, or a forbidden scripted tech tree.

**THE FIX — what the doc should now say (conceptual, no formulas):**

1. **Two strictly separated bodies of state.**
   - The **world's hidden true state** is everything the lower-half engines already compute —
     the actual physics, chemistry, geology, climate, and biology variables. This is the only
     ground truth, and it is the simulation's private business.
   - Each civilization holds its own **model of the world**: a group-level body of belief and
     explanation about why the world behaves as it does. The model is a *separate stock*. It is
     **never permitted to read the true variables directly.** Stating this prohibition is the
     load-bearing move — it is what makes "being wrong" possible and "omniscience" forbidden.
     Couples to: the true state (read-only, *only through the gate below*); writes to: the
     per-cell knowledge stock (item 6). Invariant added: **model-truth separation** — no path
     by which model content is set equal to a true variable.

2. **A perceptual gate (mechanizing "no wave without a cyclical sense").**
   - A civilization receives only **observations**: quantities *derived from* the true state but
     **filtered through the species' realized sense modalities** (from Senses and minds, crossed
     with item 3's derived manipulator/instrument reach) and through the **phenomena the world
     actually produces** at its cells (climate, geology, sky, chemistry).
   - The gate is a hard bound: **if a phenomenon casts no signal in any modality the lineage
     possesses, it produces no observation and cannot be theorized.** No observation, no
     hypothesis about it — full stop. A modality the lineage lacks is a permanent blind spot.
   - Couples to: Senses and minds (modality set), the broadened observable-sky / phenomenon
     catalogue (C8-P2-6), Tools (instruments, item 5). Invariant added: **perceptual closure** —
     the model space is bounded by the observation space, which is bounded by realized modalities.

3. **Knowledge as an emergent search for predictive models.**
   - A **hypothesis** is a candidate qualitative relationship *among observed quantities only*
     (never among hidden truth). The civilization runs a deterministic **generate-and-select
     loop**: it forms candidate relationships, **scores** each by how well it predicts the
     observations the civilization actually holds, and **penalizes complexity** (a qualitative
     **Occam pressure** — simpler accounts beat needlessly elaborate ones at equal fit).
   - The loop carries explicit **guards on both ends**: an **anti-omniscience guard** (scoring
     reads only observations, never true variables — a restatement of item 1's invariant inside
     the loop) and an **anti-stall guard** (the search always advances on accumulating
     observation, so a perceiving, surplus-bearing civilization is never frozen at zero
     knowledge). Between the guards, knowledge is neither handed down nor a fixed canon.
   - **Confirmation is provisional adequacy, not truth.** "Confirmed" / "consensus" means
     *current best-supported account carrying a support level and an entrenchment*, never a truth
     flag. A consensus can be **overturned by a better-predicting account** when one is found.
     (This absorbs SCI8-9: provisional-adequacy framing, not binary truth-acquisition.)
   - Couples to: worldview prior (C8-P1-4) multiplies into selection weight; entrenchment
     (C8-P1-5) raises the margin an overturn must beat. Invariant added: model content changes
     only through scored selection over observations.

4. **Experiment as deliberate phenomenon-production (distinct from watching).**
   - Passive observation takes whatever signals the world happens to cast. An **experiment** is
     an institution-level action that **deliberately produces a phenomenon** in order to generate
     **discriminating observations** — observations that separate rival accounts faster than
     waiting. It is gated by tools / manipulator capability (item 5, C8-P1-2/C8-P1-6) and still
     bounded by the perceptual gate (an experiment can sharpen or extend perception but never
     escape the modality bound).

5. **Instruments extend, never escape, the gate.** Tools (Tools and the shape of progress) can
   widen the observation channel (sharper, fainter, otherwise-unavailable signals), but only
   within modalities the lineage can register; an instrument cannot manufacture a sense the
   species does not have.

6. **All group-level, per-cell, spreading, deterministic.** The model/knowledge is carried as a
   **per-cell (per-civilization) knowledge stock** — a trait-frequency-like body of held
   explanation — that **spreads cell-to-cell** along contact/dispersal links exactly like Life's
   HGT (this is the C8-P1-3 stock). Isolated cell clusters can diverge; the whole loop is a
   deterministic function of held observations, the worldview prior, and entrenchment. Same seed
   + constants → same discoveries, same errors, same overturnings.

7. **Being wrong, and its fossil.** Under **sparse observations a wrong-but-adequate model can
   win** (it predicts the little that is seen) and **persist** until richer data overturns it
   (correction = anomaly pressure beating entrenchment + worldview floor, C8-P1-5). On collapse,
   surviving fragments of the model stock may **fossilize into myth** (handed to C8-P2-3 /
   Knowledge across the ages).

**WHERE:** Full rewrite of **The science — discovery and being wrong** (397–424) as the home of
items 1, 3, 4, 7 and the provisional-adequacy framing. A new derivation in **Senses and minds**
(357–395) supplies the modality set and the derived manipulator capability the gate and
experiment read (shared with C8-P1-2). The phenomenon catalogue is completed in Astrophysics
(C8-P2-6). **Knock-on:** Tools (instruments/experiment gating), Belief (worldview prior input),
Knowledge across the ages (myth fossilization), non-collapse (different-senses-different-science
keeps the knowledge distribution wide).

### C8-P0-2 — Social-collapse mortality returns to the conserved Life population reservoir.

*Restatement:* war, zealotry/persecution, famine, plague, and disaster kill people in the social
engines, but war and zealotry deaths and displacement have no producer link back into demography
— a dangling consumer that breaks conservation.

**THE FIX:** State that the civilization engine owns **no private death bookkeeping**. All
social mortality is returned to the **same conserved per-cell population/cohort reservoir from
Life**, through the **existing per-cell mortality field** that already carries environmental,
disease, senescent, and catastrophe terms. War, zealotry/persecution, and famine act as
**additional named terms in that one mortality field** (famine via the existing energy-surplus
collapse path; plague via the single Life-owned disease process, C8-P2-5; disaster via the
existing impact/LIP path). **Displacement** moves population as a **conserved cell-to-cell flux**
(refugees leaving contested or collapsing cells), never as a vanish-and-reappear. Everything
balances on the **global population sum each step**: nothing is removed off-book and nothing
"dies" narratively while the demographic stock stays full. This closes the
population → civilization → population loop. Conserved quantity added: the Life population
reservoir is the single sink for all social death; invariant: social engines may *write into*
the Life mortality field and *move* population by flux, but may not create or destroy population.

**WHERE:** **Civilizations** (446–469) — state the wiring explicitly at the collapse/contact
paragraphs. **Knock-on:** **Life** (note that its per-cell mortality field accepts social terms,
mirroring how it already accepts catastrophe terms); **non-collapse** (527–547) — social death is
real biosphere loss, not a separate ledger. Pairs with C8-P1-9 (collapse mechanics) and C8-P2-5
(disease single owner).

### C8-P0-3 — Fixed inter-engine evaluation order + read-old/write-new discipline so determinism composes.

*Restatement:* every engine claims determinism but the per-step order and the coupling discipline
are unstated, so per-engine determinism does not compose into system determinism.

**THE FIX:** State two cross-cutting rules.

1. **Fixed per-tick evaluation order.** Engines update in one **documented, fixed order every
   step**: star → interior → climate → geology → life → senses/minds → science → belief/culture →
   civilizations → technology → knowledge-transfer → record. The order is part of the constants,
   not an implementation choice.
2. **Read-old / write-new (double-buffer) discipline.** Within a step, every **cross-engine read
   consumes the previous step's committed state**, and each engine **writes the next step's
   state**; no engine sees another engine's same-step partial update. This makes every mutual
   coupling order-independent *within* a step — worldview↔science, culture-distance↔contact,
   disease↔plague — while the fixed order resolves anything that must be sequenced. The invariant
   added is **compositional determinism**: same seed + constants → the same history, exactly,
   independent of implementation, because every input is read at a defined point in a defined
   order.

This subsumes the multi-civ ordering hazard at one level down (C8-P1-7) and makes the record's
reproduction claim auditable (C8-P2-4).

**WHERE:** Best as a **new short cross-cutting subsection** — either extend **"How it's modeled —
scope & granularity"** (20–55) with a "Composition and tick order" paragraph, or extend
**"Conservation & contingency"** (57–73). Recommend "How it's modeled" since it already states the
aggregate and cell-grid disciplines; this is the third member of that set. **Knock-on:** a
one-line back-reference from each upper-half engine section (397–525) that it reads previous-step
committed state; reinforces C8-P2-4 in "What you get out of it."

---

## P1 — required for coherent dynamics

### C8-P1-1 — Re-key civilization emergence on surplus (not stress); add a surplus → specialization → institution/cohesion chain.

*Restatement:* emergence is keyed on density-at-capacity, which is the famine-collapse condition,
and nothing actually generates institutions or cohesion.

**THE FIX:** Re-key emergence on **sustained per-cell energy/biomass surplus above maintenance**
(the same surplus Life already computes, 302–307) accumulated across a **contiguous cell cluster**,
with "dense enough" demoted to a secondary necessary condition rather than the trigger. State the
chain: **sustained surplus → freed labor / specialization → institutions and social complexity.**
Carry **social complexity** and **cohesion** as **group-level aggregates** (not enumerated bodies)
that **grow from surplus and from mind-type / communication drivers** (Senses and minds, 387–391)
and **erode under sustained stress**. This lets the engine distinguish a band from a state, denies
hive/diffuse/manipulator-poor lineages a silent human-like institutional default, and gives
fracture and stagnation-collapse a real quantity to act on. Couples to: Life energy surplus
(reads); writes complexity/cohesion stocks read by contact (C8-P1-8), collapse (C8-P1-9), and
fracture. Invariant: emergence and famine now read *opposite* conditions, breaking the
birth-at-stress scripted arc.

**WHERE:** **Civilizations** (446–469), opening paragraph. **Knock-on:** Life (surplus/capacity
cross-refs), Senses and minds (mind-type drivers), non-collapse (full rise/persist/fall
distribution).

### C8-P1-2 — Derive manipulator capability and technology foundation from world+body state; technology acts back on the world.

*Restatement:* technology cites manipulators "from Senses and minds" but none is derived there; the
foundation is never derived from world state (default-to-combustion risk); and technology's
world-action side is missing.

**THE FIX:** Three coupled moves.
1. **Derive a manipulator capability in Senses and minds** as a **bounded function of per-cell
   physical state + body plan** (gravity, medium, body size/tempo), carried as a **cohort
   trait-frequency**, and **explicitly allowed to be absent**. Life's focal-lineage selection
   (343) and Tools (474–475) **read** it rather than asserting it.
2. **Derive technology foundation(s) from realized world state**, not as a free dial: from the
   per-cell **GPP energy-source menu** (263–278), the **mineral/resource inventory** (201–203),
   the **solvent/chemistry**, and the body's **manipulators**. Combustion is available only where
   oxidizer + fuel + ignition-capable manipulators coexist; living chemistry, fields/resonance,
   tides, starlight likewise each from their own preconditions. **Multiple may coexist; none is
   assumed** — killing the default-combustion path.
3. **Technology acts back on the world** as fluxes: per-cell **resource draw-down** (depletes the
   conserved mineral/nutrient stocks), **emissions** (pulse the conserved carbon/nitrogen
   reservoirs, as LIPs do), and **land use** (alters per-cell biomass/albedo). These are
   conservative — drawn from named reservoirs, balanced on the global sum. Invariant added:
   capability is selected-from-state, and technology is a conserving consumer/producer, not a
   free effect.

**WHERE:** **Senses and minds** (manipulator derivation) and **Tools and the shape of progress**
(471–489, foundation derivation + world-action fluxes). **Knock-on:** Life (343), Geology
(201–203), Climate (emissions into carbon/nitrogen reservoirs), non-collapse (no Earth-default
manipulators or foundation). Feeds C8-P1-6 (experiment needs manipulators) and C8-P0-1
(instruments).

### C8-P1-3 — Per-cell stock + cell-to-cell flux for knowledge, belief, territory, and influence.

*Restatement:* the social spatial quantities are called fluxes/trait-frequencies but no per-cell
stock is named for the fluxes to be fluxes *of*; "a set of cells" reads as binary membership.

**THE FIX:** Define, per civilization, a **per-cell area-normalized influence/control stock**;
expansion and contest are a **conservative cell-to-cell influence flux**, with **frontiers as
gradients** in that stock (replacing binary "set of cells"). Carry **knowledge and belief as
per-cell (or per-territory) trait-frequencies** that **propagate cell-to-cell along the same
contact/dispersal links**, mirroring Life's HGT — so isolation localizes divergence and
loss-on-collapse has a place. Anchor **"two peoples touch" to grid adjacency** in the influence
stock. Invariant added: all social geography lives on the one cell grid and is cell-count
independent, exactly like sediment/nutrient/heat. This is the stock the C8-P0-1 knowledge search,
C8-P1-9 collapse (vacate cells), fracture (split cell-set + belief frequencies), and C8-P2-3
inheritance all operate on.

**WHERE:** **Civilizations** (territory/influence, 452, 456, 464–465), **The science** (group-level
knowledge, 420–422), **Belief and culture** (442–444), **Knowledge across the ages** (491–504).
**Knock-on:** none beyond reinforcing the cell-grid rule in "How it's modeled."

### C8-P1-4 — Worldview → science as a group-level prior over the model space (bidirectional, mechanized).

*Restatement:* worldview "biases the science engine" and "dismisses before testing," but the
science side never names worldview as an input and neither side says how the bias acts.

**THE FIX:** Make worldview a **group-level prior over the model space** in the C8-P0-1 loop: a
candidate explanation's **qualitative compatibility with the worldview trait-frequency multiplies
into its selection weight**. Below an **entertainment floor**, a candidate is **dismissed before
testing** — mechanizing the phrase. **Dogma (C8-P2-2) raises the floor toward rigidity**, so a
dogmatic people refuses accounts a flexible one would weigh. Couple it **on both sides**: science
names worldview as an input; belief names the floor it sets. This is what lets two civilizations
reach **different accounts from identical evidence**. Invariant: the prior modulates *selection
weight only*, never the observation scoring (preserving the C8-P0-1 anti-omniscience guard).

**WHERE:** **The science** (397–424) and **Belief and culture** (426–444). **Knock-on:** C8-P2-2
(dogmatism trait-frequency supplies the floor), C8-P1-5 (floor + entrenchment together set the
overturn margin), C8-P2-3 (myth re-enters as worldview prior, closing the cross-age loop).

### C8-P1-5 — "Being wrong" persistence + correction via entrenchment vs anomaly pressure.

*Restatement:* persistence "for ages" and eventual (or never) correction are asserted with no
quantity to make a belief persist or correct.

**THE FIX:** Give each consensus explanation a **group-level entrenchment** that **grows with how
long it is held and how much downstream knowledge / technology / institution rests on it**, and
that **raises the overturn margin a rival account must beat**. **Correction is the race** between
**accumulating anomaly pressure** (observations the consensus predicts poorly, generated faster by
experiment, C8-P1-6) and **entrenchment plus the worldview floor** (C8-P1-4). So "carries for ages"
vs "never corrects" becomes emergent: deeply entrenched + high floor = persists or never falls;
low entrenchment + mounting anomalies = overturns. Invariant: entrenchment is a held stock that
decays only through overturn, keeping correction deterministic. Ties directly to C8-P0-1 item 3/7.

**WHERE:** **The science** (418–424). **Knock-on:** C8-P0-1 (loop scoring), C8-P1-4 (floor),
C8-P2-3 (entrenched + infrastructure-dependent knowledge maps to the corruption/myth partition).

### C8-P1-6 — Experiment as an active, tool-gated probe distinct from passive observation.

*Restatement:* experiment is named but does nothing different from watching, and is not tied to
tools/manipulators.

**THE FIX:** Model an experiment as an **institution-level action gated by tools / manipulator
capability** (C8-P1-2) that **targets a chosen perceivable phenomenon-class and yields a sharper or
otherwise-unavailable observation**, thereby **raising the rate at which anomaly pressure
discriminates among rival accounts** (feeding C8-P1-5's correction race). Instrument-bounded
perception can **extend but never escape** the modality bound (C8-P0-1 items 2/5). This is the
difference between empirical science and mere natural history. Invariant: experiment adds to the
observation stock only within realized modalities.

**WHERE:** **The science** (404–406), **Tools** (471–478), **Senses and minds** (manipulators).
**Knock-on:** depends on C8-P1-2; feeds C8-P0-1 and C8-P1-5.

### C8-P1-7 — Canonical deterministic multi-civilization / contested-cell resolution order.

*Restatement:* with many civilizations and contested cells per step, the resolution order is
unspecified — whoever is processed first claims a contested cell first.

**THE FIX:** Require a **canonical deterministic ordering** of civilizations (stable civ index)
and of contested-cell resolutions (stable cell index), with **all pairwise contact and influence
flux resolved simultaneously from previous-step committed state** (the C8-P0-3 read-old/write-new
discipline applied one level down). This prevents order-dependent or double-counted/dropped
territory and population. Invariant: contested-cell partition is a deterministic function of the
prior-step influence stocks, not of iteration order. Sits under C8-P0-3.

**WHERE:** **Civilizations** (450–458, 464–465) and the C8-P0-3 cross-cutting subsection.
**Knock-on:** uses C8-P1-3 influence stocks; respects C8-P0-2 conservation under displacement.

### C8-P1-8 — Contact resolution = cultural/belief distance AND resource pressure; define "rivalry pushed too far".

*Restatement:* trade-vs-war is decided only by cultural distance and kinship; resource pressure is
absent and "rivalry pushed too far" is an undefined black box.

**THE FIX:** Make trade-vs-war a function of **both** **cultural/belief distance** (C8-P1-3
trait-frequencies) **and** **resource pressure at the frontier** — per-cell surplus/scarcity plus
**resource complementarity** of the two territories. This lets **culturally similar neighbors fight
over scarce land/water/minerals** and **culturally distant peoples trade because both profit**.
**Replace "rivalry pushed too far"** with this explicit determined state (high distance and/or high
frontier scarcity → war; complementarity and/or low distance → trade). Invariant: the encounter
outcome is a deterministic function of named frontier state. War mortality returns to the Life
reservoir (C8-P0-2).

**WHERE:** **Civilizations** (456–459), **Belief and culture** (440–441). **Knock-on:** reads
C8-P1-1 surplus/cohesion and C8-P1-3 stocks; feeds C8-P0-2 and C8-P1-9.

### C8-P1-9 — Collapse from compounding stress relative to resilience, with an explicit survive/adapt/recover path.

*Restatement:* collapse is six independently sufficient one-shot kill switches, with no compounding
and no survival/recovery path — combined with the old stress-gated birth this dooms every civ.

**THE FIX:** Make collapse a function of **accumulated stress across multiple coupled pressures
relative to the civilization's resilience** — resilience built from **surplus reserve**,
**cohesion/complexity** (C8-P1-1), and **belief-flexibility** (inverse of dogmatism, C8-P2-2) — so
**a single shock is usually survivable** and only **compounding** stresses bring a civilization
down. Explicitly allow **recover** and **persist/adapt** outcomes (contraction, relocation as a
displacement flux, belief reform) **alongside fracture and collapse**. State the three transitions
on the cell grid (from the CIV8-6 disposition note): **fracture** = deterministic
cohesion/doctrinal-distance split into side-by-side rivals (cell-set + belief frequencies divide);
**collapse** = vacate cells, drop complexity, leave an inheritance deposit (C8-P2-3); **succession**
= surplus-gated re-founding on cells carrying a deposit. Invariant: collapse is a threshold on
accumulated-stress-over-resilience, not a per-cause switch — preserving the long-lived/resilient
civilization the non-collapse distribution requires.

**WHERE:** **Civilizations** (459–464). **Knock-on:** Life/Climate/Geology (stress sources), Belief
(flexibility/dogmatism), non-collapse (527–547), C8-P0-2 (vacate = population flux/mortality),
C8-P2-3 (deposit).

---

## P2 — correctness / completeness, lower urgency

### C8-P2-1 — Bound "institutions" as group-level aggregates.

*Restatement:* institutions are named as things a civilization holds but never bounded or defined as
aggregates rather than enumerated entities.

**THE FIX:** State that an **institution is a group-level aggregate / trait-frequency holder** (a
named distribution — e.g. "the share of a people organized into schools/orders/temples"), **not an
enumerated entity**. Any institution or leader promoted to individual treatment **counts against the
bounded notable-figures budget**. Invariant: aggregate-only scaling preserved; no back-door roster.

**WHERE:** **Civilizations** (452–453, 466–469), **The science** (420–422), **Knowledge across the
ages** (503–504).

### C8-P2-2 — Dogmatism as a derived group-level trait-frequency with determined onset and drift.

*Restatement:* dogmatism is an outcome with no determining input, so the zealotry-collapse branch
can't fire deterministically and the worldview→science floor can't be computed.

**THE FIX:** Carry **dogmatism as a group-level trait-frequency** that **rises under
rigidity-associated conditions** (prolonged stability/isolation, repeated external threat,
entrenching success — read from the same success/failure/collapse state at 437–438) and **falls
under discrediting shocks**. **Both** the science bias floor (C8-P1-4) **and** the ossification /
zealotry-collapse path (C8-P1-9) read this **one** quantity. Invariant: dogmatism is derived from
named state, making both downstream branches deterministic.

**WHERE:** **Belief and culture** (428–440), **Civilizations** (461–462), **The science** (431–433).

### C8-P2-3 — Inheritance partition determined by state; science discoveries are the objects that degrade; myth → worldview loop closed.

*Restatement:* the intact/corrupted/myth split has no determining state, and the science engine never
says its discoveries are the very objects that degrade and re-seed belief.

**THE FIX:** State that the **per-cell model/knowledge stock (C8-P1-3) is exactly what Knowledge
across the ages operates on at collapse.** The three-way partition is a **function of stated state**:
**institutional breadth + material/infrastructure dependence** of each body of knowledge (C8-P1-2/
C8-P1-5) crossed with **collapse severity** and **time since collapse** — broadly-held, low-dependency
knowledge **survives intact**; narrow or infrastructure-dependent knowledge **corrupts**; the rest
**degrades into myth**. Myth is **injected into the successor's worldview trait-frequency**, feeding
back as a **science prior** (C8-P1-4) — closing the cross-age myth → worldview → hypothesis loop.
Invariant: the partition is a deterministic function of collapse-time state, making the record
replayable; the species-as-hero / civilizations-as-chapters arc is grounded in degradation of real
science outputs.

**WHERE:** **Knowledge across the ages** (491–504), **The science** (418–424), **Belief and culture**
(497–498). **Knock-on:** C8-P0-1 (model stock as the degrading object), C8-P1-9 (deposit), C8-P1-3
(per-cell placement of survival/loss).

### C8-P2-4 — Distinguish record "reproduce" (re-run) from "re-render" (replay stored telling).

*Restatement:* "reproduce or re-render from seed+constants" conflates re-running the sim with
replaying a stored log.

**THE FIX:** State explicitly: **seed + constants alone re-run the simulation to the identical
record** (strong determinism / canonical reproduction; the log is redundant for this); the **stored
record enables fast re-rendering of the tellings without re-running**; and a **stored record must be
bit-identical to one produced by re-running from its header** (the auditable consistency that ties
back to C8-P0-3). Invariant: two distinct guarantees, with the cross-check that makes determinism
auditable.

**WHERE:** **What you get out of it — the record and its tellings** (506–525). **Knock-on:** C8-P0-3
(compositional determinism is what makes re-run reproducible).

### C8-P2-5 — Disease has a single owning engine (Life); civilizations read its output.

*Restatement:* the density-dependent disease process is read by both Life and Civilizations with no
single owner stated, risking double-applied or order-dependent mortality.

**THE FIX:** State that **disease is a single Life-owned per-cell process**. The civilization engine
**reads its per-cell mortality output as the plague-collapse trigger and applies no separate
mortality** — mirroring how the **surface radiation dose is produced by climate and read a second
time by biology**. Invariant: one producer, many readers — preserving conservation (C8-P0-2) and
determinism (C8-P0-3).

**WHERE:** **Civilizations** (462–463), **Life** (disease process, 319–329).

### C8-P2-6 — Complete the observable-sky phenomena enumeration feeding discovery.

*Restatement:* the witnessable sky is listed as only diurnal cycle + eclipses, while discovery leans
on "the sky" generally; seasons, the star and its light, and the migrating substellar point are real
elsewhere but ungathered.

**THE FIX:** Broaden the observable-sky statement (122–123) to name the **full set of witnessable sky
phenomena the world already produces**: the **diurnal cycle or its 1:1 absence**, the **seasonal
cycle**, **the star and the quality of its light**, **eclipses where orbits/moons allow**, and the
**migrating substellar point / long effective solar day on resonant worlds**. State these per-cell
time-varying patterns are the **sky phenomena the science engine draws on, bounded by realized sense
modalities** (the C8-P0-1 gate). **No new physics** — all already present at 76–90, 100–101, 112–114,
267. Invariant: the astronomy→discovery handoff is explicit, like insolation→GPP.

**WHERE:** **Astrophysics / observable sky** (122–123), **The science** (412–416). **Knock-on:** feeds
the C8-P0-1 perceivable-phenomenon catalogue.

---

## Coverage

All 18 consolidated findings and all 4 themes have a proposed fix above. SCI8-9 is covered inside
C8-P0-1 (provisional-adequacy framing). CIV8-6 is covered across C8-P0-2, C8-P1-3, C8-P1-9, C8-P2-3
(fracture/collapse/succession transitions stated explicitly in C8-P1-9). astrogeology contributed no
findings.
