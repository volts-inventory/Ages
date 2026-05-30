# Requirements Review — Ages

A critique of [`REQUIREMENTS.md`](./REQUIREMENTS.md). This reviews the document
*as a specification* — what it nails, where it is silent or self-contradictory,
and the decisions worth making before any code is written. It contains **no code
and no architecture**; it is meant to sharpen the requirements themselves.

Reviewed against the document as of this branch. Severities:

- **P0** — must be resolved before building; getting it wrong is expensive or
  fatal to retrofit.
- **P1** — should be decided early; shapes major modules.
- **P2** — worth noting; can be deferred but don't lose sight of it.

---

## 1. Summary

`REQUIREMENTS.md` is an unusually clear and disciplined *concept* document. As a
statement of intent and spirit it is excellent: the scope boundaries are
explicit, the "easy to get wrong" section is genuinely protective, and
determinism is correctly flagged as foundational rather than incidental.

As a *specification to build from*, it has the gap you'd expect from a doc that
deliberately avoids "formulas, data structures, mechanics": several of its
promises are individually reasonable but **jointly in tension**, and a few of the
headline features (emergent science, guaranteed determinism over a physics
simulation) are **research-grade problems stated as if they were settled
requirements**. None of this is a flaw in the vision — but each needs an explicit
decision, an acceptance test, or an acknowledgement of risk before it becomes
code.

The rest of this document is those decisions, prioritized.

---

## 2. Strengths (keep these)

- **Determinism is named as a first-class, designed-in constraint** ("designed in
  from the start, not patched on"). This is the correct instinct and rare to see
  stated up front.
- **The "Deliberately not in scope" section is excellent.** Explicit
  non-goals (no LLM, no GCM-grade weather, no quantum, no claims about
  consciousness, no sound) prevent a large class of scope creep.
- **The "Easy to get wrong" section functions as a built-in risk register** —
  privileging one path, range collapse, dormant evolution/culture, determinism
  drift are exactly the four ways a project like this quietly fails.
- **"The record is replayable" is stated as a hard promise.** Treating the run as
  a record-emitting process (rather than the output being the point) is the right
  spine for the whole system.
- **The realism bar is qualified honestly** ("qualitative and planetary-scale,
  deliberately simplified"), which keeps the physics ambition bounded.

---

## 3. Prioritized findings

### P0 — Determinism vs. a continuous physics simulation
**The single largest unspoken risk.** The doc promises "same seed, same story,
always … byte-for-byte" *and* a "living physics that runs the whole time"
(climate, tectonics, orbits, evolution). These collide:

- Floating-point arithmetic is not guaranteed bit-identical across CPUs,
  compilers, or optimization levels (FMA contraction, instruction reordering,
  transcendental-function libraries all differ).
- Parallelism and any hash-ordered iteration introduce nondeterminism.

The requirements assert the *promise* but say nothing about how it survives the
*physics*. **Decision needed before building:** what is the determinism
substrate? (e.g. integer/fixed-point durable state, an owned math library,
single-threaded reference execution, positional rather than sequential
randomness.) Whatever the answer, it has to be in place from the first module,
and there should be a cross-platform reproducibility test in CI from day one.
*Recommendation:* state determinism as a **testable** requirement, not just an
aspiration — "identical record hash across {Linux, macOS, Windows} × {x86_64,
aarch64}."

### P0 — "Real, emergent, unscripted science" is the hardest unsolved problem in the doc
The requirements call this "the heart of it" and demand that civilizations "form
hypotheses, test them … confirm the ones that hold up … overturn an old consensus
with a better one," with "no pre-written facts" — and explicitly **without a
language model**. That is, in effect, *automated scientific discovery* on
arbitrary generated physics. This is a genuine research problem, not an
implementation detail.

The doc should acknowledge this is the make-or-break module and the one most
likely to either (a) stall (civilizations discover nothing) or (b) trivially
omniscient (they instantly "discover" the simulation's internal variables).
*Recommendation:* add an explicit requirement that the science engine be
**prototyped in isolation early** against toy worlds with known laws, and define
what "success" looks like (it can discover a planted law from noisy observations;
it can be temporarily fooled by sparse data).

### P0 — No acceptance criteria for the central claims
The project's whole value rests on three claims that are currently **unfalsifiable
as written**:
1. worlds are "scientifically plausible,"
2. "the full range is reachable" (no collapse to a default case),
3. "no two playthroughs converge on the same destiny."

None has a definition of *done*. *Recommendation:* turn each into a measurable
proxy, e.g.:
- plausibility → conservation checks (energy/mass don't appear/vanish) + planets
  fall within physical sanity envelopes;
- reachability → over an N-seed sweep, tide-locked worlds, non-water
  biochemistries, hive minds, snowball/runaway climates, and non-combustion tech
  paths **all actually appear** above some frequency;
- divergence → statistical dissimilarity of outcomes across seeds.

These belong in the requirements because they are the only way to know the
"don't privilege one path" promise is being kept.

### P1 — Performance and scale are entirely unbounded
"Thousands of years," a living planetary physics, populations, full ecology, and
multiple concurrent/successive civilizations are each plausible, but **jointly**
they may be intractable, and the doc gives no budget: no target runtime, no time
step, no spatial resolution, no entity-count ceiling. (It *does* helpfully say it
"models notable figures and populations, not every individual," which caps one
axis.) *Recommendation:* add rough non-functional targets — e.g. "a full run
completes in minutes on a laptop," a coarse planetary grid, aggregate/cohort
population modeling — so designers know what they're optimizing against.

### P1 — "The record" is the contract, but its existence as a stable format isn't required
P5 of the vision ("a faithful record … replayed and retold … exactly") makes the
record the linchpin: history, live view, and prose are all *views* over it. Yet
the doc never requires the record to be a **stable, versioned, self-describing
format**. Since every output and the replay guarantee depend on it, its schema is
the real API. *Recommendation:* require an explicit record format with a version
+ seed + constants header, and require that re-running from the header reproduces
the body (the record becomes its own verification oracle).

### P1 — "No single ladder of progress" needs an anti-privileging mechanism, not just a warning
The doc rightly warns (twice) against assuming a fire-and-industry arc, but a
warning is not a mechanism. Left unaddressed, the path of least implementation
resistance *is* the Earth-like default. *Recommendation:* require that
"development character" and "ultimate fate" be **derived from what the world
actually affords** (and tested by the reachability sweep above), so the
anti-privileging promise is enforced rather than hoped for.

### P2 — "Habitable" and "water"/"oceans" are used loosely
The doc is careful elsewhere ("whatever stands in for oceans," alternative
biochemistries) but "genuinely habitable" needs a per-biochemistry definition,
or the system will silently equate habitable with Earth-like and undercut the
alien-worlds promise. *Recommendation:* require habitability to be evaluated
*relative to the chosen solvent/biochemistry*, not absolutely.

### P2 — Prose quality expectations are unstated
"A prose telling … for anyone who'd rather read it as a tale," with no language
model, implies template/grammar-based generation. The achievable quality bar is a
*stylized chronicle*, not novelistic prose. *Recommendation:* set that
expectation explicitly so it isn't later judged against an LLM's output.

### P2 — Determinism vs. evolvability of the codebase
"Same seed, same story, *always*" is in tension with ever improving the
simulation: any change to the math changes every story. The doc should
acknowledge that determinism is guaranteed **per format/version**, not across
versions, or the project can never be patched without breaking the promise.

---

## 4. Open questions to decide early

1. **Numeric strategy:** fixed-point durable state, or audited floating point?
   (Drives every subsystem; see P0.)
2. **Concurrency:** is the simulation single-threaded by contract, or is parallel
   execution required to be bit-identical to a single-threaded reference?
3. **Randomness model:** one global stream, or positional/coordinate-addressed
   randomness so subsystems can evolve without perturbing each other?
4. **Time:** one fixed tick, or hierarchical rates per subsystem? How is deep time
   (pre-life billions of years) fast-forwarded without breaking determinism?
5. **Record format:** binary, text, or both? Versioning scheme? Snapshot cadence
   for seeking the live view?
6. **Science engine scope:** how is the "true physics" exposed to discovery
   without letting civilizations read the simulation's internals directly?
7. **Acceptance thresholds:** what frequencies, in a seed sweep, count as "the
   full range is reachable"?
8. **Performance envelope:** target runtime, grid resolution, entity ceilings?
9. **Versioning policy:** is the determinism promise scoped per version?

---

## 5. Recommendations / suggested next steps

In rough order:

1. **Promote the four "easy to get wrong" items and the three central claims into
   testable acceptance criteria** (§3, P0). This is the highest-leverage change to
   the requirements themselves.
2. **Write a short determinism policy** as a requirement addendum (numeric
   substrate, concurrency, randomness) — §4 items 1–3.
3. **Add non-functional requirements** for performance/scale — §3 (P1) / §4
   item 8.
4. **Specify the record as a versioned, self-describing format** with a
   reproduce-from-header guarantee — §3 (P1) / §4 item 5.
5. **Flag the science engine as the primary technical risk** and require an
   early, isolated prototype with its own success definition — §3 (P0) / §4
   item 6.
6. Only then move to architecture/design. (An architecture plan can be produced
   on request once these decisions are made — several were drafted while
   exploring this review and can be revived.)

---

*This review covers the requirements document only; there is no source code in
the repository yet to review.*
