# Iteration 8 — Consolidated Findings Register (Synthesis)

Synthesis of six expert reviews of the restored upper-half engines (science/discovery,
belief & culture, civilizations, technology, knowledge-transfer, record/tellings).

Contributing reviews and verdicts:
- astrophysics — APPROVE (1 P2)
- astrogeology — APPROVE (0 findings)
- astrobiology — CHANGES (1 finding, "Medium" → treated as P1)
- science-engine — CHANGES (9 findings, incl. 3 P0)
- systems — CHANGES (9 findings, incl. 2 P0)
- civilizations — CHANGES (8 findings)

## Shared framing (all fixes honor this — stated once)

- **Aggregate only.** Group / cohort / institution / trait-frequency are the units. No
  per-individual state except a small bounded cast of notable figures (which institutions
  and leaders count against).
- **Equal-area cell grid.** Cell = surface area / cell count. Every spatial process is a
  **per-cell stock** plus **cell-to-cell fluxes**, normalized so results are independent of
  cell count.
- **Determinism is sacred.** Same seed + constants → the same history, exactly. Per-engine
  determinism must *compose* into system determinism.
- **Qualitative planetary-scale bar.** No formulas, code, mechanics, or engineering
  precision; small fixed qualitative catalogues, not physics enumerations.
- **Conservation via reservoirs / fluxes / sinks.** Every quantity that is created,
  moved, or destroyed must balance on the global sum each step.
- **No privileged path / non-collapse.** No Earth-default funnel (water/solitary/fire-and-
  industry); the full outcome distribution stays reachable.
- **No AI / LLM, no network, terminal-only.**

---

## Cross-cutting themes

| Theme | Description | Consolidated findings |
|---|---|---|
| **T-A** | Upper-half engines state the right *ambitions* in prose but lack the *mechanism* that makes them happen — verbs without objects, named outcomes with no determining state. | C8-P0-1, C8-P1-1, C8-P1-2, C8-P1-4, C8-P1-5, C8-P1-6, C8-P2-2, C8-P2-3 |
| **T-B** | The social engines drop the cell-grid / aggregate / conservation invariants the lower half enforces — fluxes with no per-cell stock, mortality not returned to the reservoir, institutions unbounded. | C8-P0-2, C8-P1-3, C8-P2-1, C8-P2-5 |
| **T-C** | Deterministic *composition across engines* is unspecified — no inter-engine evaluation order, no read-old/write-new discipline, no canonical multi-civ resolution order, ambiguous replay semantics. | C8-P0-3, C8-P1-7, C8-P2-4 |
| **T-D** | Technology / knowledge / capability inputs are **free dials** rather than read from upstream world and body state (manipulators, tech foundation, perceivable phenomena, inheritance partition). | C8-P0-1, C8-P1-2, C8-P1-6, C8-P2-2, C8-P2-3 |

(A finding may serve more than one theme; the centerpiece P0 below sits at the T-A/T-D
junction.)

---

## P0 — must fix for a coherent true run

### C8-P0-1 — Science engine has no TRUE-STATE vs CIVILIZATION-MODEL separation, and no mechanized perceptual gate or emergent search (omniscience-or-stall) — **CENTERPIECE**

**Issue.** The science section names the verbs of discovery (form / test / confirm /
refine / compete / overturn, plus deliberate experiment) but never defines the objects.
There is no held **model stock** distinct from the simulation's hidden true-physics
variables; no **observation channel** that sense-filters the only ground truth available;
no **perceivable-phenomenon gate** mapping a lineage's sense modalities to which
phenomenon-classes are even representable; and no specified **generate-and-select loop**
with anti-omniscience and anti-stall bounds. As written an implementer either reads the
true variables directly (omniscience) or, lacking any defined search, discovers nothing
(stall) — or fills the gap with a forbidden scripted tech tree.

**Why it matters.** This is the load-bearing claim of the whole upper half: "different
senses laid over different worlds yield genuinely different bodies of knowledge," being
wrong, persistence of error, and overturning are all *impossible* unless the civilization's
model can diverge from truth and is bounded by what its senses can register. Without it the
engine collapses to one of two degenerate poles, voiding the section's purpose and the
non-collapse distribution.

**Sections.** The science — discovery and being wrong (397–424); Senses and minds (357–395).

### C8-P0-2 — Social-collapse mortality is not returned to the conserved population reservoir (dangling consumer)

**Issue.** Civilizations consume the Life population stock at emergence and kill people via
famine, plague, war, zealotry, and disaster — but only famine/plague/disaster point at
existing Life/Climate/Geology processes. **War and zealotry mortality, and population
displacement, have no producer link into demography.** The civilization engine reads
population but its lethal outputs are never wired back into the conserved cohort/population
bookkeeping.

**Why it matters.** Conservation is a hard global-sum constraint. Either population is
destroyed without accounting or it "dies" in the narrative while the demographic stock is
untouched — both break conservation and decouple the social story from the biosphere it is
a chapter of.

**Fix direction.** War/zealotry act as additional terms in the per-cell mortality field;
displacement moves population as a conserved cell-to-cell flux; all balanced on the global
sum, restoring the population→civilization→population loop.

**Sections.** Civilizations (446–469); Life (esp. demography/mortality); non-collapse (527–547).

### C8-P0-3 — No inter-engine evaluation order or read-old/write-new discipline; system determinism does not compose

**Issue.** Every upper engine declares itself "deterministic," but the doc never states the
**order in which engines update within a step**, nor a **read-old/write-new (double-buffer)
discipline** for the mutual couplings (worldview↔science, culture-distance↔contact,
disease↔plague). A "deterministic function of inputs" is only deterministic if the inputs
are read at a defined point in a defined order. (Multi-civilization pairwise resolution
order is the same hazard one level down — see C8-P1-7.)

**Why it matters.** Per-engine determinism does not compose into system determinism without
a fixed schedule. Two faithful implementations of "same seed + constants" could otherwise
produce different histories — exactly what the foundational determinism rule forbids — and
it makes the record's reproduction claim unverifiable.

**Fix direction.** State a fixed per-step engine evaluation order (star → interior →
climate → geology → life → senses/minds → science → culture → civilizations → technology →
knowledge-transfer → record) and require cross-engine reads to consume the previous step's
committed state.

**Sections.** Scope / determinism discipline; all upper-half engine sections (397–525).

---

## P1 — required for coherent dynamics

### C8-P1-1 — Civilization emergence trigger is specified backwards (stress, not surplus); no surplus→specialization→institution chain

**Issue.** Emergence is keyed on density "pressing against carrying capacity" (448–449) —
which is the Malthusian *stress* condition the doc itself uses for **famine collapse**
(460–461), not the *surplus* condition under which complex society forms. Worse, nothing
generates institutions, cohesion, or social differentiation: "civilization" is asserted as
already present rather than emerging from state, so the engine cannot distinguish a band
from a state, and hive/diffuse/manipulator-poor lineages silently inherit a human-like
institutional default.

**Why it matters.** As written, emergence and famine read the same cell state, structurally
coupling birth to imminent collapse and biasing every run toward a scripted
rise-and-immediate-fall. Without a generative complexity/cohesion state, fracture and
stagnation-collapse have nothing to act on.

**Fix direction.** Re-key emergence on sustained per-cell energy/biomass **surplus above
maintenance** in a contiguous cell cluster (with "dense enough" as a secondary necessary
condition). Carry social complexity + cohesion as a group-level aggregate that grows from
surplus and from mind-type/communication drivers, and erodes under sustained stress.

**Sections.** Civilizations (446–469); Life (energy surplus 302–307, carrying capacity
314–318); Senses and minds (387–391); non-collapse (527–547).

### C8-P1-2 — Technology / capability inputs are free dials, not selected from world and body state (manipulators + foundation)

**Issue.** Two coupled gaps. (a) Technology gates on the species' **manipulators** "from
Senses and minds," but Senses and minds never derives a manipulator capability — it appears
only as a focal-lineage *selection key* in Life (343), not as a generated body trait, so the
"(all from Senses and minds)" citation points at a source that does not contain it. (b) The
technology **foundation** (combustion / living chemistry / fields / tides / starlight) is
something the record "should recognize and name" but is never **derived from realized world
state**; with no selection rule the implementer's path of least resistance is to default to
combustion — the fire-and-industry privileging the section explicitly forbids.

**Why it matters.** Both break the determinism-from-state chain ("same world, different
foundation") and reopen the Earth-default door (silent hand-like manipulators; default
combustion) the non-collapse requirement shuts.

**Fix direction.** Add manipulator capability to Senses-and-minds morphology as a bounded
function of per-cell physical state + body plan, carried as a cohort trait-frequency,
explicitly allowed to be **absent**; have Life (343) and Tools (474–475) read it. Derive the
available foundation(s) deterministically from the per-cell GPP energy-source menu (263),
mineral/resource inventory (201–203), solvent/chemistry, and the body's manipulators —
combustion only where oxidizer + fuel + ignition-capable manipulators coexist, etc.;
multiple may coexist, none assumed.

**Sections.** Tools and the shape of progress (471–489); Senses and minds (357–395); Life
(focal-lineage selection 343, GPP menu 261–278); Geology (minerals 201–203); non-collapse
(527–547).

### C8-P1-3 — Per-cell stock + cell-to-cell flux missing for knowledge, belief, territory, and influence

**Issue.** Territory ("a set of cells"), influence, and knowledge/belief spread are declared
as cell-to-cell fluxes or group trait-frequencies, but **no per-cell area-normalized stock**
is named for the fluxes to be fluxes *of*. "A set of cells" reads as binary membership;
knowledge/belief diffusion is aspatial, unlike HGT in Life. "Two peoples touch" presupposes
a grid adjacency that is never tied to the grid.

**Why it matters.** The cell grid is the world's only geography. Without per-cell stocks,
frontier advance/recede and contested-cell partition cannot be expressed cell-count-
independently, isolation-driven divergence of knowledge cannot be localized, and
loss-on-collapse cannot be placed — the social layer silently leaves the grid the lower half
enforces for heat/sediment/nutrient.

**Fix direction.** Define per-cell (per-civilization) influence/control stocks with
expansion/contest as conservative cell-to-cell influence flux (frontiers = gradients); carry
knowledge/belief trait-frequencies per cell (or per-territory) propagating as cell-to-cell
fluxes along the same contact/dispersal links, mirroring HGT; anchor "two peoples touch" to
grid adjacency in the influence stock.

**Sections.** Civilizations (territory/influence 452, 456, 464–465); The science (group-level
knowledge 420–422); Belief and culture (442–444); Knowledge across the ages (491–504).

### C8-P1-4 — Worldview→science coupling is one-directional and unmechanized

**Issue.** Belief says worldview "biases the science engine… shapes which hypotheses a people
will even entertain and which it will dismiss before testing," but the science side never
names worldview as an input and neither side says *how* the bias acts. "Dismiss before
testing" is a strong claim with no lever.

**Why it matters.** Two civilizations reaching different accounts from identical evidence —
the stated goal — has nothing to produce it, and the dogma-driven "refuses the discoveries
that would have saved it" path (440) stays narrative.

**Fix direction.** Make worldview a group-level **prior over the model space**: a candidate
explanation's qualitative compatibility with the worldview trait-frequency multiplies into
its selection weight (C8-P0-1's loop) and can drop it below an entertainment floor =
"dismissed before testing." Couple it on both sides; dogma raises the floor toward rigidity.

**Sections.** The science (397–424); Belief and culture (426–444).

### C8-P1-5 — "Being wrong" lacks a persistence-and-correction mechanism (entrenchment + anomaly-driven overturn)

**Issue.** Mistaken beliefs that persist "for ages" or "never" correct are asserted, but with
no model stock and no overturn threshold there is no quantity that *makes* a belief persist
or eventually correct. Persistence and correction are narrative claims with nothing to
produce them.

**Why it matters.** The brief explicitly asks that wrongness, persistence, and correction be
modeled "not just decoration"; without an entrenchment term and an anomaly-driven correction
path, "carry for ages" vs "never do" are arbitrary rather than emergent.

**Fix direction.** Give each consensus explanation a group-level **entrenchment** that grows
with how long it is held and how much downstream knowledge/tech/institution rests on it,
raising the overturn margin a rival must beat; correction is the race between accumulating
anomaly pressure and entrenchment plus the worldview floor (C8-P1-4). Ties to C8-P0-1.

**Sections.** The science (418–424).

### C8-P1-6 — Experiment not distinguished mechanically from passive observation

**Issue.** "A civilization can build experiments to probe the world deliberately," but the
doc never says an experiment *does* anything different from passive observation, nor that it
depends on tools/manipulators. Experiment and observation are currently the same thing.

**Why it matters.** Deliberate probing is what lets a civilization resolve anomalies faster
than watching — the difference between empirical science and mere natural history; one of the
six review axes. Without it "experiment" is an empty word.

**Fix direction.** Model an experiment as an institution-level action gated by
tools/manipulator capability that targets a chosen perceivable phenomenon-class and yields a
sharper or otherwise-unavailable observation, raising the rate at which explanatory pressure
discriminates among rivals; instrument-bounded perception can *extend* but never escape the
modality bound (C8-P0-1). Depends on the manipulator derivation in C8-P1-2.

**Sections.** The science (404–406); Tools (471–478); Senses and minds (manipulators).

### C8-P1-7 — Multi-civilization / contested-cell resolution order is a determinism and conservation hazard

**Issue.** Civilizations may exist "side by side as rivals," with many pairwise encounters and
contested cells per step; the order of resolving encounters and applying territory/influence
flux is unspecified. Whichever civ is processed first can claim a contested cell first.

**Why it matters.** Iteration over an unordered set is the textbook source of non-determinism
in aggregate sims; an unordered loop yields seed-stable but implementation-unstable histories
and can double-count or drop conserved territory/population. Sits under C8-P0-3.

**Fix direction.** Require a canonical deterministic ordering of civilizations and of
contested-cell resolutions (stable civ index, stable cell index), resolving all pairwise
contact and flux simultaneously from previous-step committed state, as part of the cell-grid
flux discipline already used for sediment/nutrient/heat.

**Sections.** Civilizations (450–458, 464–465); Scope / determinism discipline.

### C8-P1-8 — Contact resolution omits resource pressure and rests on an undefined "rivalry pushed too far"

**Issue.** Trade-vs-war is decided only by cultural/belief distance and kinship; **resource
pressure / competition over contested cells is not a factor** (named only as a collapse
cause), and "rivalry pushed too far" is an undefined black box with no state behind it.

**Why it matters.** The engine cannot produce culturally similar neighbors fighting over
scarce land/water/minerals, nor culturally distant peoples trading because both profit;
outcomes track cultural distance alone — impoverished and deterministic-in-the-wrong-way.

**Fix direction.** Make trade-vs-war a function of **both** cultural/belief distance **and**
resource pressure at the frontier (per-cell surplus/scarcity + resource complementarity of the
two territories); replace "rivalry pushed too far" with this explicit determined state.

**Sections.** Civilizations (456–459); Belief and culture (440–441).

### C8-P1-9 — Collapse is a menu of single sufficient triggers with no compounding and no resilience/survival path

**Issue.** Collapse is six independently sufficient causes (famine/war/stagnation/zealotry/
plague/disaster). Real collapses are multi-causal and contingent — stressors compound and a
society usually survives any one alone — and there is **no modeled path by which a stressed
civilization survives, adapts, or recovers**: every trigger is a death. Combined with the
birth-at-stress gate (C8-P1-1) this guarantees every civilization eventually trips a trigger
and dies — itself a privileged, scripted arc.

**Why it matters.** A menu of one-shot kill switches yields mono-causal predictable falls and
forbids the resilient/long-lived civilization, collapsing the outcome distribution the
non-collapse requirement protects.

**Fix direction.** Make collapse a function of **accumulated stress across multiple coupled
pressures relative to the civilization's resilience** (surplus reserve, cohesion/complexity
from C8-P1-1, belief-flexibility) so a single shock is usually survivable; explicitly allow
*recover* and *persist/adapt* (contraction, relocation, belief reform) alongside fracture and
collapse.

**Sections.** Civilizations (459–464); Life/Climate/Geology (collapse-cause sources); Belief
and culture; non-collapse (527–547).

---

## P2 — correctness / completeness, lower urgency

### C8-P2-1 — "Institutions" introduced as entities without a cardinality bound

**Issue.** Knowledge/belief are correctly carried at "group and institution level," and
notable leaders are flagged as the bounded exception, but "institutions" (schools, orders)
are named as things a civilization *holds* and never bounded or defined as group-level
aggregates rather than enumerated entities.

**Why it matters.** An unbounded roster of named institutions is a back-door to individual-
like tracking, undermining the aggregate scaling discipline.

**Fix direction.** State that an institution is a group-level aggregate / trait-frequency
holder (a named distribution, not an enumerated entity); any institution or leader promoted to
individual treatment counts against the bounded notable-figures budget.

**Sections.** Civilizations (452–453, 466–469); The science (420–422); Knowledge across the
ages (503–504).

### C8-P2-2 — Dogmatism/zealotry has no determined onset or drift direction

**Issue.** Belief "drifts as a society succeeds, fails, and collapses" and can "harden into
dogma… ossify, and die," but the *onset* of dogmatism and the *direction* of drift are
unstated. Dogmatism is an outcome with no determining input, so the zealotry-collapse branch
cannot fire deterministically and the worldview→science bias cannot be computed.

**Why it matters.** Determinism requires dogmatism be a derived trait-frequency, not a
flourish; otherwise the stagnation/zealotry collapse cause is unreachable in practice.

**Fix direction.** Carry **dogmatism as a group-level trait-frequency** that rises under
rigidity-associated conditions (prolonged stability/isolation, repeated external threat,
entrenching success) and falls under discrediting shocks, read from the same
success/failure/collapse state at 437–438; both the science bias (C8-P1-4) and the
ossification-collapse path read this one quantity.

**Sections.** Belief and culture (428–440); Civilizations (461–462); The science (431–433).

### C8-P2-3 — Inheritance partition (intact / corrupted / myth) and its science-engine linkage are undetermined

**Issue.** On a fall, knowledge splits three ways (intact / corrupted / myth) but *what
determines which bucket* is unstated, risking an arbitrary (only nominally deterministic)
partition. Separately, the science engine never says its **discoveries are the very objects**
that undergo this degradation, nor that corrupted knowledge re-enters as a worldview prior —
so the two sections describe different "knowledge" and the cross-age myth→worldview→hypothesis
feedback loop is not closed.

**Why it matters.** The species-as-hero / civilizations-as-chapters arc depends on the science
engine's outputs being the thing that degrades and re-seeds belief; for a replayable record the
partition must be a function of state.

**Fix direction.** State the per-cell model stock (C8-P1-3) is what Knowledge-across-the-ages
operates on at collapse; the partition reads **institutional breadth + material dependence** of
each body of knowledge and **collapse severity** (broadly-held/low-dependency survives;
narrow/infrastructure-dependent corrupts or mythologizes); myth is injected into the successor's
**worldview trait-frequency**, feeding back into the science bias (C8-P1-4).

**Sections.** Knowledge across the ages (491–504); The science (418–424); Belief and culture
(497–498).

### C8-P2-4 — Record "reproduce" vs "re-render" semantics are conflated

**Issue.** The record "with its header — the seed and the constants — is sufficient to
reproduce or re-render the entire story," but the record is also a large log produced *during*
the run. "Reproduce from seed+constants" (re-run; log redundant) and "re-render from the
stored record" (replay a stored artifact; needs the full log) are two different guarantees.

**Why it matters.** If replay quietly depends on the stored log rather than re-running from
seed+constants, the determinism guarantee is only as good as the serialization and a divergence
would go undetected. Distinguishing the two makes determinism *auditable*; ties to C8-P0-3.

**Fix direction.** State explicitly: seed + constants alone re-run the simulation to the
identical record (strong determinism / canonical reproduction); the stored record enables fast
re-rendering of the tellings without re-running; a stored record must be bit-identical to one
produced by re-running from its header.

**Sections.** The record and its tellings (506–525).

### C8-P2-5 — Disease/plague read by two engines with no single owner stated

**Issue.** The density-dependent disease process is defined under Life and is also the
plague-collapse trigger under Civilizations, but the doc never states it has a **single
producer** both consume, versus two engines each independently advancing disease.

**Why it matters.** If both engines independently advance disease, mortality is applied twice
or order-dependently, breaking conservation (C8-P0-2) and determinism (C8-P0-3).

**Fix direction.** State disease is a single Life-owned per-cell process; the civilization
engine **reads** its per-cell mortality output as the plague-collapse trigger and applies no
separate mortality — mirroring how surface radiation dose is produced by climate and read a
second time by biology.

**Sections.** Civilizations (462–463); Life (disease process).

### C8-P2-6 — "Observable sky phenomena" sentence under-lists what discovery draws on

**Issue.** Line 122–123 enumerates the witnessable sky as only the diurnal cycle and eclipses,
yet science/discovery (413) leans on "the sky" as a general phenomenon source. Seasons, the
star itself and the quality of its light, and — on non-1:1 worlds — the migrating substellar
point / long effective solar day are all present and physically real elsewhere (76–90, 100–101,
112–114, 267) but not gathered under the statement discovery points at. No physics is wrong; the
astronomy→discovery handoff is sound only by inference.

**Why it matters.** Tightening makes the handoff explicit rather than implied, the way
insolation→GPP was made explicit in iter-5, and feeds the perceivable-phenomenon catalogue of
C8-P0-1.

**Fix direction.** Broaden line 122–123 to name the full set of witnessable sky phenomena the
world already produces (diurnal cycle or its 1:1 absence, seasonal cycle, the star and its
light, eclipses where allowed, migrating substellar point / long solar day on resonant worlds)
and state these per-cell time-varying patterns are the sky phenomena the science engine draws
on, bounded by realized sense modalities. No new physics.

**Sections.** Astrophysics / observable sky (122–123); The science (412–416); cross-feeds
C8-P0-1's phenomenon catalogue.

---

## Severity counts

- **P0:** 3 (C8-P0-1, C8-P0-2, C8-P0-3)
- **P1:** 9 (C8-P1-1 … C8-P1-9)
- **P2:** 6 (C8-P2-1 … C8-P2-6)
- **Total consolidated findings:** 18

---

## Appendix — merge-map (every original ID accounted for)

| Consolidated | Original IDs merged | Notes |
|---|---|---|
| **C8-P0-1** | SCI8-1, SCI8-2, SCI8-3 | Three science P0s merged: perceptual gate + true-state/model separation + emergent generate-and-select loop are one inseparable mechanism (the centerpiece). |
| **C8-P0-2** | SYS8-3 | Population reservoir dangling consumer / social-collapse mortality. |
| **C8-P0-3** | SYS8-1 | Inter-engine evaluation order + read-old/write-new. (Multi-civ ordering split to C8-P1-7.) |
| **C8-P1-1** | CIV8-1, CIV8-2 | Emergence-trigger-backwards + missing surplus→specialization→institution/cohesion chain merged (CIV8-2's complexity state is the fix half of CIV8-1). |
| **C8-P1-2** | AB8-1, CIV8-7, SYS8-8 | "Technology/capability inputs are free dials": manipulators (AB8-1), foundation selection (CIV8-7), and technology's consumer/world-action side incl. mineral draw-down (SYS8-8) all merged under T-D grounding. |
| **C8-P1-3** | SYS8-4, SYS8-5, SCI8-7 | Per-cell stock + cell-to-cell flux for territory/influence (SYS8-4), knowledge/belief spread (SYS8-5), and the science-side knowledge stock/spread (SCI8-7) merged — explicitly the flagged overlap. |
| **C8-P1-4** | SCI8-4 | Worldview→science prior; pairs with CIV8-5/C8-P2-2 (dogmatism onset) on the belief side. |
| **C8-P1-5** | SCI8-5 | Entrenchment + anomaly-driven correction. |
| **C8-P1-6** | SCI8-6 | Experiment as active probing (depends on C8-P1-2 manipulators). |
| **C8-P1-7** | SYS8-2 | Multi-civilization / contested-cell resolution order (under C8-P0-3). |
| **C8-P1-8** | CIV8-3 | Contact resolution: add resource pressure, define "rivalry pushed too far." |
| **C8-P1-9** | CIV8-4 | Compounding stress + resilience/recovery path. |
| **C8-P2-1** | SYS8-7 | Institutions cardinality bound. |
| **C8-P2-2** | CIV8-5 | Dogmatism onset/drift; feeds C8-P1-4 and C8-P1-9. |
| **C8-P2-3** | SCI8-8, CIV8-8 | Inheritance partition undetermined (CIV8-8) + science→inheritance typed-stock linkage / myth→worldview loop (SCI8-8) merged — explicitly the flagged overlap. |
| **C8-P2-4** | SYS8-6 | Record reproduce-vs-re-render semantics. |
| **C8-P2-5** | SYS8-9 | Disease single-owner. |
| **C8-P2-6** | AP8-1 | Observable-sky enumeration; cross-feeds C8-P0-1 phenomenon catalogue. |
| **C8-P2-? / CIV8-6** | CIV8-6 | See note below. |

### CIV8-6 disposition

CIV8-6 (fracture/collapse/succession not mechanically distinguished; fracture has no
territory/knowledge consequence) is **distributed across three consolidated findings rather
than given its own ID**, because its substance is already required by them:
- the **collapse** transition (vacate cells, drop complexity, leave inheritance deposit) is
  covered by C8-P1-9 (collapse mechanics) + C8-P0-2 (population/mortality flux);
- the **fracture** split (cell-set + belief trait-frequencies into two civs) and **succession**
  re-founding on cells carrying a deposit are covered by C8-P1-3 (per-cell influence/knowledge
  stocks make the spatial split/deposit expressible) + C8-P2-3 (inheritance partition and the
  deposit that succession draws from).

Carried forward as an explicit fix-stage note so it is not lost: when fixing C8-P0-2, C8-P1-3,
C8-P1-9, and C8-P2-3, state the fracture / collapse / succession cell-and-group-level
transitions explicitly (fracture = deterministic cohesion/doctrinal-distance split into
side-by-side rivals; collapse = vacate + deposit; succession = surplus-gated re-founding on
deposited cells).

### Deliberately dropped / no findings

- **astrogeology** — APPROVE, **0 findings**. Nothing to merge; the technology→geology
  materials link and collapse-by-disaster/famine links were confirmed correct and
  regime-gated.

### Coverage confirmation

All original finding IDs are accounted for:
AP8-1 ✓; AB8-1 ✓; SCI8-1 ✓ SCI8-2 ✓ SCI8-3 ✓ SCI8-4 ✓ SCI8-5 ✓ SCI8-6 ✓ SCI8-7 ✓ SCI8-8 ✓
SCI8-9 (see note) ; SYS8-1 ✓ SYS8-2 ✓ SYS8-3 ✓ SYS8-4 ✓ SYS8-5 ✓ SYS8-6 ✓ SYS8-7 ✓ SYS8-8 ✓
SYS8-9 ✓; CIV8-1 ✓ CIV8-2 ✓ CIV8-3 ✓ CIV8-4 ✓ CIV8-5 ✓ CIV8-6 ✓ CIV8-7 ✓ CIV8-8 ✓.

**SCI8-9 disposition.** SCI8-9 ("confirm/consensus reads as binary truth-acquisition rather
than provisional adequacy") is **folded into C8-P0-1**: it is the same omniscience risk viewed
from the framing angle, and is resolved by the same true-state/model separation — "confirmed"
becomes current best-supported provisional consensus carrying support + entrenchment, never a
truth flag. Recorded here so it is not mistaken for a dropped finding; it is covered, not
separate.
