# Sanity Re-Check — Emergence & Outcome Distribution

Reviewer lens: dynamical-systems / complex-systems scientist.
Question carried over from `reviews/sanity-check/emergence.md`: the doc REQUIRED a
distribution (most worlds dead/simple; extremes at honest rates; intelligence
rare-but-reachable) but gave NO MECHANISM, and serial multiplicative hard gates
multiplied to near-zero — making "dead" the generic attractor and intelligence a
knife-edge. Re-checking whether the revision genuinely closes the gap, separating
"doc now gives a MECHANISM" from "doc still only REQUIRES."

---

## Bottom line (one paragraph)

The revision is real, not cosmetic: four of the five load-bearing mechanisms the
fix called for are now genuinely written into `REQUIREMENTS.md` as *mechanism*,
not restated requirement. The seed prior with an explicit sampled/derived split
and a stated straddle clause (lines 47-64), the soft time-integrated hazards with
a per-event seed-addressed deterministic draw reconciling population-level
softness with trajectory-level determinism (66-75, 386-393, 497-499, 533-542),
the leaky-accumulator reframing of "sustained surplus" (503-506), the parallel
OR-paths (512-518), the alive-window-vs-gate-chain timescale budget on the
favorable sub-ensemble (206-219), the multi-rate epoch-aware stepping (109-138),
and the no-privileged-path guards (passive-observation anomaly channel +
non-overturn entrenchment decay, 718-727; per-path independent draws, 539-542)
are all present and concrete. These together plausibly widen the alive-middle into
a basin and make intelligence rare-but-actually-appearing rather than
near-always-dead. **But the single mechanism that was supposed to make
rare-but-reachable a CHECKABLE, FUNDED property — the versioned target outcome
census, the "≥ once per N seeds" rarity floor, the build-time calibration loop
that fits gate sensitivities to hit a joint (not per-gate) rate, and the explicit
per-path census parity — did not make it into the doc.** The "Keep the full range
reachable" section (974-994) still states the distribution as bulleted adjectives
and closes with "the contingency of every load-bearing feedback exists precisely
to keep this distribution wide" — which is exactly the *requirement-without-
mechanism* the original audit flagged. The doc now provides the width-*generating*
machinery but not the width-*verifying / width-tuning* machinery, so the joint
pass-rate to minds is now plausibly non-zero but remains an **uncalibrated,
unchecked** quantity. Verdict: **PASS-WITH-RISKS** — the distribution is mechanized
and the dead-vs-alive collapse is genuinely defused, but "rare but reachable" is
not yet the checkable, falsifiable acceptance property the fix promised.

---

## Checklist

| Item | Status | One line |
|---|---|---|
| Seed-prior straddle | **Resolved** | Sampled/derived split named explicitly; each primitive drawn from a named distribution whose support is "deliberately chosen to straddle each gate's decision boundary," including the un-Earth-like side; concentration on one side declared a defect (lines 47-64). Real mechanism. |
| Soft gates | **Resolved** | Abiogenesis, complexity transition, mind emergence all reframed as soft hazards integrated over realized alive-time, varying smoothly across a band, realized against a per-event seed-addressed deterministic draw — "soft at the population level, hard-deterministic at the trajectory level," no new global randomness (66-75, 386-393, 497-499, 533-542). Leaky-accumulator for "sustained surplus" defuses the boom-bust/deadband tension (503-506). Mechanism is real and the crux trick is stated correctly. |
| Anti-multiplicative-collapse | **Partial** | Parallel OR-paths present and explicitly tied to joint-reach-rate + no-privileged-path (512-518); favorable-sub-ensemble framing present in the timescale budget (214). BUT "condition later gates on survivors" is only implicit via correlated favorable draws traveling together — it is never stated as a census/calibration definition; and "calibrate the JOINT rate, not per-gate rates in isolation" is **absent**. Two of four collapse-breakers landed; the two that make the product a *designed* quantity did not. |
| Census / rarity budget | **Not** | The "≥ once per N seeds" floor, the versioned target-outcome-census table with tolerances, the build-time calibration loop, and the standing acceptance test are **all absent**. The non-collapse section (974-994) still lists adjectives ("rare," "non-negligible rates") and rests the whole thing on feedback contingency. "Rare but reachable" is therefore still REQUIRED, not CHECKABLE. This is the headline remaining gap. |
| Timescale coherence | **Resolved** | Alive-window made an explicit designed quantity; its ratio to summed gate-crossing time held by versioned constants so on the favorable sub-ensemble the window outlasts the chain (206-219). Multi-rate epoch-aware stepping with step-admissibility/hysteresis added, hazard accumulation integrated on the feeding engine's clock so time-to-cross and alive-window share units (109-138, 217-219). Mechanism is real. |
| No-privileged-path | **Resolved** (structurally) | Per-path independent seed-addressed draws so no path inherits another's luck (539-542, 514-518); passive-observation anomaly channel + slow non-overturn entrenchment decay so manipulator-poor/hive/diffuse minds aren't frozen (718-727); straddle requirement is symmetric about the Earth-like divide (59). The one missing leg is **per-path census parity** (which depends on the absent census) — the "shared yardstick / parity-calibration" enforcement is described in prose intent but has no detecting artifact. |

---

## Remaining risks

1. **No census ⇒ no funded floor and no calibration target (primary residual
   risk).** The fix's central move was to convert "rare trivial, reliably-non-zero
   unfunded" into a funded promise via a versioned census + "≥ once per N seeds"
   floor + a build-time fit of gate sensitivities to a *joint* rate. None of this
   is in the doc. Consequence: the gate band-centers/widths and prior parameters
   are now soft and correlated (good), but nothing pins the *product* of conditional
   crossing rates to a small-but-nonzero number. The system could still, with
   honestly-chosen-but-uncalibrated constants, land the joint intelligence rate at
   10⁻⁸ (never seen in a feasible batch) or 10⁻¹ (intelligence not actually rare) —
   and the doc gives no acceptance test that would catch either. The collapse is no
   longer *structural* (soft gates + OR-paths + survivor-correlated draws + timescale
   budget genuinely lift it off the floor), but the *landing point* is unverified.

2. **"No privileged path" parity is asserted, not detectable.** The shared
   yardstick and per-path independence are real, but the original audit's #3 ("the
   loosest gate quietly wins") is only *prevented* if a per-path census parity test
   exists to catch a miss. Without the census, parity is back to being intent. The
   structural hooks make collapse-to-one-path less likely; nothing makes it
   *checkable*.

3. **"Condition on survivors" is load-bearing but only implicit.** The argument
   that the joint rate is a product of *conditional* rates over a favorable
   sub-ensemble (the order-of-magnitude rescue) lives only in the correlated-draws
   prose and the timescale-budget's "favorable sub-ensemble." It is never stated as
   the definition of the chain rates. This is probably fine dynamically (correlated
   favorable draws do travel together), but it means the rescue is an emergent
   hope rather than a specified property — a softer version of the same gap.

Net: the doc moved decisively from "only REQUIRES" to "gives a MECHANISM" for
width-generation, dead-vs-alive non-collapse, and timescale adequacy. It did NOT
add the width-*verification* layer (census / rarity floor / calibration / parity
test), so the most defensible prediction is now "a wide distribution with a
non-zero but **uncalibrated** intelligence rate" rather than the original
"all-dead with intelligence effectively never." That is a genuine, large
improvement — but "rare but reachable" remains aspirational-in-magnitude until the
census lands.

---

**SANITY: PASS-WITH-RISKS**
