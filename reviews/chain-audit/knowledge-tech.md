# Chain audit: Knowledge × Body × World → Technology (→ back-action on World)

**Scope:** Verify that "what a civilization can build is determined by what it KNOWS × what its
BODY can do × what its WORLD offers" is fully mechanized as a closed causal chain in
`REQUIREMENTS.md`, with every input read from existing upstream state, no authored foundation menu,
and a conserved back-action onto Geology/Climate/Life.

## Bottom line

The chain is **LOCKED**. A capability is unlocked exactly as the spec promises: by *reading* three
existing upstream states — a knowledge-graph node/subgraph (`The science`, lines 660–670), the
body's manipulator capability (`Senses and minds`, lines 562–570), and per-cell minerals/resources
(`Geology and resources`, lines 351–353) — with the doc explicitly stating "All three are read,
never chosen" (line 886) and "none of them a free dial" (line 872). The "no single ladder" property
is genuinely mechanized, not asserted: a capability is gated by a graph node, the named foundations
(combustion, tides, starlight, "others not yet named") are explicitly demoted to after-the-fact
illustrative labels rather than a menu the engine selects from (lines 890–905), and the development
*character* is a templated view over whichever subgraph was actually discovered, named in the record
downstream of discovery (lines 900–905), consistent with prose-from-templates (lines 975–977).
Technology acts back on the world as conserved fluxes — resource draw-down, emissions, and land-use,
each drawn from a named reservoir and balanced on the global sum (lines 914–920) — closing the loop
to Geology/Climate/Life under the hard conservation discipline of lines 167–197. No free dials, no
lingering authored foundation menu, and no unconserved back-action were found.

## Per-link table

| # | Link (Producer → Consumer) | Producer lines | Consumer lines | Status |
|---|---|---|---|---|
| 1 | Knowledge-graph node/subgraph over manipulable observed variables (`The science`) → capability gate (`Tools`) | 660–670 (graph of hypotheses, confirmed relations over observed variables) | 880–890 (capability unlocked by a held knowledge-graph node/subgraph) | LOCKED |
| 2 | Manipulator capability, derived cohort trait-frequency, may be absent (`Senses and minds`) → capability gate (`Tools`) | 562–570 | 873–876, 883–884 (read, may be absent) | LOCKED |
| 3 | Per-cell minerals/resources (`Geology and resources`) → capability gate (`Tools`) | 351–353 | 877–878, 885–886 (cell must supply the material) | LOCKED |
| 4 | All three inputs READ from upstream state, not free dials | — | 872 ("none of them a free dial"), 886 ("All three are read, never chosen") | LOCKED |
| 5 | "No single ladder" mechanized by the graph (not authored foundation menu) | — | 880–899 (graph node gates; foundations are illustrative, "not an enumerated menu the engine selects from") | LOCKED |
| 6 | Development character named *after the fact* as a templated view over the discovered subgraph | 963–966, 975–977 (record is canonical; tellings are template views, no LLM) | 900–905 ("named in the record after the fact by a template over that subgraph"; "never an authored precondition chosen from a list") | LOCKED |
| 7 | Technology acts back on world as conserved fluxes (draw-down / emissions / land-use) → Geology, Climate, Life | 351–362, 364–378 (named per-cell reservoirs, mass-closed); 167–197 (global-sum conservation) | 914–920 ("drawn from a named reservoir and balanced on the global sum… never a free effect") | LOCKED |
| 8 | Experiment gated by tools + manipulator capability → anomaly pressure (`The science`), staying within perceptual gate | 922–928 (`Tools`) | 693–701 (`The science`) | LOCKED |

## Breaks / flags

None. No technology input is a free dial (line 872, 886). No lingering authored foundation menu:
the only authored object in the discovery engine is the closed grammar of relation-types (lines
650–656), and foundations are explicitly recast as open-because-the-world-is-open, "not because an
author keeps adding rows" (lines 896–899). The back-action is explicitly conserved against named
reservoirs and balanced on the global sum (lines 914–920), under the hard conservation construction
of lines 181–193, so no unconserved effect is introduced.

### Minor observations (non-breaking)

- Link 7's back-action names per-cell biomass and albedo as land-use targets (line 917). Geology
  holds the per-cell nutrient/mineral stocks and albedo perturbation (lines 351–378) and Life holds
  biomass; the spec routes the back-action through "a named reservoir … balanced on the global sum"
  generically rather than naming each target reservoir at the `Tools` site. This is consistent with
  the conservation discipline and not a break — the named reservoirs exist upstream — but the binding
  is stated by reference rather than enumerated inline.
- The capability-gate cross-product (subgraph × manipulator × resource) is described in prose and by
  the combustion worked example (lines 886–890); there is no separate scoring formula, which is
  appropriate at requirements altitude and consistent with how GPP-from-insolation is invoked as the
  precedent (line 881).

## Verdict

CHAIN: LOCKED
