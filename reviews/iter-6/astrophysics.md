# Astrophysics Review — Ages (iter-6, biology-rates coupling check)

## Summary

This narrow pass confirms that the astrophysical inputs the proposed new biology
requirement depends on — population growth rates and timescales following from
life-history allometry (body size, metabolic rate → generation time, maturation,
lifespan, r_max) — are present in REQUIREMENTS.md and consistently provided, with no
astrophysics regression from recent edits. The two physics inputs that allometry reads
are both wired correctly to single, once-derived quantities. (1) The single gravity
value: derived once from the mass-radius consistency rule (line 74), it is explicitly
the "single mass-radius value used for escape and the interior, now consumed by biology
so one gravity drives all three layers rather than being computed for two and dropped by
the third" (lines 333–336, and 306 for the complexity transition) — body-size bounds
read the same gravity escape and the interior read, no parallel value. (2) The per-cell
thermal regime that sets metabolic tempo: temperature is an explicit per-cell stock
(line 41), produced by the climate chain from the per-cell insolation handoff — "the
incoming per-cell flux warms the surface; the atmosphere's composition sets the
greenhouse; the solvent moves heat around the grid" (lines 88, 148–150) and buffered by
the thermostat (line 155); the same per-cell temperature is read by the viability window
(line 240), and metabolic tempo "tracks the thermal regime and the solvent's operating
temperature" anchored to "per-cell physical state" (lines 331–339). Metabolism therefore
reads a real per-cell temperature produced by climate, the same one the viability test
reads — not a separate biology temperature. All other named astrophysics couplings remain
intact (insolation→climate→GPP, spectral band gating, gravity-modulated escape,
dynamo→escape, per-cell surface radiation dose, spin-orbit resonance continuum, tidal
heating, HZ soft-coupling). Zero findings.

## Coupling check

- **gravity → body size: Present.** One gravity derived from mass/radius (74), explicitly
  shared by escape, interior, and biology body-size bounds (333–336); no regression from
  prior rounds, and the "one value, three consumers" invariant is stated, not implied.
- **per-cell temperature → metabolism: Present.** Per-cell temperature is a per-cell stock
  (41) produced by the climate chain from per-cell insolation (88, 148–150, 155); metabolic
  tempo tracks that thermal regime plus solvent operating temperature (338–339), and it is
  the same per-cell temperature the viability window reads (240) — no parallel temperature.
- **no astrophysics regression: Present.** Insolation→climate→GPP handoff (88, 255–256),
  spectral-band gating (76–79, 258), gravity-modulated escape (85–87, 144), dynamo→escape
  (139–144), per-cell surface radiation dose (165–174), spin-orbit resonance continuum
  (97–106), tidal heating (107–109, 117–119), and HZ-as-guideline (92–95) all intact.

## Findings

None. The astrophysical inputs the new biological rates need — one gravity for body-size
bounds and a real per-cell climate temperature for metabolic rate — are present, derived
once, and consumed consistently. (Wording note, not a finding: line 338 names the metabolic
driver "thermal regime" where the viability test at line 240 and the stock list at line 41
say "temperature"; both denote the same per-cell climate temperature, so the coupling is
unambiguous — no fix required.)

## Cell-grid, aggregation & determinism note

Both inputs respect the shared framing. Gravity is a single global scalar applied to per-cell
biology trait-frequencies. Per-cell temperature is a per-cell stock derived deterministically
from per-cell insolation through the climate chain, read by metabolism exactly as it is read
by the viability window — one field, multiple readers, no new randomness and no per-individual
state. Determinism is untouched.
