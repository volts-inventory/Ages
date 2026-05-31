# Determinism & Reproducibility — Sanity Check

## Bottom line

The document's determinism architecture is genuinely well-conceived at the *logical* layer:
the fixed inter-engine evaluation order, the read-old/write-new discipline, the canonical
civilization/cell resolution order, and the reproduce-vs-re-render distinction together solve
the *ordering* and *composition* problems that wreck most multi-engine simulations. Within a
single build on a single platform, "same seed + same constants → same history" is achievable.
But the spec promises something strictly stronger — **"exactly," "bit-identical," cross-run
and (implicitly) cross-machine** — for a system explicitly built on **floating-point,
planetary-scale physics** (energy balance, orbits, diffusion, predator-prey, weathering loops)
with a **tolerance-based global conservation check** and **no statement anywhere about
fixed-point arithmetic, IEEE-754 rounding mode, or reproducible-FP build constraints**. That
combination is not achievable as written: floating-point results are not bit-identical across
compilers, optimization levels, CPU architectures, SIMD widths, or transcendental-function
libraries. The promise is over-strong by one qualifier. The honest scoping is
**"deterministic per build / platform / version,"** and the auditable bit-identity cross-check
must be defined against *that* same-build re-run, not against an absolute. The RNG model is the
second real gap: the doc never specifies *how* the seed becomes per-cell, per-engine
randomness, and its own architecture (new engines that consume draws) is exactly the situation
that breaks a single global RNG stream. With those two scoping fixes the central promise holds;
without them it is asserted but undermined. **PASS-WITH-RISKS.**

---

## Ranked determinism risks

### 1. Floating-point bit-identity across machines is physically unachievable as promised — FATAL (as written), MANAGEABLE (if scoped)
- **Issue.** The doc demands qualitative FP physics (climate energy balance, orbital geometry,
  diffusion of heat/sediment/nutrient, logistic predator-prey, carbonate-silicate loop) *and*
  "exact," "bit-identical" reproduction. It says nothing about fixed-point arithmetic, IEEE-754
  rounding modes, contraction/FMA control, transcendental (`sin`, `exp`, `pow`, `sqrt`) library
  choice, or `-ffast-math`-class reassociation.
- **Why it threatens the promise.** IEEE-754 guarantees bit-identical results for `+ - * /` and
  `sqrt` *only under identical rounding and identical operation order*. It does **not** standardize
  `sin/cos/exp/pow/log` — different libm/SIMD implementations differ in the last ULP — and these
  appear unavoidably in insolation geometry, escape physics, metabolic scaling, and the
  greenhouse curve. Compilers reassociate, vectorize (SSE vs AVX vs NEON produce different
  rounding via different fma/lane orders), and contract `a*b+c` to FMA. The same source on two
  machines, or one machine with two `-O` levels, diverges by ULPs — and a chaotic planetary
  sim amplifies a 1-ULP difference into a wholly different history over deep time. "Bit-identical
  across runs/machines" is therefore false for any FP build.
- **Mitigation in doc.** None. The word "exactly" and the bit-identity cross-check are stated as
  absolutes with no platform caveat. This is the single largest gap between promise and reality.
- **Minimal honest scoping.** Either (a) scope the guarantee to **"bit-identical for a given
  build on a given platform/architecture; portable determinism is not claimed,"** or (b) if true
  cross-machine portability is wanted, **mandate fixed-point or a software-deterministic FP path**
  (integer/rational state, or a pinned correctly-rounded math library, fixed rounding mode, FMA
  and reassociation disabled) — a major engineering commitment the doc currently does not make.
  Option (a) is the minimal change and is almost certainly the intended meaning; it should be
  stated, not left implicit.

### 2. The seed→randomness model is unspecified, and the architecture is the exact case that breaks a global RNG stream — SERIOUS
- **Issue.** Determinism is declared "foundational," yet the doc never says how the single seed
  produces randomness: whether there is one global PRNG stream or a positional/coordinate-addressed
  scheme (RNG keyed by `(tick, engine, cell, civ, draw-purpose)`). Multiple engines now consume
  draws — mutation/trait-frequency drift, seeded impacts/LIPs, hypothesis generation, event timing.
- **Why it threatens the promise.** With a single global stream, the value any engine draws depends
  on *how many* draws every prior engine made this tick. The fixed evaluation order makes that
  *deterministic for one build*, so it does not break same-build reproduction — but it makes the
  system **catastrophically fragile to its own evolution**: add, remove, or reorder a single draw
  in the climate engine and every downstream draw (life mutation, civ events, hypothesis search)
  shifts, changing every story. That directly contradicts the doc's stated ideal that determinism
  is "independent of how any one engine is implemented." Only a **positional / counter-based RNG**
  (e.g. a hash/stateless generator addressed by coordinates) delivers the property the doc actually
  wants: each draw is reproducible *regardless* of what other engines drew, so adding a draw in one
  engine perturbs nothing else.
- **Mitigation in doc.** Partial and implicit. The read-old/write-new + fixed-order design means a
  global stream would still reproduce per build. Impacts/LIPs are called "seeded, deterministic."
  But the doc never names the RNG discipline, so the stronger order-independence it gestures at is
  not actually guaranteed for randomness.
- **Minimal honest scoping.** Add one constraint: **all randomness is drawn from a stateless,
  positionally-addressed generator keyed by (seed, tick, engine-id, cell/civ index, purpose);
  no global mutable RNG stream is shared across engines.** This makes draws order-independent and
  is the natural completion of the read-old/write-new philosophy.

### 3. Tolerance-based conservation check vs. bit-exact determinism — MANAGEABLE, but the wording invites a real bug
- **Issue.** Conservation is enforced "on the global sum across all cells each step **within a
  documented tolerance**." Determinism is "bit-identical."
- **Why it threatens the promise.** A *tolerance check* (read-only assertion: `|sum_in − sum_out|
  < ε`) is harmless to determinism — it observes, it does not mutate state. The danger is if the
  tolerance band is ever used to **correct/renormalize** drift (clamp, rescale to close the budget,
  redistribute residuals). Any such correction makes the result depend on the summation order of
  the cell-to-cell fluxes, and FP addition is non-associative, so the corrected state becomes a
  function of iteration order — silently order-dependent. The doc does not distinguish "tolerance
  as a *check*" from "tolerance as a *fix*," leaving the dangerous reading open.
- **Mitigation in doc.** The "global sum each step" framing and "balances exactly regardless of
  cell count" intent point the right way, and the read-old/write-new flux model is conservation-by-
  construction (each flux subtracts from one cell and adds to its neighbor). But the explicit
  "within a tolerance" phrase undercuts "exactly."
- **Minimal honest scoping.** State that conservation is **exact by construction** (paired
  flux debit/credit on identical values) and that the tolerance is a **diagnostic assertion only,
  never a state-mutating renormalization**; pin the reduction order of any global sum (fixed cell
  index order, or a deterministic compensated/integer accumulator).

### 4. Iteration / aggregation order is pinned for civs and contested cells but NOT explicitly for the per-cell reductions and neighbor-flux loops — SERIOUS
- **Issue.** The doc pins a stable civilization index and stable contested-cell order, and a fixed
  inter-engine order. It does **not** explicitly state a canonical iteration order for: (a) summing
  cell-to-cell fluxes into each cell's stock, (b) the global conservation reductions, (c) order of
  neighbor visitation in diffusion, (d) horizontal-gene-transfer / knowledge-spread cross-population
  exchange, (e) the hypothesis generate-and-select search's candidate enumeration.
- **Why it threatens the promise.** Because FP addition is non-associative, the *order* in which
  fluxes/contributions are accumulated changes the last bits of every stock — so an unpinned loop
  (e.g. iterating a hash-map of neighbors, or a parallel reduction with nondeterministic chunking)
  breaks bit-identity even on the same machine. The hypothesis search is the subtlest: "score, then
  pick best, penalize complexity" needs a **deterministic tie-break** (stable candidate ordering)
  or two equally-scored hypotheses resolve arbitrarily.
- **Mitigation in doc.** Good at the macro level (engine order, civ order, cell order for
  contests). Silent at the micro level (reductions, neighbor loops, candidate enumeration,
  any parallelism). The phrase "stable cell order" for contests suggests the right instinct but
  is not generalized to all reductions.
- **Minimal honest scoping.** Add: **every reduction and every cross-cell/cross-population loop
  iterates in a fixed canonical index order; all ties (hypothesis scores, contested partitions,
  focal-lineage selection) break on a stable index; any parallelism uses deterministic
  partitioning with order-independent or fixed-order reduction.**

### 5. The header "seed + ALL constants/tuning" must be provably exhaustive, and must pin build identity — SERIOUS
- **Issue.** Reproduce = "re-run from the header alone — the seed and the constants." The bit-
  identity cross-check rests entirely on the header capturing *everything* that influences the
  run.
- **Why it threatens the promise.** The fixed evaluation order is "part of the constants," and
  conservation tolerances, transfer-efficiency anchors (the ~10%), entrenchment growth rates,
  entertainment floors, escape coefficients, etc. are all tuning. If any influential parameter,
  derived-constant rounding, *table of precomputed values*, or **the code/version itself** is
  outside the header, the re-run diverges and the cross-check fails through no fault of the engine.
  Per risk #1, the header must also pin **build/platform/version**, or the bit-identity claim is
  vacuous across environments.
- **Mitigation in doc.** The doc is admirably explicit that the header is "seed + ALL constants"
  and that the evaluation order is a constant, which is the right framing. It does not enumerate a
  closed list nor mention versioning *inside* the header (see #6).
- **Minimal honest scoping.** Require the header to be the **complete and only** source of run-
  determining inputs, **including a build/version/platform fingerprint**, and state that the
  bit-identity cross-check is defined as "re-run *with the same build* on a *compatible platform*."

### 6. Determinism is correctly scoped per version, but the spec doesn't say the version is part of the determinism contract — MANAGEABLE
- **Issue.** "Any change to the math changes every story" is the implicit and correct reality.
- **Why it threatens the promise.** A stored record reproduced under a *later* build with any
  numerical change will fail the bit-identity cross-check — which would look like a determinism
  bug but is expected. Without an explicit version pin, the auditable cross-check has no defined
  validity domain.
- **Mitigation in doc.** Implicit only. The doc treats constants as the boundary but never says
  "records are reproducible only under the version that produced them."
- **Minimal honest scoping.** State that **determinism is guaranteed per (version, build,
  platform); a record carries its producing version and is reproducible only under it.** This is a
  one-sentence addition and resolves #5 and #6 together.

### 7. Reproduce vs re-render is coherent — but re-render exactness depends on the record being lossless, which is asserted not constrained — MANAGEABLE
- **Issue.** Re-render regenerates tellings "from the stored record without re-running," and both
  paths are called "exact." Re-render exactness is a different and *weaker* claim than reproduce:
  it only requires the renderer to be a deterministic, lossless function of the record.
- **Why it threatens the promise.** Re-render is the *easy* guarantee (no FP-chaos exposure; it's
  a pure template/grammar pass over stored values) and is genuinely achievable — provided the
  record stores **every** value a telling reads (the doc says "every stock and flux," which is
  strong) and the template/grammar pass is itself order-deterministic. The conflation risk is
  rhetorical: calling both "exact" with the same word hides that reproduce carries all of risks
  #1–#5 while re-render carries almost none.
- **Mitigation in doc.** Strong. The "record is canonical, tellings are views" separation is
  clean, and "no LLM, templates+grammars only" removes the obvious nondeterminism source in prose
  generation.
- **Minimal honest scoping.** Keep both, but label them with their true strengths: re-render is
  **deterministic by construction (lossless record + deterministic renderer)**; reproduce is
  **deterministic per build/platform/version**. They cross-check only within the same build.

---

## What's already sound

- **Compositional determinism is the right backbone.** The explicit recognition that
  per-engine determinism is insufficient, and that *input read-point and order* are the real
  problem, is exactly correct and is the part most specs get wrong. The fixed inter-engine order +
  read-old/write-new discipline genuinely makes mutual couplings order-independent within a step.
- **Read-old/write-new applied recursively** to multi-civilization resolution (stable civ index,
  stable contested-cell order, all reads from prior committed state) is a clean, correct solution
  to the multi-agent ordering hazard, and it makes contested-cell partition a deterministic
  function of prior state rather than iteration order.
- **Conservation by paired flux** (a flux that debits one cell and credits its neighbor by the
  same value) is conservation-by-construction and the right model — the only caveat is keeping the
  tolerance a *check*, not a *fix* (#3).
- **"Disease/dose computed once, read many"** (single owning engine, others read it) eliminates a
  classic double-advance nondeterminism and is good discipline.
- **No-LLM / no-network / offline / templates-only** removes the largest external nondeterminism
  sources outright; prose telling is deterministic by design.
- **Reproduce-vs-re-render with a bit-identity cross-check** is a strong, auditable framing — it
  turns determinism from an assertion into a testable invariant. It only needs the version/platform
  scoping (#5, #6) to be honest.
- **Seeded, deterministic impacts/LIPs and "no new randomness in disease/boom-bust"** show the
  authors are already policing randomness sources; the remaining gap is naming the *RNG mechanism*
  (#2), not the intent.

---

## Summary of minimal honest scoping (the smallest set of edits that makes the promise true)

1. Replace "exactly / bit-identical (unqualified)" with **"bit-identical per build, platform,
   and version"** wherever the absolute appears (Vision, How it's modeled, the record section,
   Non-goals) — OR commit to fixed-point/software-deterministic FP if cross-machine portability is
   actually required.
2. Specify the RNG as a **stateless, positionally-addressed generator** keyed by
   (seed, tick, engine, cell/civ, purpose) — no shared global stream.
3. Declare conservation **exact by construction**, tolerance is a **diagnostic check only**, and
   pin the reduction order of global sums.
4. Generalize "stable order" from civs/contested-cells to **all reductions, neighbor loops, and
   tie-breaks (including hypothesis-search candidate ordering)**.
5. Make the header **complete and version/platform-fingerprinted**, and define the bit-identity
   cross-check as same-build / same-platform.

None of these change the design's intent; they make explicit what "exactly" already needs in
order to be true.
