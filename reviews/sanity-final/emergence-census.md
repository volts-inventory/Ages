# Sanity Final — Emergence Census / Calibration / Acceptance Layer

Reviewer lens: dynamical-systems / complex-systems scientist.
Scope: verify ONLY the single residual carried out of the prior re-check
(`reviews/sanity-recheck/emergence.md`): the outcome-distribution MECHANISM landed
but the CALIBRATION/VERIFICATION layer did not — no target census, no rarity
floor, no build-time joint-rate calibration, no acceptance test — leaving "rare
but reachable" mechanized but uncalibrated and uncheckable.

---

## Bottom line (one paragraph)

The residual is closed. The rewritten "Keep the full range reachable" section
(995-1075) plus the one-line hook in Conservation & contingency (219-222) now
carry every piece the fix demanded and the prior re-check found absent. The
intended distribution is promoted from adjectives into a **versioned target
outcome census** — a table of required outcome-class fractions, each with a
tolerance, with each promised extreme and each mind type listed **separately**
(999-1010, 1055-1057). Each rare endpoint, intelligence included, carries a
**rarity budget**: a small target share *and* an explicit "**≥ once per N seeds**"
floor, named in-doc as what turns "rare but reachable" into a "checkable
acceptance property... bounded away from zero by construction" (1007-1010). The
calibration is now a **build-time joint fit**: a large ensemble is run, the
realized outcome-class distribution is measured, and gate sensitivities (soft
hazard band centers/widths) plus seed-prior spreads are tuned as versioned
constants until the realized distribution falls inside the bands and meets every
floor, then frozen (1014-1023) — and crucially the fit is "**on the joint
pass-rate to minds, not each gate in isolation**," explicitly allowed to loosen
early gates and tighten late ones so the *product* of conditional crossing rates
lands on the budget, "explicitly to defeat the multiplicative collapse that
independently chosen per-gate thresholds would produce" (1019-1023). The
condition-on-survivors move that was previously only implicit is now stated as a
definition: the joint rate is calibrated "**conditional on the survivors, not the
full ensemble**," with later gates conditioned on the surviving favorable
sub-ensemble so the joint reach-rate is a product of conditional rates "orders of
magnitude larger than a product of marginal rates over random worlds"
(1024-1030). The frozen census becomes a **standing acceptance test** — a
run-many-seeds census check that fails if the realized distribution drifts outside
any band or if any rarity floor goes unmet, that any constants change must re-pass
(1039-1045). Determinism is preserved cleanly: calibration sets versioned
constants and adds "no runtime randomness," the test runs over seed-addressed runs
so each member is the same exact reproducible history (1023, 1045-1048).
No-privileged-path is made checkable rather than asserted via **per-path census
parity**: each named extreme and mind type must independently clear its own band
and floor, shaped on the same curve family against a shared path-agnostic
yardstick, each drawing its hazard quantile from its own coordinate, so a "loosest
gate wins" funnel surfaces as a census miss (1048-1064). With this, "rare but
reachable" is a genuinely calibrated, falsifiable acceptance property, and
multiplicative collapse is defeated by joint — not per-gate — calibration over a
survivor-conditioned sub-ensemble.

---

## Residual status: RESOLVED

| Sub-requirement | Status | Evidence |
|---|---|---|
| Versioned target outcome census (bands + tolerances, extremes listed separately) | **Resolved** | 999-1010: versioned table of required fractions each with a tolerance; every extreme and each mind type listed separately (1005-1006, 1055-1057). |
| Rarity budget / "≥ once per N seeds" floor making rare-but-reachable checkable | **Resolved** | 1007-1010: every rare endpoint incl. intelligence carries a small target share *and* a "≥ once per N seeds" floor, named as a checkable acceptance property bounded from zero. |
| Build-time JOINT calibration (tune once as versioned constants; fit joint pass-rate to minds, not per-gate; condition later gates on survivors; defeat multiplicative collapse) | **Resolved** | 1014-1030: large-ensemble build-time fit of gate sensitivities + prior spreads, frozen as versioned constants; fit explicitly on the joint pass-rate, loosening/tightening gates so the product lands on budget; calibrated conditional on survivors. No runtime randomness (1023). |
| Standing acceptance test (fails on band drift / unmet floor; determinism preserved; per-path parity preserves no-privileged-path) | **Resolved** | 1039-1064: run-many-seeds census check fails on band drift or any unmet floor; any constants change must re-pass; seed-addressed runs, no runtime randomness; per-path census parity each clearing its own band and floor. |

The collapse is no longer merely lifted off the floor structurally (soft gates +
OR-paths + survivor-correlated draws + timescale budget) — its *landing point* is
now a designed, measured, and continuously-guarded quantity. That converts the
prior re-check's headline residual (an uncalibrated, uncheckable joint rate that
could honestly sit at 10⁻⁸ or 10⁻¹ undetected) into a checkable property with a
test that catches either failure.

---

## Remaining risk (minor, not blocking)

- **Outcome-class enumeration is slightly under-specified for one class.** The
  prompt's intended class list separates "dead," "microbial-forever,"
  "complex-no-minds," each extreme, and "intelligence." The census bullets name
  dead/simple (sterile/frozen/boiled/permanently-microbial), the extremes
  (each separately), and intelligence/rare endpoints — but a distinct
  **complex-life-without-minds** class (worlds that cross the complexity gate yet
  never reach mind) is only implied, not given its own named census row with a
  band. This is the most common alive non-mind outcome and is exactly the bucket
  whose share the joint-rate calibration trades against; leaving it unnamed means
  the test as written could pass while that share drifts. This is a one-line
  completeness fix (add the row), not a mechanism gap — the census/calibration/
  acceptance machinery to hold it already exists and would simply gain a class.
  It does not undermine the resolution of the headline residual.

No other genuine risk remains in this layer. The four mechanisms are stated as
mechanism, the test is concrete and falsifiable, and determinism /
no-privileged-path are preserved by construction.

---

**SANITY: PASS**
