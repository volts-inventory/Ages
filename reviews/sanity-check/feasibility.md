# Feasibility / Sanity Check — Ages_V2 Simulator

Scope: judging whether the simulator described in `/home/user/Ages_V2/REQUIREMENTS.md` is
buildable and runnable — tractable, terminating, producing output in sane time on a normal
computer. This is a sanity check, not a fix loop. The doc is a requirements spec; no code exists
yet, so this assesses the computational reality the spec implies.

## Bottom line

The architecture is fundamentally sound and runnable. The two design decisions that matter most
for tractability — **aggregate-only (groups/cohorts, never individuals)** and **a fixed cell grid
with per-cell stocks moved by cell-to-cell fluxes** — are exactly the choices that keep cost
bounded and linear in grid size. Cost per step is `O(cells × engines × per-cell-stocks)` with
nearest-neighbor coupling, which is a standard, cheap finite-volume-style update. The genuinely
hard problems for a deep-time planet simulator — stiff multi-rate time-stepping across giga-years
vs. millennia, and unbounded growth of "interesting" entities (hypotheses, species, institutions,
knowledge nodes) — are the two places the spec is **thinnest**, and they are where the runnability
risk actually lives. None are obviously fatal, but the time-stepping gap and the science-engine
hypothesis-search cost are real and under-specified enough to warrant "PASS-WITH-RISKS." The
notable-figures and institution caps, the conserved-reservoir discipline, and the read-old/write-new
determinism rule are well-conceived and remove whole classes of blow-up.

## Ranked feasibility / tractability risks

### 1. Multi-rate time-stepping across deep time is never specified — SERIOUS, not mitigated
The doc demands one history spanning planet formation → billions of years → civilizations over
millennia, but **says nothing about how time is stepped**. A single fixed Δt cannot work: a
geological Δt (e.g. 10^5–10^6 yr) skips civilization dynamics entirely, while a civilization Δt
(years) makes 4.5 billion years of pre-life evolution take ~10^9 steps — at even 1 ms/step that is
weeks to months of wall-clock for the boring sterile epoch most worlds spend all their time in.
- *Why it threatens runnability:* without adaptive or multi-rate stepping, the run either never
  finishes (fine Δt over deep time) or cannot resolve the millennia-scale content that is the whole
  point (coarse Δt). This is the single biggest unaddressed performance question.
- *Mitigation in doc:* none. The doc mentions "deep time" and "millennia" but never acknowledges
  multi-rate stepping, fast-forwarding through dead epochs, or sub-stepping the active civilization
  era. The fixed per-tick evaluation order and read-old/write-new discipline are written as if a
  single uniform tick exists.
- *Tension with stated constraints:* any fast-forward / variable-Δt scheme must compose with the
  hard determinism and global-sum conservation requirements. Adaptive Δt is implementable
  deterministically (Δt as a pure function of committed state), but conservation tolerances and
  integration error grow with step size, so a "fast-forward the dead aeons" mode risks violating the
  documented conservation tolerance unless the integrator is chosen carefully. The spec gives no
  guidance, so this is the highest-leverage thing to nail down before building.

### 2. Science / hypothesis-search engine has an unbounded-cost shape — SERIOUS, partially mitigated
The science engine is a "generate-and-select search over the model space": form candidate
qualitative relationships among observed quantities, score each against held observations, apply an
Occam penalty, multiply by a worldview prior. The number of candidate relationships among N observed
quantities is combinatorial (pairs, triples, functional forms), and it must be re-scored against an
**accumulating** observation set every active step, per civilization, per cell (the model is a
per-cell knowledge stock).
- *Why it threatens runnability:* naive "all relationships among all observables" is exponential in
  the number of observables and grows as observations accumulate; done per-cell per-civilization per
  active step it can dominate total cost and is the most likely hidden combinatorial explosion in
  the design.
- *Mitigation in doc:* meaningful but incomplete. The perceptual gate hard-bounds the observable set
  (only phenomena the lineage's senses register), the Occam pressure and entertainment floor prune
  candidates, and aggregation to group/institution level (not per-scholar) caps the search to one
  model per civilization rather than per mind. These keep it finite. **But** the doc never states a
  cap on the number of held hypotheses/knowledge nodes, a bound on candidate-relationship arity, or
  a cap on retained observation history — all of which are needed to keep per-step cost flat rather
  than growing over the millennia. Bounded observables make it tractable in principle; the missing
  explicit budgets are what separate "tractable" from "tractable if implemented carefully."

### 3. Unbounded entity growth in the upper-half engines — SERIOUS, partially mitigated
Several quantities can in principle accumulate without bound over deep time: branching populations /
species lineages (diversification "as branching populations"), civilizations (side-by-side and
successive), institutions, knowledge nodes, and accumulated inheritance/myth deposits.
- *Why it threatens runnability:* per-step cost and memory scale with the live entity count; if
  lineages or institutions or knowledge nodes can branch/accumulate indefinitely over billions of
  years, both cost and the record grow without bound and the run degrades or exhausts memory.
- *Mitigation in doc:* partial and uneven. Strongly mitigated where named: the **bounded
  notable-figures budget** is explicit, institutions are explicitly **group-level aggregates / named
  distributions, never enumerated rosters** (so institution count is bounded by category, not by
  membership), and "one planet, one species / single focal lineage" caps the civilization-bearing
  lineage. Weakly mitigated elsewhere: "diversification as branching populations" and per-cell
  knowledge/belief trait-frequency stocks have **no stated cap on the number of distinct
  populations/lineages or distinct knowledge nodes per cell**. If trait-frequencies are represented
  as a fixed-dimension vector per cell (frequencies over a bounded trait space) this is naturally
  bounded; if represented as a growing set of discrete lineages it is not. The doc leans toward the
  former ("trait-frequency") but never says so explicitly, leaving the boundedness implicit.

### 4. Exact bit-for-bit determinism over floating point is over-constrained as literally stated — SERIOUS, partially mitigated
The doc requires that a stored record be **bit-identical** to one produced by re-running from the
header, and that the same seed+constants produce "the same history, exactly," independent of engine
implementation.
- *Why it threatens (build-ability, not run-time):* bit-identical floating-point reproducibility is
  notoriously fragile — it breaks across compilers, optimization levels, SIMD/FMA contraction, math
  libraries, summation order over cells, and any parallel reduction. "Independent of how any one
  engine is implemented" is literally false for floating point: two correct implementations of the
  same engine can produce different last-bit results. As written this forbids parallelizing the
  per-cell updates (parallel reductions reorder summation) unless reductions use fixed
  deterministic ordering, which throttles the main performance lever for large grids.
- *Mitigation in doc:* good structural mitigations, one gap. The read-old/write-new discipline,
  fixed engine order, stable civilization index, and stable cell order eliminate **ordering**
  nondeterminism — the hard part of cross-engine determinism — and that is genuinely well done.
  What's missing is acknowledgement of the floating-point reproducibility envelope: same-binary /
  fixed-summation-order is achievable, but "bit-identical independent of implementation" is not, and
  the conservation-on-global-sum check needs a documented tolerance precisely because exact
  cancellation won't hold. The doc does say conservation holds "within a documented tolerance,"
  which is the right instinct; it should extend the same realism to the bit-identical claim
  (constrain it to a fixed build / fixed reduction order, or relax "bit-identical" to "identical
  under the canonical reduction").

### 5. Record / output size over deep time — MANAGEABLE, mostly mitigated
The record is the canonical product: "every stock and flux, every discovery and war and collapse,
across the whole life of the world." Naively logging every per-cell stock every step over 10^9-ish
steps × thousands of cells × dozens of stocks is terabytes-to-petabytes and would not fit or finish.
- *Why it could threaten runnability:* I/O volume can dominate runtime and exhaust disk if the
  record is dense over deep time.
- *Mitigation in doc:* substantially mitigated by design, implicitly. The doc establishes that the
  record is **redundant for reproduction** — a history can be re-run from the header (seed +
  constants) alone — so the heavy full-fidelity record need not be persisted to guarantee
  reproducibility; only re-rendering needs stored state. Combined with risk #1's implied
  fast-forwarding (dead aeons produce almost no events), event-sparse logging keeps the record
  tractable. The risk is only realized if someone implements dense every-cell-every-step dumps; the
  spec's own redundancy argument points away from that. Worth an explicit statement that the
  persisted record is event/keyframe-based, not a dense per-step dump.

### 6. Stiffness within a step (fast feedbacks: disease, thermostat, escape) — MANAGEABLE, partially mitigated
Even within the civilization era, some processes (epidemic onset, runaway-greenhouse/snowball
tipping, atmospheric escape under a flare) are fast/stiff relative to others. A single explicit
Δt that resolves the fast ones forces small steps everywhere; one that doesn't can numerically
overshoot conserved reservoirs (negative populations, negative volatile stocks).
- *Why it threatens runnability:* stiff explicit updates either crawl or blow up / go negative,
  the latter violating conservation and producing nonsense that must be clamped (which itself
  breaks conservation).
- *Mitigation in doc:* partial. Logistic/density-dependent growth, bounded transfer efficiencies,
  and "co-limited by the lesser of energy and nutrient" all keep biological terms bounded and
  non-negative by construction, which is the right kind of mitigation. Climate tipping is described
  qualitatively (regimes, not stiff ODEs), which sidesteps stiffness. Remaining gap: no statement on
  positivity-preserving / sub-cycled integration for the genuinely fast terms, and the conservation
  tolerance must absorb whatever clamping happens. Tractable with standard semi-implicit or
  operator-split updates, but the spec doesn't commit to one.

## What's already well-handled

- **Aggregate-only rule (groups/cohorts/reservoirs, never individuals).** This is the single most
  important tractability decision and it is stated cleanly and enforced throughout. It removes
  per-individual N-body cost entirely; demography is cohort flows, not agent lists.
- **Cell grid with conservative cell-to-cell fluxes.** Cost is linear in cells with nearest-neighbor
  stencils; the "area-normalized, cell-count-independent" framing means the same physics runs at any
  resolution, so grid size is a tunable performance dial rather than a correctness constraint. This
  is a textbook-tractable spatial discretization.
- **Conserved reservoirs with named sources/sinks and global-sum checks within a tolerance.** This
  bounds every stock from below (can't go infinitely negative) and gives a cheap, continuous
  invariant to validate the run — both a correctness net and an implicit boundedness guarantee.
- **Bounded notable-figures budget and institutions-as-distributions.** Explicit caps that prevent
  the most obvious social-engine entity explosion. The "no back-door to individual-level tracking"
  rule is exactly the right guard.
- **Read-old / write-new + fixed engine order + stable indices.** This resolves the genuinely hard
  part of cross-engine determinism (ordering / partial-update hazards) without locking, and makes
  couplings order-independent. It is the correct foundation; it only needs the floating-point caveat
  (#4) added.
- **Perceptual gate bounding the observable space.** Caps the science engine's input set to
  realized-senses × realized-phenomena, which is what keeps an otherwise-combinatorial search
  finite.
- **Single focal lineage / one planet.** Bounds the most cost-sensitive upper-half engines to one
  species and a bounded set of civilizations rather than a galaxy.

## Verdict

Buildable and runnable as an architecture; the aggregate + cell-grid + conserved-reservoir
foundation is the right one and is cheap by construction. The two under-specified areas —
**how time is stepped across deep time (no multi-rate scheme stated)** and **explicit budgets on
the science search and on branching lineages/knowledge nodes** — are where runnability actually
hinges, and they are gaps in the spec rather than proven blockers. The determinism claim needs a
floating-point realism caveat to be implementable as literally written. None of these is fatal; all
are addressable. **SANITY: PASS-WITH-RISKS.**
