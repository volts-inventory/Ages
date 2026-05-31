# Sanity Check — Emergence & Dynamical Behavior

Reviewer lens: dynamical-systems / complex-systems scientist.
Question: would the coupled simulator described in `REQUIREMENTS.md` actually
*produce* the rich, varied, non-collapsing outcome distribution it promises, or
would it — as a many-engine coupled feedback system — in practice STALL
(everything dies/freezes/flatlines), EXPLODE (run away to one attractor), or
COLLAPSE TO A DEFAULT despite the "keep the full range reachable" requirement?

Throughout I separate two things the doc constantly conflates:
- **REQUIRES X** — the doc demands an outcome ("extremes at honest rates",
  "intelligence rare but reachable", "no privileged path").
- **MECHANISM FOR X** — the doc specifies dynamics that would actually generate
  that outcome and make its measure non-zero.

The doc is extraordinarily rich in the first and unusually thin in the second,
precisely on the quantities that decide whether runs spread into a distribution
or pile onto a point.

---

## Bottom line (one paragraph)

As *engineering* the design is sound: conservation on global sums, read-old/
write-new, a fixed evaluation order, and genuinely contingent feedbacks
(thermostat, dynamo, life itself can fail) are all correct ingredients, and the
**dead/simple half of the distribution is mechanized** — sterility, freezing,
boiling, desiccation, and microbial-forever are each tied to a real runaway or
shutdown path, so "most worlds dead or simple" will emerge for free. The problem
is the other half. Almost everywhere the doc **states a distributional target as
a requirement and then names a scalar that "decides" it, without specifying the
shape of the map from seed-space to that scalar.** "Honest rates", "rare but
reachable", "no privileged path", and "keep the full range reachable" are demands
on the output measure, while the actual machinery is a long chain of *serial
multiplicative gates* (abiogenesis → viability-window persistence → complexity
transition → diversification → focal lineage → mind emergence → sustained
surplus → civilization → science). Serial multiplicative gates with independently
chosen thresholds are the canonical recipe for a distribution that is **bimodal
at the ends — almost-everything-dead versus a vanishingly thin spike — with the
interesting middle a knife-edge**, and one that is simultaneously hypersensitive
to seed (because qualitative couplings mix) yet collapses to whichever gate is
loosest. Nothing in the doc gives a *mechanism* guaranteeing the intelligence
basin has non-vanishing measure; it is *required* to be rare-but-reachable and
the design makes "rare" trivial and "reliably non-zero across a feasible number
of runs" an unfunded promise. **Verdict: PASS-WITH-RISKS.** The failure modes are
real dynamics; the diversity, the honest-rate extremes, and the rare-but-real
intelligence basin are demanded, not produced. This is fixable in spec — mostly
by replacing hard gates with soft rates, and by adding explicit width/calibration
machinery — but as written the system's most likely steady states are
"all-dead" and "you never see a civilization," with the promised middle reachable
only by hand-tuning that the doc itself forbids privileging.

---

## Ranked dynamical risks

### 1. Serial multiplicative gating makes the interesting middle a knife-edge — and the path to minds a lottery you may never win. **(FATAL to the promise as written)**

**Issue.** The route from rock to civilization passes through a chain of *hard,
independently-conditioned gates*: abiogenesis precondition → chemistry whose
window overlaps "a non-trivial fraction of cells" → sustained viability inside a
recorded multi-axis window (temp, solvent phase, chemistry, pressure, light,
radiation) → complexity transition gated on *sustained* per-cell energy surplus →
diversification gated on isolation → focal-lineage selection on emergent traits →
mind emergence (itself rare) → *sustained* cluster-wide surplus above maintenance
→ institutions → science loop advancing. Each gate is a conjunction (an AND), and
the doc proudly emphasizes that "every step is gated" and "most biospheres never
get past the microbial stage."

**Why it threatens the promised behavior.** The probability of reaching the end
of a serial AND-chain is the *product* of the per-gate pass probabilities. If
each gate independently passes with even a generous p ≈ 0.3, eight gates give
p ≈ 7×10⁻⁵ — fine for "intelligence is rare," fatal for "must still appear across
runs you actually execute." Worse, the *interesting middle* (life persisting long
enough for minds, but not so robust it trivially fills the world) is the
intersection of "all early gates pass" AND "no late runaway fires" — a thin shell
in seed-space between the dead region and the (suppressed) Earth-like region. The
generic behavior of such a system is **bimodal-at-the-ends**: a huge dead mass, a
thin survivor spike, and a middle of near-zero measure. The doc *requires* the
middle to be a non-vanishing slice; it provides no mechanism that *makes* it one.

**Doc mitigation.** None that addresses measure. The doc names the gates and
asserts contingency; it never argues the conjunction's joint pass-rate is bounded
away from zero, nor that the gates' pass-regions overlap in seed-space rather than
being mutually near-exclusive. "Rare but reachable" is stated, not engineered.

**Fix direction.** Replace hard gates with *soft hazard rates* integrated over
time (a world with marginal conditions has a small per-tick abiogenesis hazard, so
long-lived marginal worlds accumulate real probability), and add an explicit
calibration target (an "outcome census" the constants are fit against) so the joint
rate is a tuned quantity rather than an emergent accident.

---

### 2. No width-generating mechanism: the doc requires a distribution but specifies only point-deciding scalars. **(SERIOUS, arguably FATAL to "honest rates")**

**Issue.** Repeatedly: "whether a world is habitable is decided by the
thermostat and the world's state"; "the type [of mind] is selected by group-level
drivers"; "the foundation is selected from realized world and body state." Every
fork is described as a *deterministic function* of state that "decides"/"selects"
an outcome. That is correct for determinism — but a deterministic decision rule
produces a *distribution over outcomes* only if the *inputs* are themselves spread
across the relevant decision boundaries over the seed ensemble.

**Why it threatens the promised behavior.** A requirement to "produce a
distribution" is not a mechanism for producing one. If the seed/constants sampler
concentrates the deciding scalars on one side of a boundary (e.g., most randomly
drawn worlds are stagnant-lid, or most fall outside any chemistry window), the
deterministic rule faithfully maps them all to the *same* outcome — a collapse to
default that is invisible at the engine level and only shows up as a degenerate
census. The doc never specifies the *prior over seeds*, never states which knobs
are sampled vs. derived, and never gives target marginals. "Tide-locked,
stagnant-lid, snowball, runaway, non-water chemistry, hive, diffuse must each show
up across many runs" is a constraint on the *output histogram* with no stated
control over the *input histogram* that would realize it.

**Doc mitigation.** Partial and indirect: making feedbacks contingent and keeping
"the whole resonance continuum reachable" keeps the boundaries *crossable* in
principle. But reachable-in-principle ≠ non-negligible-in-measure. There is no
sampler spec, no marginal targets, no calibration loop.

**Fix direction.** Specify the seed prior explicitly and treat the outcome census
as a first-class acceptance test the constants are tuned to satisfy; without that,
"honest rate" is unfalsifiable and untunable.

---

### 3. Hand-tuned thresholds with no privileged path — but the loosest gate will dominate the census. **(SERIOUS)**

**Issue.** The abiogenesis gate, the "non-trivial fraction of cells" overlap
test, the complexity-transition surplus threshold, the mind-emergence criteria,
the civilization surplus trigger, the entertainment floor, and the collapse
stress/resilience balance are all qualitative thresholds the doc treats as given.
The doc explicitly forbids privileging any one path ("no privileged path", "no
default to combustion", "nothing may privilege a fire-and-industry arc").

**Why it threatens the promised behavior.** In a multi-branch gated system, the
*relative* tuning of thresholds determines the census far more than any single
value. Whichever transition is set even slightly loose becomes the de-facto
default — not by design intent but by dynamics. "No privileged path" is a property
of the *joint* threshold setting, and the doc gives no procedure to enforce
parity across paths (no shared yardstick, no cross-path calibration). The honest
prediction is that the *easiest-to-pass* foundation/chemistry/mind-type quietly
dominates, reproducing the very Earth-like (or whatever-is-loosest) collapse the
non-collapse requirement forbids — and doing so silently, because each engine is
locally "correct."

**Doc mitigation.** The intent is stated forcefully and the *structural* hooks
exist (multiple foundations, three mind types, solvent-conditioned chemistry).
But intent + structure without a *parity-calibration mechanism* does not prevent
the loosest gate from winning.

**Fix direction.** A cross-path calibration pass that adjusts thresholds so each
named extreme hits its target rate; otherwise "no privileged path" is aspiration.

---

### 4. Feedback timescale mismatches can deaden the dynamics or freeze the upper half. **(SERIOUS)**

**Issue.** The engines run on wildly separated natural timescales: stellar
brightening and interior cooling (gigayears), carbonate-silicate thermostat
(10⁵–10⁶ yr), orbital/diurnal insolation (days–years), population logistics and
disease (generations), and the science/belief loop (civilizational, far faster
still). All are stepped on **one shared tick** with read-old/write-new coupling.

**Why it threatens the promised behavior.** A single global Δt forces a bad
choice. (a) If Δt is geological, the fast loops (demography, disease boom-bust,
the science search, war/trade) are *under-resolved* — they either don't run long
enough to produce the required non-monotonic boom-bust history, or each tick
applies an enormous logistic step that **snaps population to carrying capacity**,
which the doc explicitly calls a defect. (b) If Δt is demographic, the deep-time
engines barely move per tick and the run needs astronomically many ticks to reach
mind emergence — a stall in practice. (c) Read-old/write-new across a 10-decade
timescale gap means slow variables are effectively frozen relative to fast ones
(fine) but fast variables coupled back into slow reservoirs can be *integrated
with a step far larger than their own relaxation time*, the classic recipe for
spurious oscillation or numerical death in stiff systems. The thermostat in
particular is a delayed negative feedback (weathering responds to temperature with
lag); a delayed negative feedback integrated with a coarse step is exactly what
produces either sluggish over-damped flatlining or limit-cycle overshoot — neither
is the "buffer the brightening star for a long time" behavior promised.

**Doc mitigation.** The fixed-order, read-old/write-new discipline guarantees
*determinism* but says nothing about *numerical stability or timescale
adequacy*. There is no mention of substepping, adaptive Δt, or stiffness handling.
Logistic growth is required to be S-shaped, which is the right intent, but a
coarse explicit step on a logistic map is itself a route to oscillation/overshoot
(the discrete logistic is the textbook chaos example).

**Fix direction.** Per-engine substepping or an explicitly stiff-aware integrator,
and a stated tick small enough that the logistic and thermostat steps stay in
their stable regimes.

---

### 5. Conservation + terminal sinks bias the ensemble toward monotone, irreversible death. **(SERIOUS)**

**Issue.** Volatiles and solvent leave through atmospheric escape (a *terminal*
sink) modulated by XUV, dynamo, gravity. Carbon on a stagnant-lid world "piles up
in the crust with no way back." Nutrient leaves through burial. These are
one-way.

**Why it threatens the promised behavior.** Hard conservation with terminal sinks
and no countervailing *source* of comparable strength means the generic long-time
trajectory of *every* world is monotone depletion toward a dead absorbing state.
That is physically honest and correctly produces the dead-end majority — but it
also means the window in which a world is *alive and complexifying* is a transient,
not an attractor. For the rare-intelligence requirement to hold, mind emergence
must complete *before* the depletion clock runs out, and the two timescales
(depletion vs. the serial gate chain of risk #1) are set by independent constants
with no stated relationship. If depletion is generically faster than the gate
chain (very plausible, since the gate chain is long and each gate needs *sustained*
conditions), intelligence is not merely rare — it is **effectively never**, because
the alive-transient closes before the chain completes. Absorbing-state dynamics
also mean once-dead-stays-dead, so there is no rescue.

**Doc mitigation.** Tidal heating and outgossing/LIP pulses are genuine
*re-injection* sources that can extend the alive-transient — a real, well-chosen
mitigation. But they are episodic/conditional, not a guaranteed brake on
depletion, and the doc never argues the source-vs-sink balance leaves a
non-vanishing alive-window across the ensemble.

**Fix direction.** Make the alive-window-vs-gate-chain timescale ratio an explicit
designed quantity, not an emergent coincidence of independently chosen constants.

---

### 6. The science/belief loop has a stall guard but a weak diversity guard; entrenchment is a one-way ratchet. **(MANAGEABLE-to-SERIOUS)**

**Issue.** The knowledge loop has an explicit *anti-stall guard* (search always
advances on accumulating observation) and an *anti-omniscience guard* (scoring
reads only observations). Entrenchment "decays only through overturn" and raises
the margin a rival must beat.

**Why it threatens the promised behavior.** Entrenchment-that-decays-only-through-
overturn is a positive feedback / ratchet: the longer a consensus holds, the
harder it is to dislodge, which makes it hold longer. Coupled with dogmatism that
"rises under prolonged stability" and raises the entertainment floor, this is a
*self-amplifying lock-in* whose generic attractor is **ossification** — exactly
the zealotry-collapse path. That is fine as *one* outcome, but with two reinforcing
positive feedbacks (entrenchment, dogmatism) and only an anomaly-pressure *race*
to oppose them, the loop is biased toward the frozen-dogma end unless anomaly
production (experiments, which require manipulators + tools, themselves gated) is
reliably strong. For manipulator-poor / hive / diffuse lineages — which the doc
insists must be reachable — experiment is weak, so anomaly pressure is weak, so
those lineages are dynamically funneled into permanent dogmatic stall. The
*intended* diversity of minds thus collapses, in the upper half, toward whichever
lineage can run experiments — quietly privileging the manipulator-rich, fire-and-
industry arc the doc explicitly forbids.

**Doc mitigation.** The anti-stall guard prevents the *trivial* zero-knowledge
freeze, and recovery/reform is a first-class outcome that can lower dogmatism via
discrediting shocks. Good. But there is no symmetric anti-ossification guard
balancing the entrenchment ratchet, and no mechanism ensuring low-manipulator
lineages can still generate anomaly pressure by other means.

**Fix direction.** An entrenchment decay term that is not solely overturn-gated,
and a non-experimental anomaly channel so manipulator-poor minds aren't structurally
frozen.

---

### 7. Bistable tectonic fork + contingent thermostat can globally synchronize the ensemble onto one branch. **(MANAGEABLE)**

**Issue.** The tectonic regime is explicitly "self-reinforcing and bistable," and
it *gates* the thermostat and resource cycles. Mobile-lid → working thermostat →
long habitability; stagnant-lid → dead thermostat → cold trap.

**Why it threatens the promised behavior.** A bistable switch upstream of the
central life-enabling feedback means the *whole* downstream fate is largely
decided by one early bifurcation. If the basin boundary in seed-space is lopsided
(most worlds fall to stagnant-lid, plausibly the case since mobile-lid plate
tectonics is thought rare), then most worlds lose the thermostat early and the
ensemble synchronizes onto the cold-dead branch — reinforcing the dead majority
(good) but also starving the mobile-lid/alive branch that the upper half needs
(bad for intelligence measure). Bistability also makes the outcome *hypersensitive*
near the basin boundary: tiny seed changes flip the entire planetary fate, which is
fine for variety but bad for *reliably* hitting target rates without calibration.

**Doc mitigation.** Correctly modeled as bistable and contingent; the existence of
the mobile-lid branch keeps the alive path *reachable*. The risk is measure/balance,
not absence — hence MANAGEABLE, contingent on calibration (risk #2/#3).

**Fix direction.** Same as #2/#3 — sample/calibrate the regime split to a target.

---

### 8. "Sustained surplus" triggers create a deadband that can suppress both life-complexity and civilization onset. **(MANAGEABLE)**

**Issue.** The complexity transition needs *sustained* per-cell energy surplus;
civilization needs *sustained* per-cell surplus above maintenance across a
contiguous cluster. "Sustained" = a threshold held over a duration.

**Why it threatens the promised behavior.** Hold-a-threshold-over-a-window
triggers are *deadband* mechanisms: a world that hovers near the threshold with
boom-bust dynamics (which the doc also *requires*) may never satisfy the
*sustained* condition because the busts keep resetting the clock. The two
requirements — "non-monotonic boom-bust" and "sustained surplus to advance" — are
in mild tension: the more honestly the boom-bust dips are modeled, the harder it is
to ever accumulate the sustained surplus needed to climb, biasing worlds toward
permanent-microbial / no-civilization (good for the dead-simple majority, but
another subtraction from the already-thin intelligence basin).

**Doc mitigation.** Adaptive radiation and raised post-catastrophe carrying
capacity give surplus *spikes* that can satisfy sustained-surplus windows after a
bust — a genuine accelerant the doc names. Whether spike-after-bust reliably clears
the sustained threshold is a tuning question, not guaranteed.

---

## What's already sound

- **The dead/simple majority is genuinely mechanized.** Runaway greenhouse,
  snowball, desiccation via escape, dynamo-death stripping, stagnant-lid thermostat
  failure, and the abiogenesis gate are each tied to real positive-feedback runaways
  or one-way depletion. "Most worlds dead or simple" will emerge without tuning.
- **Contingent feedbacks are the right modeling stance.** Letting the thermostat,
  dynamo, and life itself fail — and treating failure as normal — is exactly what
  keeps the dead end from being an error state and the ensemble from auto-stabilizing
  to Earth-like. This is the single best dynamical decision in the doc.
- **Conservation + terminal sinks** give the system a physically grounded arrow of
  time and a real "can run out of what it needs" — the correct substrate for honest
  death, even though (#5) it biases toward death.
- **Re-injection sources** (tidal heating, LIP/impact outgassing pulses,
  post-catastrophe carrying-capacity boosts) are well-chosen counters to monotone
  depletion and are the doc's main, real, lever for keeping the alive-transient open.
- **Catastrophe-biased (non-random) selection + adaptive radiation** is a correct
  diversity-generating mechanism: it spreads trait-frequencies rather than collapsing
  them, and is the one place the doc supplies a genuine *width-producing* mechanism
  rather than a *width requirement*.
- **Determinism architecture** (fixed order, read-old/write-new, global-sum
  conservation, canonical sub-orderings) is internally coherent and does not itself
  threaten the dynamics — it guarantees reproducibility without constraining outcome
  variety.
- **The anti-stall guard** on the knowledge loop correctly prevents the trivial
  zero-knowledge freeze, so perceiving surplus-bearing civilizations do advance.

---

## Summary judgment

The doc builds the *floor* of the distribution (dead/simple) out of real dynamics
and builds the *ceiling* (rich, varied, intelligent, honest-rate extremes) out of
*requirements*. The missing pieces are all the same shape: **a mechanism that
guarantees non-vanishing measure for the interesting outcomes** — a seed prior, a
calibration/census loop, soft hazard rates instead of hard serial gates, a
timescale-ratio budget linking the alive-window to the gate chain, and parity
enforcement across the "no privileged path" branches. None of these is
architecturally hard to add, and none contradicts determinism. But until they are
specified, the most defensible prediction of the system *as written* is: a large
all-dead mass, occasional honest extremes at *uncalibrated* (likely wrong) rates,
and an intelligence basin so thin you could run the simulator many times and never
see a civilization. That is COLLAPSE-TO-DEFAULT of the silent kind — not toward
Earth-like, but toward dead — which is the opposite failure from the one the doc
spends most of its words guarding against.
