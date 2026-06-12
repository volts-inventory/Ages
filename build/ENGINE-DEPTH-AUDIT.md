# Engine depth audit — does each engine work to the docs' intended depth? (2026-06-10, user-requested)

Parallel 4-agent audit comparing SPEC §4 + REQUIREMENTS.md intent vs actual engine output + projection.

## WORKING to intended depth (no major logic gap; some constants PROVISIONAL/uncalibrated)
- **Geology (4)**: C/N/O2 redox loops, weathering(temp/area), nutrient recycle, volatile delivery, depletion-terminal, cross-tier accrual — all compute + commit paired/conserved. Gap: constants uncalibrated (P5).
- **Senses & Minds (6)**: 6 sense modalities gate on signal; manipulator [0,1] (may be absent); all THREE mind types (solitary/hive/diffuse) reachable via independent draws (no funneling); body size/plan/tempo. WORKING.
- **Belief (8)**: worldview vectors VARY, religion crystallizes, dogmatism entrenches+drains, cultural distance, inherited-myth + cross-age unease loop. DEPTH-1+. WORKING.
- **Civilizations (9)**: territory (FIXED, D-110 scale 100->500), trade(knowledge-node transfer)+war, multi-pressure collapse (severity/survivor/pressure/pop), succession+myth-inherit, social-mortality contract, standing-relations. DEPTH-1+. (Notable-figure ARCS skeletal — census only, no role/archetype labels.)
- **Record/NDJSON (12 record layer)**: sparse event+keyframe, header-leading, split-version gate, one-projection. Complete + correct.

## DEPTH GAPS (shallow / stubbed / not-projected) — the real work
1. **SCIENCE (7) — CRITICAL (the tech-tree root)**: depth-1 derived/co-periodic knowledge RARELY confirms. ROOT: `score_coperiodic` (crates/science/src/search.rs:571) scores a depth-1 co-periodic from phase-lock support ALONE, then OCCAM penalty (-1 for binary) drops weak phase-lock (2-3) below SUPPORT_FLOOR (3). Real climate fields (insolation->temp lag/damp) rarely phase-lock -> grid mass scatters off the diagonal -> depth-1 never confirms -> civs stuck at depth-0 -> only ~12 of 32 capability bits reachable. FIX (recommended): reweight score_coperiodic so a co-periodic atop a CONFIRMED, entrenched base INHERITS some of that confidence (convergent on stable civs), not from phase-lock alone. (Mirrors real science: discover the orbit, THEN detect waves on it.) Do NOT just lower the floor (breaks AC-P2-07 non-vacuity).
2. **TECHNOLOGY (10) — tied to Science**: realization logic + back-action WORK; depth-tree reachability shallow because knowledge is depth-0-only (~12/32 bits) + resource arms (genesis-endowment fix in place). Unlocks once Science depth-1 lands.
3. **LIFE (5) — MAJOR**: (a) TROPHIC levels never written — `LineageSlot::trophic` defaults 0 for all -> no herbivore/consumer tiers -> no trophic web (field exists, no engine assigns it). (b) TRAIT evolution FROZEN — traits are read-only genesis distribution; no selection/mutation writes. Demography/disease-oscillator/speciation(once-per-cohort)/extinction WORK.
4. **STAR (1) — MAJOR**: Milankovitch oscillator MISSING — orbital_phase is a constant-rate counter; no eccentricity/obliquity/precession envelope -> no deterministic glacial-interglacial pacing (climate gets per-firing noise instead).
5. **INTERIOR (2) — MAJOR**: (a) dynamo is a GLOBAL On/Off scalar, not a per-cell field (blocks magnetoreception + per-cell radiation shield). (b) DIFFERENTIATION entirely absent — no felsic flux, no crustal budget, no link to continental growth.
6. **CLIMATE (3) — MAJOR**: sea-level is a diagnostic hump (NOT a conserved paired transfer to the solvent budget); no glacio-isostatic rebound accumulator; tide-lock UNIMPLEMENTED; radiation dose shallow (pressure-shield only, no per-cell ozone column, no per-cell dynamo shield).
7. **KNOWLEDGE/TELLINGS (11) — projection/narrative gaps**: knowledge-graph TOPOLOGY (edges/derived/band/sign) computed every step but NEVER projected (= PROJ-KNOWLEDGE-GRAPH task); narrative BEATS mostly absent (only CIV_WAR_BEAT fires; oxygenation/contact/peace/standing-relations-change have no emitter = BEATS-EMIT task); notable-figure ARCS unrendered (census only); maps draw 2 of ~10 scalar layers.

## PRIORITY for "rich, deep, developing civilizations" (user goal)
P1 SCIENCE depth-1 (score_coperiodic reweight) -> unlocks the deep tech tree (way more tools) + TECHNOLOGY richness.
P2 LIFE trophic webs + trait evolution -> a genuinely deep biosphere.
P3 STAR Milankovitch / INTERIOR dynamo+differentiation / CLIMATE sea-level+tide-lock -> physical depth (glacial cycles, magnetosphere).
P4 KNOWLEDGE/TELLINGS projection (PROJ-KNOWLEDGE-GRAPH) + BEATS-EMIT + figure arcs -> make the richness VISIBLE.
