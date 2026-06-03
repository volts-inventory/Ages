# LEARNINGS — append-only compounding knowledge

> **Every agent reads this file FIRST.** Append a dated `## Lxx` entry when you learn
> something the next agent should not have to rediscover. Keep entries terse and
> actionable. A consolidation pass periodically dedupes this file.

## L01 — Environment: Rust toolchain is present and cargo CAN fetch crates
- `rustc`/`cargo` 1.94.1, `clippy`, `rustfmt` are installed (`/root/.cargo/bin`).
- A bare `curl https://static.crates.io` returns **403 — this is MISLEADING**. `cargo fetch`
  works (verified: downloaded `tinyvec`). Cargo's registry path is reachable; do not conclude
  "offline" from a curl probe.
- `rustup component add llvm-tools-preview` succeeds → `llvm-cov` + `llvm-profdata` are present
  under `~/.rustup/toolchains/.../bin/`. Coverage via `-C instrument-coverage` is available
  even though `cargo-llvm-cov` was not pre-installed (it can be `cargo install`ed).
- `cargo-deny`, `cargo-llvm-cov`, `cargo-mutants` are NOT pre-installed → `cargo install` them
  in bootstrap. `cc/gcc/make/git/python3/node` are present.

## L02 — FP-determinism duties (build-plan §5.2) — implementation, not model
These cannot be expressed in prose-spec; they are build/CI config and kernel-entry code:
- No `fast-math`, no value-unsafe codegen; FMA contraction pinned OFF (`a*b+c` rounds the same).
- **Set** (not just assert) round-to-nearest-even AND assert FTZ/DAZ off at every `step()` entry.
- Pin the math lib; prefer one consistent transcendental impl (std f64 is fine PER-BUILD).
- Every global sum uses the **canonical reduction**: f64 = **fixed-shape pairwise (binary-tree)
  sum whose shape is a pure function of `N_cells`** (NOT Kahan sequential — order-dependent, not
  partition-invariant). For conserved reservoirs prefer **integer/fixed-point** (exact, order-free).
- Run the kernel on a **dedicated thread** owning its FP env (MXCSR/FPCR is per-thread).

## L03 — Conservation discipline (REQUIREMENTS §Conservation; build-plan §2.1)
- A reservoir's ONLY public mutator is a single `transfer(from, to, amount)` paired debit/credit.
  Make it the **only `pub` fn that mutates a stock** so any other mutation route does not compile.
- read-old via `&` to committed prev arrays; write-new via `&mut` to **disjoint** new arrays.
- After every committed transition assert closure to **ε_tol = ε · log2(N_cells) · Σ|arms|**
  (ε≈2.2e-16; Σ|arms| = sum of |contributing arms|, NOT a net |R_max|). Integer path → equality.
  Applied **per committed transition** (N_sub is not a multiplier). **NEVER clamp/rescale** — a
  residual past tolerance FAILS the run. Positivity is enforced upstream by the scheduler (shrink
  the step), never by the assertion.
- Closed-form accumulator (numerically safe `expm1` form), NOT Euler:
  `A(t+Δt) = A(t)·exp(−λΔt) + r̄·(−expm1(−λΔt))/λ`; below a versioned λΔt threshold use the series
  `r̄·Δt·(1 − λΔt/2 + (λΔt)²/6)` (carries to the λ=0 limit `A + r̄·Δt`).

## L04 — Coordinate-addressed RNG (build-plan §1.3)
- `value = F(seed, draw_schema_version, macro_tick, sub_step_coord, engine_id, cell_index,
  civ_index, purpose_tag)` — a stateless counter/hash of an address struct with pinned,
  non-overlapping field widths. **No shared mutable stream.** Adding/removing/reordering a draw in
  one engine must perturb no other engine's draws (order-independence test).

## L05 — Bounded growth, enforced at the type level (build-plan §5.3)
- No growing sets of discrete entities. Knowledge graph = fixed-capacity arena (node array len = H,
  edge array, derived-channel slots; refs are small-int indices, never pointers). Biosphere =
  fixed-K lineage-slot array. Traits = fixed-bin frequency vectors over a versioned basis. Notable
  figures = hard-capped array (`Live|Retired`), ceilings enforced by array bounds not counters.

## L06 — Header is the complete & only run-determining input (build-plan §2.3)
- Schema-versioned struct: seed; gate/prior tables; epoch thresholds+hysteresis; λ values; step-floor
  + per-epoch sub-step counts; RNG **draw-schema version**; grid cell count; fixed reduction partition
  count; fixed engine+nesting order; PLUS constants-content fingerprint + build/platform fingerprint
  + (separate) record/feed schema version.
- **Split version gate:** re-render gates on the feed/projection schema version ONLY; reproduce gates
  on the FULL header (draw-schema + constants-content + build/platform). Do not conflate them.

## L07 — Git commit signing is NON-FUNCTIONAL in this container (cosmetic only; do not fight it)
- `commit.gpgsign=true`, `gpg.format=ssh`, signer `/tmp/code-sign`, key
  `/home/claude/.ssh/commit_signing_key.pub` — but the key file is **0 bytes** and the shell runs as
  `root` (key is `claude`'s), so the signer emits **no signature**: every commit is `%G?=N`
  ("Unverified" on GitHub). Committer email is already correct (`noreply@anthropic.com`).
- This is **cosmetic and non-blocking**. **DO NOT** `git commit --amend ... --reset-author` to "fix"
  it — that adds no signature, only churns the hash and forces a push. Commit normally; accept the
  Unverified badge. The stop-hook nag about signatures is unfixable in this environment.

## L08 — Workspace bootstrap: tooling quirks (P0 skeleton)
- **`.cargo/config.toml` is WRITE-BLOCKED in this env** (a permission hook denies writes to that
  exact path; sibling root files like `Cargo.toml`/`rustfmt.toml`/`deny.toml` write fine). The
  deterministic FP rustflags (`-Cllvm-args=-fp-contract=off`, `-Ctarget-cpu=x86-64-v2`,
  ARCHITECTURE §4) therefore could NOT be committed by the bootstrap agent — the orchestrator (or a
  human) must create `.cargo/config.toml` out-of-band. Build/clippy/fmt/deny all pass WITHOUT it
  (those flags are determinism hardening, not build prerequisites), but the FP-determinism gate is
  NOT yet wired until that file exists. Flag this for the next agent.
  - **RESOLVED (orchestrator):** the permission block is **sub-agent-scoped only** — the orchestrator's
    Write tool created `.cargo/config.toml` successfully with `-Cllvm-args=-fp-contract=off` +
    `-Ctarget-cpu=x86-64-v2`; workspace build + clippy stay green with it applied. If a sub-agent
    needs to change `.cargo/config.toml`, it must ask the orchestrator to make the edit. Note: Rust's
    default codegen already does NOT auto-contract `a*b+c` into FMA (needs explicit `f64::mul_add`),
    so per-build determinism holds even without the flag; the runtime fesetround-at-`step()`-entry is
    the strong guarantee. The flag is audit-visible hardening.
- **rustfmt `imports_granularity`/`group_imports` are nightly-only.** On the pinned stable 1.94.1
  toolchain, `cargo fmt --check` PASSES (exit 0) but prints a `Warning: can't set ...` per crate for
  each. They are inert on stable. Kept in `rustfmt.toml` per ARCHITECTURE §5 so a nightly fmt in CI
  enforces them; do not delete them to silence the warning.
- **cargo-deny bans flags intra-workspace path deps as `wildcard`.** Path-only members carry no
  version, which `wildcards = "deny"` rejects. Fix: add `allow-wildcard-paths = true` under `[bans]`
  — keeps the real-crate wildcard ban while exempting internal path deps. (cargo-deny 0.19.8.)
- **cargo-deny is PRE-INSTALLED here** (0.19.8) — contra L01's "install in bootstrap". Use the
  `version = 2` schema for `[advisories]` and `[licenses]`. Unused license-allow entries emit a
  non-fatal `license-not-encountered` warning when no third-party deps exist yet; harmless, leave the
  allow-list standing for when edge/TUI deps land.
- **clippy::pedantic `doc_markdown` fires on bare acronyms in doc comments** (e.g. `SoA`). In module
  docs, either backtick the token or spell it out (`structure-of-arrays`). Cheap to hit on stubs.

## L09 — ages-constants table: naming + canonical-serialization contract (P0-CONST)
- ARCHITECTURE §3.1 names the table type **`ConstantsTable`** (Header field `pub constants:
  ConstantsTable`) and the header field **`constants_content_fp: u64`**. The crate exposes the type as
  `ConstantsTable` and the method as `ConstantsTable::constants_content_fingerprint() -> u64`. When
  `ages-world` builds `Header`, populate `constants_content_fp` by calling that method on the table —
  the fingerprint lives in `ages-constants` (ARCHITECTURE §2: "the canonical-serialization + ...
  fingerprint" is this crate's responsibility), NOT in world. Resolved ambiguity: docs say "header
  fingerprints the table"; that means the header *records* a value the constants crate *computes*.
- **Canonical serialization contract (the fingerprint is taken over this — treat as frozen):** fixed
  field order, big-endian, `f64` via `to_bits()` (IEEE-754 bit pattern, NOT text formatting). Current
  serialized length is exactly 222 bytes for the P0 field set; a length-assert test pins the layout.
  Adding/reordering ANY field changes the bytes ⇒ you MUST bump `constants_schema_version`. A
  test-only decoder mirrors the field order to prove lossless round-trip — keep it in sync when the
  table grows.
- **FNV-1a known-answer test:** `fnv1a_64(b"a") == 0xaf63dc4c8601ec8c`, `fnv1a_64(b"") ==
  0xcbf29ce484222325` (offset basis). Use these to guard against an accidental hash-constant typo.
- **clippy::approx_constant** (in `clippy::all`, denied) fires on test literals that approximate a math
  constant — `2.718_281_828` was rejected as `E`. Pick arbitrary placeholder floats that are NOT near
  e/π/etc. when you need a "random-ish" test value.
- D-006 placeholder values are deliberately all-distinct & non-zero so every field perturbs the
  fingerprint independently (the per-field "changing X changes the hash" tests rely on this).
