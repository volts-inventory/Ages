# Conceptual Fixes — Multi-Rate Time-Stepping & Determinism Scoping

These are conceptual/qualitative designs for two of the non-structural risks raised by the
sanity check (feasibility risk #1 multi-rate stepping; determinism risks #1–#6 FP scoping, RNG,
ordering, header/version). They are written to compose with — never contradict — the three
existing disciplines: the **aggregate rule**, the **cell-grid + conservative-flux rule**, and
**deterministic composition across engines** (fixed inter-engine order + read-old/write-new). The
two structural risks (science data model, outcome distribution) are out of scope here.

---

## FIX 1 — Multi-rate / epoch time-stepping

### The problem being answered
A single fixed Δt cannot serve a history that spans planet formation → billions of sterile years →
civilizations over millennia. A geological Δt skips the civilization content that is the whole
point; a civilization Δt makes the sterile deep time take ~10^9 steps and run for weeks. The spec
currently writes the fixed engine order and read-old/write-new as if one uniform tick exists. The
fix introduces multiple rates and explicit epochs **without** breaking that single-tick framing.

### The scheme

- **A single master clock advancing in coarse "macro-steps."** The world has one canonical clock.
  Each macro-step covers an interval Δt_macro. The fixed inter-engine order and read-old/write-new
  discipline operate at the macro-step boundary exactly as today: every macro-step is one committed
  state transition, and that committed transition is still what the record, conservation check, and
  reproduce/re-render cross-check see. Nothing below changes the fact that there is one ordered,
  committed transition per macro-step.

- **Engines are partitioned into rate classes by how fast their state can meaningfully change:**
  - **Slow engines** — stellar evolution, interior/heat budget, tectonics, dynamo, deep volatile
    reservoirs. Their state changes on 10^5–10^8 yr scales. They advance **once per macro-step**.
  - **Fast engines** — populations/demography, disease, science, belief/culture, civilizations,
    technology, knowledge-transfer. Their state changes on year-to-millennium scales. When active,
    they advance on **fine sub-steps** Δt_fine that evenly subdivide the macro-step.
  - **Climate and geology-surface (weathering, sediment, nutrient transport, impacts/LIPs)** are
    **intermediate**: they sub-step when life or civilizations are present (so the biosphere and the
    thermostat see a resolved climate), and ride the coarse macro-step when the world is sterile.

- **Sub-stepping is nested strictly inside the macro-step.** Within one macro-step, the slow
  engines are evaluated once (producing the slow committed state for that macro-step). The fast
  engines are then advanced over N_sub fine sub-steps, each Δt_fine = Δt_macro / N_sub. During those
  fine sub-steps the slow state is held constant (it is the macro-step's committed slow state —
  legitimately so, because slow state genuinely does not change appreciably over the macro-step).
  The fine sub-steps still obey the **fixed inter-engine order and read-old/write-new among the fast
  engines**: each fine sub-step reads the previous fine sub-step's committed fast state and the
  held macro slow state, and writes the next fine sub-step's fast state. The macro-step's committed
  fast state is the result after the last sub-step. The existing discipline is applied recursively,
  exactly as it already is for multi-civ resolution one level down.

- **Explicit EPOCHS as a coarse-grain mode classifier.** The world is always in exactly one named
  **epoch class**, derived deterministically from committed state (see determinism below):
  - **Sterile quiescent** (pre-life, or life-extinct, no civilization, no active catastrophe): only
    slow + intermediate engines have anything to do; fast engines have no live entities. The world
    runs at the **coarse** rate (large Δt_macro, N_sub = 1).
  - **Biospheric** (life present, no civilization): climate/surface and biology sub-step; social
    engines idle. Δt_macro shortens and N_sub rises so the biosphere's demography and the thermostat
    are resolved.
  - **Civilizational** (one or more civilizations existing): full fast-engine sub-stepping at the
    finest rate.
  - **Catastrophe-active** (an impact/LIP perturbation interval is open, or a runaway/snowball
    tipping is unfolding, or an epidemic is in onset): forces the **finest** rate for the duration
    of the bounded event interval regardless of the other classifiers, then releases back.
  - The epoch class is the explicit "fast-forward the dead aeons, slow down when something
    interesting is active" switch the feasibility review asked for. It is a *classifier over state*,
    not a script.

- **Step size is selected, not fixed.** Δt_macro and N_sub at each macro-step are chosen by a
  **deterministic step-size policy** (below). Coarse when quiescent, fine when active, with the
  catastrophe class overriding upward.

### How it stays DETERMINISTIC

- **Step size is a pure function of committed world state + versioned constants — never of
  wall-clock, load, or thread timing.** At each macro-step boundary the policy reads only the
  *previous* macro-step's committed state (the same state every engine reads) and the versioned
  step-size constants, and emits (epoch class, Δt_macro, N_sub) by a fixed rule. Because the inputs
  are committed state + constants, the **same seed and constants always produce the identical step
  schedule** — the sequence of (Δt_macro, N_sub) is itself a deterministic, reproducible artifact of
  the run, replayable from the header alone like everything else.

- **The classifier uses stated, stable thresholds with hysteresis to avoid chattering.** Epoch-class
  transitions (e.g. sterile → biospheric when life first persists; civilizational → biospheric on
  the last civilization's fall) are decided by fixed thresholds on committed aggregates (total live
  biomass above a floor, civilization count, open-catastrophe-interval flag). Hysteresis bands
  (separate enter/exit thresholds) are part of the versioned constants so a marginal world does not
  oscillate rate every step. Because the thresholds and bands are constants and the aggregates are
  committed state, the classification is deterministic.

- **It composes with the fixed engine order and read-old/write-new rather than replacing them.**
  The macro-step is still one ordered, committed transition. Sub-stepping nests the *same* two rules
  inside the macro-step for the fast engines. The step-size policy is evaluated at a single defined
  point (the macro-step boundary, before any engine runs that macro-step) and reads only committed
  state — so it is just another deterministic-function-of-committed-inputs, consistent with the whole
  architecture. The schedule is recorded in the header-derived run, so reproduce and re-render see
  the identical stepping.

### How it conserves (coarse steps still close the budget)

- **Conservation is per committed transition, integrated over whatever interval that transition
  spans.** A flux is still a paired debit/credit between reservoirs/cells; over a coarse macro-step
  the flux is **integrated over the longer interval** (flux-rate × Δt_macro), and the paired
  debit/credit uses that same integrated amount, so the global sum closes exactly by construction
  regardless of step size — exactly as the existing conservation rule already requires
  "regardless of how many cells the grid uses." Step size joins cell count as a dimension the
  paired-flux construction is invariant to.

- **Positivity is the real coarse-step hazard, and it bounds the step rather than breaking
  conservation.** A coarse step integrates a depletion flux over a long interval and could in
  principle drive a reservoir negative (overshoot), which clamping would then "fix" by violating
  conservation. The policy forbids this: **a reservoir/cohort/stock may not be drawn below zero
  within a single integrated step.** Operationally this is a *deterministic step-admissibility
  condition* — the same fluxes-over-Δt that would overshoot a reservoir cause the policy to select a
  smaller Δt_macro (or more sub-steps) so no integrated draw exceeds the available stock. Because the
  admissibility test reads committed state and versioned constants, it is deterministic and feeds the
  same step-size schedule. No clamp, no renormalization, so conservation stays exact.

- **The conservation check remains a read-only assertion** (see Fix 2): it validates that the
  integrated global sum closed within tolerance; it never rescales state. Larger steps do not loosen
  this — the paired-flux construction closes exactly; the tolerance only absorbs FP rounding of the
  reduction, which is independent of step size.

### When coarse is "safe" — criteria so fast-forward doesn't change outcomes

Coarse stepping is admissible for a macro-step only when **all** of the following hold on committed
state; otherwise the policy refuses coarse and sub-steps. These are the stated criteria the
feasibility review asked for ("when coarse is safe"):

- **No fast engine has live entities** whose dynamics the coarse step would skip — i.e. the epoch
  class is sterile quiescent (no life, no civilization). Fast-engine state that is identically empty
  cannot be mis-integrated.
- **No catastrophe interval is open** and no tipping is in progress — the catastrophe-active class
  always forces fine resolution for its bounded duration.
- **All active (slow/intermediate) processes are near-linear / monotone over the interval** — no
  reservoir crosses a stated tipping threshold (runaway-greenhouse onset, snowball onset, dynamo
  shutoff, tectonic-regime flip) inside the step. A pending threshold crossing detected from
  committed state forces the step to shrink so the crossing lands on a step boundary and is resolved
  at fine resolution, not jumped.
- **The positivity / step-admissibility condition above holds** — no integrated flux overshoots a
  reservoir.

The governing principle: **coarse stepping is permitted only across spans that are genuinely
quiescent and near-linear, where integrating a slowly-varying flux over a long interval yields the
same committed trajectory (to within the conservation/FP tolerance) as many fine steps would.** The
interesting content — life, civilizations, catastrophes, tipping points — is exactly the set of
conditions that force the rate fine, so fast-forwarding never skips it.

### What new prose REQUIREMENTS.md needs (Fix 1)

- In **"How it's modeled — scope & granularity"** (alongside the deterministic-composition
  subsection): a paragraph introducing the **master clock with coarse macro-steps and nested fine
  sub-steps**, the **slow/intermediate/fast rate classes** mapped to the named engines, and the
  statement that the fixed engine order + read-old/write-new apply at the macro-step boundary and
  recursively within the sub-steps (one level down, like multi-civ resolution).
- In the same section: a paragraph defining **EPOCH CLASSES** (sterile-quiescent, biospheric,
  civilizational, catastrophe-active) as a **deterministic classifier over committed state with
  versioned hysteresis thresholds**, and stating that **step size (Δt_macro, N_sub) is a pure
  function of committed state + versioned constants — never wall-clock or load** — so the step
  schedule is itself reproducible from the header.
- In **"Conservation & contingency"**: a sentence that fluxes are **integrated over the step
  interval** so paired debit/credit closes the global sum exactly **regardless of step size** (joining
  the existing "regardless of cell count"), and a sentence stating the **positivity / step-
  admissibility condition** — a step may not draw any reservoir below zero or jump a stated tipping
  threshold; such conditions deterministically shrink the step rather than clamping state.
- A short stated list (can live in the same section) of the **coarse-safe criteria** above, framing
  fast-forward as permitted only across quiescent, near-linear, life-and-civilization-free,
  catastrophe-free spans.

---

## FIX 2 — Determinism scoping (honest restatement)

### The problem being answered
The spec promises "exactly / bit-identical / independent of how any one engine is implemented" for
floating-point planetary physics. That absolute is false across compilers, optimization levels, CPU
architectures, SIMD widths, FMA contraction, and transcendental-library ULP differences, and a
chaotic deep-time sim amplifies a 1-ULP divergence into a different history. The fix restates the
promise honestly and pins the mechanisms (RNG, ordering, tolerance, version) that make the honest
promise actually hold.

### FP scoping recommendation

- **Recommendation: scope exact reproducibility to "deterministic per BUILD / PLATFORM / VERSION"**
  — same binary, same machine class, same version of math and constants — rather than absolute
  cross-machine bit-identity. This is the minimal, honest change and is almost certainly the intended
  meaning. Within one build on one platform/architecture, "same seed + same constants → same history,
  bit-identical" is fully achievable given the ordering pins below; across builds/platforms it is not
  promised.

- **Tradeoff vs the fixed-point alternative.** The alternative — hold all *durable* state (the
  reservoirs, stocks, trait-frequencies, knowledge, influence) in fixed-point/integer and use
  floating point only as transient intermediates — would buy true cross-machine bit-identity. But it
  is a large engineering commitment: every conserved quantity, flux, and aggregate would need a fixed
  scale and rounding convention; transcendental functions would need correctly-rounded or pinned
  software implementations; and the qualitative-at-planetary-scale framing does not actually need
  cross-machine portability — the determinism it relies on (reproduce-from-header, the bit-identity
  cross-check) is all *same-build self-consistency*, which per-build scoping fully delivers.

- **Recommended choice: per-build/platform/version scoping (option a), not fixed-point.** It makes
  the stated promise true with a one-qualifier change, preserves the ability to parallelize per-cell
  updates (so long as reductions use the pinned order below), and matches the spec's actual
  auditable claim (a stored record is bit-identical to a re-run *of the same build on a compatible
  platform*). Fixed-point is named as the escape hatch *if* true portability is ever required, with
  its cost stated; it is not recommended now.

### Coordinate-addressed RNG (answers the global-stream perturbation risk)

- **All randomness comes from a stateless, coordinate-addressed generator — no shared global mutable
  RNG stream.** Every random draw is a pure function:
  `value = F(seed, version, tick/sub-step, engine-id, cell-or-civ index, purpose-tag)`.
  The generator is a stateless hash/counter-based function of that address tuple; there is no stream
  position that advances as draws are consumed.

- **Why this answers the critique.** Because each draw is addressed by *where and why* it is needed
  rather than by *how many draws came before it*, **adding, removing, or reordering a draw in one
  engine perturbs no other engine's values**. The climate engine drawing an extra number does not
  shift the life engine's mutation draws or the science engine's candidate draws. This is the
  order-independence the spec already wants for cross-engine reads (read-old/write-new) extended to
  randomness, and it makes the system robust to its own evolution — adding an engine or a draw is
  safe by construction. Impacts/LIPs, trait-frequency drift, event timing, and hypothesis generation
  all draw from this scheme under distinct purpose-tags.

- **It composes with multi-rate stepping.** The address tuple includes the tick *and sub-step*
  index, so a draw inside a fine sub-step is uniquely and reproducibly addressed; changing the step
  schedule for an unrelated reason does not collide addresses, and the schedule itself is
  deterministic (Fix 1), so the addresses are reproducible from the header.

### Pinned aggregation / iteration order

Because FP addition is non-associative, *order* changes the last bits of every sum. Generalize the
existing "stable civ index / stable contested-cell order" to **all** reductions and loops:

- **Cell loops and global sums** (per-cell flux accumulation, global conservation reductions) iterate
  in a **fixed canonical cell-index order**; any parallelism uses deterministic partitioning with an
  **order-independent or fixed-order reduction** (e.g. a fixed reduction tree or a deterministic
  compensated/integer accumulator), so the result is identical to the serial canonical order.
- **Neighbor / flux loops** (diffusion of heat, sediment, nutrient; dispersal; influence flux) visit
  neighbors in a **fixed canonical neighbor order**.
- **Cross-population exchange** (horizontal gene transfer, knowledge/belief spread) iterates source
  and target populations in a **stable index order**.
- **Multi-civ and institution iteration** keep the existing stable civilization index and stable
  contested-cell order; institution categories iterate in a stable category order.
- **Hypothesis-search candidate enumeration and tie-breaks** enumerate candidates in a **stable
  canonical order** and break score ties on a **stable candidate index**, so two equally-scored
  hypotheses resolve identically every run rather than arbitrarily.

The governing rule: **every reduction and every cross-cell / cross-population / cross-candidate loop
iterates in a fixed, stated canonical order, and every tie breaks on a stable index.** This is the
micro-level generalization of the macro-level ordering the spec already pins.

### Tolerance as validation, not renormalization

- **Conservation is exact by construction** — each flux is a paired debit/credit of the *same*
  integrated value between two reservoirs/cells, so the global sum closes identically regardless of
  cell count or step size (Fix 1).
- **The "within a documented tolerance" check is a read-only diagnostic assertion**: it verifies
  `|sum_in − sum_out| < ε` (absorbing only FP rounding of the reduction) and may **never** mutate
  state — no clamp, no rescale, no residual redistribution. Any such correction would make state a
  function of the flux summation order (FP non-associativity) and silently reintroduce
  order-dependence. The tolerance observes; it does not fix. (Positivity is enforced upstream by the
  step-admissibility condition of Fix 1, which shrinks the step rather than clamping — so it too never
  introduces an order-dependent correction.)

### Per-version scoping

- **Determinism is guaranteed per (version, build, platform).** Any change to the math, the
  constants, the fixed engine order, the step-size policy, the RNG function, or the canonical
  iteration orders changes every story — this is expected, not a bug.
- **The record header carries seed + ALL constants + a version/build/platform fingerprint**, and is
  the **complete and only** source of run-determining inputs. The bit-identity cross-check
  (stored record vs re-run from header) is defined as **re-run with the same build on a compatible
  platform**; a record is reproducible only under the version that produced it. Re-render
  (regenerating tellings from the stored record without re-running) is deterministic by construction
  — a lossless record through a deterministic, order-fixed template/grammar pass — and carries none
  of the FP-chaos exposure that reproduce does; both are exact, but only cross-check within the same
  build.

### What new prose REQUIREMENTS.md needs (Fix 2)

- In **"How it's modeled — scope & granularity"** (deterministic-composition subsection) and
  wherever the absolute appears (**Vision**, **the record section**, **Non-goals**): replace
  unqualified "exactly / bit-identical" with **"bit-identical per build, platform, and version,"**
  and add one sentence naming fixed-point/integer-durable-state as the escape hatch *only if*
  cross-machine portability is ever required, with its cost noted.
- In the deterministic-composition subsection: a new constraint that **all randomness is drawn from a
  stateless, coordinate-addressed generator keyed by (seed, version, tick/sub-step, engine-id,
  cell/civ index, purpose) — no shared global mutable RNG stream** — stated as the natural completion
  of read-old/write-new, with the explicit property that adding/removing a draw in one engine
  perturbs no other.
- In the same subsection: generalize the existing stable-order rule to **all reductions, neighbor
  loops, cross-population loops, and tie-breaks (including hypothesis-search candidate enumeration)**,
  and state that any parallelism uses deterministic partitioning with fixed-order / order-independent
  reduction.
- In **"Conservation & contingency"**: state conservation is **exact by construction (paired flux
  debit/credit)** and that the documented tolerance is a **diagnostic assertion only — never a
  state-mutating renormalization**, with the global-sum reduction pinned to canonical order.
- In **"What you get out of it — the record and its tellings"**: state that **determinism is scoped
  per (version, build, platform)**; the header carries seed + all constants + version/build/platform
  fingerprint and is the complete and only source of run-determining inputs; the bit-identity
  cross-check is defined as a same-build/same-platform re-run; and label **reproduce** as
  deterministic-per-build/platform/version while **re-render** is deterministic-by-construction.

---

## How these compose with the existing discipline (no contradictions)

- **Fixed inter-engine order + read-old/write-new is preserved verbatim** and applied at the
  macro-step boundary and recursively within fine sub-steps (one level down, exactly as multi-civ
  resolution already nests it).
- **The step-size policy and epoch classifier are themselves deterministic functions of committed
  state + versioned constants**, evaluated at one defined point — i.e. they are ordinary citizens of
  the same "deterministic function of defined-order inputs" architecture, not an exception to it.
- **Conservation stays exact by construction** under both coarse integration (paired flux over the
  longer interval) and the positivity step-admissibility condition (shrink the step, never clamp).
- **Aggregate rule and cell-grid + conservative-flux rule are untouched** — no individuals, no
  sub-cell geography; multi-rate stepping and the RNG/ordering pins operate purely on the existing
  per-cell stocks and fluxes.
- **No-LLM / qualitative-bar framing is untouched** — the prose telling stays templates+grammars,
  and the per-version scoping makes its re-render exactness explicit rather than weakening it.
