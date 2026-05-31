# Chain Audit — Energy + Nutrients → Carrying Capacity → Population

**Chain:** "ENERGY + NUTRIENTS determine how much life a cell supports, and BIOLOGY
sets how its population grows."

Scope: `/home/user/Ages_V2/REQUIREMENTS.md` (the unified "Ages" spec). Producers read:
*The star* (insolation, spectral band), *Climate, air, and ocean* (per-cell insolation
handoff, radiation dose), *Geology and resources* (per-cell nutrient stock), *Senses and
minds* (body size / metabolic tempo), and *Life* (the consumer).

## Bottom line

The chain is **fully locked**. Every link in the energy/nutrient → carrying-capacity →
demography path is produced by a named upstream engine and consumed downstream with an
explicit citation, and the spec defends the two seams that would normally leak. Production
is co-limited by the *lesser* of available energy and the geology-delivered nutrient stock
(line 430); heterotroph biomass is "energetically pinned to its GPP rather than fabricated"
with a ~10% per-level transfer anchor (lines 434-435); and the reproductive surplus is an
explicit *partition* of the existing GPP/nutrient budget that "creates nothing" (line 464).
No demographic rate is a free dial: births come from a heritable reproductive-strategy
trait-frequency bounded by body size and metabolic tempo (lines 437-457), and intrinsic
growth rate, generation time, lifespan, maintenance cost, and the senescent death floor all
follow from life-history allometry over body size + per-cell temperature (lines 451-464,
549-560). Growth is logistic and non-monotonic, broken by density-dependent disease (owned
in Life, computed once, transmissible across the dispersal links) plus catastrophe and
famine (lines 474-494). I found no biomass/energy created off-book and no ungrounded rate.

## Per-link table

| # | Link (PRODUCER → CONSUMER) | Lines | Status |
|---|----------------------------|-------|--------|
| 1 | Star insolation + usable spectral band (The star) → per-cell photoautotrophic GPP, with chemo/thermo/radiolysis as alternative energy sources from an explicit per-cell menu (Life); never defaulted to photosynthesis | 230-232, 242-243, 420-428 | **LOCKED** |
| 2 | Per-cell available-nutrient stock, mass-closed, sediment-transported (Geology) → GPP co-limitation; "production follows the lesser of available energy and available nutrient" | 355-362, 429-432 | **LOCKED** |
| 3 | GPP + nutrient stock → per-cell carrying capacity; ~10% per-trophic-level transfer efficiency pins total biomass, "energetically pinned to its GPP rather than fabricated" | 432-435, 471-473 | **LOCKED** |
| 4 | Body size + metabolic tempo (Senses and minds, derived from gravity/medium/thermal regime/solvent) → births from heritable reproductive strategy (fecundity/cadence, age at maturity, r/K axis); intrinsic growth-rate ceiling, generation time, lifespan, maintenance cost, senescent floor from allometry + per-cell temperature | 437-464, 549-560, 34-45 | **LOCKED** |
| 5 | Density-dependent S-shaped (logistic) growth, made non-monotonic by density-dependent disease + catastrophe (impact/LIP) + famine (energy-surplus collapse); disease owned in Life, computed once, propagates across the cell-to-cell dispersal links | 474-494, 524-532 | **LOCKED** |
| 6 | Per-cell energy surplus = GPP/nutrient budget above metabolic maintenance (Life) → realized fecundity reads surplus; maintenance scales with tempo/thermal regime/body size; the split "merely partitions the existing budget... and creates nothing" | 458-466 | **LOCKED** |

## Breaks / holes found

None. Notes on robustness:

- **Co-limitation is the *lesser* of energy and nutrient** (line 430), not a product or a
  sum, so a cell rich in energy but nutrient-starved "stays unproductive" — the seam that
  would otherwise let energy alone inflate production is explicitly closed.
- **No off-book biomass.** Heterotroph biomass is capped and pinned to GPP (lines 434-435);
  the reproductive-surplus split is a partition that creates nothing (line 464); nutrient
  uptake draws the stock down and death/recycling returns it (lines 358-361, 430-431). This
  sits under the hard global conservation discipline (lines 167-197).
- **No free demographic dials.** Fecundity, cadence, and age at maturity are *bounded by*
  body size and metabolic tempo, and the r/K position is anchored there with environment
  only *perturbing* the biological anchor, "rather than choosing freely" (lines 443-448).
  Growth-rate ceiling, generation time, lifespan, maintenance cost, and the senescent
  mortality floor are all derived from the same body-size-and-tempo envelope (lines 451-464,
  558-560), and that envelope is itself derived from gravity/medium/thermal regime/solvent
  (lines 549-557) — so the whole rate set traces back to environment + biology, never to an
  authored number.
- **Disease single-ownership is explicit** (lines 490-494): Life owns and computes disease
  once; the civilization engine only *reads* the per-cell disease mortality and advances no
  disease of its own. Disease reads the same trait-frequencies (resistance, dispersal range,
  energy needs) and travels the same dispersal links as organisms (lines 478-481).
- **Non-monotonicity is a hard requirement, not optional** — the non-collapse section
  re-asserts that a smooth unbroken climb or an instant snap to carrying capacity "is a
  defect, not a success" (lines 1071-1075), reinforcing link 5.

## Verdict

CHAIN: LOCKED
