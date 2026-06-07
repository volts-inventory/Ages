# M5-PLAN — Milestone 5 (Phase P3: Belief / Civilizations / Technology / Knowledge)

> **Status: PLANNING ARTIFACT (Architect pass).** The verified, honestly-scoped P3 plan — the
> dependency-ordered task graph + the frozen P3 interface contracts the orchestrator executes
> wave-by-wave under the fresh-implementer → fresh-critic loop. It does NOT implement engine logic.
> Grounded in `build/SPEC.md` (AC-P3-01..05, §4 engines 8 Belief / 9 Civilizations / 10 Technology /
> 11 Knowledge, OQ-3), `build/ARCHITECTURE.md` (§3 frozen P0 contracts + §4 P1 amendments — the
> `Engine::advance(ctx, prev, next, arms, sched, evs)` + `propose_fluxes` shape, the per-invariant
> closure registry D-015, fixed-capacity arenas NF-3), `build/LEARNINGS.md` (read in full — determinism
> §B, conservation §C, the single mortality field, the knowledge-graph reuse §J, the engine-host
> contract §G, the live-smoke discriminator §J), and the existing accepted code in `crates/**`. Read it
> WITH `build/P1-PLAN.md` (template) and `crates/engines/src/{senses_minds,science,life}.rs` (the exact
> engine shape engines 8–11 follow).

---

## 0. What M5 IS (confirmed against SPEC §4 + AC-P3-*)

M5 = the four social-layer engines on top of the accepted P0/P1/P2 substrate:

| Conceptual engine | Register `const ID` | Tier | Job (SPEC §4 P3) |
|---|---|---|---|
| **8 Belief** | **9** | Fast | Worldview prior + entertainment floor; religion; dogmatism; cultural distance; belief→behavior disposition (bounded, NON-Lamarckian birth-inflow multiplier — EX-ANTH standard) |
| **9 Civilizations** | **10** | Fast | Surplus-triggered influence flux; institutions/cohesion/complexity; trade-vs-war + realized conservative trade flux; **social-mortality terms into Life's one mortality field**; collapse (incl. resource-exhaustion) + succession; figures-cast promotion |
| **10 Technology** | **11** | Fast | **Capability = subgraph × manipulator × resources**; experiments (small conserved perturbation); knowledge→survival; conservative back-action (draw-down / emissions / land-use) |
| **11 Knowledge** | **12** | Fast | Inheritance deposit at collapse; two decoupled thresholds (mythologize = breadth×severity; corrupt = infrastructure-dependence); myth re-enters successor worldview; cross-age inherited "unease" |

The headline P3 gates:

| AC | What it tests | M5 owner |
|---|---|---|
| **AC-P3-01** | Population global-sum **closes with social deaths entered ONLY as named terms in Life's one mortality field — no private death ledger** | P3-CIV-LIFE-MORTALITY (the interface contract) + P3-CIV + P3-CONSERVE-HARNESS |
| **AC-P3-02** | Multi-civ resolution **invariant to nothing but the stable civ index + stable cell order** | P3-CIV + P3-DETERMINISM-HARNESS |
| **AC-P3-03** | Technology capability appears **only where (subgraph × manipulator × resources) coincide** — a world lacking a foundation takes a **different road**, not the same rungs late | P3-TECH + P3-ANTICHAIN-ORACLE |
| **AC-P3-04** | **Road-incomparability antichain**: terminal-capability sets pairwise no-dominance / non-subset, ≥ k clusters with `k ≥ k_floor(N_foundations)` | P3-ANTICHAIN-ORACLE (ensemble) |
| **AC-P3-05** | Inheritance partition is a **deterministic function of collapse-time state**, and **myth re-enters the successor worldview** | P3-KNOWLEDGE (couples Knowledge↔Belief across the collapse/succession boundary) + P3-INTEGRATION |

**Deferred / NOT claimed in M5 (honest scope, D-001):** the calibrated `N_foundations` / `k_floor`
census constants (OQ-3) are P5 — AC-P3-04 grades the antichain PROPERTY against whatever foundation
menu the provisional table carries, not a fixed list; the M5 antichain oracle proves the property is
ACHIEVABLE and the grader is correct, with `k_floor` read symbolically from a provisional constant. The
full per-path parity census (AC-P5-03 includes the antichain) is P5. Tellings of any P3 record field are
P4 (M6).

---

## 1. Wave grouping + task list (one line each)

Dependency-ordered. A wave starts only after the prior wave's tasks are accepted. Tasks within a wave
run in parallel ONLY where `parallel_safe` AND `files_owned` are disjoint. IDs match `build/BACKLOG.json`.

### Wave 0 — shared schema/state/constants foundation (single-owner, BLOCKS everything)
- **P3-SCHEMA** — land EVERY shared cross-cutting edit FIRST, as ONE single-owner task: the new
  fixed-capacity WorldState arenas + per-cell/per-civ SoA fields for belief/civ/tech/knowledge state
  (NF-3 int-indexed bounds), the P3 caps appended to `ConstantsTable::GrowthCaps` (the atomic 5-part
  byte-layout edit + schema-version bump), the `FigureState` payload growth, any new `Event`/`BeatKind`
  variants, and the engine module pre-declaration + `pub use` stubs in `crates/engines/src/lib.rs`. This
  is the COLLISION-HAZARD wave — after it, the four engine tasks edit only their own module file.

### Wave 1 — interface contracts (single-owner each; unblock the engines)
- **P3-CIV-LIFE-MORTALITY** — the Civilizations↔Life social-mortality interface contract (AC-P3-01): a
  named social-mortality TERM channel that routes through Life's SINGLE `mortality` field + the
  `transfer_population` Population sink, with NO private civ death ledger. Lands the contract (a SoA
  `social_mortality` term array Civ writes and Life reads/integrates, OR a `propose_fluxes`-style named
  term) + the `propose_fluxes` admissibility wiring so social deaths shrink the step like any mortality.
  Touches `life.rs` + the world SoA — single-owner, serialized before P3-CIV and P3-LIFE-AMEND.
- **P3-LIFE-AMEND** — the minimal, single-owner amendment to `life.rs` so Life READS the social-mortality
  named terms (from P3-CIV-LIFE-MORTALITY's channel) and integrates them through its existing one
  mortality field + `transfer_population`, preserving Population closure (AC-P1-01 stays green). Kept
  SEPARATE from P3-CIV-LIFE-MORTALITY only if the contract task lands the world-side field and this lands
  the life.rs read; the orchestrator MAY merge them (see §4 OQ-P3-A).

### Wave 2 — the four engine impls (parallel where file-disjoint)
- **P3-BELIEF** — Engine 8 (register ID 9, Fast). Worldview prior + entertainment floor; religion;
  dogmatism; cultural distance; belief→behavior disposition. Reads minds/knowledge descriptors; writes
  belief SoA; the bounded birth-inflow multiplier is a `propose_fluxes`/driver, NOT a heritable-trait
  write (EX-ANTH NON-Lamarckian standard). Owns `crates/engines/src/belief.rs`.
- **P3-CIV** — Engine 9 (register ID 10, Fast). Surplus-triggered influence flux; institutions/cohesion;
  trade/war + realized conservative cross-civ trade flux (paired transfer, global sum closes); collapse +
  succession; figures-cast promotion (`PromotionDeferred` on full). Emits social-mortality named terms
  through the P3-CIV-LIFE-MORTALITY channel (NOT a private ledger). Owns `crates/engines/src/civilizations.rs`.
- **P3-TECH** — Engine 10 (register ID 11, Fast). Capability = subgraph × manipulator × resources;
  experiments (small conserved perturbation via paired transfer); back-action (conservative draw-down /
  emissions / land-use). Reads the knowledge subgraph (`next.knowledge`) + minds manipulator capability +
  resource arms; writes tech-capability SoA. Owns `crates/engines/src/technology.rs`.
- **P3-KNOWLEDGE** — Engine 11 (register ID 12, Fast). Inheritance deposit at collapse; mythologize
  (breadth×severity) + corrupt (infrastructure-dependence) decoupled thresholds; myth re-enters successor
  worldview; cross-age unease. Reuses `crates/science` graph ops over `next.knowledge` (the frozen arena,
  do NOT define a parallel one). Couples to Belief (myth→worldview) across the collapse/succession
  boundary. Owns `crates/engines/src/knowledge.rs`.

### Wave 3 — oracle + verification harness arms (parallel where dir-disjoint)
- **P3-ANTICHAIN-ORACLE** — the ensemble road-incomparability oracle (AC-P3-03/04). Drives a multi-seed
  ensemble of full P3 runs, extracts each world's terminal-capability set, and GRADES the antichain
  property: pairwise no-dominance / non-subset, ≥ k clusters with `k ≥ k_floor(N_foundations)` read
  symbolically from a provisional constant. New harness dir `harness/oracle` arm or `harness/antichain`.
- **P3-DETERMINISM-HARNESS** — AC-P3-02 multi-civ determinism arm: same seed → byte-identical multi-civ
  record; invariant to nothing but stable civ index + stable cell order (a civ-index permutation / cell
  reorder oracle that must NOT change the canonical-order result). New arm in `harness/determinism`.
- **P3-CONSERVE-HARNESS** — AC-P3-01 + conservation closure under the full P3 set: social deaths close
  the Population global sum as named terms (no off-book), trade flux closes cross-civ, tech back-action
  closes its resource arms. New arm in `harness/conservation`.

### Wave 4 — live multi-engine integration
- **P3-INTEGRATION** — the live engines-1..12 smoke (AC-P3-05 end-to-end + AC-P3-02 + closure + caps):
  assemble `full_life_set + senses_minds + science + belief + civ + tech + knowledge`, drive a hand-seeded
  multi-civ world, assert determinism + conservation closure + cap respect, and assert the collapse→
  inheritance→myth-re-enters-successor-worldview boundary (AC-P3-05). New harness arms (own files for
  parallel-safety) in `harness/determinism` + `harness/conservation`.

---

## 2. Engine → register-ID → tier → reads / owned writes / fluxes / events / arenas / DrawAddr — FROZEN for M5

> **CRITICAL — register-ID disambiguation (mirrors D-020/D-033).** Register slots 1..=8 are TAKEN:
> 1 Star, 2 Interior, 3 Climate, 4 Geology-deep, 5 Geology-surface, 6 Life, 7 Senses/Minds, 8 Science.
> So the CONCEPTUAL P3 engines 8/9/10/11 take REGISTER ids **9/10/11/12** (the same +1 conceptual→register
> offset the dual-tier Geology introduced, D-033 — every post-Geology engine is offset by one). This
> EXACTLY fills the frozen `1..=12` budget; `EngineSet::register` enforces uniqueness and the `1..=12`
> range. Each engine's module mirrors `science.rs`: a `const <ENGINE>_REGISTER_ID: u8 = <n>` single source
> of truth used BOTH as `const ID` and as the `DrawAddr.engine_id` (a divergence is a determinism footgun).
> **This needs orchestrator confirmation (OQ-P3-B) — there is no slot left for a 13th engine (Record =
> engine 12 conceptually is the EDGE/record projection, not a registered kernel `Engine`); confirm the
> Record "engine 12" is NOT a registered host engine before consuming register slot 12 for Knowledge.**

All conserved moves MUST be PRIVATE + transfer-mediated (D-011 / AC-P0-06): any new conserved arm is a
PRIVATE WorldState array reached only via the `Reservoirs` registry (paired `transfer`/`transfer_arm`/
`transfer_population`), never a `pub Vec<Stock>`. Non-conserved belief/civ/tech descriptors are plain
`pub Vec<_>`/enum SoA growth (single-owner P3-SCHEMA edit). Knowledge state reuses the NON-conserved
`pub knowledge` arena — no transfer.

| Engine | Reg ID | Tier | READS (from `prev`/`ctx`/`next.knowledge`) | OWNED `next` writes | Conserved fluxes MOVED (paired) | Events emitted | New arenas/SoA (P3-SCHEMA) | DrawAddr purpose-tags |
|---|---|---|---|---|---|---|---|---|
| **Belief** | 9 | Fast | minds (`mind_type`, descriptors), `next.knowledge` (published worldview-relevant nodes), prev belief SoA | belief SoA: per-(cell,civ) worldview vector / dogmatism / cultural-distance / religion descriptors | NONE directly conserved; the pronatal/ascetic disposition is a BOUNDED birth-inflow multiplier reported as a DRIVER/`propose_fluxes`, NEVER a heritable-trait or off-book Population write | `Beat` on a worldview/religion emergence | per-(cell,civ) belief descriptor arena/SoA (NF-3 fixed-width, like `SenseModalitySet`) | `BELIEF_WORLDVIEW`, `BELIEF_DOGMA`, `BELIEF_DISPOSITION` |
| **Civilizations** | 10 | Fast | population (`lineage_population` via `arms`), surplus/resource arms (read-only), belief disposition, prev civ SoA, `figures` | civ SoA: institutions/cohesion/complexity/influence; collapse/succession state; figures-cast `Live`/`Retired` | **influence flux** + **realized cross-civ trade flux** = conservative paired `transfer_arm` (global sum closes); **social-mortality named terms** routed into Life's mortality field + `transfer_population` Population sink (AC-P3-01 — NO private ledger); displacement = conserved cell-to-cell `transfer_population` | `Beat` on collapse/succession; `PromotionDeferred { civ }` on a full figures cast | per-civ civ-state SoA (NF-3 int-indexed); `FigureState` payload growth | `CIV_INFLUENCE`, `CIV_TRADE_WAR`, `CIV_COLLAPSE`, `CIV_SUCCESSION`, `CIV_PROMOTION`, `CIV_SOCIAL_MORTALITY` |
| **Technology** | 11 | Fast | `next.knowledge` (the confirmed subgraph — `graph::*` live-node queries), minds `manipulator_capability`, resource arms (read-only), prev tech SoA | tech SoA: per-(cell,civ) realized-capability set (a fixed-width bitset / bounded vector over the versioned capability basis) | **experiments** = small conserved perturbation (paired `transfer_arm`); **back-action** = conservative draw-down/emissions/land-use on the named resource arms (Carbon/Redox/Volatile/Phosphorus) — all paired, global sum closes | `Beat` on a capability emergence (the rung) | per-(cell,civ) tech-capability arena/SoA (NF-3 fixed-width) | `TECH_CAPABILITY`, `TECH_EXPERIMENT`, `TECH_BACKACTION` |
| **Knowledge** | 12 | Fast | collapse-time committed state (civ collapse flags + `next.knowledge` + belief worldview), prev knowledge-inheritance SoA | inheritance/myth SoA: per-(cell,civ) inheritance partition + myth/folklore descriptors + cross-age "unease"; writes the myth term Belief re-reads next succession | NONE conserved (knowledge is non-conserved; mutates `next.knowledge` + the inheritance SoA only — NO `arms.transfer_*`) | `Beat` on a mythologize / corrupt threshold crossing | per-(cell,civ) inheritance/myth SoA + reuse `pub knowledge` arena (NF-3) | `KNOW_INHERIT`, `KNOW_MYTHOLOGIZE`, `KNOW_CORRUPT` |

**Ownership rule (single-writer, AC-P0-06 + D-011/D-018):** each conserved arm is moved by exactly one
engine. Civilizations OWNS the influence/trade/social-mortality moves; Technology OWNS the experiment/
back-action moves on the resource arms (it READS them; the SINGLE WRITER per arm rule means Tech's
back-action arm is a DISTINCT arm or Tech is the sole writer of the draw-down leg — fix the exact arm map
in P3-SCHEMA so no arm has two writers). Belief and Knowledge move NO conserved quantity.

**DrawAddr discipline (AC-P0-04 / NF-1):** every engine's draws use `engine_id == <ENGINE>_REGISTER_ID`,
`cell_index`, `civ_index`, and a per-engine `purpose_tag` from a small FROZEN enum local to that engine's
module (NOT a shared crate — preserves perturbation independence). `macro_tick`/`sub_step_coord` come
from `StepCtx` (D-014). All four engines are Fast (per fine sub-step, after intermediate engines).

---

## 3. The shared P3 substrate the schema wave lands (P3-SCHEMA) — collision-hazard, single-owner

P3-SCHEMA is the ONLY task that touches the cross-cutting registries. It lands, atomically:

1. **New fixed-capacity WorldState arenas + SoA fields** (NF-3, int-indexed, bounded — mirror the
   `SenseModalitySet`/`KnowledgeArena` discipline; ceilings are array bounds, not counters): the belief,
   civ-state, tech-capability, and inheritance/myth descriptor stores, plus the `social_mortality` named-
   term field (the AC-P3-01 carrier). Sized in `with_dims(n_cells, n_civ)` (per-civ arrays now actually
   populated — Civilizations seeds `n_civ > 0`). All genesis-defaulted so the accepted P0/P1/P2 byte-
   identity tests stay byte-identical (the D-016 genesis-default discipline — these are WorldState-internal,
   NOT emitted to the P2 feed). AUDIT: any conserved arm added here is PRIVATE + transfer-only; run the
   `grep every Stock / pub &mut-to-quantity` whole-state audit (LEARNINGS §C — this took three rounds in P0).
2. **P3 caps appended to `ConstantsTable::GrowthCaps`** — the atomic 5-part byte-layout edit (append after
   the last field, NEVER reorder; update `provisional()`, `canonical_bytes` append, `decode_canonical`
   mirror, the byte-LENGTH assert + `CURRENT_SCHEMA_VERSION 2 → 3`). Caps: belief-descriptor width, civ
   ceiling (per-civ + global, an array bound), tech-capability basis width, myth/inheritance width, and
   the `k_floor` / `N_foundations` SYMBOLIC census constants AC-P3-04 reads (provisional, P5-calibrated —
   OQ-3). `constants_content_fp` moves (the reproduce axis only; draw/feed schema untouched — NF-6).
3. **`FigureState` payload growth** for the Civilizations figures cast (it is a P3 placeholder today).
4. **New `Event`/`BeatKind` variants** if collapse/succession/promotion/mythologize need them (else reuse
   `Beat`/`PromotionDeferred`/`Diagnostic`). `event.rs` is a collision hazard — single-owner here.
5. **Engine module pre-declaration + `pub use` stubs** in `crates/engines/src/lib.rs`: `mod belief;
   mod civilizations; mod technology; mod knowledge;` + doc-only compiling stubs, and the `ages-engines`
   `Cargo.toml` dep on `ages-science` (already present) — so each Wave-2 engine task edits ONLY its module
   file (rustfmt owns the alphabetical `pub mod` order — do NOT hand-order; LEARNINGS §D).

This is why P3-SCHEMA is `parallel_safe: false` and BLOCKS all of Wave 1+. The exact ARM-OWNERSHIP MAP
(which engine writes which conserved arm leg) is FROZEN in this plan's §2 table and recorded by P3-SCHEMA
as the single-writer contract (D-018 analogue) so Civ/Tech never co-write an arm.

---

## 4. Risk register + honest-scope deferrals (D-001) + open questions

### Highest-risk tasks
1. **P3-CIV — HIGHEST RISK.** It owns the most conserved moves (influence, trade, social-mortality,
   displacement), the multi-civ determinism contract (AC-P3-02 — the resolution must be invariant to
   nothing but stable civ index + cell order, i.e. blend/resolve in CANONICAL order, never HashMap/
   registration order — LEARNINGS §B/§I), AND the AC-P3-01 social-death-into-Life coupling. A private
   death ledger is the single most likely AC-P3-01 violation. Mitigation: land P3-CIV-LIFE-MORTALITY
   FIRST as a frozen contract; grade closure in P3-CONSERVE-HARNESS; grade the civ-permutation invariance
   in P3-DETERMINISM-HARNESS.
2. **P3-TECH + P3-ANTICHAIN-ORACLE — HIGH RISK.** AC-P3-03/04 (capability ONLY where subgraph × manipulator
   × resources coincide; the road-incomparability antichain ≥ k clusters) is the hardest PROPERTY to make
   GENUINELY achievable pre-calibration. The antichain grader must be a real ensemble oracle (pairwise
   no-dominance / non-subset clustering) with `k_floor` read symbolically (OQ-3 deferred). Mitigation:
   build the ORACLE + grader against PLANTED capability sets first (prove the grader catches a dominated/
   subset set), THEN drive the real ensemble; the property — not a fixed foundation list — is graded.
3. **P3-KNOWLEDGE + AC-P3-05 — HIGH RISK on the cross-boundary coupling.** The inheritance partition must
   be a DETERMINISTIC function of collapse-time state, and myth must RE-ENTER the successor worldview —
   coupling Knowledge↔Belief across a collapse/succession boundary (a cross-engine, cross-tick handshake).
   Mitigation: freeze the myth→worldview re-entry field in P3-SCHEMA; prove the partition determinism in
   isolation; assert the full boundary in P3-INTEGRATION.

### Genuinely achievable in this M5 run
- AC-P3-01, AC-P3-02, AC-P3-03, AC-P3-04 (property, symbolic `k_floor`), AC-P3-05. All depend only on the
  P3 engines + the accepted P0/P1/P2 substrate + the antichain/determinism/conservation harness arms.

### Deferred (NOT claimed in M5)
- **`N_foundations` / `k_floor` numeric calibration (OQ-3)** → P5. M5 reads them symbolically; AC-P3-04
  grades the PROPERTY, not a fixed list.
- **The full per-path parity census including the antichain (AC-P5-03)** → P5.
- **Tellings of P3 record fields (archetype labels, history of collapses/myths)** → P4 (M6).

### Open questions for the orchestrator (no defensible default)
- **OQ-P3-A:** Merge P3-CIV-LIFE-MORTALITY and P3-LIFE-AMEND into ONE task, or keep them split? Split keeps
  the world-side field-landing separate from the `life.rs` read-amendment (cleaner ownership of `life.rs`),
  but both touch the social-mortality contract. Proposed default: keep SPLIT (P3-CIV-LIFE-MORTALITY lands
  the world SoA `social_mortality` field + the named-term contract + `propose_fluxes` admissibility wiring;
  P3-LIFE-AMEND edits ONLY `life.rs` to read+integrate the terms). Confirm at dispatch.
- **OQ-P3-B (CRITICAL — register slot 12):** Confirm the conceptual "engine 12 Record" is NOT a registered
  host `Engine` (it is the edge/record projection, ARCHITECTURE §7 `ages-record`/`ages-edge`), so register
  slot 12 is FREE for Knowledge. If Record IS ever a registered engine, the `1..=12` budget overflows and
  `EngineSet::register` must be widened — a frozen-contract change. Do NOT guess; the plan ASSUMES Record
  is not a registered kernel engine (consistent with §7 DAG: record/edge are downstream of the host).
- **OQ-P3-C:** Are belief/civ/tech state per-(cell,civ) or per-civ (global)? SPEC §3.2 says "per-civ arrays
  keyed by stable civ index" for civ state but worldview blends "in canonical cell order" (per-cell-civ).
  Proposed default: civ institutions/cohesion = per-civ; belief worldview / tech capability = per-(cell,civ)
  (sized `n_cells * n_civ`, like `knowledge`). Confirm the exact arena keying in P3-SCHEMA.

---

## 5. Acceptance mapping (per task → AC-P3-*)

| Task | AC-P3-* satisfied / advanced |
|---|---|
| P3-SCHEMA | (foundation — no AC; enables all) |
| P3-CIV-LIFE-MORTALITY | AC-P3-01 (the named-term contract, no private ledger) |
| P3-LIFE-AMEND | AC-P3-01 (Life integrates the named terms through its one mortality field; AC-P1-01 stays green) |
| P3-BELIEF | (advances AC-P3-05 — provides the worldview myth re-enters; no standalone AC) |
| P3-CIV | AC-P3-01, AC-P3-02 |
| P3-TECH | AC-P3-03 |
| P3-KNOWLEDGE | AC-P3-05 |
| P3-ANTICHAIN-ORACLE | AC-P3-03, AC-P3-04 |
| P3-DETERMINISM-HARNESS | AC-P3-02 |
| P3-CONSERVE-HARNESS | AC-P3-01 |
| P3-INTEGRATION | AC-P3-02, AC-P3-05 (+ live closure/caps under engines 1..12) |

## 6. Required experts per task (implementer + a DIFFERENT same-domain critic)

| Task | required_experts |
|---|---|
| P3-SCHEMA | EX-RUST, EX-CONS, EX-POL, EX-ANTH, EX-TECH (the schema must satisfy every domain's state needs at once) |
| P3-CIV-LIFE-MORTALITY | EX-POL, EX-CONS, EX-BIO, EX-RUST, EX-TEST |
| P3-LIFE-AMEND | EX-BIO, EX-CONS, EX-POL, EX-TEST |
| P3-BELIEF | EX-ANTH, EX-RUST, EX-TEST |
| P3-CIV | EX-POL, EX-CONS, EX-RUST, EX-TEST |
| P3-TECH | EX-TECH, EX-CONS, EX-RUST, EX-TEST |
| P3-KNOWLEDGE | EX-TECH, EX-ANTH, EX-EPI, EX-RUST, EX-TEST |
| P3-ANTICHAIN-ORACLE | EX-TECH, EX-CAL, EX-TEST |
| P3-DETERMINISM-HARNESS | EX-POL, EX-TEST, EX-NUM |
| P3-CONSERVE-HARNESS | EX-CONS, EX-POL, EX-TEST |
| P3-INTEGRATION | EX-TEST, EX-RUST, EX-CONS, EX-ANTH |

*End of M5-PLAN.md. Implementers build against ARCHITECTURE §3 (FROZEN) as amended by §4, plus this
plan's §2 per-engine contract table + §3 shared-substrate map. All decisions trace to SPEC.md,
DECISIONS.md, and LEARNINGS.md.*
