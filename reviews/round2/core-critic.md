# Core Critic — Round 2 (fresh adversarial pass)

Reviewer lens: deterministic-simulation architect + dynamical-systems critic.
Scope: REQUIREMENTS.md only (TUI doc skimmed for the renderer's needs, not reviewed).
Goal: find what prior rounds MISSED — second-order problems — not re-flag closed ones.

---

## Bottom line

The doc is in genuinely good shape; the easy issues are gone and the three disciplines
(aggregate / cell-grid-flux / deterministic-composition) plus the multi-rate stepping, the
soft-hazard + census layer, and the hypothesis-graph data model are all real mechanisms, not
hand-waving. I did **not** find a determinism hole in the per-tick machinery as written — the
order/RNG/reduction pins are solid.

But there are **four genuinely new problems the prior rounds did not surface**, all living in the
*seams between* mechanisms that were each audited in isolation: (1) the leaky-accumulator gates are
specified as state but their integration is **not pinned to be step-size-invariant**, so the gate
outcomes depend on the step schedule — and the step schedule depends on the gates, which is a
determinism-relevant circularity that the conservation invariance language explicitly does *not*
cover; (2) the **epoch classifier reads committed aggregates with hysteresis, but the catastrophe-active
class can be entered mid-macro-step by an event the coarse step was admitted over**, so "always exactly
one epoch class" and "step size is a pure function of committed state" are jointly violated at exactly
the transition they exist to handle; (3) the **keyframe / seek contract needs per-civilization knowledge
graphs reconstructed at an arbitrary sought moment**, which the record was never said to snapshot at
keyframe granularity — a telling needs something the record may not capture; (4) **mind-type and
foundation per-path parity is enforced by the census, but the seed prior's straddle requirement is only
specified over physical primitives**, leaving the late biological/social forks (mind type, foundation)
with no stated source of the input width their parity floors require — a requirement that is plausible
and a requirement that is plausible, but jointly unsatisfiable without an unstated mechanism.

Severity: **2 SERIOUS, 2 MINOR-to-SERIOUS borderline (graded below), 0 CRITICAL.**

Final tag: **CORE-R2: ISSUES**

---

## Findings (ranked)

### F1 — SERIOUS — Leaky-accumulator gates are not step-size-invariant, and the step schedule depends on them (NEW)
**Location:** lines 109–138 (multi-rate stepping), 181–193 (conservation invariance), 209–219
(alive-window budget), 510–520 (leaky accumulator), 66–75 (hazard accumulation).

The conservation section is careful to make *reservoir fluxes* exactly step-size-invariant: a flux
is "integrated over the longer interval" with a paired debit/credit so "the balance holds exactly
regardless of step size" (181–186). The soft-hazard accumulators and the leaky-accumulator
("fills while surplus is present and drains slowly when surplus lapses," 517) are the *other* class
of accumulated-over-time state, and they are **never given the same invariance guarantee.** A leaky
integrator with a drain term is governed by an ODE whose discrete realization (whether you take one
coarse step of Δt or N fine steps summing to Δt) gives **different** accumulated values unless the
integrator is specified to be integrated analytically over the interval the way fluxes are. The doc
says the hazard "is integrated on the same clock as the engine that feeds it" (217–218) — that pins
*which clock*, not *that the integral is invariant to how that clock is subdivided.*

This is worse than a generic precision worry because of a circularity the prior rounds did not
connect: **step size is "a pure function of committed state and versioned constants" (131–132), and
one of the committed-state inputs to the classifier is whether a gate is near a tipping threshold.**
So the schedule depends on the accumulators, and (per the gap above) the accumulators depend on the
schedule. Two builds — or the same build after an unrelated change that shifts a hysteresis band —
can produce a *different step schedule*, which produces *different accumulated hazard*, which crosses
a gate at a different time. The determinism scoping ("same build/platform/version," 155–165) hides
this only as long as nothing touches stepping; it is **not** the order-independence the doc claims
for the rest of the system, because here the *answer*, not just the rounding, moves with the schedule.

**Fix direction:** state explicitly that every accumulated-over-time gate quantity (soft-hazard
integrals AND the leaky surplus accumulator) is integrated over the step interval by the same
closed-form/paired-integral discipline as conserved fluxes, so its value is invariant to how the
interval is subdivided — i.e. extend the "regardless of step size" invariant (186) from reservoirs
to accumulators by name. Without that, the gates are not step-invariant and the schedule↔gate loop
is a real determinism hazard.

---

### F2 — SERIOUS — Epoch-class transition INTO catastrophe-active can happen inside a step the coarse rate already committed to (NEW)
**Location:** lines 125–138 (epoch classifier, admissibility), 127–128 (catastrophe-active forces
finest rate), 383–392 (impacts/LIPs as seeded deterministic events).

The classifier asserts the world "is always in exactly one named epoch class" and that step size is
"a pure function of committed state" (125, 131). Catastrophe-active is entered by "an open impact/LIP
interval, an unfolding runaway or snowball tipping, or an epidemic in onset" (127–128). The
admissibility condition (134–138) forbids a coarse step that *crosses* a stated tipping threshold and
shrinks the step so the crossing "lands on a step boundary." This is coherent for **continuous**
crossings (a reservoir drifting across a snowball line) because the classifier can see the approach in
committed aggregates and pre-shrink.

It is **not** coherent for the **discrete, seeded events** — impacts and LIPs (383–388) and
epidemic onset (486–494) — which are exactly two of the three catastrophe-active triggers. An impact
is a seed-addressed event that fires at a coordinate-addressed time; a sterile-quiescent world fast-
forwarding on a coarse macro-step has, by construction, **no committed aggregate that rises smoothly
toward "an impact is imminent"** the way a reservoir rises toward a tipping line. So the world can
commit a large coarse step *over* the moment an impact should have fired, and only the *next*
classifier evaluation — at the far boundary — discovers the world should have been catastrophe-active
for the interior of the step that already happened. Either (a) the event's fine-resolution interval is
silently skipped (sim-time resolution drops an event — the exact failure the prompt names), or (b) the
event time must be known *before* the step is sized, which means impact/LIP/epidemic-onset times must
be a pre-computable input to the step-sizer, which the doc never says and which sits uneasily with
epidemic onset being a *density-dependent* (hence state-dependent, not pre-schedulable) process (486).

**Fix direction:** state that the step-admissibility condition also forbids a coarse step from
*enclosing* a seeded discrete-event firing time, and specify that discrete-event firing times that are
pure functions of seed+committed-state (impacts/LIPs) are computed and used as step-boundary
constraints by the sizer; for the *state-dependent* trigger (epidemic onset), state how the sizer
bounds a step so onset cannot be jumped (e.g. a density-threshold pre-check that forces fine rate
before onset, mirroring the tipping-line pre-shrink). As written, "exactly one epoch class at all
times" and "fast-forward sterile deep time" are jointly violated precisely at the events that justify
catastrophe-active.

---

### F3 — SERIOUS(borderline)/MINOR — Keyframe seek needs per-civilization knowledge-graph state the record is not specified to snapshot (NEW; render-feed-vs-rest tension)
**Location:** lines 1070–1074 (periodic keyframes, "any moment can be reconstructed… jump to an age
and see its map and state"), 680–690 (per-cell knowledge graph), 660–661 (observation summaries),
983–985 (record is "every stock and flux… across the whole life of the world").

The render-feed contract promises a viewer "may jump to an age and see its map and state without
replaying the history that led there" (1073–1074), backed by "periodic keyframes… a complete enough
snapshot that any moment can be reconstructed" (1071–1072). The feed-exposes list (1049–1061)
enumerates **per-cell aggregate map fields** (surface phase, temperature, biomass, population,
influence) and **events** — but the knowledge state it exposes is only the *event lifecycle*
("relations confirmed, overturned, transmitted, mythologized," 1056–1057), i.e. the **deltas**, not a
keyframe snapshot of the live per-cell knowledge graph. The knowledge graph is a genuine evolving
stock (a per-cell graph of held hypotheses with entrenchment, support, dependency edges, published
derived channels — 680–711), and the development "character" labels are "a templated view over
whichever subgraph the civilization actually discovered" (920–924).

To honor "jump to an age and see its state," a keyframe must therefore snapshot the **full per-cell
knowledge graph and worldview/dogmatism trait-frequencies** for every live civilization, not just the
map fields — otherwise the prose/written-history telling, which *is* defined to narrate discoveries,
beliefs, and the development character at that age, cannot be re-rendered at a sought keyframe without
replaying. The doc says keyframes are "complete enough" (1072) but the *one stock that is by far the
largest and most structured* — the knowledge graph — is never named as part of keyframe content, and
the only knowledge entry in the feed list is event-stream deltas. This is the new render-feed contract
quietly demanding either (a) keyframes far heavier than the map-field list implies, or (b) a fallback to
delta-replay from the last keyframe that contradicts "without replaying the history that led there."

**Fix direction:** state that keyframes snapshot *all* re-render-relevant aggregate stocks including
each live civilization's per-cell knowledge graph and belief/worldview trait-frequencies (not only the
map fields), OR weaken the seek promise to "reconstructable from the nearest keyframe plus bounded
delta-replay," and reconcile that with "without replaying the history that led there" (1073). Pick one;
as written they conflict. (Graded SERIOUS if the written-history/prose telling at an arbitrary sought
age is in scope; MINOR if seek is only ever to keyframe-aligned ages with map-only fidelity.)

---

### F4 — SERIOUS(borderline)/MINOR — Per-path parity floors for late forks (mind type, foundation) have no stated source of input width (NEW; census-vs-prior tension)
**Location:** lines 1144–1157 (path-blind widening, straddle "symmetric about every boundary,"
per-path parity), 47–64 (seed prior — the *primitive draws* enumerated), 600–610 (mind types),
890–932 (foundations).

The census enforces **per-path parity**: each mind type and each foundation "must independently clear
its own band and floor" (1142, 1147–1151), and the prior's straddle requirement "is symmetric about
every boundary… including the un-Earth-like side" (1153–1157). The straddle requirement is the *only*
stated source of outcome width ("Width in outcomes comes from width in inputs crossing thresholds,"
60). But the enumerated **primitive draws** (47–52) are all *physical*: stellar mass, orbit, planet
size/mass, volatile budget, solvent identity, heat endowment. The boundaries the straddle clause names
(1155–1156) are likewise physical: star harshness, gravity, solvent, stagnant-lid, resonance.

The **late forks that parity demands width on — solitary vs hive vs diffuse mind type, and which
technological foundation a world takes — are not primitive draws and have no stated input axis the prior
straddles.** Mind type is "selected by explicit group-level drivers" (resource patchiness, comms
bandwidth × density, kin structure — 602–607); foundation is "whatever capability emerges from the
coincidence of subgraph, body, and resource" (913). These are *derived from the physical world state* —
which is good for no-privileged-path in principle, but it means the **distribution over mind types and
foundations is a deterministic image of the physical-prior distribution**, with no independent width
source. There is no stated reason the physical straddle produces, e.g., a non-negligible *diffuse-mind*
fraction: diffuse-mind drivers may require a narrow corner of (bandwidth × density × kin) space that the
physical prior, even straddled on its own axes, almost never lands in. The census would then *fail*
(parity floor unmet) with **no constant the calibration is allowed to turn** — because calibration tunes
"gate sensitivities and seed-prior spreads" (1107–1116), and there is no seed-prior spread for "mind
type" or "foundation" to widen. So parity-floor-met and calibration-only-touches-physical-priors are
jointly unsatisfiable for any path whose driver-corner the physical prior underpopulates.

**Fix direction:** either (a) state that the per-path hazard *band centers/widths* for mind type and
foundation are themselves calibration constants (so calibration has a knob to hit parity without a
physical-prior straddle on those axes), and that the path-selection draw is seed-addressed at its own
coordinate (1151 already says the *quantile* is independent — extend this to the *band shaping*), or
(b) acknowledge that some parity floors may be physically unreachable for some priors and scope the
census floors to paths the physical prior can actually populate. As written, "per-path parity floor
must be met" + "width comes only from the physical straddle" + "calibration tunes only physical-prior
spreads and gate sensitivities" is an over-constrained system.

---

### F5 — MINOR — "Notable figures" bounded cast vs. cross-age succession has no stated retirement/budget-reclaim rule (NEW)
**Location:** lines 24–27 (bounded notable-figures cast), 820–822 & 884–886 (institutions/leaders
count against the budget), 974–979 (species carries across many civilizations).

The notable-figures cast is "a deliberately limited cast" / "bounded set" (25–26), and every promoted
institution or leader "counts against the bounded notable-figures budget" (822, 885). But the species
persists "across the rise and fall of many civilizations" (974), each of which may promote founders,
conquerors, reformers. Over deep time the number of *would-be* notable figures is unbounded while the
budget is fixed, and the doc never says whether the budget is **per-civilization, per-epoch, or global-
for-all-time**, nor whether a dead civilization's figures are retired to reclaim budget. If global-for-
all-time, late civilizations get zero notable figures (a telling defect); if per-civilization, the
"bounded cast" is actually unbounded across a long run (the aggregate-rule defect it exists to prevent).

**Fix direction:** state the budget's scope (almost certainly a small per-live-civilization cap plus a
global concurrent ceiling) and that figures from collapsed civilizations are retired from the live cast
(retained only as record/event entries, not live individual-tracked state), so the cast stays bounded
without starving late ages.

---

### F6 — MINOR — Disease "owned in Life, read by civilizations" crosses the fixed engine order backwards within a step (NEW; small)
**Location:** lines 95–99 (fixed per-tick order: life … then civilizations), 500–504 (disease owned in
Life, civ only reads it), 864–871 (plague reads Life's per-cell disease mortality).

The fixed order runs life *before* civilizations (96–98), and read-old/write-new says every cross-engine
read consumes the previous step's committed state (100–104). So when civilizations read "this engine's
per-cell disease mortality" as a collapse pressure (502, 870), under read-old/write-new they read the
*previous* step's disease field, not the current one — a one-step lag that is fine and consistent. But
the prose ("computed once… the civilization engine only reads this engine's per-cell disease mortality,"
500–503) reads as if civ sees the *same-step* disease value, mirroring "surface radiation dose produced
by climate and read a second time by biology" (503–504) — and that climate→biology read **is** same-
order (climate is before life in the order, 97), so within read-old/write-new biology still reads
previous-step climate. The analogy holds but the doc never states that these cross-engine "read a second
time" couplings inherit the one-step lag, which matters for a plague that should bite the *same* age it
peaks. Not a determinism hole (it's deterministic either way) — a **fidelity/expectation** gap.

**Fix direction:** one sentence noting that all "produced by engine X, read by later engine Y"
couplings (radiation→biology, disease→civ) are previous-step reads under read-old/write-new, i.e. carry
an intrinsic one-step lag, and that the step is fine enough in active epochs that the lag is immaterial.

---

## What I checked and found SOLID (so coverage is visible)

- **Per-tick determinism core** (95–107, 140–153): fixed inter-engine order, read-old/write-new,
  stateless coordinate-addressed RNG with add/remove/reorder-perturbs-nothing, canonical cell/neighbor/
  population/civ/candidate iteration order, stable tie-breaks, parallelism required to match serial.
  This is airtight as written; F1/F2 are about state *outside* this core (accumulators, the schedule),
  not the core itself.
- **Conservation exactness** (181–197): paired debit/credit, integrated-flux step-invariance for
  *reservoirs*, read-only tolerance assertion that may never clamp/rescale/redistribute, social deaths
  routed into the one mortality field with no private ledger, displacement as conserved flux. Solid —
  F1 is precisely that this invariance was *not* extended to the accumulator class.
- **Model–truth separation / anti-omniscience** (615–711): no model object can hold a true value
  (structural, not runtime), lossy perceptual gate as the sole bridge, worldview prior modulates
  selection weight only (never scoring), bounded rolling summary that does not grow with deep time,
  every blow-up dimension capped. The hardest part of the whole doc, and it holds.
- **Multiplicative-collapse defeat** (1104–1129): condition-on-survivors, OR-paths, alive-window budget,
  joint-not-per-gate calibration. The *width-defeating-collapse* logic is sound; F4 is a narrower point
  about *late-fork* width specifically, not the collapse argument.
- **Population↔civilization conservation loop** (already chain-audited; re-verified 786–881): emergence
  on surplus vs collapse on density reads opposite states, no funnel to rise-and-fall, recovery first-
  class. Confirmed.
- **Census / acceptance test** (1083–1142): versioned target census, rarity floors with ≥1-per-N,
  standing run-many-seeds check, path-blind shared yardstick. Real and checkable. F4 is the one seam.
- **Reproduce-vs-re-render distinction** (998–1013): cleanly separated, header as sole source of run-
  determining inputs, same-build bit-identity cross-check. Solid; F3 is about keyframe *content
  completeness*, not the reproduce/re-render distinction itself.
- **Render-feed read-only / display-vs-run-constant split** (1015–1081): pure-view invariant, header on
  every stream, cell-count run-constant vs viewport display-only, backpressure not unbounded buffering.
  Solid except the keyframe-content gap in F3.
