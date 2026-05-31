# Chain Audit — "The planet's INTERIOR drives its GEOLOGY, AIR, and CLIMATE"

Scope: `/home/user/Ages_V2/REQUIREMENTS.md`. Sections read in full; focus on
"The star…", "The interior and deep time", "Climate, air, and ocean",
"Geology and resources", "Conservation & contingency".

## Bottom line

The chain is wired end to end and is conservation-honest. Every named upstream
producer hands its quantity to the stated downstream consumer with no break: the
interior heat budget (radiogenic + primordial + tidal − surface loss) is declared
the *master driver* of tectonics, volcanism, outgassing, and the dynamo (L277–289);
the tectonic regime gates the carbon thermostat so a stagnant-lid world's
carbonate-silicate loop genuinely stalls (L296–298, 313–320, 364–371); the dynamo,
read together with stellar XUV and the single gravity value, modulates both
atmospheric escape and the per-cell surface radiation dose, with the dose explicitly
"read a second time" from the same two fields (L178–179, 300–305, 326–335); carbon
is a closed reservoir with escape as the terminal sink (L169–181, 371); and the star
(insolation, spectral band, XUV) and gravity (one mass-radius value) hand off to
climate, escape, interior, and biology consistently (L229–243, 309–311, 504–505,
549–552). No conservation hole and no orphaned feedback was found. The only soft
spot is presentational, not structural: nitrogen is declared a mass-closed reservoir
and pulsed/looped alongside carbon, but its specific weathering/outgassing/subduction
fluxes are never enumerated independently of carbon's — it rides "(and nitrogen)" on
the carbon-loop prose. That is a PARTIAL on detail, not a break in the chain.

## Per-link table

| # | Link | Producer → Consumer | Lines | Status |
|---|------|---------------------|-------|--------|
| 1 | Heat budget → tectonic regime, volcanism, outgassing, dynamo | Interior heat budget (radiogenic+primordial+tidal−surface loss) → tectonics/volcanism/outgassing/dynamo, named "master driver" | 277–289, 294–305 | LOCKED |
| 1a | Surface heat loss ← tectonic regime (the bistable feedback that closes link 1) | Regime (mobile vs stagnant) sets loss rate → feeds back into mantle temp that selects regime; self-reinforcing/bistable | 283–289 | LOCKED |
| 1b | Tidal heating source → heat budget | Star/orbit tidal dissipation pathway → interior heat budget (can dominate on Io-like worlds) | 261–262 → 277–280 | LOCKED |
| 2 | Tectonic regime gates carbon/volatile thermostat (stagnant-lid stalls) | Tectonic fork → climate thermostat + resource cycles; stagnant-lid kills subduction return flux → loop runs down → cold trap → climate | 296–298, 313–320, 364–371 | LOCKED |
| 3 | Dynamo (× XUV × gravity) → atmospheric escape | Dynamo field strength + stellar XUV + gravity → non-thermal/stellar-wind escape flux | 178–179, 238–240, 300–305 | LOCKED |
| 3a | Dynamo + XUV + atmospheric column → per-cell surface radiation dose | Same dynamo + same XUV ("read a second time") + per-cell air column → per-cell surface dose → delivered to biology as habitability gate | 326–335 | LOCKED |
| 4 | Carbon mass-closed across interior/geology/climate; escape = terminal sink | Atmosphere ⇄ per-cell crust ⇄ mantle via weathering/outgassing/subduction; total invariant minus escape | 169–181, 364–371 | LOCKED |
| 4a | Nitrogen mass-closed reservoir | Declared mass-closed (L173); LIP-pulsed (L376); feeds nutrient stock (L356–357); looped "(and nitrogen)" on carbon prose (L364) | 173, 356–357, 364, 376 | PARTIAL |
| 5 | Star → climate handoff | Per-cell time-varying insolation flux *is* the astronomy→climate handoff; spectral band + XUV carried forward | 229–243, 309–311 | LOCKED |
| 5a | Gravity = one value → escape + interior + biology | Single mass-radius gravity value drives escape, interior, and biology ("computed once, not for two and dropped by the third") | 504–505, 549–552 | LOCKED |

## Holes / flags found

- **Conservation holes: none.** Carbon is explicitly invariant on the global sum
  minus the escape sink (L371). Escape is the only named terminal sink for
  volatiles/solvent (L176), and it is correctly modulated rather than free
  (L178–179). The global construction is paired-debit/credit and step-size-invariant
  (L181–193). No quantity in this chain is created or destroyed off-book.

- **Nitrogen flux detail (PARTIAL, not a break).** Nitrogen is asserted mass-closed
  (L173) and is pulsed by LIPs (L376) and drawn into the nutrient stock (L356–357),
  so it is owned and conserved. But the actual transport mechanics — what moves
  nitrogen between atmosphere, crust, and mantle — are only given for carbon (L364–371),
  with nitrogen appended as "(and nitrogen)" at L364. The reservoir is closed; the
  loop's nitrogen-specific fluxes are under-specified versus carbon's. No conservation
  hole results (a closed reservoir with no enumerated internal flux simply doesn't
  move), but the spec does not state how nitrogen cycles, only that it is conserved.

- **No feedback asserted-but-unwired.** Every feedback named in this chain has both
  ends present: the tectonic bistability loop closes (L283–289), the thermostat-stall
  path closes through subduction return going to zero (L368–371), and escape/dose both
  resolve to concrete producers (XUV from star L229–238, dynamo from interior L300–305,
  gravity from mass-radius L505). The spec is also careful to keep the dynamo and the
  thermostat *contingent* (they may fail), which is consistent with the chain rather
  than a gap (L199–204).

## Verdict

CHAIN: MOSTLY-LOCKED
