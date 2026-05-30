# Expert Review Loop — Convergence Record

The `REQUIREMENTS.md` document was refined by a looped multi-agent graph until
all three domain experts approved it with **zero remaining findings**.

## The graph (run each iteration)

```
  ┌──────────────────────────────────────────────────────────┐
  │  astrophysicist ║ astrogeologist ║ astrobiologist (parallel)
  └──────────────────────────────────────────────────────────┘
                       │  all APPROVE & no findings? → STOP
                       │  else ↓
              synthesis (consolidate + de-dupe findings)
                       ↓
              propose fixes to every finding
                       ↓
              rewrite full REQUIREMENTS.md with fixes
                       ↓
                  (loop back to top)
```

Shared framing enforced on every agent: **aggregate** simulation (populations /
cohorts / trait-frequencies as the unit, individuals untracked except a bounded
set of notable figures); an **equal-area cell grid** where each cell = (planet
surface area) ÷ (cell count), with all spatial processes expressed as per-cell
area-based stocks and cell-to-cell fluxes; determinism sacred; qualitative
planetary-scale accuracy bar; reachability of extremes; load-bearing feedbacks
contingent and able to fail.

## Iteration history

The loop ran in several campaigns, each converging on `APPROVE`-with-zero-findings
before the next requirement or scope expansion was introduced.

### Campaign A — scientific correctness (3 experts: astrophysics, astrogeology, astrobiology)
| Iter | Astrophysics | Astrogeology | Astrobiology | Action |
|------|-------------|--------------|--------------|--------|
| 1 | CHANGES (1 P0 / 3 P1 / 3 P2) | CHANGES | CHANGES | 21 consolidated findings → fixes → full rewrite |
| 2 | APPROVE (0/0/2) | APPROVE (0/0/2+2) | APPROVE (0/0/5) | all P0/P1 resolved; polish remaining P2/P3 |
| 3 | **APPROVE (0)** | APPROVE then 1 Low (AG3-1) → fixed → **APPROVE (0)** | **APPROVE (0)** | converged |

### Campaign B — demography & full physics↔biology coupling (user: "grows according to biology", "it's a full sim")
| Iter | Result | Action |
|------|--------|--------|
| 4 | all 3 CHANGES (8 findings) | physics→biology seams (gravity, insolation→GPP, radiation, nutrients not delivered to biology); fecundity from reproductive strategy; non-monotonic disease/event growth curve |
| 5 | **all 3 APPROVE (0)** | full chain planet→viability→biochemistry/body→GPP→carrying capacity→cohort demography verified |
| 6 | astrobiology CHANGES (1 P0/3 P1/1 P2); others APPROVE | life-history allometry: growth *rate & shape* (r_max, generation time, lifespan, maintenance, senescence) grounded in body size & metabolism |
| 7 | **all 3 APPROVE (0)** | growth-from-biology verified; no regression; budget split conserved |

### Campaign C — all engines (panel expanded to 6: + science-engine/epistemology, civilizations/anthropology, systems/architecture)
The upper-half engines (science, culture, civilizations, technology, knowledge
transfer, record) had been silently dropped by earlier rewrites; they were
re-authored and the whole graph reviewed.
| Iter | 3 science experts | Science engine | Civilizations | Systems | Action |
|------|-------------------|----------------|---------------|---------|--------|
| 8 | AP/AG APPROVE, AB CHANGES (1) | CHANGES (3 P0) | CHANGES (4 P1/4 P2) | CHANGES (2 P0) | 18 consolidated findings → fixes → rewrite of all 6 upper-half engines |
| 9 | **all APPROVE (0)** | **APPROVE (0)** | **APPROVE (0)** | **APPROVE (0)** | full engine graph converged & linked end to end |

## Termination

Each campaign terminated only when **every reviewer on the panel returned
`APPROVE` with 0 findings at any severity**. The final state (iteration 9) has
all **six** reviewers — three science domains plus epistemology, anthropology/
collapse-studies, and systems/architecture — approving with zero findings: the
twelve-engine simulation is specified as one coupled, deterministic, conserved,
aggregate, cell-grid system with no dangling producers or consumers.

## What changed in REQUIREMENTS.md

Grew from a 260-line concept doc to a ~305-line grounded spec, adding:

- a **"How it's modeled — scope & granularity"** section (aggregate cohort unit +
  equal-area cell grid stated explicitly);
- a **"Conservation & contingency"** section (named reservoirs / fluxes /
  terminal sinks; thermostat, dynamo, and the existence of life all contingent
  and able to fail);
- an **interior / deep-time** section (declining heat budget = radiogenic +
  primordial + tidal − surface loss; bulk differentiation; mobile-lid vs
  stagnant-lid tectonic fork gating thermostat and resources);
- per-cell time-varying insolation as the climate handoff; HZ drift as a soft
  guideline; non-1:1 spin-orbit resonances & tide-locked geometry; escape scaled
  by stellar XUV and modulated by gravity and dynamo state;
- closed carbon/nitrogen reservoir loops; heat loss tied to regime/crustal area;
  impacts/LIPs as geological & volatile agents;
- environment-selected primary producers with ~10%/trophic-level attenuation and
  energy-budgeted biomass; microbe→focal-species complexity/branching/selection;
  enumerated solitary/hive/diffuse mind drivers; post-catastrophe adaptive
  radiation; biochemistry required to overlap the realized per-cell solvent
  window;
- a strengthened **non-collapse / outcome-distribution** requirement (most worlds
  dead or simple; extremes appear at real rates; intelligence rare).

Per-iteration findings, syntheses, fix proposals, and verification reviews are in
`reviews/iter-1/`, `reviews/iter-2/`, and `reviews/iter-3/`.
