# End-to-End Run Trace — Scientific-Realism Sanity Check

Reviewer note: this is a "turn the crank" trace. I mentally ran the simulator described
in REQUIREMENTS.md on three imagined seeds and checked, engine by engine, whether each
handoff carries what the next engine needs and whether the final record would read as a
coherent, varied story.

## Bottom line (one paragraph)

The pipeline holds together end to end. On all three traced seeds every engine is handed
something the next engine actually consumes, and the doc is unusually disciplined about
naming each handoff explicitly (insolation flux astronomy→climate; per-cell nutrient stock
geology→life; surface radiation dose climate→life; energy surplus life→civilizations;
manipulator capability senses→science/tools; worldview prior belief→science; collapse
fragments knowledge→belief). The dead-world and microbial-forever seeds both produce a
coherent, terminating-but-still-narratable planetary history with no minds, which is the
intended common case. The rare full run survives every handoff I could find a reason to
doubt — the chain from "star fixes light quality" through "science is bounded by realized
senses crossed with realized phenomena" to "collapse fragments fossilize into the
successor's worldview prior" closes without a gap, and the model-truth separation gives the
record genuinely *different* (not just early/late) sciences per world. The three promised
tellings (written history, live view, prose-from-templates) are all derivable from the
record because the record is declared canonical and complete, and prose is template/grammar
based with no LLM. Remaining concerns are risks of degree, not broken handoffs: nothing in
the doc *forces* the boom/bust shape, the rarity of minds, or the non-Earth-default
distribution at runtime — those are stated as requirements but their enforcement lives in
tuning the doc does not pin down, so a careless implementation could still smooth them away.
I therefore pass it, with those distribution risks flagged.

---

## Run 1 — DEAD WORLD (small, low-gravity world under a harsh young M-dwarf)

Seed intent: low mass + small radius → low surface gravity → low escape velocity; young
low-mass star → high XUV/activity; no strong dynamo assumed.

| Handoff | What's passed | Verdict |
|---|---|---|
| star → (consistency) | mass→gravity, mass→luminosity/lifetime/activity, type+mass→Teff/spectral band. Low gravity + high XUV co-modulate escape. | PASS — escape flux rises with XUV, falls with gravity; both present. |
| star → climate | per-cell time-varying insolation flux | PASS — explicit named handoff. |
| star/dynamo → escape | high XUV + weak/absent field → strong stripping; low gravity reinforces | PASS — the desiccate/suffocate branch is explicitly the low-g/harsh-star case. |
| interior → climate/geology | weak/absent dynamo, possibly stagnant lid; cooling interior | PASS — contingent feedbacks allowed to be absent. |
| climate → solvent | escape bleeds volatiles + solvent to terminal sink; world dries/suffocates/freezes | PASS — conservation lets the world genuinely run out. |
| climate → life (abiogenesis gate) | viability window test on temp, solvent phase, pressure, light, AND surface radiation dose | PASS — high dose under flare star + dead dynamo + thinned air sterilizes; abiogenesis precondition fails. |
| life → senses/minds → … → record | no life, so all upper engines no-op | PASS — they are gated, nothing fabricated. |
| → record | record renders planetary-only history: birth, interior run-down, atmosphere stripped, sterile end | PASS — "story of the planet" chapter stands alone; written history + live view + prose all need only lower-half stocks. |

Per-handoff result: **all PASS.** This is the most common outcome and the doc produces a
clean, readable sterile history. No engine is asked for an input that wasn't produced.

---

## Run 2 — MICROBIAL-FOREVER WORLD (Earth-ish mass, mobile-lid, but complexity transition never fires)

Seed intent: abiogenesis succeeds; GPP base established; but sustained per-cell energy
surplus never clears the complexity-transition gate (e.g. chronically nutrient-co-limited
or surplus too intermittent under repeated catastrophe).

| Handoff | What's passed | Verdict |
|---|---|---|
| star → climate → life | insolation + viable window in a non-trivial cell fraction | PASS — chemistry conditioned on *realized* liquid-solvent cells, not nominal solvent. |
| geology → life | per-cell available-nutrient stock (N, P) co-limiting GPP, transported by sediment flux | PASS — explicit; production = lesser of energy and nutrient. |
| life base | per-cell GPP from energy-source menu (photo/chemo/thermo/radiolysis), trophic cap ~10% | PASS — base produced without assuming photosynthesis. |
| life demography | cohort births from heritable fecundity on surplus; mortality field (env+disease+senescent+catastrophe); logistic + boom/bust | PASS — full demographic loop closes; disease owned here. |
| catastrophe → life | impact/LIP perturbs grid+volatiles first, then biased mortality + adaptive radiation | PASS — order is correct (geology shifts before biology reads it). |
| life → complexity transition | gate = sustained per-cell surplus + suitable medium, cost modulated by gravity | PASS — gate can simply never be met; "most biospheres never get past microbial." |
| complexity → senses/minds | transition never fires, so no focal species, no minds | PASS — gated; nothing forced. |
| → record | long biography of a living-but-mindless world: boom/bust, HGT, radiations after extinctions, eventual end as star brightens / interior cools | PASS — rich multi-epoch story with no chapter-per-civilization, just the species/biosphere arc. |

Per-handoff result: **all PASS.** The doc gives a long, plausible, non-monotonic biosphere
story (the explicit boom/bust + adaptive-radiation machinery does real narrative work here)
that terminates without minds. Readable.

Risk (not a break): whether the transition *actually* stays rare depends on the surplus-gate
threshold, which the doc requires but does not numerically pin. A mis-tuned gate could let
nearly every biosphere cross. Flagged under distribution risks.

---

## Run 3 — RARE FULL RUN to civilizations (Earth-class world, mobile lid, working thermostat)

Seed intent: every contingent feedback happens to hold long enough; complexity transition
fires; a focal lineage with senses + a manipulator emerges; one or more civilizations rise.

| Handoff | What's passed | Verdict |
|---|---|---|
| star → climate | insolation flux + light *quality* (Teff, spectral band) carried forward | PASS — quality, not just amount, is propagated (needed later for photoautotrophy gate and for sky phenomena). |
| climate → geology/thermostat | carbonate-silicate loop buffers temp on mobile-lid world | PASS — thermostat explicitly gated on geology; here it holds. |
| geology → life | per-cell nutrient stock + per-cell mineral/resource inventory (uneven) | PASS — nutrient co-limits production; minerals staged for later tech. |
| life → focal species | complexity transition fires; diversification; focal-lineage selection on emergent traits (info-integration, sociality, manipulator) | PASS — focal selection keys on emergent traits, not a preset body plan. |
| senses/minds → focal body | body size/plan/tempo from gravity+medium+thermal; **manipulator capability** as cohort trait-frequency (may be absent — here present); mind type (solitary/hive/diffuse) from group drivers | PASS — manipulator and mind type both produced, both feed downstream. |
| sky phenomena → science (perceptual gate) | witnessable sky set (diurnal/seasonal/star/eclipse/migrating substellar) crossed with lineage's realized sense modalities | PASS — "no wave without a cyclical sense"; observations derived from true state then filtered through senses. |
| science loop | generate-and-select hypotheses over *observed* quantities only; Occam pressure; anti-omniscience + anti-stall guards; worldview prior multiplies selection weight; entrenchment + anomaly race | PASS — model-truth separation intact; science can be wrong-but-adequate and persist. |
| belief ↔ science | worldview = prior; dogmatism raises entertainment floor; coupling named both ways | PASS — bidirectional coupling consistent, read-old/write-new keeps it order-independent. |
| science/senses/geology → tools | tech = understanding × manipulator/mind × per-cell resources; no single ladder; foundation selected from realized state (combustion only where oxidizer+fuel+ignition manipulators coexist) | PASS — non-fire roads reachable; tech acts back as conservative draw-down/emissions/land-use. |
| life surplus → civilizations | trigger = sustained per-cell surplus over a contiguous cluster (density is the famine/end condition, not the trigger) | PASS — emergence and collapse read *opposite* cell states; avoids rise-and-instant-fall funnel. |
| civilizations internal | territory as per-cell influence stock; contact = grid adjacency; trade-vs-war from cultural/belief distance + frontier resource pressure; fracture/collapse/succession; all deaths returned to the one Life mortality field | PASS — population conserved; no private death ledger; deterministic civ ordering. |
| collapse → knowledge | model/knowledge stock fossilizes by institutional breadth × dependency × severity × survivor fraction × time; broadly-held survives, narrow corrupts, rest → myth | PASS — the object that fossilizes is exactly the object science built. |
| knowledge → next civ | myth injected into successor worldview trait-frequency → prior on next science | PASS — cross-age loop closes; heirs build on mythologized foundation. |
| everything → record | per-civ chapters, who-lived-where maps, highlight reel, live view, template prose | PASS — record declared canonical & complete; all tellings are views over it; prose template/grammar, no LLM. |

Per-handoff result: **all PASS.** Every input the upper half needs is produced upstream and
named. The final history would read coherently: a planet, then a species, then chapters of
civilizations that discover a *world-bounded* (possibly wrong) science, trade and war by
determined state, collapse under compounding stress, and leave myth that biases the heirs.
Crucially the science differs by world because it is senses × realized phenomena, so two full
runs yield genuinely different knowledge rather than the same canon early/late — the variety
the vision demands is structurally guaranteed, not hoped for.

---

## Broken or nonsensical handoffs found

**None.** I could not find a handoff that breaks, demands an input not produced upstream, or
emits something a reader couldn't make sense of. The doc is notably careful to name each
cross-engine quantity and to state which engine *owns* shared state (disease owned by Life and
only read by civilizations; surface radiation dose owned by climate and read by life;
manipulator owned by senses and read by tools/science), which is exactly what prevents
double-computation and dangling-input bugs in a multi-engine pipeline.

## Distribution risks (degree, not breakage)

These are not broken handoffs; they are places where the *story comes out right only if tuning
cooperates*, and the doc states the requirement without pinning the mechanism:

1. **Boom/bust shape is required but not forced.** The non-collapse section demands
   non-monotonic, S-shaped histories, but whether disease/famine/catastrophe actually dip the
   curve depends on unspecified rates. A timid implementation could yield smooth climbs and
   still satisfy the letter of every handoff.
2. **Rarity of minds / non-Earth-default distribution is required but threshold-dependent.**
   The complexity-transition gate, the abiogenesis precondition, and the mind-type drivers are
   all qualitative; nothing numerical guarantees minds stay rare or that hive/diffuse and
   non-water cases occur at "honest rates." This is the doc's own stated primary risk.
3. **"Notable figures" budget is the one individual-level seam.** It is bounded by rule, but
   the bound is unspecified; an implementer could inflate it and quietly drift toward
   individual tracking. Handoff-wise fine; discipline-wise worth a guard.

## Judgment on the three tellings

- **Written history** (planet → species → chapter-per-civilization + territory maps + highlight
  reel): derivable. Every element maps to recorded stocks/fluxes/events.
- **Live view**: derivable — it is explicitly a view over the same record in motion.
- **Prose telling**: derivable and compliant — assembled from templates/grammars, no LLM, and
  the record carries the named events (discoveries, wars, collapses, myths) the grammar needs.

Real, readable, and *varied* stories would come out: variety is guaranteed structurally by the
model-truth separation plus senses × realized-phenomena bounding of science, and by the
contingent feedbacks that let most worlds die or stay simple. The only thing standing between
"could be varied" and "will be varied" is runtime tuning of the gates and rates — a risk, not a
break.

## Verdict

**SANITY: PASS-WITH-RISKS** — every traced handoff carries what the next engine needs and all
three runs produce coherent, readable histories; the residual risks are distribution-tuning
ones the doc itself flags, not broken or nonsensical handoffs.
