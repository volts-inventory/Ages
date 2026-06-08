# M7 / P5 — Outcome-census calibration + acceptance — PLANNER decomposition

> Author: fresh PLANNER pass (2026-06-08). Governs the M7 milestone. Decomposes SPEC §6 **AC-P5-01..07**
> + **NF-8** into a dependency-ordered, collision-safe task graph and writes it to BACKLOG. This is a
> PLAN, not feature code. All paths absolute-relative to `/home/user/Ages_V2`.
>
> Reading trail: `build/{LEARNINGS,SPEC,ARCHITECTURE,AUDIT,DECISIONS,EXPERTS}.md`,
> `crates/feasibility/src/{ledger,solver,driver,stubs}.rs`, `crates/classifier/src/lib.rs`,
> `crates/constants/src/lib.rs`, `crates/world/src/event.rs`, `harness/{oracle,feasibility}/`,
> `build/BACKLOG.json`. Every file path / type / line anchor below was verified in source.

---

## 1. Re-derived P5 intent (faithful restatement + flagged gaps)

P5 is the design's **terminal simulation phase** (SPEC.md:134-135; phase ladder D-061). It is a
**build-time** activity, never a per-run knob, with **no runtime randomness** (EXPERTS EX-CAL). Its job:

1. **Outcome-census fit over the REAL gate chain.** Run a frozen seed corpus through the *production*
   12-engine chain (`full_p3_set`, the same one `ages run` now drives — LEARNINGS §L/L242, D-036),
   classify each run's outcome, and tally the realized distribution of outcome classes + per-extreme
   rarities. This is the census. (SPEC.md:23-24 "the full outcome range stays reachable… the spectacular
   extremes each occur at an honest, calibrated rate"; SPEC.md:57, 153; REQUIREMENTS "Keep the full range
   reachable" ~L2760-2789, cited in AUDIT M3 header.)
2. **Freeze versioned calibration constants** against that corpus. The PROVISIONAL placeholders in
   `ConstantsTable` (`gate_bands: [GateBand; N_GATE_BANDS=4]` constants/src/lib.rs:182-183;
   `caps.k_floor`/`caps.n_foundations` lib.rs:126-133; ε_depletion/step-floor/hysteresis lib.rs:190-198)
   — every one marked "frozen at P5" (lib.rs:18, :41, :81, :108, :130, :148, :181) — get their calibrated
   values committed, and the `constants_content_fp` (the canonical-`canonical_bytes` hash, lib.rs:212-248)
   moves once, deliberately, exactly as the M4/M5 schema bumps did (lib.rs:217-248).
3. **Standing acceptance test** (NF-8, SPEC.md:153; AC-P5-07): a first-class harness that re-runs the
   frozen corpus and asserts the census stays inside every band + meets every floor with margin. Any
   later constant change must re-pass it (AC-P5-07).

The seven acceptance criteria (SPEC.md:219-226), re-derived:

- **AC-P5-01** realized distribution inside **every** target band (membership, two-sided).
- **AC-P5-02** **every rarity floor met with margin**: intelligence + each named extreme clears
  "≥ once per N seeds" via a **one-sided lower confidence bound** over the standing corpus (M ≫ N),
  under a **family-wise correction** (the ~20–30 expected-count target is *per check after* α-adjustment).
- **AC-P5-03** **per-path parity**: each chemistry, each mind type (solitary/hive/diffuse), each
  foundation **independently** clears its band + floor on its **own coordinate / own band lever** — the
  ensemble cannot pass by funnelling onto one easy route. Folds in the AC-P3-04 road-incomparability
  antichain (already mechanized end-to-end at `harness/oracle/tests/p3_antichain.rs`, AUDIT M5).
- **AC-P5-04** **straddle**: each gate's deciding scalar has non-trivial mass on **both sides** incl.
  the un-Earth-like side (marginal); among survivors past each late gate, non-trivial mass on the
  un-Earth-like side of upstream scalars (conditional/joint) + a **time-to-cross straddle**.
- **AC-P5-05** the **two numbered census checks**: (a) **active OR-path count > 1 per floored gate**;
  (b) **expected alive-time > summed expected gate-crossing time** (with margin) on the favorable
  sub-ensemble.
- **AC-P5-06** the harness reports **"did not converge" vs "feasible region empty"** distinctly (empty
  = design fault, fixed by adding a lever — already structural in the P1.5 solver `Verdict` enum,
  `solver.rs:131`, AUDIT M3 Area 3; P5 re-uses + extends it over the real chain).
- **AC-P5-07** any later constant change **re-passes** against the frozen seed corpus (standing).
- **NF-8** census inside every band + meets every floor with margin (the standing acceptance, == 01+02).

### Flagged ambiguities / conflicts / gaps (→ Open decisions §6)

- **G1 (BLOCKING for a meaningful census): the classifier only emits Dead/Microbial.**
  `crates/classifier/src/lib.rs:104-108` `classify_lifeless_thermal` still returns `OutcomeClass::Dead`
  unconditionally and is documented **"P1-DEFERRED"** — even though `RenderState.map.surface_temp` IS now
  a committed field (`crates/world/src/event.rs:196-197,463`). So `Frozen`/`Boiled` (SPEC §7.1 outcome
  classes) are **never produced**, and `Microbial` lumps biospheric + civilizational + (would-be)
  intelligence into one bucket. **A 4-class-only / 2-class-in-practice classifier cannot express the
  per-extreme bands AC-P5-01/02 grade.** P5 MUST first widen the committed outcome taxonomy (wire the
  thermal split; add the named extremes the rarity floors need — intelligence, plus whichever extremes
  OQ-3/OQ-4 enumerate). This is a real, load-bearing prerequisite task, not polish (→ T1).
- **G2: the census *over the real chain* has no harness yet.** P1.5's solver/ledger
  (`crates/feasibility/`) operate on a **reduced grid + crude P2/P3 stubs + abstract late-gate
  stand-ins** (SPEC.md:137-138, AC-P15-01). P5 needs the census on the **REAL** full chain. The ledger's
  `SourceConst` rows (63 of 71 DoFs, AUDIT M3 Area 1) are *not* build-time-varyable — only the 8 substrate
  `LiveTableField` rows + 5 stub levers actuate. So a genuine P5 *fit* that tunes the real engines'
  behavior is constrained by how few levers reach a run (D-028 inert-lever finding). The honest P5 fit
  tunes the **calibration-table bands themselves + the live substrate levers + the symbolic census
  constants**, and verifies the realized census lands inside them — it does NOT claim to re-tune every
  engine const (→ OD-3, T2/T6).
- **G3: numeric targets are deliberately unfixed (OQ-3/OQ-4/OQ-6).** Band centers/widths, rarity-floor
  `N`, corpus size `M`, family-wise α, `N_foundations`, `k_floor`, the per-extreme list are all
  "versioned P5 constants" (SPEC OQ-3 :262, OQ-4 :263, OQ-6 :265). They must be **chosen and frozen in
  M7** with defensible defaults (→ §6 proposes them; OD-1/OD-2).
- **G4: F-M3-1 / F-M3-2 soft bands.** Several real-P1 feasibility constraints are soft/un-failable at
  P1.5 by design (`lip_catastrophe_rate` band [0,1] full-range, `ledger.rs:1218-1222`; reachability
  `AtLeast` lower-edge-0 bands, `ledger.rs:1314-1331`; `boom_bust_amplitude` `Floor(0.0)`,
  `ledger.rs:1226-1230`). AUDIT F-M3-1/F-M3-2 (lines 147-157) assign their tightening explicitly to P5.
  Folded in as T7/T8.
- **G5: AC-P5-04 conditional/time-to-cross straddle needs per-gate trajectory instrumentation.** The
  census harness must record, per run, **which gates were crossed and when** (a per-run gate-crossing
  log), not just the terminal class — otherwise conditional-straddle and the AC-P5-05(b) alive-time-vs-
  crossing-time check are uncomputable. This is a census-harness data-model requirement (→ T2 owns it).

---

## 2. The M7 task graph (BACKLOG schema objects, dependency-ordered)

> Cross-cutting collision-managed files (single-owner / serialized, never two `parallel_safe:true` tasks
> sharing one): **`crates/constants/src/lib.rs`** (the calibration table + fingerprint — owner: T6 ONLY,
> after every other task that wants new census constants has declared its need to T2/T6),
> **`crates/feasibility/src/ledger.rs`** (owner serialized: T2 → T7 → T8, each appends), the new
> **census-harness module** `harness/census/src/lib.rs` (owner: T2 ONLY; downstream tasks add `tests/`
> files beside it), **`crates/world/src/{header,event}.rs`** + **`crates/edge/src/projection.rs`**
> (planet-card feed files — owner: T9 ONLY; cross-cutting per BACKLOG note), and
> **`crates/classifier/src/lib.rs`** (owner: T1 ONLY). Prefer append-only / codegen patterns (LEARNINGS
> §D pre-declared modules; §G atomic byte-layout edit for the table).

```json
{
  "id": "M7-CLASSIFY-EXTREMES",
  "milestone": "M7",
  "title": "Widen the committed outcome taxonomy: wire the thermal split + add the named census extremes",
  "job_to_be_done": "G1 blocker. crates/classifier/src/lib.rs:104-108 classify_lifeless_thermal still returns OutcomeClass::Dead unconditionally ('P1-DEFERRED'), so Frozen/Boiled are never produced and Microbial conflates biospheric/civilizational/intelligence. P5's per-extreme bands+floors cannot be graded on a 2-class-in-practice classifier. (a) Read the now-committed RenderState.map.surface_temp (event.rs:196-197) in classify_lifeless_thermal and return Frozen/Boiled/Dead against versioned freezing/boiling aggregate thresholds (new ConstantsTable fields, declared to T6). (b) Extend OutcomeClass / add an orthogonal census-tier readout so the named extremes the rarity floors grade (at minimum INTELLIGENCE = a committed Civilizational life signal distinct from microbial; plus any extreme OD-2 enumerates) are each a distinct, classifier-derivable label read from committed record values ONLY (no renderer-side classifier — the classifier crate is the kernel-side reader). Pure/total/deterministic; reads committed values only.",
  "files_owned": ["crates/classifier/src/lib.rs"],
  "dependencies": [],
  "role": "implementer",
  "required_experts": ["EX-REC", "EX-CLIM", "EX-CAL"],
  "parallel_safe": true,
  "acceptance_criteria": [
    "classify_record produces all of Dead/Frozen/Boiled/Microbial on hand-picked records (the Frozen/Boiled branches reachable from committed surface_temp, non-vacuously tested)",
    "a distinct INTELLIGENCE/civilizational census label is derivable from committed values and separable from microbial",
    "classifier remains pure/total/deterministic; reads only committed record values; no panic (NF-7)",
    "thermal thresholds + any new label constants are declared as ConstantsTable fields owned by T6 (placeholder values until T6 freezes them)"
  ],
  "retries_remaining": 3,
  "status": "pending"
}
```

```json
{
  "id": "M7-CENSUS-HARNESS",
  "milestone": "M7",
  "title": "Standing outcome-census harness over the REAL 12-engine chain (the P5 census engine)",
  "job_to_be_done": "Create harness/census (a new publish=false workspace member; ages-world/testonly as a DEV-dep so it can seed a biosphere, LEARNINGS §F/L242 — keep grep -c testonly on ages-cli = 0). src/lib.rs drives the SAME full_p3_set() production chain (D-036) over a frozen seed corpus, projects each committed next_world via RenderState::from_committed (the exact production wire), classifies via ages-classifier (T1's widened taxonomy), and produces a deterministic Census artifact: per-outcome-class counts, per-extreme rarity counts, AND a per-run GATE-CROSSING LOG (which gates crossed + the macro_tick each crossed at + total alive-time) so the straddle/alive-time checks (T4/T5) are computable. Pre-declare the module/data-model so downstream test-tasks (T3/T4/T5) add only their own tests/*.rs file (no lib.rs collision, §D). The corpus seed list + size M is read from a versioned source (declared to T6). Pure, no RNG/clock/threads beyond the kernel's own; byte-identical re-run.",
  "files_owned": ["harness/census/src/lib.rs", "harness/census/Cargo.toml", "Cargo.toml"],
  "dependencies": ["M7-CLASSIFY-EXTREMES"],
  "role": "implementer",
  "required_experts": ["EX-CAL", "EX-TEST"],
  "parallel_safe": false,
  "acceptance_criteria": [
    "harness/census builds as a workspace member; cargo tree -p ages-cli -e features | grep -c testonly == 0 (ages-world/testonly is a DEV-dep only)",
    "Census artifact carries per-class counts + per-extreme rarity counts + per-run gate-crossing log (gate id, crossing macro_tick, alive-time)",
    "the census drives full_p3_set (production chain), classifies via ages-classifier, projects via RenderState::from_committed (the production wire)",
    "re-running the corpus is byte-identical (NF-1); the artifact is deterministic and inspectable (a dump method like Ledger::dump)",
    "non-vacuity: the corpus yields a NON-degenerate spread of outcome classes (not all one bucket)"
  ],
  "retries_remaining": 3,
  "status": "pending"
}
```

```json
{
  "id": "M7-LEDGER-CENSUS-AXES",
  "milestone": "M7",
  "title": "Extend the feasibility ledger with the REAL-census deciding scalars + bands (band+floor membership)",
  "job_to_be_done": "Extend crates/feasibility/src/ledger.rs (append-only — the §G/§E discipline; serialized owner before T7/T8) so the census-relevant axes the P1.5 ledger deferred to P5 become real graded constraints fed by the T2 real-chain census (not the reduced-grid stubs): per-outcome-class target-band constraints (AC-P5-01), per-extreme rarity-FLOOR constraints (AC-P5-02), and per-path-parity constraints (AC-P5-03, each chemistry/mind-type/foundation on its OWN coordinate/own band lever). Add the ScalarSource variants that read the T2 Census artifact (per-class fraction, per-extreme count, per-path band/floor). Keep the Band/Floor/BandSense/Constraint vocabulary already in ledger.rs (Band::center/Band::floor lib.rs:355-365). Re-use the antichain grader (harness/oracle/src/antichain.rs) for the AC-P3-04 tooth of AC-P5-03. Numeric centers/widths/floor-N are PLACEHOLDERS pending T6 freeze; the SHAPES land here.",
  "files_owned": ["crates/feasibility/src/ledger.rs"],
  "dependencies": ["M7-CENSUS-HARNESS"],
  "role": "implementer",
  "required_experts": ["EX-CAL", "EX-TEST"],
  "parallel_safe": false,
  "acceptance_criteria": [
    "ledger carries a target-band constraint per outcome class (AC-P5-01) fed by the T2 census fractions",
    "ledger carries a rarity-floor constraint per named extreme (AC-P5-02) as a Band::floor / one-sided lower bound",
    "ledger carries per-path-parity constraints (AC-P5-03): each chemistry / mind-type / foundation independently, on its own coordinate; the antichain grader is invoked for the AC-P3-04 tooth",
    "each new ScalarSource reads the T2 Census artifact; existing P1.5 ledger tests stay green; new constraints are non-vacuous (an injected out-of-band census FAILS)"
  ],
  "retries_remaining": 3,
  "status": "pending"
}
```

```json
{
  "id": "M7-CONFIDENCE-FAMILYWISE",
  "milestone": "M7",
  "title": "One-sided lower confidence bound + family-wise correction for the rarity floors",
  "job_to_be_done": "AC-P5-02's statistical teeth. In harness/census (its own tests/ file + a pure stats helper module the harness owns, NOT ledger.rs), implement the one-sided lower confidence bound on each per-extreme rarity COUNT over the standing corpus (binomial/Poisson exact lower bound — deterministic, pinned-libm-safe, no RNG) and a FAMILY-WISE correction across the K rarity checks (e.g. Bonferroni/Sidak on α), so the ~20-30 expected-count-after-correction target (SPEC.md:221) is the per-check standard. Assert each extreme's lower confidence bound still clears its floor N under the corrected α with M >> N. Pure, deterministic, total (NF-7).",
  "files_owned": ["harness/census/tests/ac_p5_02_rarity_floors.rs", "harness/census/src/stats.rs"],
  "dependencies": ["M7-LEDGER-CENSUS-AXES", "M7-CONSTANTS-FREEZE"],
  "role": "implementer",
  "required_experts": ["EX-STAT", "EX-CAL"],
  "parallel_safe": true,
  "acceptance_criteria": [
    "a deterministic one-sided lower confidence bound is computed per extreme over the corpus (no RNG, pinned-FP-safe)",
    "a family-wise (multiple-comparison) correction is applied across all rarity checks and is exercised by a test",
    "each named extreme's corrected lower bound clears its floor N with M >> N and margin (AC-P5-02)",
    "non-vacuity: a synthetic corpus with one extreme just under floor FAILS; the helper is pure/total"
  ],
  "retries_remaining": 3,
  "status": "pending"
}
```

```json
{
  "id": "M7-STRADDLE-NUMBERED-CHECKS",
  "milestone": "M7",
  "title": "Straddle (marginal + conditional + time-to-cross) and the two numbered census checks",
  "job_to_be_done": "AC-P5-04 + AC-P5-05. In harness/census/tests, reading the T2 per-run gate-crossing log: (04) assert each gate's deciding scalar has non-trivial mass on BOTH sides incl. the un-Earth-like side (marginal straddle); among survivors past each late gate, non-trivial mass on the un-Earth-like side of upstream scalars (conditional/joint straddle); and a time-to-cross straddle (the crossing macro_tick distribution is non-degenerate). (05a) active OR-path count > 1 per floored gate; (05b) expected alive-time > summed expected gate-crossing time (with margin) on the favorable sub-ensemble. Each check pure/deterministic over the census artifact, with a non-vacuity counterexample.",
  "files_owned": ["harness/census/tests/ac_p5_04_straddle.rs", "harness/census/tests/ac_p5_05_numbered.rs"],
  "dependencies": ["M7-LEDGER-CENSUS-AXES", "M7-CONSTANTS-FREEZE"],
  "role": "implementer",
  "required_experts": ["EX-CAL", "EX-TEST"],
  "parallel_safe": true,
  "acceptance_criteria": [
    "marginal straddle: each gate's deciding scalar carries non-trivial mass on both sides incl. un-Earth-like (AC-P5-04)",
    "conditional/joint straddle among late-gate survivors + a non-degenerate time-to-cross distribution (AC-P5-04)",
    "active OR-path count > 1 per floored gate (AC-P5-05a)",
    "expected alive-time > summed expected gate-crossing time with margin on the favorable sub-ensemble (AC-P5-05b)",
    "each check has a non-vacuity counterexample (a degenerate one-sided / single-path corpus fails)"
  ],
  "retries_remaining": 3,
  "status": "pending"
}
```

```json
{
  "id": "M7-CONSTANTS-FREEZE",
  "milestone": "M7",
  "title": "Freeze the versioned calibration constants + bump the constants-content fingerprint",
  "job_to_be_done": "The single-owner edit to crates/constants/src/lib.rs. Replace the PROVISIONAL placeholder calibration values (gate_bands [GateBand;4] lib.rs:182-183; ε_depletion/step_floor/hysteresis_widths lib.rs:190-198; caps.k_floor/caps.n_foundations lib.rs:126-133; any new fields T1/T2/T4 declared: thermal thresholds, the named-extreme list, target-band centers/widths, rarity-floor N, corpus size M, family-wise alpha) with the values the T2 census fit + the OD-1/OD-2 defaults dictate. Follow the §G atomic byte-layout edit: if the field SET changes, BUMP CURRENT_SCHEMA_VERSION (5->6), update canonical_bytes + its length-assert + the version-pin test + the decode_canonical mirror (grep '== 5'/the byte-length literal/SCHEMA_VERSION before trusting any list — LEARNINGS §G/D-054). If only VALUES change (no field set change), the fingerprint moves automatically via canonical_bytes with no schema bump. Document the bump in the lib.rs CURRENT_SCHEMA_VERSION history block (lib.rs:217-248) and a DECISIONS entry.",
  "files_owned": ["crates/constants/src/lib.rs"],
  "dependencies": ["M7-LEDGER-CENSUS-AXES"],
  "role": "implementer",
  "required_experts": ["EX-CAL", "EX-REC", "EX-NUM"],
  "parallel_safe": false,
  "acceptance_criteria": [
    "every 'frozen at P5' PROVISIONAL field carries a calibrated, justified value (no remaining 'PROVISIONAL/frozen at P5' on a census-relevant field)",
    "constants_content_fp moves exactly once (canonical_bytes); if the field set changed, CURRENT_SCHEMA_VERSION bumped 5->6 with length-assert + version-pin + decode mirror updated, and the history block extended",
    "draw_schema_version and feed_schema_version are UNCHANGED (split version gate NF-6: only the constants/reproduce axis moves)",
    "round-trip + fingerprint tests pass; a DECISIONS entry records the freeze"
  ],
  "retries_remaining": 3,
  "status": "pending"
}
```

```json
{
  "id": "P5-BAND-TIGHTEN-F-M3-1",
  "milestone": "M7",
  "title": "P5: tighten the soft real-P1 feasibility bands (audit F-M3-1)",
  "job_to_be_done": "AUDIT F-M3-1 (lines 147-154). Tighten the soft/un-failable real-P1 constraints in crates/feasibility/src/ledger.rs now that the real-chain census exists: lip_catastrophe_rate (band [0,1] spans the indicator's full range, un-failable, ledger.rs:1210-1222) -> a sub-unit two-sided band fed a WINDOWED averaged rate from the census driver; the reachability AtLeast lower-edge-0 bands (ledger.rs:1314-1331) -> meaningful lower edges where a degenerate never-fire must fail. Append-only; serialized AFTER T3 (shares ledger.rs). Re-uses the T2 census windowed-rate feed.",
  "files_owned": ["crates/feasibility/src/ledger.rs"],
  "dependencies": ["M7-LEDGER-CENSUS-AXES"],
  "role": "implementer",
  "required_experts": ["EX-CAL", "EX-GEO"],
  "parallel_safe": false,
  "acceptance_criteria": [
    "lip_catastrophe_rate is graded against a sub-unit band on a WINDOWED averaged rate so a degenerate always-/never-fire rate FAILS (non-vacuously tested)",
    "the reachability AtLeast bands carry meaningful lower edges; a wholly-degenerate scalar fails",
    "existing ledger tests stay green; the tightened bands are exercised by the real-chain census"
  ],
  "retries_remaining": 3,
  "status": "pending"
}
```

```json
{
  "id": "P5-BOOMBUST-DEPTH-F-M3-2",
  "milestone": "M7",
  "title": "P5: set a minimum boom-bust amplitude depth (audit F-M3-2)",
  "job_to_be_done": "AUDIT F-M3-2 (lines 155-157). The boom_bust_amplitude axis is Floor(0.0) at P1.5 (any oscillation passes, ledger.rs:1226-1230). At P5 set a minimum amplitude depth so a too-shallow oscillation FAILS the census band. Replace Band::floor(0.0) with a calibrated minimum-depth Band::floor(min>0) (the min value declared to T6 / frozen there). Append-only; serialized AFTER P5-BAND-TIGHTEN-F-M3-1 (shares ledger.rs).",
  "files_owned": ["crates/feasibility/src/ledger.rs"],
  "dependencies": ["P5-BAND-TIGHTEN-F-M3-1"],
  "role": "implementer",
  "required_experts": ["EX-CAL", "EX-BIO"],
  "parallel_safe": false,
  "acceptance_criteria": [
    "boom_bust_amplitude is a Band::floor(min>0) calibrated minimum depth (value frozen by T6)",
    "a too-shallow oscillation FAILS the band (non-vacuously tested); a genuine boom-bust passes with margin",
    "existing ledger + life-harness boom-bust tests stay green"
  ],
  "retries_remaining": 3,
  "status": "pending"
}
```

```json
{
  "id": "PLANET-CARD-SCALARS",
  "milestone": "M7",
  "title": "Commit the 4 planet-card scalars (moon count, obliquity, day-length, orbital-period)",
  "job_to_be_done": "D-056/D-062 deferred cross-phase reach-back. Model the 4 once-per-run planet-card framing scalars currently NOT committed (moon-count + obliquity unmodeled; day-length/orbital-period only as arms+phase). Commit them from the P1 Star/Interior engines into Header/WorldState, surface them in RenderState planet_card, replacing the PlanetCardPlaceholders{modeled:false} placeholder (LEARNINGS §L D-056). COLLISION HAZARD: event.rs/projection.rs/header.rs are cross-cutting feed files — this task is their SINGLE owner for M7 (serialize against any other feed touch). A feed-layout change bumps feed_schema_version ONLY (NF-6), not the constants/draw axes. Watch the §C WorldState-encapsulation audit + the §E with_dims positional-literal break + the §L manual-Default/project_* dual-edit (E0063, --all-targets).",
  "files_owned": ["crates/engines/src/star.rs", "crates/engines/src/interior.rs", "crates/world/src/header.rs", "crates/world/src/event.rs", "crates/edge/src/projection.rs"],
  "dependencies": [],
  "role": "implementer",
  "required_experts": ["EX-ASTRO", "EX-GEO", "EX-REC"],
  "parallel_safe": true,
  "acceptance_criteria": [
    "the 4 planet-card scalars are committed (Header/WorldState) from the Star/Interior engines",
    "RenderState planet_card carries them; the PlanetCardPlaceholders{modeled:false} placeholder is replaced",
    "feed_schema_version bumps (feed axis only, NF-6); constants_content_fp + draw_schema_version UNCHANGED",
    "determinism (NF-1) + conservation closure (NF-2) preserved; --all-targets + the relative goldens green"
  ],
  "retries_remaining": 3,
  "status": "pending"
}
```

```json
{
  "id": "SCIENCE-PHASE-DISCRIMINATION",
  "milestone": "M7",
  "title": "Make the live co-periodic phase-lock a DISCRIMINATING phase test (not a structuring>0 synthesis)",
  "job_to_be_done": "P4-ENGINE7-REINJECT critic NIT (deferred). crates/engines/src/science.rs re-injects a derived channel that synthesizes a full anti-diagonal whenever structuring>0 (LEARNINGS §L/L241), so the depth-1 co-periodic is always-confirmable given a publisher + nonzero field — a structural-capability witness, not a discriminating measurement of a genuine cross-field phase relationship. Derive the joint phase-lock from an ACTUAL cross-field phase relation between two distinct real committed fields, so depth>0 DISCRIMINATES real co-periodicity. Leaf engine edit; keep NF-1 byte-identity + conservation unchanged.",
  "files_owned": ["crates/engines/src/science.rs"],
  "dependencies": [],
  "role": "implementer",
  "required_experts": ["EX-EPI", "EX-COG"],
  "parallel_safe": true,
  "acceptance_criteria": [
    "the co-periodic phase-lock reflects a genuine cross-field phase relation between two distinct real fields (not a structuring>0 synthesis)",
    "a world with NO real cross-field phase relation does NOT confirm the depth-1 co-periodic (discrimination, non-vacuous)",
    "a world WITH a real phase relation still composes the depth>0 wave; NF-1 byte-identity + conservation preserved"
  ],
  "retries_remaining": 3,
  "status": "pending"
}
```

```json
{
  "id": "M7-STANDING-ACCEPTANCE",
  "milestone": "M7",
  "title": "The NF-8 standing acceptance test + the AC-P5-06/07 convergence-vs-empty + re-pass guard",
  "job_to_be_done": "The terminal P5 deliverable. In harness/census/tests: (NF-8 + AC-P5-01/02/03) a single standing acceptance test that re-runs the frozen corpus and asserts the census lands inside EVERY target band + meets EVERY rarity floor with margin (delegating to the T3 ledger constraints + the T4 confidence bounds). (AC-P5-06) re-use/extend the P1.5 solver Verdict (solver.rs:131) so the harness reports 'did not converge' vs 'feasible region empty' distinctly over the real-chain census (both arms exercised with synthetic ledgers, mirroring ac_p15_02.rs). (AC-P5-07) a re-pass guard: perturb a calibration constant and assert the standing test RE-EVALUATES against the FROZEN corpus (the corpus is the fixed oracle; a constant change must re-pass). Pure/deterministic; the corpus is byte-identical on re-run (NF-1).",
  "files_owned": ["harness/census/tests/nf8_standing_acceptance.rs", "harness/census/tests/ac_p5_06_07.rs"],
  "dependencies": ["M7-CONFIDENCE-FAMILYWISE", "M7-STRADDLE-NUMBERED-CHECKS", "P5-BOOMBUST-DEPTH-F-M3-2", "PLANET-CARD-SCALARS", "SCIENCE-PHASE-DISCRIMINATION"],
  "role": "implementer",
  "required_experts": ["EX-CAL", "EX-TEST"],
  "parallel_safe": false,
  "acceptance_criteria": [
    "NF-8 standing test: census inside every target band + every rarity floor met with margin (AC-P5-01/02/03)",
    "AC-P5-06: 'did not converge' vs 'feasible region empty' reported distinctly over the real-chain census; both arms exercised",
    "AC-P5-07: a calibration-constant change re-evaluates against the frozen corpus (re-pass guard, non-vacuous)",
    "the corpus re-runs byte-identically (NF-1); the whole suite is deterministic and green"
  ],
  "retries_remaining": 3,
  "status": "pending"
}
```

---

## 3. Wave grouping

| Wave | Tasks | Parallel? | Why |
|---|---|---|---|
| **W0 (prereqs)** | **M7-CLASSIFY-EXTREMES** (T1); and independently **PLANET-CARD-SCALARS** (T9), **SCIENCE-PHASE-DISCRIMINATION** (T10) | T1 ‖ T9 ‖ T10 | Disjoint files (classifier.rs vs feed-files vs science.rs). T1 is the G1 blocker the census depends on; T9/T10 are deferred-candidate engine/feed edits with no census dependency, so they run in parallel as soon as the wave opens. All three feed the final standing test. |
| **W1 (census engine)** | **M7-CENSUS-HARNESS** (T2) | serial (sole owner of `harness/census/src/lib.rs` + `Cargo.toml`) | Depends on T1's widened taxonomy. Pre-declares the harness module + data-model so W2/W3 tests don't collide on lib.rs (§D). |
| **W2 (ledger axes + freeze)** | **M7-LEDGER-CENSUS-AXES** (T3) → **M7-CONSTANTS-FREEZE** (T6); then **P5-BAND-TIGHTEN-F-M3-1** (T7) → **P5-BOOMBUST-DEPTH-F-M3-2** (T8) | **serialized on ledger.rs**: T3 → T7 → T8 (all own `ledger.rs`, append-only); T6 follows T3 (needs the band shapes to know which constants to freeze) | `ledger.rs` is collision-managed — never two `parallel_safe:true` sharing it. T6 (constants table) is single-owner and gates the numeric tests in W3, so it must land before W3. |
| **W3 (statistical + straddle tests)** | **M7-CONFIDENCE-FAMILYWISE** (T4) ‖ **M7-STRADDLE-NUMBERED-CHECKS** (T5) | parallel (distinct `tests/*.rs` files; both read the T2 artifact + T6 frozen constants read-only) | Independent test files, no shared writable file. Both depend on T3 (ledger shapes) + T6 (frozen numbers). |
| **W4 (terminal acceptance)** | **M7-STANDING-ACCEPTANCE** (T11) | serial | Depends on the entire census stack (T4, T5, T8, T9, T10). The NF-8 standing test + AC-P5-06/07 — the milestone capstone. |

Serialization rationale recap (LEARNINGS §D canonical rule): the three collision-managed writables —
`ledger.rs`, `constants/src/lib.rs`, `harness/census/src/lib.rs` + `Cargo.toml`, and the planet-card feed
trio — each have exactly one owner per wave; everywhere else (separate `tests/*.rs`, separate engine
modules, the classifier) tasks are independently buildable and marked `parallel_safe:true`.

---

## 4. Milestone gates & smoke

**Per-wave gate scope** (the §5 ARCHITECTURE order, scoped to changed crates — `build → check → clippy
→ fmt → deny → test+coverage`):
- W0: `-p ages-classifier` (T1); `-p ages-engines -p ages-world -p ages-edge --all-targets` (T9, the §E
  rule — a new field breaks positional literals only under `--all-targets`); `-p ages-engines` (T10).
- W1/W2: `-p ages-harness-census` (T2); `-p ages-feasibility -p ages-harness-feasibility` (T3/T7/T8);
  `-p ages-constants` + full-workspace `--all-targets` for T6 (a fingerprint/schema bump ripples — §G).
- W3/W4: `-p ages-harness-census --all-targets`.
- Sibling-task isolation under serialized ledger/lib edits: prove your own scope in a throwaway
  `git worktree` (`cp` only your owned file in) per LEARNINGS §D, never `git stash` a live tree.

**Milestone test scope** (at M7 close, after all waves clean): full `cargo test --workspace`;
`clippy --workspace --all-targets -D warnings`; `fmt --check`; `deny check`; the firewall checks
`cargo tree -p ages-cli -e features | grep -c testonly == 0` and (unchanged from P4)
`cargo tree -p ages-tellings --edges normal` shows no engine/edge/network/LLM.

**Mutation scope** (per-milestone, ≥80% caught on changed code; conserve/numerics paths ≥90% — D-005 /
ARCHITECTURE §5): scope to M7's changed code — the widened classifier (T1), the census harness LOGIC
(T2 tallying + gate-log), the new ledger constraints + ScalarSources (T3/T7/T8), the confidence-bound +
family-wise stats (T4 — exact-value asserts on boundary inputs, §E mutation discipline), the straddle/
numbered-check logic (T5). Aggregate justified equivalents into `build/MUTATION-M7.md` at milestone
close (the D-066 pattern). Statistical helpers get exact-value boundary probes (a confidence-bound
arithmetic flip must be killed by an exact lower-bound assert, not a `<=` ordering assert — §E class 2).

**M7 RUNTIME SMOKE (explicit):**
1. **SPEC core path** (SPEC §7.1, BACKLOG `full_smoke_path`): `ages run --seed <S> --out /tmp/m7.ndjson`
   on a hand-picked seed reaches a defined outcome class (now incl. Frozen/Boiled from T1, not just
   Dead/Microbial), the classifier labels it, `ages render /tmp/m7.ndjson` re-renders, and a second
   run is byte-identical (AC-P0-01) + re-renders byte-identically (AC-P4-01). With T9 landed, the
   rendered planet-card shows the 4 now-modeled scalars (no `modeled:false` placeholder).
2. **New census standing test**: run `cargo test -p ages-harness-census` — the NF-8 standing acceptance
   (T11) passes (census inside every band + every rarity floor with margin), and the AC-P5-07 re-pass
   guard confirms a constant perturbation re-evaluates against the frozen corpus.
3. **Firewall non-regression**: `cargo tree -p ages-cli -e features | grep -c testonly == 0` (the census
   harness's `ages-world/testonly` stays a dev-dep, never leaks to the production binary — §F/L242).

---

## 5. New EXPERTS needed

EX-CAL (Outcome-census calibration & feasibility, EXPERTS.md:255-266) covers the census/parity/straddle/
family-wise/frozen-corpus core. The one **uncovered sub-domain is the statistical machinery of AC-P5-02**
— exact one-sided confidence bounds + multiple-comparison/family-wise correction is a distinct
discipline (deterministic computational statistics) from calibration ensemble design. Proposed new stub:

> **EX-STAT — Computational statistics: confidence bounds & multiple-comparison correction**
> - **Scope:** Deterministic one-sided (lower) confidence bounds on rare-event counts over a fixed
>   corpus (exact binomial/Poisson, no RNG, pinned-libm-safe); family-wise / multiple-comparison
>   correction (Bonferroni/Šidák) across the K rarity checks; the M ≫ N corpus-sizing argument so the
>   corrected lower bound clears each floor with margin; expected-count-after-α-adjustment target sizing.
> - **Standards:** AC-P5-02 verbatim — every rarity floor met with a one-sided lower-confidence margin
>   under a family-wise correction; ~20–30 expected count per check after α-adjustment; build-time only,
>   no runtime randomness, deterministic + pinned-FP (NF-1). Confidence-bound arithmetic is mutation-
>   covered by exact-value boundary probes (§E), not `<=` ordering asserts.
> - **When consulted:** T4 (M7-CONFIDENCE-FAMILYWISE); the corpus-size M and floor-N defaults (OD-1/OD-2);
>   any later re-pass that changes the corpus or the rarity set.
> - **Role:** BOTH (critic pairs with EX-CAL). **Earliest phase:** P5.

(If the orchestrator prefers not to add a roster entry, fold EX-STAT's scope into EX-CAL and staff T4's
critic from EX-TEST + EX-CAL — but the statistics is genuinely a separate competency and the plan
recommends the stub.)

---

## 6. Open decisions (need DECISION RESOLUTION before/while building)

These are the OQ-3/OQ-4/OQ-6 "versioned P5 constants" the docs deliberately leave unfixed (SPEC.md:262-266).
Proposed defensible defaults so building is not blocked; the orchestrator/decision-panel ratifies.

- **OD-1 — Corpus size M, rarity floor N, family-wise α (OQ-4, AC-P5-02).** The floor is "≥ once per N
  seeds"; the corpus must be M ≫ N so a one-sided lower confidence bound still clears N after α-correction
  with the ~20–30 expected-count target. **Proposed default:** N is per-extreme (rare extremes get a
  larger N, e.g. intelligence N≈1e3, the rarest extreme N up to ~1e4); M chosen so each floored extreme
  has ≥ ~25 expected counts after a Bonferroni α/K correction over the K rarity checks → M ≈ 25·N_max·K
  (a few ×10^4 to 10^5 seeds, sub-sampled deterministically from a fixed enumerated seed list). **Risk:**
  M directly drives census runtime (M full 12-engine deep-time runs); if M·runtime is prohibitive, reduce
  the grid (`n_cells_default`) for the census corpus per AC-P15 reduced-grid precedent and record the
  trade in DECISIONS. Needs EX-CAL + EX-STAT.
- **OD-2 — The named-extreme list + per-outcome-class target bands (OQ-4, AC-P5-01/02).** SPEC names
  "intelligence and each named extreme" but does not enumerate. **Proposed default:** outcome-class bands
  over {Dead, Frozen, Boiled, Microbial(+life-bearing sub-tiers)} with "most worlds die or stay simple"
  (SPEC.md:23) → Dead/Frozen/Boiled the bulk, Microbial a minority, the life-bearing/intelligence tiers
  the floored rarities. The named extremes = {abiogenesis, complex life, intelligence/civilizational,
  each climate tip (runaway/snowball), the tectonic fork modes} read from existing engine beats +
  T1's taxonomy. **This list is a hard prerequisite for T1/T3** and must be fixed early. Needs EX-CAL.
- **OD-3 — What the P5 fit actually tunes (G2 / D-028).** Because 63/71 ledger DoFs are non-actuatable
  `SourceConst` (AUDIT M3 Area 1; D-028 inert-lever finding), the honest P5 fit tunes the **calibration-
  table bands + the live substrate levers + the symbolic census constants**, and verifies the realized
  census lands inside them — it does NOT claim to re-tune every engine const at build time. **Proposed
  default:** ratify this scope explicitly (a DECISIONS entry) so the auditor does not read T2/T6 as an
  over-claim. If a band is genuinely unreachable with the available levers, AC-P5-06 reports EmptyRegion
  → a design fault fixed by promoting an engine const to a `LiveTableField` lever (the D-029-style loop).
  Needs EX-CAL + EX-RUST.
- **OD-4 — Schema bump vs value-only freeze for T6 (OQ-6).** If T1/T2/T4 add NEW `ConstantsTable` fields
  (thermal thresholds, extreme list, target bands, M/N/α), T6 must bump `CURRENT_SCHEMA_VERSION` 5→6 and
  re-do the canonical_bytes length-assert/version-pin/decode-mirror (§G). If they fit existing fields
  (e.g. re-use `gate_bands`), it is a value-only freeze (fingerprint moves, no schema bump). **Proposed
  default:** prefer APPEND-only new fields (clearer audit trail, the M4/M5/D-044 precedent) and accept the
  5→6 bump. Decide once T1/T2/T4 have declared their field needs to T6. Needs EX-REC + EX-NUM.
- **OD-5 — Does Frozen/Boiled wiring (T1) require any Climate-engine commit?** T1 reads the committed
  `RenderState.map.surface_temp` (already present). If a per-world AGGREGATE temperature (vs per-cell) is
  needed for a clean thermal class, T1 may need a tiny committed aggregate field. **Proposed default:**
  derive the aggregate inside the classifier from the committed per-cell `surface_temp` (no Climate-engine
  change), keeping T1 self-contained; escalate only if the auditor wants a committed aggregate. Needs
  EX-CLIM + EX-REC.
```
