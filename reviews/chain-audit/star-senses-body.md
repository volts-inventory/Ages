# Chain audit: "The environment determines what SENSES and BODY a species evolves"

Audited file: `/home/user/Ages_V2/REQUIREMENTS.md`
Focus: `Senses and minds` (534–590) consuming upstream from `The star…` (224–273),
`Climate, air, and ocean` (307–338), and `Life` (384–532); plus the science gate (592–633)
as the downstream consumer that re-reads senses.

## Bottom line

The BODY half of the chain is fully locked: body size, body plan, metabolic rate,
manipulator capability, and tolerances are each stated as bounded functions of named,
upstream-produced per-cell physical quantities — surface gravity (the single mass-radius
value shared with escape and the interior), the medium (solvent + atmosphere phase and
density from Climate), the thermal regime, and the solvent's operating temperature (the same
per-cell climate temperature the viability window reads). No body trait floats free. The
SENSE half is locked at the *principle* level — the general sense-modality rule (signal +
medium + receiver cost/benefit) is genuinely a rule, not an Earth-set assertion, and its
three ingredients map cleanly onto upstream producers — but it is wired *generically* rather
than *per modality*: the doc never explicitly enumerates, inside the Senses section, that
e.g. vision reads the Star's insolation/spectral band, hearing/mechanoreception reads a
Climate medium that carries pressure waves, thermoreception reads the thermal field, etc.
That per-modality wiring is implied and is actually realized downstream in the science gate
(which builds observation channels as "realized senses crossed with realized phenomena" and
names insolation as a real channel/blind-spot), so it is not a free dial — but it is stated
abstractly enough that one link is PARTIAL rather than fully LOCKED. No free dials and no
breaks were found; the single soft spot is descriptive, not a missing coupling.

## Per-link table

| Link | Producer → Consumer | Line refs | Status |
|---|---|---|---|
| Star quality of light (effective temperature + spectral band) drives whether a light-based sense/energy source is even possible | The star produces eff. temp + spectral band as derived stellar property "carried forward to biology" → Life gates photoautotrophy on it; sky phenomena (star, color, spectral band) are the raw material senses register | 229–232, 268, 423–427, 264–273 | LOCKED |
| Insolation flux (per-cell, time-varying) as the handoff to climate and biology, and as a sense channel | Star produces per-cell insolation flux ("this flux *is* the handoff") → Climate consumes it; photoautotrophic GPP wired to "the same per-cell insolation flux climate consumes"; science gate names insolation as a real observation channel / blind-spot | 241–243, 423–425, 630 | LOCKED |
| Vision exists only where usable light reaches a cell (signal + medium + receiver) | Star insolation + spectral band + per-cell surface radiation dose (Climate) → general sense-modality rule's "usable signal / medium that carries it"; downstream science gate makes insolation an actual channel only where structure exists | 241–243, 268, 572–574, 630–634 | PARTIAL — the rule's "usable signal" maps to insolation but the Senses section never names insolation/spectral band as vision's specific driver; wiring is implied + realized in the science gate, not asserted in Senses |
| Hearing / mechanoreception gated by a medium that carries the signal | Climate produces the medium — solvent + atmosphere, their phase and density → general rule's "medium that carries it"; "no sound" clarified as no audio *output*, hearing still permitted by the rule | 307–311, 553–554, 572–578 | PARTIAL — medium is a named upstream product (same medium the body-plan link consumes) but the Senses section does not explicitly state hearing reads atmospheric/solvent pressure-wave transport; coupling is generic, not per-modality |
| Chemo- / thermo- / electro- / magneto-reception each gated by a real signal + medium + receiver cost-benefit | Upstream signals exist (chemistry/redox interfaces in Life 420–421; thermal field/regime in Climate+Senses; dynamo field in interior 300–305) → general sense-modality rule applies uniformly to "Any modality — chemical, mechanical, electrical, thermal, visual" | 420–421, 300–305, 554, 572–575 | PARTIAL — the rule explicitly enumerates these modalities and forbids assuming the Earth set, and each has a plausible upstream signal in the doc, but the Senses section does not bind each modality to its specific producer (e.g. magneto→dynamo field); generic coupling only |
| Body size ← surface gravity | Mass-radius consistency rule produces single surface-gravity value (shared with escape + interior) → "Characteristic achievable size scales against the world's surface gravity… one gravity drives all three layers" | 227–228, 238–239, 504–505, 549–552 | LOCKED |
| Body plan / locomotion / structural support / sensory reach ← medium | Climate produces medium (solvent + atmosphere phase & density) → "Locomotion, structural support, and sensory reach follow the medium — the cell's solvent and atmosphere, their phase and density" | 307–311, 398–404, 553–554 | LOCKED |
| Metabolic rate / tempo ← thermal regime + solvent operating temperature + body size | Climate produces per-cell temperature / thermal regime; solvent identity + operating temp from solvent menu → "Metabolic tempo tracks the thermal regime and the solvent's operating temperature — the same per-cell climate temperature the viability window reads"; rate per biomass also falls with body size | 307–311, 398–404, 554–557 | LOCKED |
| Manipulator capability ← gravity + medium + body size + metabolic tempo | Same upstream physical state + body envelope → "a bounded function of per-cell physical state and body plan — gravity, medium, body size, and metabolic tempo," carried as cohort trait-frequency, explicitly allowed absent; read downstream by Tools/science | 562–570 | LOCKED |
| Tolerances ← per-cell physical state (incl. radiation dose, pressure, light) | Climate produces per-cell surface radiation dose, pressure, light; viability window recorded across these axes in Life → body "tolerances are not free inventions but bounded functions of per-cell physical state" | 326–335, 406–416, 547–548 | LOCKED |
| Body envelope → demography (reproductive rate, generation time, lifespan, maintenance cost, senescence) | Senses' body-size-and-tempo envelope → Life reads "the same envelope demography reads"; fecundity/cadence/age-at-maturity/r-K bounded by body size + metabolic tempo "derived from gravity, medium, thermal regime, and solvent — see Senses and minds" | 441–448, 458–462, 557–560 | LOCKED (closes the loop back into Life) |
| Mind type ← group-level drivers (resource patchiness, predation, communication bandwidth, density, reproductive strategy/kin) | Life produces ecology (resource/GPP patchiness, predation, density) + reproductive-strategy trait-frequency → mind type selected by explicit group-level drivers, all three types reachable | 418–435, 437–448, 580–590 | LOCKED |

## Free dials found

None. Every body trait (size, plan, metabolic rate, manipulator, tolerances) and every sense
is governed by a stated upstream physical driver. The "no audio output" stance (576–578) is
explicitly *not* a free disabling of hearing — hearing is re-admitted by the general rule, so
it is not a hidden dial either.

## Breaks found

None. No link reads a quantity that is never produced upstream, and no consumer is left
dangling.

## Soft spot (the only PARTIAL cluster)

The four sense links are PARTIAL for one reason only: the Senses section states the
sense-modality *rule* (signal + medium + receiver cost/benefit, 572–575) abstractly and lists
the modalities (chemical, mechanical, electrical, thermal, visual) without binding each one to
its specific named producer *inside that section*. The producers all exist (insolation +
spectral band from Star; medium from Climate; thermal field; chemistry/redox interfaces;
dynamo field), and the binding is genuinely realized downstream where the science gate
constructs observation channels as "(realized senses plus instruments) crossed with realized
phenomena" and names insolation as a real channel or permanent blind-spot (628–634). So the
coupling is present and load-bearing, just expressed generically + downstream rather than as a
per-modality map in Senses. To upgrade these to LOCKED, the Senses section would name, per
modality, the upstream quantity that serves as its "usable signal" (vision←insolation/spectral
band; mechanoreception/hearing←medium pressure-wave transport; thermoreception←thermal field;
chemoreception←redox/chemical gradients; magnetoreception←dynamo field strength).
