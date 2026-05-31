# Chain Audit: Senses × World → Science

**Chain:** "What a civilization can DISCOVER (its science) is determined by what its species
can PERCEIVE and what its world PRESENTS."

Scope: REQUIREMENTS.md sections "The star and the world's place around it" (L224-273),
"Life" (L384-532), "Senses and minds" (L534-590), "The science — discovery and being wrong"
(L592-748), "Belief and culture" (L750-782), "Tools and the shape of progress" (L870-928),
"Knowledge across the ages" (L930-959).

## Bottom line

The chain is fully locked. Every link in "perceive + present ⇒ discover" is produced by a
named upstream engine and consumed downstream with no break. Observed variables are explicitly
**(realized senses + instruments) × realized phenomena** (L627-635), the hypothesis/knowledge-graph
data model is structurally bounded by that cross-product rather than being a free-floating fact
list (L644-670), the worldview prior is wired in as a bias over which hypotheses are *entertained*
and explicitly modulates **selection weight only, never observation scoring** (L703-713, L755-757),
and model-truth separation is enforced at the object level — no model object has a slot that could
name or hold a true value (L598-606, L648-649). Anti-omniscience is therefore a structural fact of
the schema, not a runtime check. No omniscience leaks and no free dials were found in the science
path; the spec is unusually careful to make every "discovered" thing trace back to a perceivable,
upstream-produced phenomenon. The "no wave without a cyclical sense" invariant is realized twice —
once at the observation gate (a phenomenon with no signal in any held modality yields no
observation, L617-625) and again at the data-model level (no periodicity node ⇒ no published phase
channel ⇒ a wave is literally unrepresentable, L660-670).

## Per-link table

| # | Link | Producer → Consumer | Lines | Status |
|---|------|---------------------|-------|--------|
| 1 | Sense modalities exist only on physical grounds (signal + medium + receiver) | Senses and minds (sense-modality rule) → science observed-variable channels | L572-578 → L608-610, L627-630 | LOCKED |
| 2 | World produces real per-cell/temporal phenomena (sky, climate, geology, chemistry) | Star/astronomy + climate + geology + Life → perceptual gate's phenomenon set | L264-273, L241-243, L326-335 → L611-613, L627-635 | LOCKED |
| 3 | Observed variables = realized senses × realized phenomena (perceptual gate) | Senses + world phenomena → observed-variable channel set | L608-635 | LOCKED |
| 4 | No signal in any held sense ⇒ no observation ⇒ cannot be theorized ("no wave w/o cyclical sense") | Perceptual gate → hypothesis generation | L617-625, L628-630 | LOCKED |
| 5 | Hypothesis object is bounded by realized channels; no slot can hold a true value | Observed-variable channels → hypothesis grammar/object | L644-649 | LOCKED |
| 6 | Knowledge graph bounded by senses × phenomena, not a free fact list; derived-channel publication cascades | Hypotheses → per-cell knowledge graph | L660-670 | LOCKED |
| 7 | Worldview prior biases which hypotheses are entertained (entertainment floor) | Belief and culture (worldview/dogmatism) → science selection weight | L703-713, L755-757, L764-772 | LOCKED |
| 8 | Prior modulates selection weight ONLY, never observation scoring | Worldview → selection (scoring isolated) | L711-713 | LOCKED |
| 9 | Model never reads true variables (model-truth separation) | Hidden true state ↔ model, only the lossy gate bridges them | L598-606, L648-649, L685-686 | LOCKED |
| 10 | Experiment/instruments gated by tools + manipulator capability, stay within held modalities | Senses (manipulator) + Tools → experiment, bound by gate | L693-701, L922-928 | LOCKED |
| 11 | Manipulator capability is derived (may be absent), read not asserted | Senses and minds → Tools / experiment | L562-570 → L873-876, L922-924 | LOCKED |
| 12 | Different senses × different worlds ⇒ genuinely different knowledge (no universal canon) | Cross-product → discoverable space | L620-625, L655-658 | LOCKED |
| 13 | Cross-age myth → successor worldview → prior over next civ's model space | Knowledge across the ages → Belief → science | L948-952 | LOCKED |

## Breaks / leaks / free dials

None found in the science path.

Specific checks that passed (i.e., places a leak *could* have hidden but does not):

- **Scoring isolation.** The worldview prior is the one place a culture term touches science.
  The spec explicitly fences it to selection weight and forbids it from touching observation
  scoring (L711-713: "This prior modulates selection weight only — never the observation scoring,
  which preserves the anti-omniscience guard"). A weaker spec would have let the prior leak into
  fit. It does not.

- **Instruments do not manufacture senses.** A plausible leak — instruments granting a modality
  the species lacks — is explicitly forbidden in two places (L699-701 and L926-928): instruments
  "extend but never escape" the gate, only within modalities already possessed.

- **Object-level anti-omniscience.** Rather than relying on a runtime "don't peek" check, the
  hypothesis object has *no slot* that could name or hold a true value (L648-649), so omniscience
  is structurally impossible, not merely policed.

- **Channels are emergent, not authored.** "nobody writes that a world has a temperature variable;
  a thermal modality laid over cells that vary in temperature produces a thermal channel" (L631-634).
  The only authored thing in the engine is the content-free grammar of relation-types (L650-658);
  *which* variables make a relation true is discovered, not authored — so the grammar cannot smuggle
  in a specific law as a free dial.

- **Anti-stall vs. omniscience.** The anti-stall guard (L686-690) could have been a backdoor that
  injects free knowledge to avoid a frozen civilization. Instead it only guarantees that a channel
  *already carrying structured variation* yields a low-arity candidate — it adds no information not
  already gated in through perception. Clean.

### Minor observations (not breaks)

- L264-273 ("Observable sky phenomena") and L611-613 are the cleanest producer→consumer handoff:
  the sky-phenomena list is explicitly framed as "the raw material later civilizations have to
  explain ... each witnessable only insofar as the lineage has a sense modality that registers it
  (see The science)." The gate reciprocally names "the full set of witnessable sky phenomena
  gathered under the astronomy section." Both ends cross-reference each other, so the handoff is
  bidirectionally anchored — no dangling edge.

- The chain has a genuine *closed* cross-age loop (link 13): collapse fossilizes the same per-cell
  model stock science built (L930-935), which is injected into the successor's worldview (L948-950),
  which is the prior science reads (L755-757). This is consistent and adds no leak, since myth
  enters as a *prior* (selection bias), never as observation content.

**CHAIN: LOCKED**
