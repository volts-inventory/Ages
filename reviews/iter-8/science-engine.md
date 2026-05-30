# Iter-8 Review — The Science: discovery and being wrong

Reviewer: senior cognitive scientist / philosopher of science (epistemology, HPS)
Target: `REQUIREMENTS.md` §"The science — discovery and being wrong" (ll.397–424),
with couplings to §"Senses and minds" (ll.357–395), §"Belief and culture" (ll.426–444),
and §"Tools and the shape of progress" (ll.471–489).

## Summary

The section states the right *ambitions* in prose — perceptual boundedness, hypotheses
that form/test/confirm/refine/compete/overturn, deliberate experiment, mistaken beliefs
that persist and are corrected, worldview bias, group-level knowledge, determinism, and
no LLM — and it correctly frames discovery as world-and-sense-bounded rather than a fixed
canon ("no universal canon of truths waiting to be uncovered in a fixed order"). But as
written it is almost entirely *aspiration without mechanism*: it names the verbs of science
without specifying what a hypothesis **is** as an aggregate object, what a test reads, what
"confirm/overturn" operate on, or — most dangerously — what the hypotheses are tested
*against*. That last gap is the heart of the problem: the only ground truth in the system is
the simulation's own hidden state variables (true physics), so unless an explicit perceptual
barrier and an explicit "model space distinct from world-state" are specified, the engine
will either trivially read off the true variables (omniscience) or, lacking any defined search,
discover nothing (stall). The perceptual-boundedness principle and the worldview bias are
asserted but not made mechanizable at the group/cell level. **This is not yet a buildable
emergent-discovery engine; it is a specification of one. Changes are required.**

## Coupling check

| Coupling | Status | Note |
|---|---|---|
| science ← senses (Senses and minds) | **Partial** | The dependency is *stated* ("hard-bounded by what it can perceive", the wave/color example) but no mechanism converts a lineage's sense-modality set into a restriction on which phenomena/hypotheses are even representable. The bound is narrative, not operational. See SCI8-1. |
| science ← worldview (Belief and culture) | **Partial** | Belief side says worldview "biases the science engine… shapes which hypotheses a people will even entertain and which it will dismiss before testing." The science side never names worldview as an input or says *how* the bias enters (prior weighting on hypotheses). One-directional, under-coupled. See SCI8-4. |
| science → technology (Tools) | **Present** | Tools §explicitly draws on "what it understands (its science)" as one of three inputs. Direction and dependency are clear. Minor: no statement that experiment *requires* tools (instrument-bounded perception), see SCI8-6. |

Two further couplings are essentially **Missing** as mechanisms: science → experiment →
world (does building an experiment actually perturb a cell and generate a new observation
the engine reads back?), and science ↔ inheritance/myth (degraded knowledge handoff is in
§Knowledge across the ages but the science engine never says discoveries are the *stock*
that degrades). See SCI8-6 and SCI8-8.

---

## Findings

### SCI8-1 — Perceptual boundedness is asserted, not mechanized (no "perceivable-phenomenon" gate) — P0

**Issue.** The doc says discovery is "hard-bounded by what it can perceive" and that a species
that never senses anything cyclical "can no more conceive of a wave than a sightless one can
conceive of color." But it never defines the object that enforces this. There is no stated
mapping from a lineage's sense-modality set (chemical/mechanical/electrical/thermal/visual,
per §Senses and minds) to a set of **perceivable phenomenon-classes**, and no rule that a
hypothesis can only be formed over phenomena in that perceivable set. As written, nothing
stops the engine from "discovering" a phenomenon no sense can detect.

**Why it matters.** This is the load-bearing claim of the whole section — that "different
senses laid over different worlds yield genuinely different bodies of knowledge." If it is not
mechanized, a hive-mind with no cyclical sense and a solitary visual mind reach the *same*
science, which is exactly the Earth-like collapse the project forbids (ll.527–547). Without
this gate the perceptual bound is decoration.

**Conceptual fix.** Define a derived, per-world **perceivable-phenomenon set**: each true
phenomenon-class the world presents (a cell's insolation cycle, a chemical gradient, a seismic
event, a magnetic field, a thermal gradient, etc.) carries a tag for *which sense modality
would register it*. A phenomenon-class is "available to be explained" by a civilization only if
its modality is in that lineage's possessed-modality set (read directly from the group-level
sense attributes in Senses and minds). The mind's model space is constructed only over available
phenomenon-classes; everything else is literally not in the search space. The "no cyclical
sense → no wave" rule then falls out: wave/periodicity is a phenomenon-class tagged to a sense
of cyclical variation (rhythmic mechanical, diurnal-light, tidal); absent that sense, the class
is never available, so no hypothesis can range over it. Keep it qualitative: a small fixed
catalogue of phenomenon-classes, each modality-tagged, not a physics enumeration.

### SCI8-2 — No defined separation between the world's true state and the civilization's model (omniscience risk) — P0

**Issue.** The engine must test hypotheses "against what it can actually witness," but the only
ground truth available is the simulation's own hidden true-physics variables (mantle temperature,
escape flux, carbon reservoirs, insolation, etc.). The doc never says that what a civilization
*holds to be true* is a **separate object** from those true variables, nor that the only contact
between them is through perceived, sense-filtered, possibly-noisy observations. There is no guard
against the engine "discovering" the true variable directly.

**Why it matters.** If a "discovery" is just a flag set when the civilization's belief equals the
hidden true value, the engine is omniscient by construction and "being wrong," "competing
explanations," and "overturning" are impossible — they require a model that can diverge from
truth. This is the single most likely failure mode of a naïve implementation and would void the
section's entire purpose.

**Conceptual fix.** Make the civilization's knowledge an explicit, group-level **model stock**:
a set of held explanations, each an *account of a perceivable phenomenon-class*, carrying its own
asserted relationships — never a copy of the engine's true-physics variables. The world-state is
never read into the model directly. The only bridge is an **observation channel**: perceivable
phenomena (SCI8-1) generate sense-filtered observations (qualitative, possibly coarse or biased),
and hypotheses are scored only by how well they *predict those observations*, not by proximity to
the hidden variable. A held explanation may be observationally adequate yet wrong about the
hidden mechanism — which is precisely what makes overturning possible later.

### SCI8-3 — "Form / test / confirm / refine / compete / overturn" is named but not specified as an emergent search — P0

**Issue.** The verbs are listed but there is no statement of *how* a new hypothesis is generated
(combination/variation of existing held explanations? prompted by an anomalous observation?),
how confirmation accumulates, what threshold flips consensus, or what triggers an overturn. As
written this reads as a checklist that an implementer would satisfy with a **pre-written fact
list** unlocked by milestones — which the doc elsewhere explicitly forbids ("no universal canon…
in a fixed order"). There is also **no stall guard**: nothing guarantees the search ever produces
a first hypothesis or ever moves.

**Why it matters.** A true run requires emergent search, not a scripted tech tree. Without a
specified generate-and-select loop and without anti-stall / anti-omniscience bounds, the engine
collapses to one of the two degenerate poles the brief warns against: trivial discovery of
everything, or perpetual discovery of nothing.

**Conceptual fix.** Specify discovery as a deterministic **generate-and-select loop over the
model stock**, run at the institution level: (1) *anomaly* — an observation a currently-held
explanation predicts poorly raises explanatory pressure; (2) *generation* — new candidate
explanations are produced by varying/recombining existing held explanations within the
perceivable set (bounded branching, seed-driven, no randomness beyond the seed); (3) *selection*
— candidates compete on qualitative observational adequacy *and* worldview prior (SCI8-4), with
support accumulating as more confirming observations arrive; (4) *consensus* — when one
candidate's accumulated support exceeds the incumbent's by a documented qualitative margin, it
becomes consensus = **overturn**; (5) *refinement* — sub-threshold updates adjust the incumbent
without replacing it. State the two bounds explicitly: the loop can only range over perceivable
phenomena and adequate-vs-observation scoring (anti-omniscience: it never reads the hidden
variable), and explanatory pressure plus a non-empty initial perceivable set guarantee at least
slow progress where minds and stability persist (anti-stall). Tie cadence to qualitative
planetary time so most worlds resolve little before they fall.

### SCI8-4 — Worldview bias on hypothesis entertainment is one-directional and unmechanized — P1

**Issue.** §Belief and culture says worldview "biases the science engine… shapes which
hypotheses a people will even entertain and which it will dismiss before testing." §The science
never reciprocally names worldview as an input, and neither side says *how* the bias acts. "Dismiss
before testing" is strong and needs a mechanism, or it is just a label.

**Why it matters.** The brief asks specifically whether worldview biases which hypotheses are
entertained. Right now two civilizations facing identical evidence reaching *different* accounts —
the stated goal — has no lever to produce it. And a dogma-driven civilization that "refuses the
discoveries that would have saved it" (l.440) needs this coupling to be real, not narrative.

**Conceptual fix.** Let worldview act as a **group-level prior over the model space**: each
candidate explanation has a qualitative compatibility with the current worldview trait-frequency
distribution, and that compatibility multiplies into its selection weight in SCI8-3 (and can drop
a candidate below an entertainment floor = "dismissed before testing"). Make the coupling explicit
on both sides. Dogma (l.440) raises that floor toward rigidity, so observationally-superior but
worldview-incompatible explanations are suppressed even against mounting anomaly — yielding the
"ossify and die" path mechanically. Keep it as trait-frequency over a people, never a scholar's view.

### SCI8-5 — "Being wrong" lacks a persistence-and-correction mechanism (risk of decoration) — P1

**Issue.** The doc says civilizations "hold mistaken beliefs… build on them, and sometimes carry
them for ages before a rival account unseats them — and sometimes never do." Good intent, but with
no model stock (SCI8-2) and no overturn threshold (SCI8-3) there is no quantity that *makes* a
belief persist (inertia/entrenchment) or *eventually* correct. As written, persistence and
correction are narrative claims with nothing to produce them.

**Why it matters.** The brief explicitly asks whether mistaken beliefs, their persistence, and
correction are genuinely modeled "not just decoration." Without an entrenchment term and an
anomaly-driven correction path, the engine cannot honestly say "sometimes never do" vs "carry for
ages" — those outcomes would be arbitrary rather than emergent.

**Conceptual fix.** Give each consensus explanation a group-level **entrenchment** that grows with
how long it has been held and how much downstream knowledge/technology/institution rests on it
(higher entrenchment raises the overturn margin a rival must beat — SCI8-3). Correction is then the
race between accumulating anomaly/explanatory pressure and entrenchment plus worldview floor
(SCI8-4): where pressure wins, overturn; where it never accumulates enough before collapse,
"never do." This makes both wrongness and its persistence emergent and deterministic.

### SCI8-6 — Experiment is named but not distinguished mechanically from passive observation — P1

**Issue.** "It need not only watch and wait: a civilization can build experiments to probe the
world deliberately." But the doc never says an experiment *does* anything different: ordinarily
observations arrive passively from whatever phenomena the world presents; an experiment should
*generate an observation that would not otherwise occur* (probing a cell's state, forcing a
phenomenon to manifest) and should depend on tools/manipulators. None of that is specified, so
"experiment" and "observation" are currently the same thing.

**Why it matters.** Deliberate probing is one of the six review axes and is what lets a
civilization resolve anomalies faster than passive watching — the difference between empirical
science and mere natural history. Without it, experiment is an empty word.

**Conceptual fix.** Model an experiment as an institution-level action, gated by tools and
manipulator capability (Senses and minds → Tools), that **targets a chosen perceivable
phenomenon-class and yields a sharper or otherwise-unavailable observation** of it (lower noise,
or a phenomenon coaxed into the perceivable set). Experiments therefore raise the rate at which
explanatory pressure can discriminate among competing explanations (SCI8-3), and they cost
resources/tools, so experiment-capable civilizations resolve anomalies faster. State that
instrument-bounded perception can *extend* but never escape the modality bound of SCI8-1 (a tool
amplifies a possessed sense; it cannot grant a modality the lineage lacks).

### SCI8-7 — Knowledge is "group/institution level" but not expressed as a per-cell stock with cell-to-cell spread — P1

**Issue.** The doc correctly forbids per-scholar insight and locates knowledge "at the group and
institution level." But the project's spatial law is per-cell stocks plus cell-to-cell fluxes, and
knowledge is never expressed that way. How does a discovery made in one institution/territory
**spread** across the grid? §Civilizations moves territory/influence as cell-to-cell fluxes;
knowledge should too, but the science section is silent.

**Why it matters.** Determinism + aggregate + grid are the project's sacred constraints. A
free-floating "civilization knows X" attribute breaks the spatial model and makes diffusion,
isolation-driven divergence of knowledge, and loss-on-collapse impossible to localize. It also
undercuts SCI8-1's promise that *different* worlds/peoples reach *different* knowledge, since
divergence needs spatial isolation.

**Conceptual fix.** Carry the model stock as a **per-cell (or per-institution-on-cells) knowledge
stock** held by whichever civilization occupies the cells, and let confirmed explanations **spread
as a cell-to-cell flux** along the same contact/influence links §Civilizations already uses (gated
by cultural/belief distance and contact). Isolated cell clusters can then hold divergent
explanations; contact mixes them (and triggers competition, SCI8-3). Loss-on-collapse and the
degraded handoff (§Knowledge across the ages) become a draining/corruption of this stock. This
makes knowledge obey the same conservation-of-bookkeeping discipline as every other stock and keeps
the whole engine deterministic and grid-bounded.

### SCI8-8 — Discovery is not linked to the inheritance/myth degradation as a typed stock — P2

**Issue.** §Knowledge across the ages describes knowledge surviving intact, being corrupted, or
degrading into myth across civilizations, and says myth "seeds the next civilization's worldview."
But §The science never says its discoveries are the very objects that undergo this degradation, nor
that corrupted knowledge re-enters as a worldview prior (closing the loop to SCI8-4).

**Why it matters.** The species-as-hero, civilizations-as-chapters arc depends on the science
engine's outputs being the thing that degrades and re-seeds belief. Left unlinked, the two sections
describe different "knowledge" and the cross-age feedback (myth → worldview → which hypotheses are
entertained) is not closed.

**Conceptual fix.** State that the per-cell model stock (SCI8-7) is what §Knowledge across the ages
operates on at collapse: a fraction survives intact, a fraction is corrupted (explanation retained
but its observational grounding lost → degraded adequacy), and a fraction degrades to myth, which
is injected into the successor's **worldview trait-frequency** — feeding back into SCI8-4 as a prior
on what the next civilization will entertain. This closes the long-arc loop deterministically.

### SCI8-9 — "Confirm" / consensus reads as binary truth-acquisition rather than provisional adequacy — P2

**Issue.** The verb "confirms the explanations that hold" can be read as a permanent, true-or-false
acquisition. Coupled with the missing model/world separation (SCI8-2), an implementer could treat
"confirmed" as "now known to be true," which forecloses later overturning and contradicts the
section's own claim that consensus can be unseated.

**Why it matters.** Epistemically, confirmation is always provisional and defeasible; a confirmed-
equals-true reading reintroduces omniscience by the back door and makes the "overturn" clause
inconsistent with the "confirm" clause — an internal inconsistency.

**Conceptual fix.** Frame "confirmed" as **current best-supported consensus given observations so
far**, an always-provisional status carrying accumulated support and entrenchment (SCI8-5), never a
truth flag. Make explicit that any consensus remains overturnable by sufficient anomaly. This is a
wording-and-framing fix but it removes a latent internal inconsistency.

---

## Disposition

The section sets the correct goals and avoids the obvious traps in *prose* (it explicitly disclaims
a fixed canon and a fixed order), but the mechanisms that would make emergent, sense-and-world-
bounded discovery *actually happen* — a model stock separate from world truth, a perceivable-
phenomenon gate, a generate-and-select loop with anti-omniscience and anti-stall bounds, worldview
as a prior, entrenchment for persistence, experiment as active probing, and knowledge as a per-cell
spreadable stock — are absent or only named. Three of these (SCI8-1, SCI8-2, SCI8-3) are P0: without
them the engine cannot give a true run and would degenerate to omniscience, stall, or a scripted
tree. Changes are required.
