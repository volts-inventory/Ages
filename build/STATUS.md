# STATUS — snapshot (overwritten each checkpoint) — RESUME POINT for a fresh session

## ★ NEXT-ACTION (resume here)
ALL ENGINE DEPTH GAPS ARE DONE (D-113 audit closed). Resume the remaining M7.6 actions IN THIS ORDER:
1. **M76-CIV-GUARANTEE (in_progress)** — finish "way more tools": depth-1 now UNLOCKS the deep tech tree
   (DEPTH-SCIENCE done; a seed showed tool_count=4 vs old ~3 ceiling), but tools are still RESOURCE-capped
   (genesis_resource_charge=0.5 biomass-direct DRAINS before realization, D-112). LEVER to tune in
   `civ_rich()` (crates/constants/src/lib.rs): raise/sustain biomass so the tech resource gate
   (technology.rs:795, reads CARBON_ARM_BIOMASS) clears 0.05 THROUGHOUT a civ's life WITHOUT the runaway
   greenhouse that crashed habitability at charge=100 (endow BIOMASS directly, not atm-CO2 — already done;
   tune the magnitude up from 0.5 + verify life PRESERVED: Dead=0, LifeOnset=1.0, lifespan ~176, AND
   tool_count climbs). Verify on a civ_rich corpus (probe: `recalibrate_probe civ_rich <N>`, --release).
2. **M76-ACCEPTANCE** — the milestone GATE: a frozen seed corpus asserting AC-CIV-01..04 (SPEC §6 P7.6):
   every seed habitable + life + a DEVELOPING civ (tool_count>0) + culture/religion + variety. (The probe
   already measures bands; turn it into the standing acceptance test like harness/census/tests/m76_*.)
3. **M76-MODES** — default = every-world-civ (civ_rich); `--realistic` selects provisional/Default (the old
   census). Repurpose the ConstantsProfile selector + CLI flag (D-105).
4. **CONT-*** (5 tasks: LOOP/STREAMING/REPRODUCE/PHYSICS/ACCEPTANCE) — continuous open-ended sim.
5. **CLEANUP-DEAD-PUB** — delete the 10 dead pub items + TRADE_DECISION_BASE (DEAD-CODE-AND-PROPAGATION-AUDIT §A/B).
6. **MILESTONE CLOSE**: regenerate CODEMAP.md, full suite, MUTATION (scoped to M7.6 changes), runtime SMOKE,
   the new AC-CIV acceptance, then the AUDIT LOOP. Then M8 (TUI).

## ★ THESIS (D-104 + D-106): any seed -> a UNIQUE habitable, life-bearing, civ-DEVELOPING world.
civ_rich profile holds all the forcing; provisional/Default = the opt-in `--realistic` census (byte-identical).

## ★ DONE THIS SESSION (all committed; build+clippy+conservation+determinism green throughout)
RUNTIME (D-107): ~2.45x via Science-engine parallelization (Technology stays serial — intentional intra-step
  `arms` resource contention, can't parallelize byte-identically). + 4 byte-identical compute/alloc fixes
  (depth_walk memoize/hoist, zero-alloc longest_chains, inactive-(cell,civ) skip).
EVERY-WORLD-CIV CHAIN:
- AC-CIV-01 HABITABLE (D-106): civ_rich luminosity_spread=0.10 -> 0 Frozen/Boiled. DONE.
- AC-CIV-02 LIFE (M76-ABIOGENESIS done): abiogenesis_rate 1.2e-6->1e-1 -> LifeOnset=1.0, Dead=0, 8/8 civ-bearing.
- CULTURE/RELIGION: verified working (varied worldviews/dogmatism/religions). No fix needed.
- TERRITORY (D-110): civ_collapse_resource_gpp_scale 100->500 -> civs SEED influence (home_resource clears surplus).
- TECH MECHANISM (D-111/D-112): genesis_resource_charge (biomass-direct, civ_rich=0.5) -> tools CAN realize.
ENGINE DEPTH AUDIT (D-113, ALL DONE): SCIENCE depth-1 confirmation (entrenchment-bonus, non-vacuity preserved),
  LIFE trophic+traits, STAR Milankovitch, INTERIOR per-cell dynamo, CLIMATE tide-lock/ozone/ice-load,
  FIGURE-ARCS archetypes, BEATS-EMIT (oxygenation/contact-peace/knowledge-confirmed-overturned),
  PROJ-KNOWLEDGE-GRAPH (topology projected), DIFFERENTIATION (new conserved Silicate invariant, felsic flux).
PERF DISCIPLINE: caught+fixed a reintroduced memo-rebuild regression (producer_entrenchment: 183->28 s/world);
  LEARNINGS has the anti-pattern rule.

## ★ SCHEMA / KEY STATE (current)
- constants CURRENT_SCHEMA_VERSION = **20** (levers added this session: genesis_resource_charge,
  milankovitch_amplitude, tide_lock_strength, differentiation_rate — each OD-7-neutral 0.0 in provisional,
  ON in civ_rich; provisional/Default stay byte-identical).
- feed_schema_version = **5** (PROJ-KNOWLEDGE-GRAPH topology fields; NF-6 re-render axis only).
- conserved Invariants now **10** (added Silicate). HEADER_SCHEMA_VERSION unchanged.
- Decisions thru **D-113**. Learnings updated. NO GitHub CI (D-053).

## ★ KNOWN OPEN / RISKS
- Tools still LOW on most seeds (resource-capped) — M76-CIV resource tuning is the next lever (NEXT-ACTION 1).
- DEPTH-CLIMATE deferred the CONSERVED sea-level<->solvent paired transfer (shipped the non-conserved ice-load
  accumulator; the conserved version risks NF-2 — a follow-up).
- DIFFERENTIATION: feasibility STATIC ledger left at 9 axes (a SilicateArmSum static axis is an optional
  follow-up); runtime NF-2 fully enforced by the generic closure loop.
- civ_rich census is ~28-45 s/world (gate-class). Per-wave: SMALL corpus (N=4-8); full N=64 at the milestone gate.

## ★ INFRA / PROCESS (carry forward)
- cargo is ORCHESTRATOR-ONLY (subagents are sandbox-denied) — the orchestrator runs ALL gates + profiles.
- PROFILE-FIRST + re-time after any per-step/graph change (a graph-memo regression cost 4.4x once).
- COLLISION HAZARDS (serialize edits): crates/world/src/state.rs, crates/world/src/event.rs,
  crates/edge/src/projection.rs, crates/constants/src/lib.rs. Disjoint-file tasks CAN run parallel agents.
- Helper: `python3 build/_setstatus.py <TASK> <status>` flips BACKLOG.json. Cargo at ~/.cargo/bin (1.94.1).
