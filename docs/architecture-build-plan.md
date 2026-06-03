# Ages — Architecture & Build Plan

*A staff-level architecture and phased build plan derived strictly from
[`../REQUIREMENTS.md`](../REQUIREMENTS.md), honoring its determinism, stepping, and
science-data-model design decisions, and pairing with the engine dependency view in
[`engine-diagram.md`](./engine-diagram.md).*

This is a **planning artifact**. It contains no application code. Where it is concrete it is
concrete about *shape and discipline*; where the spec is deliberately conceptual (the science
grammar, the foundations) it stays technology-light and defers to the spec.

---

## 1. Architecture Overview

### 1.1 Recommended language / runtime

**Primary recommendation: Rust.**

The spec's hard constraints select the runtime more than taste does. Tying each back to the doc:

| Requirement (source) | What it demands of the runtime | Why Rust fits |
|---|---|---|
| Determinism per build/platform/version, bit-identical re-run (Non-goals and constraints; see ../REQUIREMENTS.md, 'How it's modeled — scope & granularity') | Tight, predictable control over FP evaluation, reduction order, and the math library; no hidden JIT reordering or GC pauses that perturb scheduling | AOT-compiled, no GC, no JIT; FP contraction (FMA) and `fast-math` are off by default and controllable per build; `libm` can be pinned (see §5) |
| Performance over deep time, ~10⁹-equivalent integrated time on a normal computer (multi-rate, epoch-aware stepping — see ../REQUIREMENTS.md, 'How it's modeled — scope & granularity') | Linear-in-cells finite-volume updates at native speed; cheap structure-of-arrays loops | Zero-overhead abstractions, contiguous arrays, no boxing; competitive with C |
| No network, terminal-only (Non-goals and constraints) | Static, self-contained binary; no runtime services | Single static binary; mature TUI crates that need no network |
| Conservation / aggregate bookkeeping with no off-book leaks (see ../REQUIREMENTS.md, 'Conservation & contingency') | Strong typing to make "every flux is a paired debit/credit" and "no individual tracking" enforceable at the type level | Newtypes + the borrow checker give two **type-enforced** guarantees and leave one **runtime** guarantee. **(1) Encapsulation:** the conservation module's single `transfer` primitive is the **only `pub` mutator of any reservoir/stock**, so an engine that tries to move quantity by any other route **genuinely does not compile** — uncompilable-if-violated, not merely conventional. **(2) Non-aliasing:** reads of prior state go through `&` to the old arrays and writes go through `&mut` to disjoint new arrays, so an engine physically cannot read another engine's same-step partial write. **(3) Closure** (debit==credit) is the one invariant the type system **cannot** protect — `transfer` is exactly the place an arithmetic error would slip through — so it is checked at **runtime** by the tolerance assertion (§2.1) and `transfer` itself is **exhaustively unit-tested** as the single trusted mutator. |
| Coordinate-addressed RNG, stateless hash draws (see ../REQUIREMENTS.md, 'How it's modeled — scope & granularity') | A fast counter/hash-based generator with no shared mutable stream | Trivial to implement deterministically; no thread-local RNG temptation |

**Key tradeoff.** Rust's borrow checker and the discipline of structure-of-arrays raise the
cost of early prototyping versus a garbage-collected language (Go) or a numerics-friendly one
(C++ with Eigen, or even Python for the science prototype). The spec's two highest-uncertainty
pieces — the science data-model and the calibration harness (§5) — are exactly the parts where
fast iteration matters most. The recommended mitigation is to **prototype P2's science engine
in a throwaway high-level language against synthetic worlds**, then port the *validated design*
into the Rust kernel. The determinism guarantee only has to hold for the shipped Rust build; a
prototype that explores the design space does not need it.

**The prototype's authority is strictly bounded.** Its sole sanctioned purpose is **design
validation of the science search's recovery behavior on known-law worlds** — that the
generate-and-select search recovers a planted law's shape, composes in dependency order, stays
inside the caps, and can be wrong under sparse data. It is **never** a numerical or bit-parity
reference: the prototype and the Rust kernel are **never compared bit-for-bit**, and the
**golden-seed baseline is taken only from the Rust kernel**. The prototype is **retired after
P2 design-lock**; what survives as the standing regression harness is the **language-agnostic
synthetic known-law oracle worlds** (the planted-law worlds and their out-of-gate comparators),
not the prototype engine itself. To keep the port from silently shifting discovery order, the
**candidate-ranking / tie-break ordering layer is shared by contract** — a single canonical-ordering
API whose contract is the spec's stable order: candidate order = the lexicographic stable
**content-key tuple** (shown here in its arity-1 form `(sense-id, phenomenon-id, relation-type-id)`;
for arity ≥ 2 it is the sorted per-channel `(sense-id, phenomenon-id)` keys then `relation-type-id`,
with the ordered-vs-unordered convention per relation-type — see §5.3 and the spec), never allocation
or admission order (see ../REQUIREMENTS.md, 'The science — discovery and being wrong'). A **cross-implementation
discovery-order parity check** (prototype vs. Rust agree on candidate *ordering*, not on numeric
scores) is on the P2 verification list.

**Porting risk to name explicitly.** The prototype will, for speed, use Euler integration and a
sequential RNG — exactly the two disciplines the kernel forbids (the closed-form accumulator of
§4.5, the coordinate-addressed RNG of §1.3). Porting the prototype's gate and accumulator logic is
therefore a **redesign of the update rules, not a line-for-line translation**, and the redesign can
silently reintroduce Euler divergence or stream-order dependence if done carelessly. The mitigation
is to **write the P0 golden-seed and multi-rate harnesses against the Rust kernel *before* porting
the prototype's gate logic**, so the correct discipline is enforced by a failing test the moment a
Euler accumulator or a sequential draw slips in, rather than discovered at calibration time.

**Alternatives considered.** C++ buys the same control and ecosystem maturity but loses the
type-level conservation/aggregate enforcement and is more error-prone under the strict
no-off-book-mutation rule. Go's GC and weaker FP control make per-build bit-identity harder to
pin. Both are viable; Rust is the recommendation because it makes the spec's *invariants*
mechanically enforceable rather than merely conventional.

**Fixed-point escape hatch.** The doc names holding all durable state in fixed-point as the
route to *true cross-machine* bit-identity, at large engineering cost, and explicitly does
**not** adopt it now. This plan honors that: durable state is `f64`, determinism is scoped
per build/platform/version, and fixed-point remains a documented future option (§5) — not a P0
task. Choosing Rust keeps that door open: a later fixed-point migration is **localized to the
numerics layer** behind the newtypes rather than a system-wide rewrite — with the caveat that it
is **not** a free type-swap. The transcendental evaluations (`exp`, `expm1`, `log`, the inverse-CDF
path) and the conservation **tolerance derivation** are genuine fixed-point engineering work, not
mechanical substitutions, since fixed-point changes how each is conditioned and bounded.

### 1.2 Core architectural shape

The whole system is organized around a **pure deterministic step kernel** with all I/O at the
edges:

```
                          STEP KERNEL (pure)
   header (seed + ┌─────────────────────────────────────────────────────┐
   all constants  │  step : (WorldState, Schedule) ->                   │
   + fingerprint) │    Result<(WorldState', [Event]), StepError>        │  events +
   ───────────────▶│   - reads ONLY committed prev state via &          │  diagnostics
        │          │   - writes ONLY disjoint new arrays via &mut       │──────────▶ EDGE
        │          │   - draws ONLY from coordinate RNG                  │   - persists record
        │          │   - every flux via conservation `transfer`         │   - consumes the
        │          │   - fixed engine order, read-old/write-new         │     diagnostic channel
        │          │   - NO I/O, NO logging, NO clock inside engines     │   - RENDERERS (pure views)
        │          └─────────────────────────────────────────────────────┘     history / live / prose
        ▼
   (the ONLY run-determining input)
```

Load-bearing properties of this shape, each tied to the spec:

- **Pure kernel, failures are values, I/O at the edges.** `step` is a pure function of committed
  state and the schedule; it performs no I/O, reads no clock, and consults no global mutable state.
  Its signature returns `Result<(WorldState', [Event]), StepError>`, so **conservation,
  admissibility, and schema failures are returned values, not side effects** — they never `panic!`,
  never log, never `eprintln`. **Logging inside engines is forbidden**: any diagnostic an engine
  wants to surface is routed through a **returned structured diagnostic channel** that the edge
  consumes. **Conservation-residual and admissibility-exhaustion failures are returned `StepError`
  values** that the **edge** renders to a `RunAborted` beat; a **panic-unwind `RunAborted`** is
  emitted by the **edge's `catch_unwind` boundary** (never by the pure kernel) and is **best-effort**
  — if the panic prevents the flush, the consumer falls back to a truncated-stream banner (see
  ../REQUIREMENTS.md, 'What you get out of it — the record and its tellings'). This is what makes
  "the same seed and constants produce the same history" (see ../REQUIREMENTS.md, 'How it's modeled
  — scope & granularity') a property of a function rather than a hope, and it is what lets
  **reproduce** (re-run from the header) and **re-render** (regenerate tellings from the stored
  record) be cleanly separated (see ../REQUIREMENTS.md, 'What you get out of it'). The header —
  seed + *all* versioned constants + version/build/platform fingerprint — is the complete and only
  source of run-determining inputs.

- **Non-aliasing: read-old via `&`, write-new via `&mut`.** Every cross-engine read borrows the
  *previous* committed state through a shared reference `&`; every write goes through a `&mut`
  borrow of a **disjoint** new array. The borrow checker therefore enforces **non-aliasing** — an
  engine physically cannot read another engine's same-step partial write — at compile time. The
  closure invariant (debit==credit) is a separate, *runtime* guarantee (see §2.1).

- **World state as per-cell structure-of-arrays keyed by stable indices.** Every spatial
  quantity is an array indexed by a stable cell index; every per-civilization quantity by a
  stable civilization index; every trait as a fixed-dimension trait-frequency vector (never a
  growing set of discrete entities — see ../REQUIREMENTS.md, 'Life', the fixed-bin trait basis and
  fixed-K lineage-slot array). This is the equal-area cell grid as the world's only geography (see
  ../REQUIREMENTS.md, 'How it's modeled — scope & granularity'), and the structure-of-arrays layout
  is what makes the canonical-cell-order reductions of §4 both fast and pinnable.

- **Coordinate-addressed RNG.** All randomness is `value = F(seed, draw-schema version,
  macro-tick, hierarchical sub-step coordinate, engine-id, cell-index, civ-index, purpose-tag)` —
  a stateless counter-based hash of an address struct with pinned, non-overlapping field widths, no
  shared stream (see ../REQUIREMENTS.md, 'How it's modeled — scope & granularity'). Because draws
  are addressed by *where and why*, adding/removing/reordering a draw in one engine perturbs no
  other. The soft-gate hazards draw their per-event quantiles from this same scheme (see
  ../REQUIREMENTS.md, 'Keep the full range reachable — the non-collapse requirement', and the
  soft-hazard draws in 'How it's modeled'), each path from its own coordinate so no path inherits
  another's luck.

- **Event-sourced record as the canonical product; renderers as pure views.** The kernel emits
  the in-memory event/keyframe stream; the **record** (event/keyframe-based, not a dense per-step
  dump — see ../REQUIREMENTS.md, 'What you get out of it') is the canonical truth, but its
  **on-disk persistence is strictly an edge concern**: engine 12 (Record) owns only the in-memory
  event/keyframe *value*, and the edge writer applies backpressure and serializes it (NDJSON, see
  the spec) outside the pure kernel. History, live view, and prose are **pure, deterministic views**
  over the record, assembled from templates and grammars, never an LLM (Non-goals and constraints).
  Re-render is deterministic *by construction*; reproduce is deterministic *per build/platform/version*.

### 1.3 The four cross-cutting disciplines as foundational modules

The spec's four disciplines are not advice scattered through the engines; they are **foundation
modules every engine sits on top of**:

1. **Numerics / RNG layer.** Owns the coordinate-addressed generator, the seed→prior quantile
   expansion (the named seed prior — see ../REQUIREMENTS.md, 'How it's modeled — scope &
   granularity', and 'Keep the full range reachable — the non-collapse requirement'), the
   per-event soft-gate draws, the pinned FP conventions, and the canonical reductions that every
   global sum must use: the f64 path is a **fixed-shape pairwise (binary-tree) sum whose shape is a
   pure function of `N_cells`** (Kahan-class sequential compensation is **not** partition-count-
   invariant and is **not** the f64 path), and the recommended path is **integer / fixed-point**,
   exact and genuinely order-independent. Parallel reductions reconstruct that exact `N_cells`-keyed
   tree shape (or the exact integer sum), so the canonical f64 sum is **thread-count-invariant
   because the tree shape is fixed by `N_cells`** — a record is byte-identical at 1, 2, or N threads;
   the unconditional **"regardless of partition" bit-for-bit claim is reserved for the integer /
   fixed-point path**. *Discipline owned:* determinism at the bit
   level. The "version"
   field of the RNG address tuple is a **draw-schema version** — a small integer bumped only when a
   draw is added, removed, or repurposed across an engine boundary — and is **distinct from the
   record header's version/build/platform fingerprint** that scopes per-build FP determinism (§2.3).
   Both are carried in the header and both are frozen before a golden-seed baseline is taken;
   changing a constant's *value* changes neither (it perturbs trajectories but not the draw schema
   or the build identity).

2. **Cell grid.** Owns the equal-area tessellation, the stable cell index, the fixed neighbor
   ordering, and the area-per-cell that rescales when planet size changes. Every per-cell stock
   and every cell-to-cell flux is expressed against this module. *Discipline owned:* the
   cell-grid + area-normalization rule.

3. **Conservation / reservoir bookkeeping.** Owns the named reservoirs and the *paired
   debit/credit* primitive: a flux is one operation that subtracts from A and adds the identical
   integrated amount to B, so the global sum closes by construction regardless of cell count or
   step size. Owns the read-only tolerance assertion (validation, never renormalization) and the
   positivity/step-admissibility check that feeds the scheduler. *Discipline owned:* conservation
   exact by construction.

4. **Scheduler.** Owns the master clock, the macro-step/fine-sub-step nesting, the epoch
   classifier (sterile-quiescent / biospheric-quiescent / biospheric-active / civilizational / catastrophe-active) with
   hysteresis, and the step-size policy — a pure function of committed state + constants (see
   ../REQUIREMENTS.md, 'How it's modeled — scope & granularity', the multi-rate epoch-aware
   stepping). Drives the engines in the fixed inter-engine order
   under read-old/write-new, recursively within sub-steps. *Discipline owned:* deterministic
   composition + multi-rate stepping.

   The **intra-macro-step nesting is specified exactly**, since the choice changes the
   biology↔climate feedback and the O2 conservation balance: the **slow engines fire once at
   macro-step start**; then **N_sub fine sub-steps** run, each firing the **intermediate engines
   (Climate, Geology-surface) in canonical order, then the fast engines in canonical order**, every engine
   reading the **previous sub-step's committed intermediate state**; **Geology's deep-volatile
   sub-component fires once per macro-step on the slow tier**, not in every fine sub-step. The record
   sees the **final sub-step as the macro-step transition**. On a sterile-quiescent world N_sub = 1 and the
   intermediate engines ride the coarse step. This nesting (intermediates inside every fine
   sub-step, not once per macro-step) is a **run-determining constant carried in the header**
   (§2.3) and is reflected in the engine-diagram cross-cutting box.

Every engine in §2 is a pure transform that the scheduler invokes; it reads committed state
through the cell grid, draws through the RNG layer, and moves quantity only through the
conservation layer's paired-flux primitive. No engine may bypass these.

---

## 2. Module / Component Breakdown

Notation: each row gives the component's **responsibility**, the **quantity it owns** (the
authoritative stock/state nothing else may write), its **inputs** (read from previous committed
state), and its **key risks**.

### 2.1 Foundational layers

| Component | Responsibility | Owns | Inputs | Key risks |
|---|---|---|---|---|
| **Numerics / RNG** | Stateless coordinate-addressed draws; seed→prior quantile expansion; per-event soft-gate quantiles; pinned FP + canonical reductions | The RNG function; the canonical-sum primitive | seed, version, address tuples | FP non-determinism if reductions/FMA/libm not pinned (§5) |
| **Cell grid** | Equal-area tessellation; stable indices; fixed neighbor order; per-cell area | Cell topology + area | planet radius (from seed prior) | Equal-area scheme must give stable neighbor order at all grid sizes |
| **Conservation / reservoirs** | The single `pub` `transfer` primitive (paired debit/credit) — the only public reservoir mutator; terminal sinks; read-only tolerance assertion; positivity admissibility test | The named reservoir totals and the closure invariant | all engine fluxes | `transfer` is the one place the type system cannot enforce closure — exhaustively unit-tested; a residual then fails the run (never clamps) |
| **Scheduler** | Master clock; macro/fine nesting; epoch classifier + hysteresis; step-size policy (incl. the **coupling-CFL ceiling** — macro-Δt × coupling-rate < versioned cap per tightly-coupled engine pair, bounding the first-order inter-engine splitting lag, parallel to the rΔt ceiling); drives fixed engine order under read-old/write-new | The step schedule (`Δt_macro`, `N_sub`, epoch class) | committed aggregates (biomass, civ count, open-catastrophe flag), constants | Rate chatter without hysteresis; coarse step jumping a tipping threshold; macro-step exceeding the coupling-CFL of a tight pair (climate↔biology, climate↔geology thermostat) |

### 2.2 The twelve engines (run in this fixed order each macro-step)

| # | Engine | Rate class | Responsibility | Owns (quantity) | Inputs (prev committed) | Key risks |
|---|---|---|---|---|---|---|
| 1 | **Star** | slow | Stellar evolution; per-cell time-varying insolation; XUV; spin-orbit resonance; sky phenomena | Insolation flux, XUV, luminosity, spectral band; the **orbital-and-spin energy reservoir** (source of tidal dissipation, debited by Interior's paired transfer) | stellar mass, orbit, eccentricity, tick | Resonance continuum must stay reachable, not snap to 1:1 or fast |
| 2 | **Interior** | slow | Heat budget (radiogenic+primordial+tidal − loss); tectonic regime fork; dynamo strength; **executes the once-per-macro-step Interior-owned paired transfer** debiting the Star-owned orbital/spin-energy reservoir and crediting the interior-thermal reservoir (evaluated from prior-committed state) | Mantle temperature, tectonic regime, dynamo field | heat endowment, prior-committed orbital/spin energy (tidal heating), regime (self-feedback) | Bistable fork must keep both basins; regime-dependent loss feeds the temp that selects it |
| 3 | **Climate** | intermediate | Greenhouse from composition; solvent heat transport; per-cell surface radiation dose; runaway/snowball tipping | Per-cell temperature, atmospheric column, radiation dose | insolation, XUV, dynamo, carbon/N stocks, solvent | Stiff tipping must land on a step boundary; thermostat is contingent and may stall |
| 4 | **Geology** | slow (deep volatiles) / intermediate (surface) | Erosion/weathering/sediment transport; per-cell minerals + nutrient stock; carbon/N loop; impacts & LIPs | Per-cell mineral & nutrient stocks; crustal carbon | tectonic regime, climate, escape sink | Conservative transport must close; LIP/impact pulses must be paired fluxes |
| 5 | **Life** | fast | Cohort demography; GPP & trophic cap; reproductive traits; dispersal; disease; abiogenesis & complexity & focal-lineage soft hazards; mortality field (sole owner of all death) | Per-cell population/cohort reservoir; trait-frequencies; the one mortality field | insolation, climate, nutrient, radiation dose, gravity, surplus | Trait space must be fixed-dimension (bounded); soft hazards + leaky accumulators must produce boom-bust, not smooth climb |
| 6 | **Senses / Minds** | fast | Body size/plan/metabolic tempo from physical state; manipulator capability; sense modalities; mind-type (solitary/hive/diffuse) emergence soft hazard | Body & sense trait-frequencies; manipulator capability; mind type | gravity, medium, thermal regime, solvent, complexity state | All three mind types must be reachable; manipulator capability may be absent |
| 7 | **Science** | fast | Observation gate; observed-variable channels; hypothesis generate-and-select over the relation grammar; per-cell knowledge graph; consensus/entrenchment/anomaly | Per-cell knowledge/model stock (the graph) | sense modalities, realized phenomena (gated), worldview prior | **Highest uncertainty**: buildability of the relation-grammar + bounded-cost search (§5) |
| 8 | **Belief** | fast | Worldview (prior over model space); religion; dogmatism; belief drift; cultural distance | Per-cell belief trait-frequencies; dogmatism | success/failure/collapse state, inherited myth | Dogmatism must feed both science floor and collapse path consistently |
| 9 | **Civilizations** | fast | Surplus-triggered emergence; territory/influence flux; trade-vs-war; fracture/collapse/succession; deposits social deaths into Life's mortality field | Per-cell influence/control stock; cohesion/complexity aggregates | surplus (Life), belief distance, disease & disaster (read, not re-run) | No private death ledger; multi-civ resolution in stable index + stable cell order |
| 10 | **Technology** | fast | Capability = (knowledge subgraph × manipulator capability × per-cell resources); resource draw-down, emissions, land-use as conservative fluxes; experiment gating | Capability state; tech-driven fluxes | knowledge graph, manipulator capability, minerals/nutrients | "No single ladder" must be mechanized by the graph, not authored as a menu |
| 11 | **Knowledge** | fast | Inheritance partition on collapse (survive/corrupt/myth) by breadth × dependence × severity; inheritance deposit; myth → successor worldview | The fossilized fraction of the model stock; deposits | knowledge graph, collapse-time state | Partition must be a deterministic function of stated collapse state |
| 12 | **Record** | — | Emit the **in-memory** canonical event/keyframe value from the committed transition (on-disk persistence is an edge concern, not this engine); emit the **after-the-fact development-"character"/archetype label value** computed over the discovered subgraph + realized history into the record (per REQUIREMENTS-TUI N-9a) so renderers print it verbatim | The in-memory event/keyframe stream value; the core-emitted development-character/archetype label field | the committed state transition + events | Must stay event/keyframe-sparse over deep time (see ../REQUIREMENTS.md, 'What you get out of it — the record and its tellings') |

**Geology runs at two rate classes as one engine.** The spec clocks deep volatile reservoirs as
slow but the geological surface as intermediate, so Geology is split into (a) a **deep-volatile
sub-component** — the mantle store, long-term outgassing, and exogenous delivery — clocked **slow**,
and (b) a **surface sub-component** — per-cell nutrient/mineral stocks, weathering, sediment
transport, impacts and LIPs — clocked **intermediate**. The scheduler drives them as one engine at
the two rates, writing into **separate committed arrays**, and **both arrays are summed by the
conservation assertion** so the C/N/O loops still close across the rate boundary. The engine-diagram
annotates Geology "(slow: deep volatiles / intermediate: surface)".

### 2.3 Record, renderers, CLI, calibration

| Component | Responsibility | Owns | Inputs | Key risks |
|---|---|---|---|---|
| **Record writer / format** (edge) | Canonical, lossless, event/keyframe-based store; header carries seed + all constants + fingerprints; the **edge writer** serializes engine 12's in-memory value to NDJSON and applies backpressure (on-disk persistence is the edge's job, not the kernel's) | The on-disk canonical product | engine 12's in-memory event/keyframe value | Must be lossless enough to re-render every telling without re-running |
| **Outcome-class classifier** (P0/P1) | Trivial pure reader over the record that maps a finished run to its **outcome class** (dead/frozen/boiled/microbial/complex-without-minds/each extreme/each mind type/each foundation) — emitting a label for every census row the per-path parity check floors, so its output domain provably covers that check's input domain; the only "renderer" the early census harness needs | nothing (read-only) | the record | Class boundaries must be deterministic functions of recorded state, not display heuristics |
| **Tellings** (history / live / prose, P4) | Pure, deterministic views over the record; prose from templates + grammars; print the **core-emitted development-character/archetype label verbatim** (renderers never classify the subgraph themselves, per REQUIREMENTS-TUI N-9a) | nothing (read-only views) | the record | Re-render must be order-fixed and LLM-free |
| **CLI** | Terminal-only entry: seed in, run / reproduce / re-render, watch live view | nothing | header, record | Must keep all I/O at the edge of the pure kernel |
| **Outcome-census ensemble harness** | Build-time **first-class build item** (own effort): run a large seed ensemble, measure realized outcome distribution via the classifier, tune gate sensitivities + prior spreads as versioned constants, freeze; standing acceptance test | The versioned constants table (build-time only) | many seed-addressed runs | **Highest uncertainty**: convergence of the joint conditional fit, or an **empty feasible region** (§5) |
| **Science known-law oracle harness** | Build-time **first-class build item** (own effort): the language-agnostic synthetic known-law oracle worlds that validate the science search's recovery behavior and stand as its regression test (§5.1, item 1) | the planted-law worlds + out-of-gate comparators | synthetic worlds | Must stay language-agnostic so it outlives the retired prototype |

**Header is a schema-versioned struct, not a loose bag of constants.** "The header is the complete
and only source of run-determining inputs" is made normative by enumerating every run-determining
field in a **schema-versioned struct**: the seed; the P5 gate-sensitivity and prior-spread table; the
epoch-classifier thresholds and hysteresis widths; the accumulator λ values; the scheduler step-floor
and per-epoch sub-step counts; the RNG **draw-schema version** (§1.3); the grid cell count; the fixed
parallel-reduction partition count (§4.5); and the fixed engine + nesting order. It also carries the
two non-version identity fingerprints — the **constants-content fingerprint** (a hash over the
canonical serialization of the run-determining constants *values*) and the **build/platform
fingerprint** — and, distinct from all of these, the **record/event-stream (feed/projection) schema
version** that versions the *layout* of the event and keyframe payloads (see ../REQUIREMENTS.md, 'The
render feed — what the simulation exposes to its tellings').

**The version gate is split, because re-render and reproduce read different things.**

- **Re-render gates on the record/event-stream (feed/projection) schema version ONLY.** Re-render
  reads the stored event/keyframe stream and **never re-runs the kernel**, so it depends only on the
  payload layout. A **draw-schema-version bump must leave re-render of old records working** — a new
  draw schema changes only what a *re-run* would draw, not how to read an already-stored stream — so
  the CLI must not refuse re-render of an old record merely because its draw schema is stale.
- **Reproduce gates on the FULL header** — the **draw-schema version + the constants-content
  fingerprint + the build/platform fingerprint** — because re-running from the header must reproduce
  the kernel's exact arithmetic, which all three pin. The CLI **refuses to reproduce** a record whose
  draw schema, constants content, or build fingerprint it does not match, rather than silently
  filling defaults or producing a divergent history.

These are **distinct gates**, and conflating them is a defect: a layout-only feed bump must not block
reproduce of a still-valid run, and a draw-schema or constants bump must not block re-render of an
old record. This is the auditable form of "header is the complete and only source of run-determining
inputs."

---

## 3. Build Order (phased roadmap)

Each phase is **independently testable before the next begins**. The dependency arrows below
are hard: nothing in a later phase compiles meaningfully without the earlier substrate.

### Phase diagram

```
 P0  Determinism substrate
 ┌───────────────────────────────────────────────────────────┐
 │ numerics+RNG · cell grid · conservation harness ·          │
 │ scheduler (epoch/step policy) · record format ·            │
 │ trivial record→outcome-class classifier ·                  │
 │ GOLDEN-SEED determinism test                               │
 └───────────────────────────────────────────────────────────┘
        │ (every later engine sits on this)
        ▼
 P1  Lower-half world engines        ── first end-to-end milestone:
 ┌───────────────────────────────┐      a seed -> dead/microbial world
 │ Star → Interior → Climate →   │      + a rendered planetary history
 │ Geology → Life                │      + constraint-vs-DoF feasibility ledger
 └───────────────────────────────┘
        │
        ├──────────────▶ P1.5  parallel feasibility track
        │              ┌───────────────────────────────────┐
        │              │ reduced grid · P1 engines + crude  │
        │              │ P2/P3 gate stubs + abstract late-  │
        │              │ gate stand-ins (own bands + own    │
        │              │ coords) · early census slice ·     │
        │              │ feasible-region (non-empty) probe  │
        │              └───────────────────────────────────┘
        ▼
 P2  Minds + Science (HARDEST)       ── prototype in isolation first
 ┌───────────────────────────────┐      against synthetic worlds with
 │ Senses/Minds · Science engine │      KNOWN laws (oracle harness);
 │ (relation grammar + graph)    │      RETIRE prototype after design-lock
 └───────────────────────────────┘
        │
        ▼
 P3  Upper-half social engines
 ┌───────────────────────────────┐
 │ Belief · Civilizations ·      │
 │ Technology · Knowledge        │
 └───────────────────────────────┘
        │
        ▼
 P4  Tellings (renderers)
 ┌───────────────────────────────┐
 │ history-with-maps · live view │
 │ · prose                       │
 └───────────────────────────────┘
        │
        ▼
 P5  Full calibration + acceptance
 ┌───────────────────────────────┐
 │ outcome-census harness ·      │
 │ rarity floors · parity ·      │
 │ standing acceptance test      │
 └───────────────────────────────┘
```

### P0 — Determinism substrate

- **Delivers:** the four foundation modules (numerics/RNG, cell grid, conservation, scheduler),
  the record format with header, the **trivial record→outcome-class classifier** (the only renderer
  the early census harness needs — the three tellings wait for P4), and a **golden-seed determinism
  test** — all standing alone, exercised by a trivial placeholder engine that just moves a quantity
  by paired flux.
- **Verified by:** (a) a fixed seed produces byte-identical state and record across two runs of
  the same build; (b) the conservation tolerance assertion passes on the placeholder fluxes; (c)
  the step-size policy + epoch classifier produce a reproducible schedule from a synthetic state
  trace, with hysteresis preventing chatter on a marginal trace; (d) coordinate-RNG order-
  independence: inserting a dummy draw in the placeholder engine leaves all other draws unchanged;
  (e) **thread-count invariance**: the same seed run at 1, 2, and N threads yields a **byte-identical
  record**, with parallel reductions reconstructing the **fixed `N_cells`-keyed pairwise-tree shape**
  (or the exact integer sum) under the **fixed, header-recorded partition count** (§4.5), not the
  detected CPU count — f64 byte-identity holds because the tree shape is fixed by `N_cells`, not
  because any accumulator is order-independent.
- **Why first:** everything else is a deterministic function of these. If determinism, the
  paired-flux primitive, and the scheduler are not solid, no engine above can be trusted.

### P1 — Lower-half world engines (Star → Interior → Climate → Geology → Life)

- **Delivers:** a runnable planetary history. The **first end-to-end milestone**: a seed expands
  through the prior into a world, the slow/intermediate/fast engines run under the scheduler, and
  the seed yields a **dead, frozen, boiled, or microbial world** plus a rendered (even if crude)
  history of its planetary life. Also a named deliverable: the **constraint-versus-degrees-of-freedom
  feasibility ledger** (see ../REQUIREMENTS.md, 'Keep the full range reachable') — every census band
  and rarity floor enumerated as a scalar constraint and every tunable constant as a degree of
  freedom — the artifact the P1.5 track exercises to show the feasible region is non-empty.
- **Verified by:** (a) conservation closes across the full lower-half run at all step sizes; (b)
  positivity admissibility never lets a reservoir go negative — verified by deliberately seeding
  a near-depletion world and checking the scheduler shrinks the step; (c) the tectonic fork,
  runaway, and snowball each occur on hand-picked seeds (range smoke-test, not yet calibrated);
  (d) a microbial biosphere shows the required **boom-bust, non-monotonic** population shape **on a
  quiescent, catastrophe-free world** — the endogenous host-pathogen / maturation-lag oscillator
  (see ../REQUIREMENTS.md, 'Life'), not an exogenous-impact shake — proving the non-monotonicity is
  structural rather than catastrophe-driven; (e) golden-seed determinism still holds end-to-end.
- **Why here:** Life depends on Climate/Geology/Star/Interior outputs; these are the bulk of the
  conserved-reservoir physics and must be stable before the social layer reads them.

### P1.5 — Parallel feasibility track (early calibration probe)

- **Delivers:** the thin vertical census slice of §5.1 — a **reduced grid**, the **real P1 engines**,
  **crude P2/P3 gate stubs**, and **abstract late-gate stand-ins** (each with its own band constants
  and own seed-addressed coordinate), running a seed ensemble against the **dead-majority** and
  **complex-life-without-minds** census bands plus the late-gate stand-ins.
- **Verified by:** the **feasible region is demonstrated non-empty** on the full constraint vector —
  the constraint-vs-DoF ledger admits at least one setting — and the harness **distinguishes "did not
  converge" from "feasible region empty"** (an empty region is a design fault to be fixed by adding a
  lever, not by running the optimizer longer). It validates **plumbing + the FULL constraint vector
  with placeholder physics**, never a truncated constraint set with real early physics.
- **Why here / parallel:** the spec requires calibration feasibility to be probed *as early as a
  partial gate chain exists*; this runs alongside P2/P3 so the conditioning structure and per-path
  parity constraints are present early. The **full P5 fit stays last**.

### P2 — Senses/Minds + the Science data-model engine (the hardest)

- **Delivers:** body/sense/manipulator derivation, mind-type emergence, and the **science
  engine**: observation gate, observed-variable channels, the authored relation grammar, the
  generate-and-select search, the per-cell knowledge graph with derived-channel publication, and
  consensus/entrenchment/anomaly.
- **Prototype-in-isolation mandate:** before wiring into the kernel, build the relation-grammar /
  knowledge-graph search **standalone against synthetic worlds with known laws** (e.g. a world
  where a known periodicity and a known threshold exist), and confirm the engine discovers them,
  composes a wave only after a periodicity node publishes a phase channel, stays inside all the
  caps (channels, arity, candidates/step, live hypotheses, graph depth), and can be **wrong**
  under sparse data. This de-risks the borderline-fatal piece (see ../REQUIREMENTS.md, 'The science
  — discovery and being wrong'). The prototype's authority is **design validation only** (never
  bit-parity with the kernel); it is **retired after P2 design-lock**, leaving the language-agnostic
  known-law oracle worlds as the standing regression harness.
- **Verified by:** (a) on synthetic known-law worlds, the engine recovers the law's *shape* and
  not before its dependencies exist — including the **joint (contingency-grid / derived-quantity)
  summary** recovering a threshold/gated or conserved/trade-off law, not marginals alone; (b)
  per-step cost is flat (does not grow with deep time) — measured by stepping a synthetic world far
  forward and watching cost stay bounded; (c) anti-omniscience audit: no model-side stage reads a
  quantity, the gate is the sole writer of observations, admission scores only the post-gate summary;
  (d) anti-stall: a structured channel always yields a confirmable node, including for a
  manipulator-poor lineage via the passive-observation anomaly channel; (e) determinism of the
  search including stable candidate-tie-break order; (f) **dependency-protected eviction**: at the
  live-hypothesis cap, a node with live descendants or an in-use published derived channel is never
  evicted, and a deep dependency chain assembles under the cap instead of thrashing its foundations;
  (g) **discovery-recovery under a bounded candidates-per-step budget** (distinct from the cost-
  flatness check (b)): the planted law is still recovered when the per-step candidate budget is
  tight, proving graph-locality expansion suffices and recovery does not depend on an unbounded
  frontier; (h) **cross-implementation discovery-order parity**: prototype and Rust agree on
  candidate *ordering* — the canonical lexicographic stable content-key tuple
  `(sense-id, phenomenon-id, relation-type-id)` shared by contract — **not on numeric scores**, so
  the port cannot silently shift discovery order; (i) **grammar-symmetry (lattice-symmetry)
  assertion** — a static, relation-grammar-authoring property checkable on the oracle harness: **no
  relation-form is reachable by fewer dependency edges than its channel-relabeling rotations**, so
  the lattice depth itself cannot encode a preferred road by making one form structurally cheaper to
  reach than its symmetric peers. This is one of the three "no single ladder" teeth (with the
  road-incomparability antichain in §4.4 and per-foundation parity in P5), and being a property of
  the authored grammar it is asserted here at grammar-lock rather than over the census ensemble.
- **Why here:** Science needs Senses/Minds (the modalities that gate observation) and the
  lower-half phenomena (P1) to observe. It is sequenced before the social engines because Belief,
  Technology, and Knowledge all read the knowledge graph.

### P3 — Belief / Civilizations / Technology / Knowledge

- **Delivers:** the social layer — worldview/religion/dogmatism, surplus-triggered civilizations
  with influence flux and trade-vs-war and the three end modes, capability-from-subgraph
  technology with conservative back-action, and cross-age inheritance/myth.
- **Verified by:** (a) the population global-sum closes with social deaths entered only as named
  terms in Life's one mortality field — no private death ledger; (b) multi-civ resolution is
  invariant to nothing but the stable civilization index and stable cell order; (c) technology
  capability appears only where (subgraph × manipulator × resources) coincide — verified by a
  world that lacks a foundation taking a *different road*, not climbing the same rungs late, and the
  discovered terminal-capability sets across the ensemble form a **road-incomparability antichain**
  (pairwise no-dominance / non-subset, **≥ k clusters** with `k ≥ k_floor(N_foundations)` — §4.4);
  (d) inheritance partition is a deterministic function of collapse-time state, and myth re-enters
  the successor worldview.
- **Why here:** all four read P2's knowledge graph and P1's surplus/population; they close the
  population → civilization → population loop.

### P4 — Tellings (history-with-maps / live view / prose)

- **Delivers:** the **three tellings** as pure views over the record — written history with maps
  and a highlight reel, the live view, and the template-and-grammar prose telling. The
  after-the-fact development-character/archetype label is **not** computed by the renderer: it is a
  **core-emitted record field** (engine 12 / its upstream committed output, per REQUIREMENTS-TUI
  N-9a) that the tellings print **verbatim**. (The trivial
  record→outcome-class classifier the census harness consumes already shipped in P0/P1; only these
  three tellings wait for P4.)
- **Verified by:** (a) **re-render** is byte-identical across runs and carries no FP-chaos
  exposure (it is a fixed-order pass over the stored record), and gates only on the
  **record/event-stream (feed/projection) schema version** (§2.3) — a draw-schema bump must leave
  re-render of old records working; (b) **reproduce vs. re-render** cross-check: re-running from the
  **full header** (draw-schema version + constants-content fingerprint + build/platform fingerprint)
  on the same build yields a record bit-identical to the stored one, and both produce the identical
  tellings; (c) no LLM/network dependency anywhere in the renderer path; (d) the
  **development-character/archetype label is read verbatim from the core-emitted record field** —
  asserted by the absence of any renderer-side subgraph classifier and by an unrecognized label
  still printing verbatim (REQUIREMENTS-TUI N-9a / D-4(a)).
- **Why here:** tellings consume the record produced by P1–P3; they need real histories to render,
  but they do not block the engines, so they sit after the simulation is complete.

### P5 — Full outcome-census calibration + acceptance tests

- **Delivers:** the **full** build-time calibration over the real gate chain (the thin P1.5 slice
  already proved the fit feasible). Runs a large seed ensemble, measures the realized outcome
  distribution via the P0/P1 classifier, tunes gate sensitivities (band center and width), the
  per-extreme and per-late-fork own-band constants, and seed-prior spreads as versioned constants
  against the **target outcome census**, posed as a **constrained-feasibility problem (minimize the
  maximum band violation subject to the rarity floors)** and fitting the **joint conditional
  pass-rate** (conditioned on survivors), then freezes the constants against a **frozen, versioned
  seed corpus** distinct from the calibration ensemble. The census becomes a standing acceptance
  test. In the feasibility-ledger framing each **rare-endpoint row contributes two distinct
  terms** — its **floor as a hard constraint** and its (separate, upper-side) **band as an objective
  term** — which are **not the same scalar**: the floor is a lower-side hard bound, the band penalty
  is the upper-side miss minimized in the objective. (Equivalently, the floor may be folded into the
  band as a one-sided hard edge so each row appears exactly once; either form is admissible as long
  as the floor stays a hard constraint and the band a minimized term.)
- **Verified by:** (a) realized distribution falls inside every target band; (b) every rarity floor
  met **with margin** — intelligence and each named extreme clear "≥ once per N seeds" so a one-sided
  lower confidence bound over the standing corpus still clears the floor (implying M ≫ N), under a
  **family-wise correction**: the ~20–30 expected-count target is the **per-check** count **after**
  the family-wise α-adjustment (the corpus of size M evaluated against the corrected per-check
  confidence level, not the nominal one), so the corpus size that clears all floors under correction
  is derivable from N and the number of floored checks; (c) **per-path parity** — each chemistry,
  each mind type, each foundation independently clears its band and floor (its own coordinate, its
  own band lever), so the ensemble cannot pass by funnelling onto one easy route, **and the discovered
  terminal-capability sets across the ensemble form a road-incomparability antichain** (pairwise
  no-dominance / non-subset, **≥ k clusters**, `k ≥ k_floor(N_foundations)` — §4.4); (d) the **marginal straddle** — each gate's deciding
  scalar has non-trivial mass on both sides of its boundary, including the un-Earth-like side — **and
  the conditional (joint) straddle**: among survivors crossing each late gate there is non-trivial
  mass on the un-Earth-like side of the upstream scalars, plus a time-to-cross straddle; (e) the two
  numbered census checks — **active OR-path count > 1 per floored gate** and **expected alive-time >
  summed expected gate-crossing time** on the favorable sub-ensemble; (f) the harness reports
  **"did not converge" vs "feasible region empty"** distinctly (an empty region is a design fault);
  (g) any later constant change must re-pass this test.
- **Why last:** the **full** calibration is meaningful only once the full gate chain (P1–P3) exists
  and the classifier can label outcomes from the record; feasibility was already probed early in
  P1.5. It is build-time, never a per-run knob.

---

## 4. Testing & Verification Strategy

The verification regime is itself a load-bearing part of the architecture; the spec promises
properties that are only real if they are *checked*.

### 4.1 Determinism tests

- **Golden-seed byte-identity (per build).** A fixed corpus of seeds, each with a stored golden
  record produced by the current build. Re-running must yield byte-identical state and record.
  This is the auditable form of "same seed + constants → same history" (Non-goals; record
  section). Re-baselined whenever the version/build/platform fingerprint legitimately changes.
- **Same-build cross-check (reproduce vs. stored record).** A stored record must be bit-identical
  to one produced by re-running from its header alone on the same build and machine class — the
  spec's explicit auditable equality.
- **Reproduce vs. re-render separation (split version gate).** Verify that **re-render** (tellings
  from the stored record, no re-run) is deterministic by construction and order-fixed and gates
  **only on the record/event-stream (feed/projection) schema version** — a draw-schema bump must
  leave re-render of old records working, since re-render never re-runs the kernel — while
  **reproduce** (re-run from the **full header**: draw-schema version + constants-content fingerprint
  + build/platform fingerprint) is deterministic per build/platform/version. Confirm both produce
  identical tellings, and that a layout-only feed bump does not block reproduce while a draw-schema
  or constants bump does not block re-render.
- **Coordinate-RNG perturbation test.** Insert/remove/reorder a draw in one engine; assert no
  other engine's draws change. This guards the order-independence the RNG scheme promises.

### 4.2 Conservation assertions (read-only)

- After every committed transition, the conservation layer computes the global sum for each named
  reservoir using the **mandated fixed-shape pairwise (binary-tree) sum whose shape is a pure
  function of `N_cells` — or integer / fixed-point accumulation, which is recommended for conserved
  reservoirs since closure is then exact and genuinely order-independent** (Kahan-class sequential
  compensation is not partition-count-invariant and is not the f64 path) — and asserts closure within
  the documented FP tolerance. The tolerance is **derived from
  that mandated reduction, not naive summation**: per committed transition,
  **ε_tol = ε · log2(N_cells) · Σ|arms|** — ε the f64 machine epsilon (~2.2×10⁻¹⁶), the
  **log2(N_cells)** factor the pairwise-tree-reduction error growth (not the N_cells of a naive
  running sum), and **Σ|arms| the sum of the absolute magnitudes of the reservoir's contributing
  arms** (not a single net |R_max|), so a near-cancelling invariant such as the O2 redox ledger is
  bounded by the true magnitude of its terms rather than by a net that hides them. The check is
  applied **per committed transition, so N_sub does not enter as a multiplier** — a sub-step is its
  own committed transition checked on its own; only a genuinely cross-step cumulative invariant
  carries its own √(N_steps)-scaled tolerance, named where used. Where integer/fixed-point
  accumulation is adopted the tolerance degenerates to an equality (zero residual). A residual
  beyond the applicable bound is treated as an **off-book mutation and fails the run**. The
  assertion **may never clamp, rescale, or redistribute** — any such correction would make state
  depend on summation order and reintroduce order-dependence (see ../REQUIREMENTS.md, 'Conservation
  & contingency'). Positivity is enforced *upstream* by the scheduler's step-admissibility condition
  (shrink the step, never clamp), not by the assertion.
- A dedicated stress suite seeds near-depletion and near-tipping worlds to force the admissibility
  path and confirm the step shrinks so crossings land on step boundaries. It includes explicit
  **positivity-admissibility tests**: an **rΔt-ceiling shrink** (a logistic growth term forces the
  step below the rΔt ceiling rather than overshooting), an **integrated-mortality-exceeds-stock
  shrink** (summed mortality over a step would exceed the cohort's standing stock, forcing a shrink),
  and a **depletion-terminal transition at the step-floor** (a reservoir below ε_depletion·R_max is
  retired to its named terminal sink by a paired transfer at the floor — never clamped — and the
  global sum still closes). It also covers the **non-depletion floor conflict** (parallel to the
  EXHAUSTED rule): two boundary constraints — two seeded discrete events, an event plus a
  tipping-band crossing, or **a coupled-hazard gate crossing realized on a fine boundary** (the
  bisect-on-threshold branch of the coupled-hazard rule) — placed **closer than one step-floor width** must land on the **earliest**,
  with all enclosed events processed at that single boundary in the **canonical event order** (event
  kind, then cell-index, then civ-index) and a **diagnostic emitted** recording the sub-floor cluster —
  never a sub-floor step nor an interior enclosure.

### 4.3 Standing outcome-census acceptance test

- The run-many-seeds census check (P5): a large ensemble of seed-addressed runs, realized
  distribution tabulated, **fails** if the distribution drifts outside any target band or any
  rarity floor goes unmet. Adds no runtime randomness (each run is its own exact history; the
  census only reads across them). This is what turns "keep the full range reachable" and "no
  Earth-like-default collapse" into checkable properties.

### 4.4 No-privileged-path / per-path parity check

- Part of the census test: each named extreme and each mind type must **independently** clear its
  own band and floor, so the ensemble cannot pass by funnelling worlds onto a single easy route
  (solitary / water-based / manipulator-rich). The shared-yardstick (same curve family,
  path-agnostic normalized distance-into-favorable-region) and independent per-path seed
  coordinates are verified so no branch is handed an easier band. The classifier feeding this check
  emits a label for **every census row the parity check floors** — explicitly including the
  **stagnant-lid** late fork, **each non-water chemistry**, **each mind type**, and **each foundation** — so the
  classifier's output domain provably covers the parity test's input domain (no floored row can be
  silently un-classifiable).
- **Road-incomparability antichain (one of the "no single ladder" teeth, alongside per-foundation
  parity and grammar-symmetry).** Across the seed ensemble, on the same path-agnostic yardstick, the
  discovered terminal-capability sets must form an **antichain**: **pairwise no-dominance /
  non-subset**, clustering into **at least k clusters** whose terminal-capability sets do not contain
  one another (so a late capability on one road is a different terminus, not a later rung of another
  road). **k is a versioned census constant with a floor tied to the number of distinct realized
  technological foundations** (`k ≥ k_floor(N_foundations)`), so the antichain cannot be satisfied
  trivially by one foundation's spread but must witness the incomparability of the foundations the
  worlds actually realized. This is verified alongside the per-path parity checks above (and is
  asserted in the P3/P5 verification lists).

### 4.5 Isolated harnesses

- **Science known-law oracle harness (first-class build item).** Synthetic worlds with *known* laws
  (a planted periodicity, a planted threshold, a planted conserved combination) to confirm the
  search recovers the law's shape, respects dependency ordering (no wave before a phase channel),
  stays within all caps, and can be wrong under sparse data — run independently of the full kernel.
  These **language-agnostic oracle worlds are the standing regression harness that outlives the
  retired prototype** (the P2 prototype is design-validation only and is retired after design-lock);
  the **golden-seed baseline is taken only from the Rust kernel**, never from a prototype-vs-Rust
  bit comparison. The harness also asserts the **cross-implementation discovery-order parity** (P2):
  candidate *ordering* by the canonical content-key tuple agrees across implementations.
- **Multi-rate stepping harness.** **Coarse == fine where it matters:** for a quiescent,
  near-linear span the committed trajectory under a coarse macro-step must match a fine-stepped run
  to within the conservation/FP tolerance; across an active or tipping span the policy must refuse
  coarse and the two must still agree at the resolved fine resolution. This validates that
  fast-forward never changes outcomes. The accumulators carry the **exact closed form, written in the
  numerically safe `expm1` form**
  `A(t+Δt) = A(t)·exp(−λΔt) + r̄·(−expm1(−λΔt))/λ` (r̄ the source rate held at its committed value
  over the step), degrading **below a versioned λΔt threshold to the series
  `r̄·Δt·(1 − λΔt/2 + (λΔt)²/6)`** that carries cleanly to the λ=0 limit `A + r̄·Δt`;
  **first-order Euler is inadmissible**, and a coarse-quiescent test alone cannot catch an Euler
  slip, since it only exercises near-linear spans. The harness therefore carries seven standing arms:
  - **(0) Accumulator non-linearity regression.** A biospheric-epoch synthetic world driven by a
    **non-linear (sigmoid) source** over the span, run at **1×, 4×, and 16× sub-step resolution**,
    asserting the final accumulated value matches across resolutions to **ε_tol** — which the
    closed-form integrator passes and an Euler integrator fails.
  - **(a) Accumulator λ→0 cancellation regression.** At **tiny λΔt** (the common slow-drain regime),
    assert the integrator matches the **series limit** to ε_tol — catching the catastrophic
    cancellation that the algebraically-equal `(1−exp(−λΔt))` form would suffer (a determinism
    hazard, since the lost ULPs are libm-dependent).
  - **(b) Adversarial admissibility audit.** Re-run, at fine resolution, every span the epoch
    classifier labelled **quiescent** (and therefore fast-forwarded), and assert the fine and coarse
    committed trajectories agree to tolerance — catching **classifier false-negatives** that
    fast-forward a span that was not actually quiescent.
  - **(c) Coupled-source harness case.** An accumulator whose **source depends on a second reservoir
    updated in the same sub-step**, exercising the **operator-splitting error** that the
    single-accumulator quiescent test (0) cannot see. The claim is resolution-dependent on the source
    structure. For a **decoupled** accumulator — source a function of the accumulator itself plus
    slow/frozen inputs — **strict step-size invariance to ε_tol** holds. For a **coupled** source,
    because the spec **holds each source r̄ at its prior-committed value over the step**
    (read-old/write-new), the coarse and fine runs **integrate the same committed source** and so
    **agree at the gate to ε_tol**; any residual cross-resolution difference (the source's own
    intra-step drift, not re-read mid-step) is asserted to converge **first-order (~Δt)** and to stay
    within the scheduler's **admissible step bound**. This is the same first-order **Lie–Trotter
    operator-splitting** error that fixed-order read-old/write-new injects at the *inter-engine* level:
    the harness asserts the cross-engine lag stays within the scheduler's **coupling-CFL ceiling**
    (macro-Δt × coupling-rate < versioned cap per tight pair), and — for a coupled hazard whose gate is
    a binary threshold comparison — the **value-margin-aware** bound (the O(Δt) drift provably below
    the accumulated-value-to-quantile distance) **or** bisection of the coupled-hazard crossing with
    realization only on a fine step boundary, per the spec. The harness does **not** claim ε_tol-exact
    invariance for a genuinely coupled, intra-step-re-read source — that would contradict the
    read-old/write-new hold.
  - **(d) Geology cross-rate closure test.** A **deep-volatile slow-tier debit paired to a
    surface/atmospheric credit consumed across N fine sub-steps** (the deferred cross-tier paired
    transfer of the spec) must **close to tolerance** at macro-step commit. These are **two different
    assertions, not a conflict**: the slow-tier debit equals the fine accumulator's stored integrated
    amount **bit-identically** (verbatim reuse of the same stored value, exact), while the
    **per-reservoir closure** check across the rate boundary is to **ε_tol**.
  - **(e) Thread-count-invariance test.** The **same seed run at 1, 2, and N threads yields a
    byte-identical record**; parallel reductions reconstruct the **fixed `N_cells`-keyed pairwise-tree
    shape** (or the exact integer sum) under a **fixed, header-recorded partition count independent of
    the detected CPU count**, so partitioning never perturbs the canonical sum — f64 byte-identity
    rides on the `N_cells`-fixed tree shape, the unconditional partition-invariance on the integer path
    (Kahan-class sequential compensation, being order-dependent, is not the f64 path).
  - **(f) Cycle-average accumulator conservation + invariance test.** A **biospheric-quiescent**
    synthetic world resting on a certified bounded attractor (host-pathogen / trophic limit cycle),
    whose fast-tier span is fast-forwarded via the **cycle-average accumulator**, must **(i)** reproduce
    the fine-resolution committed trajectory's aggregates to **ε_tol** — one coarse fast-tier macro-step
    equals the N fine sub-steps it replaces, with the **partial-period boundary residual** of a
    non-integer-period span bounded by ε_tol — and **(ii)** **close the population/nutrient conservation
    invariant**: the precomputed cycle-averaged net effect is applied as a **paired transfer**
    (prey-debit == consumer-credit + nutrient-recycle-credit), so the global sum closes. This is the
    regression a **non-conservative cycle-average shortcut** would silently break — a tabulated net
    effect applied as a one-sided credit, or one that drifts from the fine trajectory across a
    non-integer-period span. The accumulator is **not** an exact closed-form `expm1` integral (its
    oscillator is a nonlinear limit cycle), so arm (0)'s closed-form-vs-Euler check does not cover it;
    this arm asserts the paired-transfer closure and step-size invariance directly.

---

## 5. Key Risks & Sequencing Notes

### 5.1 The two structural risks just fixed — highest uncertainty, prototype early in isolation

These two were the borderline-fatal findings the structural fixes addressed; they remain the
highest-uncertainty *engineering* work even though the *design* is now specified.

1. **Science data-model buildability (see ../REQUIREMENTS.md, 'The science — discovery and being
   wrong').** The risk is that the generate-and-select search over the relation grammar either (a)
   cannot actually discover structured laws from gated observations, (b) blows up combinatorially
   despite the caps, or (c) smuggles in authored content. **Recommendation:** build it **first
   within P2, in isolation, against synthetic worlds with known laws** (and in a fast prototyping
   language if helpful), proving recovery, dependency-ordered composition, flat per-step cost,
   anti-omniscience, and wrong-but-adequate behavior *before* porting the validated design into the
   kernel. Retain the language-agnostic known-law oracle worlds as a permanent regression test.

2. **Outcome-distribution calibration (see ../REQUIREMENTS.md, 'Keep the full range reachable — the
   non-collapse requirement').** The risk is that the joint conditional fit to the census does not
   converge — that no setting of frozen constants simultaneously hits the dead majority, the
   complex-life-without-minds class, every extreme's band, and every rarity floor with per-path
   parity, or worse that the **feasible region is empty** (too many constraints for the free
   constants — a design fault, not an optimizer-runtime fault). **Recommendation:** stand up the
   thin **P1.5 / parallel feasibility track** census slice (below) as early as a partial gate chain
   exists, so calibration feasibility — and specifically the **constraint-versus-degrees-of-freedom
   feasibility ledger** the spec now requires — is probed long before the full P5 fit. Treat the
   census table itself as a versioned artifact and the calibration as the build-time loop the spec
   mandates — never a per-run knob, never runtime randomness.

**P1.5 / parallel feasibility track (early calibration probe).** Because §5.1, item 2 says calibration
feasibility must be probed *as early as a partial gate chain exists* while the full P5 fit stays
last, a thin **vertical census slice** is promoted to an explicit early milestone running in
parallel with P2/P3. It uses a **reduced cell grid**, the **real P1 engines**, **crude stubs for
the P2/P3 gates**, *and* **abstract stand-ins for the late gates** (each late gate given its own
band constants and its **own seed-addressed coordinate draw**, so the conditioning structure and the
per-path parity constraints are present from the start). It runs a seed ensemble against the
**dead-majority** and **complex-life-without-minds** census bands and the late-gate stand-ins, and
its job is to **validate the constraint-vs-DoF feasibility ledger — demonstrate the feasible region
is non-empty — BEFORE the full P5 fit is committed to**. Critically it validates **plumbing plus the
FULL constraint vector with placeholder physics**, not a truncated constraint set with real early
physics: the conditioning structure, the per-path coordinates, and every census band/floor must be
present even though the physics behind the late gates is a stub. The **full P5 calibration stays
last** (it needs the real gate chain); this early track only proves the fit is *posable* and
*feasible*, not that the real constants are found.

Both risks share a sequencing note: they are the reasons P2 is prototyped in isolation and the
census fit is probed early via P1.5. Do not defer either to the end of its phase.

### 5.2 Floating-point determinism obligation — an implementation duty the spec scopes but cannot enforce

The spec scopes determinism to **per build, platform, and version** and pins the *logical*
sources of order-dependence (fixed engine order, read-old/write-new, coordinate RNG, canonical
reductions, stable ties). What it cannot enforce in prose is the **floating-point implementation
discipline** that the per-build guarantee rests on:

- **Pin FP reassociation off** (no `fast-math`, no value-unsafe optimizations) so the compiler
  cannot silently reorder sums.
- **Pin FMA contraction** to a single decision per build, so `a*b + c` always rounds the same way.
- **Pin the math library (`libm`)** — use a single, version-locked correctly-or-consistently-
  rounded implementation of transcendentals, not the platform default whose ULPs vary.
- **Pin reduction order:** every global sum and cross-cell/cross-population/cross-candidate loop
  uses the canonical reduction — for f64, a **fixed-shape pairwise (binary-tree) sum whose shape is a
  pure function of `N_cells`** (not Kahan-class sequential compensation, which is order-dependent and
  not partition-count-invariant); for conserved reservoirs, the recommended **integer / fixed-point**
  accumulator, exact and order-independent. Any parallelism uses deterministic partitioning that
  reconstructs that exact `N_cells`-keyed tree shape (or the exact integer sum), so it matches the
  serial canonical result; the unconditional **partition-invariant bit-for-bit** result is the
  integer path's, the f64 path's holding because the tree shape is fixed by `N_cells`.
- **Set and assert the FP environment at kernel entry:** **set** (not merely assert)
  **round-to-nearest-even** at the start of every `step()` kernel entry (`fesetround` /
  `_MM_SET_ROUNDING_MODE` / the Rust equivalent), and **expand the kernel-entry assertion to cover
  FTZ/DAZ (denormal flushing)** as well as the rounding mode, since a flush-to-zero MXCSR/FPCR bit
  silently changes results near zero. Golden-seed tests alone cannot catch a stray rounding-mode or
  denormal-flush change made by a third-party component loaded in-process, so setting the
  environment at entry is the enforceable defense rather than trusting it.
- **Isolate the kernel's FP environment on a dedicated thread.** Architecturally **run the kernel on
  a dedicated thread that owns its FP environment**, with the TUI/CLI crates on a **separate
  thread**, because the MXCSR/FPCR control register is **per-thread** — so no third-party crate
  sharing the kernel thread can perturb the kernel's rounding mode or denormal handling between
  steps. This makes the set-at-entry discipline robust even against a library that flips control bits
  mid-run.
- **CI fast-math gate.** A **CI gate fails the build if any dependency is compiled with fast-math or
  any non-default FP codegen flag** (value-unsafe reassociation, contraction defaults, FTZ-by-default
  targets) — auditing the full transitive dependency graph, since a single such crate would silently
  break per-build bit-identity in a way the source-level pins above cannot see.

These are an **implementation duty**, captured in build configuration and CI, not in the model.
The golden-seed and same-build cross-check tests (§4.1) are the enforcement mechanism: a build
that violates the FP discipline fails them. If true cross-machine bit-identity is ever required,
the **fixed-point durable-state escape hatch** (named but not adopted) is the route — a large
engineering commitment **localized to the numerics layer** behind the newtypes rather than a
system-wide rewrite, with the caveat (§1.1) that the transcendentals and the conservation tolerance
derivation are genuine fixed-point work, not a mechanical type-swap.

### 5.3 Other sequencing notes

- **Bounded entity growth (see ../REQUIREMENTS.md, 'Life', the fixed-bin trait basis and fixed-K
  lineage-slot array, and 'The science — discovery and being wrong', the capped channels/graph):**
  trait-frequencies, knowledge nodes, institutions, and channels must all be **fixed-dimension or
  hard-capped** representations, never growing sets of discrete entities. Enforce this at the type
  level in P0/P1 so it cannot regress.
- **Notable-figures cast — the one non-fixed-dimension entity, still hard-capped (How it's
  modeled).** The cast is represented as a **hard-capped array of length = the global concurrent
  ceiling** (a versioned constant), each slot either `Live(figure_state)` or `Retired(record_ref)`;
  a retired slot holds only a record id for re-render lookup and may be **overwritten** by a later
  promotion. Both the **per-civilization and global ceilings are enforced at the type level (array
  bounds), not by a runtime counter**. When the array is full, a promotion is **blocked until a
  collapse retires a figure**, and the kernel emits a **"promotion-deferred" event** so the deferral
  is in the record rather than silent.
- **Knowledge graph as a fixed-capacity arena (see ../REQUIREMENTS.md, 'The science — discovery and
  being wrong').** The per-(cell, civ) knowledge graph is **not** a pointer-linked structure but a
  **fixed-capacity arena**: a **fixed-size node array** (length = the versioned live-hypothesis cap
  H) plus a **fixed-size edge array**, with **every reference a small integer index into those
  arrays, never a pointer** — so the graph is determinism- and serialization-safe by construction.
  Eviction at the cap **overwrites the lowest-scoring eligible leaf slot**, with **score ties broken
  on the same canonical content-key tuple used for candidate enumeration** (the sorted per-channel
  `(sense-id, phenomenon-id)` keys, then `relation-type-id`) — **not** a separate node-index order —
  and is **dependency-protected** per the spec — a node with live descendants or an in-use
  published derived channel is ineligible — so H must be at least the longest dependency chain plus
  a working-frontier margin (a versioned constant). The per-(cell, civ) footprint is the node array
  **plus** the edge array **plus** the derived-channel slots this section names, so the
  **(grid-cells × civs × (MAX_NODES + MAX_EDGES + MAX_DERIVED_CHANNELS)) memory product is a real
  sizing constraint** (all three caps versioned) that bounds the practical grid×civ size of a run,
  and must be budgeted, not discovered at scale.
- **Biosphere lineage slots and trait axes as arenas (see ../REQUIREMENTS.md, 'Life').** By the same
  discipline, the per-cell biosphere is a **fixed-K array of lineage slots** (K a versioned cap;
  slot-split on speciation, least-distinct-pair merge when full), and each trait axis is a
  **fixed-bin frequency distribution** over a pre-enumerated, versioned basis — never a growing set
  of discrete entities or a runtime-created axis. All of these — the knowledge arena, the
  lineage-slot array, and the fixed-bin trait basis — are enforced **at the type level in P0/P1** so
  the bounded-growth guarantee cannot regress.
- **Record sparsity (see ../REQUIREMENTS.md, 'What you get out of it — the record and its
  tellings'):** the persisted record is event/keyframe-based, not a dense per-step dump. Establish
  this in the P0 record format so deep-time runs do not exhaust disk.
- **Stiff fast terms (see ../REQUIREMENTS.md, 'Conservation & contingency', the positivity-by-
  admissibility rules, and 'Life', the disease/maturation oscillator):** logistic growth, bounded
  transfer efficiencies, and
  positivity-preserving updates keep biological terms non-negative by construction; the scheduler's
  catastrophe-active epoch forces the finest rate for tipping and epidemics. Validate in the P1
  and multi-rate harnesses.

---

*End of architecture & build plan. All decisions trace to [`../REQUIREMENTS.md`](../REQUIREMENTS.md).*
