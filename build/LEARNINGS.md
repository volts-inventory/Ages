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

## L10 — ages-grid: equal-area zonal tessellation + cast-lint discipline (P0-GRID)
- **Scheme chosen for the FROZEN `Grid` (ARCH §3.5):** recursive-zonal / latitude-band equal-area
  partition (Leopardi/Beckers-Roosbeek family). Two polar caps (south = cell 0, north = cell n-1,
  each EXACTLY the target area `4πR²/N`), collar split into equal-area latitude bands, each band into
  an integer count of equal-area longitude cells. Pros: closed-form, std-only, **stable indices**
  (south→north bands, west→east slices — pure fn of N), **exact area sum = 4πR²** (areas are
  arithmetic in stored `cos`-edges so they scale with R² exactly: 2× radius → 4× area bit-checkably),
  **fixed neighbor role order** (W, E, southward-overlap W→E, northward-overlap W→E; poles = full
  adjacent ring). Per-cell area is within the mean only up to integer cells-per-band rounding — at the
  default N=10242 the spread is <±25% of mean; small N (3, 8) is looser, so bound tests by a ratio
  band that you state, not a tight ε. Store band edges as **cosines of colatitude** (not angles) so
  `area()` is pure arithmetic — no per-call transcendental, R²-exact, and FP-deterministic.
- **Neighbor adjacency via longitude-fraction overlap:** two slices in adjacent bands are neighbors
  iff their `[i/m, (i+1)/m)` longitude intervals overlap with positive measure. Pure integer-derived,
  so the order is deterministic and the relation comes out **symmetric** (assert it). Use a CSR layout
  (`offsets: Vec<u32>` + `neighbors_flat: Vec<u32>`) so `neighbors()` returns a `&[u32]` slice with no
  per-call allocation, matching the FROZEN return type exactly.
- **No-panic construction (ARCH §5):** clamp `n_cells` up to ≥2 (the two caps) and a non-finite/≤0
  radius to 1.0 instead of asserting; `area`/`neighbors` return `0.0`/`&[]` for out-of-range indices.
  Gives a well-formed grid for ANY input with zero `unwrap/expect/panic` in lib code.
- **clippy::pedantic cast lints are the main friction, mostly in TESTS.** `x as u32` / `x as f64` /
  `x as usize` trip `cast_possible_truncation` / `cast_precision_loss` / `cast_sign_loss` under
  `-D clippy::pedantic`. Fixes: (a) `u32::try_from(...).unwrap_or(fallback)` for int→int (NOT
  `.unwrap()` — that trips `unwrap_used`); (b) one tiny `#[allow(cast_*)]`-annotated `f64_to_u32`
  helper that range-clamps BEFORE the single `as` cast, for the unavoidable float→int; (c) in tests
  add helpers `fn nc(g)->u32` and `fn unit_mean_area(g)->f64` instead of inline casts. Watch a
  global text-replace of `g.n_cells() as u32 → nc(&g)`: it collides with any local `let nc = ...`
  binding — rename the local (e.g. `count`) first.
- **`float_cmp` (denied outside conservation tests, ARCH §5) fires on `assert_eq!(area, 0.0)`.** To
  assert an exact-`0.0` sentinel, compare bit patterns with the sign bit masked:
  `(x.to_bits() & !(1u64<<63)) == 0`. For exact-equality determinism checks use `a.to_bits() ==
  b.to_bits()` (also dodges `float_cmp` and proves byte-identity, which is what NF-1 actually wants).
- **Beware non-finite guard ordering:** `f64::INFINITY.is_finite()` is false, so an `is_finite` guard
  catches ∞ BEFORE any `>= u32::MAX` saturation branch — ∞ returns the "reject" value (0 here), only a
  *finite* over-range value hits the saturation path. Test both cases distinctly.
- Coverage on this crate: 99% line / 100% fn with 17 in-crate tests. The last ~3 uncovered lines are
  provably-unreachable defensive `None`/`unwrap_or(MAX)` guards + a failure-only `assert` format arg;
  not worth contorting tests to hit. ≥90% bar cleared with margin.

## L10 — Coordinate RNG + quantile expansion (P0-NUM-RNG, ages-numerics)
- **`DrawAddr` byte layout (FROZEN, pin with a test):** 8 fields pack into a **31-byte, non-overlapping,
  big-endian** buffer in this order — `seed`(0..8), `draw_schema_version`(8..10), `macro_tick`(10..18),
  `sub_step_coord`(18..22), `engine_id`(22), `cell_index`(23..27), `civ_index`(27..29),
  `purpose_tag`(29..31). Big-endian = host-byte-order independent (NF-1). The hash is a pure fn of this
  buffer; a `to_bytes_layout_is_pinned` test asserts each offset (mirror of the ages-constants length
  test, L09). Perturb-each-field tests prove no field aliases another.
- **`sub_step_coord` is a sim-time FRACTION, not an ordinal:** model it as `floor(k/N_sub * 2^32)` so the
  same fraction at a different `N_sub` (e.g. 1/4 == 2/8) yields the *same* coordinate → refining sub-steps
  does NOT re-index draws. `u32::MAX` is reserved as the **slow-tier sentinel** (`SLOW_TIER_SENTINEL`):
  a real fraction is `< 2^32` so it can never collide with the sentinel.
- **`draw_unit` MUST use the top-53-bits construction** (`(draw_u64 >> 11) as f64 * 2^-53`), NOT divide by
  `u64::MAX` (that can round to 1.0). The `as f64` cast there is **lossless** (value < 2^53) — annotate with
  a scoped `#[allow(clippy::cast_precision_loss)]` + justification, because pedantic denies it crate-wide.
- **Half-open `[lo, hi)` is NOT free under affine scaling.** Even with `u` clamped `< 1`, `lo + u*(hi-lo)`
  can **round up to exactly `hi`** (the scaled step lands within half a ulp of `hi`; hit at lo=10,hi=20).
  Fix: pass the result through an `into_half_open` that nudges any `>= hi` down to `hi`'s f64 predecessor
  via `f64::from_bits(hi.to_bits() - 1)`. Also: the largest f64 below 1.0 is `1 - 2^-53`; a decimal literal
  `0.999...9` rounds back to 1.0, so name it as `f64::from_bits(0x3FEF_FFFF_FFFF_FFFF)`.
- **Quantile (inverse-CDF) is a pure transform that does NOT draw** — caller supplies `u` from its own
  coordinate (own `purpose_tag`), so no path inherits another's luck (AC-P0-04). Provided `Uniform`,
  `UniformRange`, `TriangularSymmetric` (single-`sqrt` closed form, no transcendental → bit-reproducible).
  Keep arms **total/no-panic** (NF-7): clamp out-of-domain `u`, collapse a degenerate/inverted/NaN support
  to a point at `lo`. `PriorId` carries `f64` params ⇒ it can derive only `Clone,Copy,Debug,PartialEq`
  (NOT `Eq`/`Hash`).
- **Pedantic cast lints flood statistical TEST code** (chi-square bucketing: `usize`→`f64`, `f64`→`usize`).
  Put a scoped `#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation,
  clippy::cast_sign_loss)]` on the `#[cfg(test)] mod tests` block rather than peppering each line.
- **The `ages-numerics` crate is split across two serialized tasks editing `lib.rs`:** P0-NUM-RNG owns
  `rng.rs`+`quantile.rs` and declares ONLY `mod rng; mod quantile;`; P0-NUM-REDUCE later adds
  `reduce.rs`/`accumulate.rs`/`fpenv.rs`. Leave room — don't reference the later modules.
- **fmt/clippy are crate-scoped here.** `cargo fmt --all -- --check` may report failures in a *sibling*
  crate (e.g. an in-flight `crates/grid`) you don't own; verify your own crate with `cargo fmt -p <crate>
  -- --check` (exit 0) and don't touch the sibling. The `imports_granularity`/`group_imports` nightly
  warnings (L08) are inert on stable — fmt still exits 0.

## L11 — quantile `into_half_open`: hand-rolled f64 predecessor is NaN at `+0.0` and sign-wrong for `hi<0` (P0-NUM-DEBUG)
- **Root cause (MAJOR, reachable NaN):** the half-open clamp computed `hi`'s f64 predecessor as
  `f64::from_bits(hi.to_bits() - 1)`. At `hi == +0.0`, `to_bits() == 0`, so `0 - 1` wraps to
  `0xFFFF_FFFF_FFFF_FFFF` = **NaN**. The `value >= hi` branch fires whenever the affine map rounds up
  to `hi`; reachable e.g. via `quantile(UniformRange{lo:-1e-308, hi:0.0}, u)` at the clamped
  `u = 1 - 2^-53` (the map rounds to exactly `0.0 == hi`). A NaN result breaks the total/in-support/
  monotone contract. Reproduced standalone: `from_bits(0u64.wrapping_sub(1))` is NaN.
- **Root cause (MINOR, sign):** for `hi < 0`, decrementing the bit pattern steps the magnitude
  *toward zero* (less negative) → ~2 ulp ABOVE `hi`, overshooting the true top-of-range. Reproduced:
  old pred(-2.0) = -1.999...998 (> -2.0, violates half-openness); `next_down()` = -2.000...004 (< hi).
- **Fix:** use `hi.next_down()` (stable since 1.86; this build is 1.94.1). It is pure bit arithmetic,
  no transcendental → deterministic/libm-free (NF-1), and is sign-correct + NaN-safe: `+0.0 → -5e-324`,
  negatives step more negative. Keep `value.min(predecessor_of_hi).max(lo)` so the result stays in
  `[lo, hi)` and never below `lo`; the degenerate `lo == hi` branch still collapses to the point.
  Equivalent explicit form `if hi==0.0 {-from_bits(1)} else if hi<0.0 {from_bits(to_bits()+1)} else
  {from_bits(to_bits()-1)}` works too, but `next_down()` is simplest. Supersedes the L10 note that
  named `from_bits(hi.to_bits() - 1)` as the predecessor recipe.
- **Doc nits fixed same crate (no value/golden changes):** `rng.rs` MIX_A/MIX_B (`0xff51afd7ed558ccd`/
  `0xc4ceb9fe1a85ec53`) are **MurmurHash3 `fmix64`** finalizer constants, NOT SplitMix64
  (`0xbf58...e5b9`/`0x94d0...11eb`) — relabeled module/const/fn docs. `draw_u64` doc said "five 64-bit
  lanes"; 31 bytes is `ceil(31/8) = 4` lanes — corrected to four.
- Regression tests (quantile.rs): `hi == +0.0` w/ tiny-neg lo, `hi < 0` ({-5,-2}) top-of-range below hi
  & monotone, `lo == hi` point collapse, and a `u`-near-1 sweep over adversarial supports — all assert
  finite ∧ `>= lo` ∧ `< hi`. 27 tests green; build/clippy(-D warnings)/fmt all pass.

## L12 — ages-grid: 2-cell-band wrap duplicates + the upper clamp must be CHEAP to build, not just bounded-memory (P0-GRID-DEBUG)
- **Root cause (MAJOR, duplicate neighbors):** in `build_topology`'s intra-band longitude wrap, west
  `(s + n_lon - 1) % n_lon` and east `(s + 1) % n_lon` collapse to the **same opposite cell** when
  `n_lon == 2`, so emitting both pushed a duplicate. First manifests at **`n_cells = 4`** (one collar
  band, `n_lon == 2`): cell 1 → `[2,2,0,3]`, cell 2 → `[1,1,0,3]`. Undetected only because `test_sizes()`
  skipped n=4. **Fix:** guard the east push on `n_lon >= 3` (structural, order-preserving — NOT a
  HashSet post-filter which would reorder). `n_lon == 1` emits neither (no intra-band wrap); `n_lon == 2`
  emits the shared cell once as "west"; `n_lon >= 3` keeps the full W,E,…order so neighbor sequences for
  existing sizes are byte-unchanged. Regression: explicit `Grid::new(4,1.0)` → `neighbors(1)==[2,0,3]`,
  `neighbors(2)==[1,0,3]`, plus n∈{4,5,6} added to `test_sizes()` so the no-dup/symmetry/in-range/stable
  suite actually exercises the degenerate band.
- **Root cause (MAJOR, the upper clamp turned an abort into a HANG):** the "clamp `n_cells`, don't abort"
  fix capped at `MAX_CELLS = 64_000_000`, but `push_overlap` scanned the **entire** neighbor band
  (`O(other.n_lon)`) per slice → whole-grid build was ~`O(N·√N)`. Measured (release): 1M = 10.5s, 10M =
  335s, so the 64M clamp would take *hours*. `Grid::new(usize::MAX, …)` (the `absurd_n_cells…not_aborted`
  test) therefore never terminated — a non-bounded "total function" is no better than the abort it
  replaced. **Fix:** `push_overlap` now computes the small contiguous `other`-slice window that can
  overlap `[s/m,(s+1)/m)` directly (`floor`/`ceil` of `start·other_n`/`end·other_n`, ±1 slice margin,
  clamped), then applies the SAME `1e-12` positive-measure float test per candidate → `O(overlap)` not
  `O(other.n_lon)`. Emitted set + W→E order are byte-identical (verified: 0 dup/range/asymmetry
  violations brute-forced over n=2..=2000). Now: 1M = 0.06s, **64M = 7.7s** (release); debug grid test
  suite finishes in ~13s with the 64M clamp test passing. **Lesson:** an upper clamp must be cheap to
  *construct at*, not merely bounded in memory — benchmark `Grid::new` at the clamp before trusting it.
- **Doc nit:** module doc claimed "the only transcendental used is `f64::acos`" but no `acos`/`sin` is
  ever called — area is pure arithmetic over stored `cos` band edges; only `f64::sqrt` (band sizing) +
  `f64::round` appear. Corrected so a determinism auditor isn't misled.
- Gates green: `cargo build/clippy(-D warnings, pedantic via workspace lints)/fmt(-p)/test` all pass; 19
  grid tests. `#![forbid(unsafe_code)]` intact, no unwrap/expect/panic/todo in lib.

## L13 — ages-numerics reduce/accumulate/fpenv (P0-NUM-REDUCE)
- **`canonical_combine` MUST mirror the INDEX-range midpoint via the boundary vector — NOT the
  piece COUNT (`n.div_ceil(2)`). The earlier L13 claim that the `div_ceil(2)`-left `combine_range`
  was the fix was WRONG; that was still the bug (BLOCKER, AC-P0-05 byte-identity).** The
  single-block tree bisects a range `[lo,hi)` at the INDEX midpoint `lo+(hi-lo)/2`. A combine that
  recurses on the *piece count* (left group = `ceil(parts/2)` pieces) only coincides with the index
  midpoint when `parts` is a power of two (or boundaries happen to bisect the index range evenly).
  For other `parts` the partial groups cover DIFFERENT sub-trees → 1-ULP divergence. **Powers of two
  MASKED the bug** — the old test set `{1,2,3,4,5,7,8,...}` happened to dodge the divergent cases.
  Minimal witness **N=13, parts=12** (`bounds=[0,1,3,4,6,7,9,10,11,13]`): piece-count combine groups
  `((((p0+p1)+p2)+(p3+p4))+((p5+p6)+(p7+p8)))`, index-midpoint tree is
  `(((p0+p1)+(p2+p3))+((p4+p5)+((p6+p7)+p8)))` → whole `…f06` vs combine `…f05`. Brute force: the
  piece-count combine diverges on **1619/45150** `(N,parts)` over N=1..=300; the index-midpoint
  combine has **0** divergences.
  **Correct fix (signature change):** `canonical_combine(partials, bounds)` where
  `bounds = canonical_partitions(n, parts)` (length `parts+1`). The private `combine(partials,
  bounds, plo, phi)` splits at `mid = bounds[plo] + (bounds[phi]-bounds[plo])/2` and locates `mid`
  in `bounds[plo..=phi]` (always present for valid `canonical_partitions` output — boundaries sit on
  tree-split points). The flat partials slice ALONE is insufficient; the boundary positions are
  required. `lib.rs` re-export unchanged (same names); only the arity grew.
  **Lesson:** pinning partition boundaries to tree nodes is necessary but NOT sufficient — the
  combine's parenthesization must be the SAME function of the INDEX range as the single-block tree.
  ALWAYS test non-power-of-two `parts` (sweep `1..=N` for small N + the witness N=13,parts=12);
  power-of-two-only sweeps give false confidence.
- **NF-7 totality bug in the combine base case (found + fixed re-doing L13).** The recursive
  `combine` only had `if phi - plo == 1 { return partials[plo]; }`. The degenerate
  `canonical_combine(&[], &[0])` (zero partials) routes to the fallback and calls
  `combine(_, _, 0, 0)`: `phi-plo == 0` skips the base case, `s = 0`, and it self-recurses
  `combine(0,0)+combine(0,0)` forever → **stack overflow / SIGABRT** (an NF-7 violation that the
  `combine_malformed_bounds_is_total` test exposed). Fix: add an empty-span guard
  `if phi <= plo { return 0.0; }` BEFORE the singleton case. This also makes the `unwrap_or(plo+1)`
  defensive fallback provably-progressing (left = one piece, right = a strictly shorter or empty
  span). Lesson: a `phi-plo==1`-only base case is not total — the empty span must terminate too.
- **`accumulate` AC-MR-00 sub-step invariance is about the integrator composing for a CONSTANT
  committed `r̄`, not about re-sampling a time-varying source.** The closed form is the exact
  solution of `dA/dt = r̄ − λA`, so for a fixed committed `r̄` over a span, integrating as 1 step vs
  4 vs 16 sub-steps agrees to ε_tol (only FP rounding of the extra adds separates them). Forward
  Euler does NOT compose → 1× vs 16× differ by O(Δt) ≫ ε_tol (that IS why Euler is inadmissible).
  A first draft wrongly re-sampled a sigmoid at each sub-step midpoint and asserted 4×≈16× to ε_tol;
  that gap is genuine *discretization of a time-varying source* (~2e-3 here), not a numerical error.
  Hold `r̄` at its committed value (sigmoid sampled ONCE at the span midpoint) for the ε_tol claim.
- **Branch-continuity at the λΔt threshold is a WHITE-BOX test:** evaluate BOTH branch formulas
  (series `1−x/2+x²/6` and expm1 `−expm1(−x)/λ`) at the *same* `x = threshold`; the gap is the
  series truncation error `≈ r̄·Δt·x³/24` (~4e-14 at x=1e-4), bound by that, not ε_tol. Comparing
  `accumulate` at two *different* λ straddling the seam measures the PHYSICAL slope (≈1.6·Δλ here),
  not the seam — that was a second draft mistake. Chosen threshold `LAMBDA_DT_SERIES_THRESHOLD =
  1e-4` (documented module const; the constants table has no versioned λΔt-threshold field at
  `constants_schema_version=1` — swap to a table field if one is later added).
- **`ε_tol = ε·log2(N_cells)·Σ|arms|` uses ABSOLUTE arm magnitudes (a signed set netting to 0 still
  has non-zero tol), and `N_cells ≤ 1 ⇒ tol = 0`** (a single element involves no pairwise add ⇒ no
  rounding). The Σ|arms| reduction itself uses the canonical pairwise tree (over |arm|) so the
  tolerance is partition-shape-invariant too.
- **An associativity-trap test that asserts EXACT recovery is layout-fragile.** `[1e16, 1.0, −1e16]`
  gives tree=1.0 (exact) vs left-fold=0.0 (the 1.0 is below 1e16's ULP≈2 and absorbed) — robust and
  rigorous at n=3. But a longer ladder's tree result (e.g. `[1e16, 50×1.0, −1e16]` → 48, not 50)
  depends on exactly how the balanced tree groups the ones around the 1e16; don't assert exact
  recovery there — assert (a) tree≠left-fold and (b) tree is far CLOSER to the true sum. Also note
  the trap only fires when the huge value comes FIRST (so the running sum is already at 1e16 when the
  ones arrive); ones-first lets them accumulate cleanly and no absorption happens.
- **MXCSR needs `unsafe`; `#![forbid(unsafe_code)]` cannot be locally relaxed (forbid outranks
  allow), so the crate uses `#![deny(unsafe_code)]` + one scoped `#[allow(unsafe_code)]` on the
  `fpenv::arch` submodule.** Every other module still inherits the deny → no stray unsafe compiles.
  Use `core::arch::asm!` `stmxcsr`/`ldmxcsr` (NOT `_mm_getcsr`/`_mm_setcsr` — those are DEPRECATED and
  trip `clippy -D warnings`). `enter_kernel_fp_env()` SETS RNE (clears MXCSR RC bits 13..=14),
  re-reads, and reports FTZ(bit15)/DAZ(bit6) violations as an `FpEnvError` VALUE (no panic, NF-7);
  the returned `FpGuard` restores the prior control word on Drop so a `step()` can't leak the
  rounding mode. Tests flip RC/FTZ/DAZ, assert detection, and restore — MXCSR is per-thread so this
  is self-contained. Non-x86_64 std has no portable MXCSR access → `FpEnvError::Unsupported` (those
  cfg arms are the only uncovered lines; this crate runs on the pinned x86-64-v2 baseline).
- **`fpenv` test module needs `#[allow(clippy::expect_used)]`** (asserts/`.expect` in tests trip the
  crate-level `#![deny(clippy::expect_used)]`); `reduce`/`accumulate` test modules need
  `cast_lossless` added to the existing cast-lint allow set. Gates green: build, clippy (-D warnings,
  pedantic), fmt(-p), 52 tests. Coverage: accumulate 100% line/fn, reduce 99.35%, fpenv 95.1% (misses
  only non-x86_64 cfg arms) — all clear the ≥90% bar; accumulator path is at the 100% bar.

## L14 — ages-numerics `canonical_combine`: NF-7 totality on LENGTH-MATCHING malformed bounds (P0-NUM-DEBUG)
- **Root cause #1 (BLOCKER, stack overflow / SIGABRT):** `canonical_combine`'s length guard only
  diverts WRONG-length `bounds` to the well-formed fallback; a malformed `bounds` whose
  `len()-1 == partials.len()` flows into `combine` on the RAW bounds. There the split index was
  `let s = (plo..=phi).find(|&k| bounds[k] == mid).unwrap_or(plo + 1)`. The `unwrap_or(plo+1)`
  progress fallback ONLY fires on `find → None` — but a non-monotonic `bounds` can make `find`
  SUCCEED at `s == plo` (the located `mid` coincides with `bounds[plo]`), so the right child
  `combine(_, _, s, phi)` equals the parent `[plo, phi)` → unbounded self-recursion. Reproducer
  (aborts "stack overflow"): `canonical_combine(&[1.0,2.0,3.0], &[3,7,4,5])` (mid=3 found at
  bounds[0] → s=0 → loops); also `&[0,9,1,13]`, `&[5,5,5,5]`. **Fix:** add a progress filter so the
  split index always satisfies `plo < s < phi`:
  `.find(...).filter(|&k| k > plo && k < phi).unwrap_or(plo + 1)`. `plo+1` provably progresses
  (`combine` only recurses when `phi-plo >= 2`). STRICT NO-OP on valid input (where `plo < s < phi`
  already holds) → byte-identity / partition-invariance proof unaffected (the 3 `.to_bits()`
  invariance sweeps stay bit-identical).
- **Root cause #2 (the prescribed fix alone was INSUFFICIENT — found by the new test's DESCENDING
  case):** the midpoint `let mid = bounds[plo] + (bounds[phi] - bounds[plo]) / 2` underflows when
  `bounds[phi] < bounds[plo]` (a descending vector like `&[8,6,4,2,0]`) → `attempt to subtract with
  overflow` panic in a checked build = ANOTHER NF-7 violation, on a DIFFERENT line than the recursion
  loop. The progress filter does not help because the panic happens BEFORE the filter. **Fix:** use
  `bounds[phi].saturating_sub(bounds[plo])`. On valid monotonic bounds `bounds[phi] >= bounds[plo]`
  so saturation never triggers → byte-identical; on descending input it yields `mid == bounds[plo]`,
  which the `plo < s < phi` filter then rejects → falls to `plo+1`. Both totality holes are now
  closed.
- **LESSON (the headline): ALWAYS test malformed inputs with a length that PASSES the guard, not
  just mismatched lengths.** The prior `combine_malformed_bounds_is_total` test only fed
  length-MISMATCHED bounds (all routed to the well-formed fallback), so it NEVER exercised the raw
  `combine` path and missed BOTH bugs. The new `combine_length_matching_nonmonotonic_bounds_is_total`
  feeds non-monotonic vectors with `bounds.len()-1 == partials.len()` (the exact reproducer
  `[3,7,4,5]`, plus `[0,9,1,13]`, `[5,5,5,5]`, and descending `[8,6,4,2,0]`) and asserts TERMINATION +
  finiteness. It ABORTS (stack overflow) on the unfiltered code and, once the filter alone was added,
  PANICS (subtract-overflow) on the descending case — only both fixes together make it pass. A second
  lesson: a "verified" prescribed fix can still leave a sibling totality hole on a code path it didn't
  touch; let the regression test (with adversarial cases) be the arbiter, not the fix spec.
- **Doc nit (same file):** `canonical_partitions` doc said it "returns `parts + 1` boundaries" but it
  frequently returns FEWER pieces (bisection stops at `hi-lo <= 1`), e.g. `canonical_partitions(13,12)`
  → 9 pieces `[0,1,3,4,6,7,9,10,11,13]`. Clarified: realized piece count is `bounds.len()-1 <= parts`;
  `canonical_combine`'s precondition references the ACTUAL returned bounds, not requested `parts`.
- Gates green: `cargo build/clippy(-D warnings)/fmt(-p)/test` all pass; 55 tests. No
  `unwrap/expect/panic/todo` in lib code (`unwrap_or` is total); `#![deny(unsafe_code)]` intact;
  std-only.

## L15 — ages-conserve: the conservation layer (P0-CONSERVE)
- **The FROZEN `transfer` signature in ARCHITECTURE §3.3 names `Reservoirs`/`ArmId`/`TransferReceipt`,
  but the JTBD + the pre-existing `stock.rs` stub both want `transfer(from: &mut Stock, to: &mut
  Stock, amount)`. Resolved: implement the `&mut Stock` form as THE single pub mutator** (returns
  `Result<TransferReceipt, ConserveError>` per the frozen return type), and model `ArmId`/`Invariant`/
  `Flux`/`Admissibility` as concrete supporting types for the closure + admissibility paths. `ArmId`
  is a pure address handle (invariant + index + ArmKind) carrying NO balance — the balance lives in
  the `Stock`. This keeps the encapsulation discipline strict while honoring the frozen *intent*.
  A future `Reservoirs` arena (if `ages-world`/`ages-engine` needs index-addressed arms) can wrap
  these without changing `transfer`'s paired-move core.
- **The single `amount` BINDING feeds both legs** (`from.debit(amount); to.credit(amount)`), so debit
  and credit are the identical bit pattern by construction — a paired flux's only residual is the
  round-off of the two `±amount` adds, always within ε_tol. Test `to_bits()` equality of the receipt
  and the credited stock to prove bit-pairing, not just `==`.
- **`transfer` must NOT enforce positivity** — it deliberately lets a stock go negative (e.g.
  `transfer(1.0→, 3.0)` ⇒ source = −2.0) because positivity is the scheduler's upstream `admissible`
  concern. A test asserting the negative result + still-closing pair documents this split (it is the
  #1 thing a reviewer will wrongly "fix").
- **`assert_closure` takes `(inv, before: &[f64], after: &[f64], n_cells)`** and checks
  `|Σ_after − Σ_before| <= epsilon_tolerance(after, n_cells)`. The ε_tol is computed over the AFTER
  arms' ABSOLUTE magnitudes (`ages_numerics::epsilon_tolerance` already does the |·| pairwise sum),
  so a near-cancelling signed Redox ledger (net≈0) is still bounded by true term magnitude (L13). Do
  NOT recompute Σ|arms| by hand — delegate to `epsilon_tolerance`.
- **Injected-residual test is a TEST-ONLY synthesized `after` slice, NOT a public mutator** — you
  fabricate `after = [100.5, 25.0]` vs `before = [100.0, 25.0]` directly and assert `assert_closure`
  returns `Err` (proving it catches an off-book delta and never clamps). A separate
  `closure_never_mutates_its_inputs` test snapshots `after` and asserts bit-identity after a failing
  check — proving READ-ONLY (no rescale/redistribute).
- **`N_cells <= 1 ⇒ ε_tol == 0`** (no pairwise add), so a single-cell closure test only passes on an
  EXACT paired move and fails a `+1e-10` perturbation — a clean way to test the zero-tolerance path
  without fighting f64 round-off.
- **Depletion-terminal (AC-P1-02c) is a `depletion_plan(from, sink, balance, r_max, ε_depletion)
  -> Option<DepletionPlan>` decision + a normal `transfer` execution.** The plan moves the WHOLE
  remaining balance so the reservoir lands at EXACTLY 0.0 (not clamped), and the global sum still
  closes because it's a paired move into the (terminal-flagged) sink arm. `ε_depletion`/`step_floor`
  live in `ConstantsTable` (provisional: 1e-9 / 1e-6). Terminal-ness is an `ArmKind` flag on `ArmId`,
  not on `Stock` (Stock stays representation-only).
- **Test-module clippy allows needed:** `#[allow(clippy::float_cmp, clippy::expect_used)]` on every
  `#[cfg(test)] mod tests` (the crate is `#![deny(clippy::expect_used)]` and conservation tests do
  exact f64 compares); add `clippy::panic` too for any `match … other => panic!(...)` assertion arm.
  Receipt's `i64→f64` and `i128→f64` projection casts need a scoped `#[allow(clippy::cast_precision_loss)]`
  (they're report-only — the pass/fail decision is exact integer equality, never the f64 cast).
- **AC-P0-06 compile_fail doctests are std-only (no trybuild):** five ```compile_fail blocks on
  `Stock`'s module doc prove `s.0 = x`, `s += x`, `*s = x`, `s.set_value(x)`, and `Stock(x)` (private
  tuple field from another crate) all fail to compile. They need a `#[doc(hidden)] pub fn
  testonly_stock(f64) -> Stock` to build an attackable `Stock` without exposing a real pub constructor
  — the helper grants NO mutation path so the invariant is intact.
- Gates green: `cargo build/clippy(-D warnings,pedantic)/fmt(-p)/test` all pass; 32 unit tests + 5
  compile_fail doctests. Coverage 99.54% line / 100% fn (transfer.rs + closure.rs at 100% lines — the
  trusted mutator + assertion); the 2 uncovered lines are test-only `panic!` assertion arms.
  `#![forbid(unsafe_code)]` intact; no `unwrap/expect/panic/todo` in lib (`unwrap_or` is total);
  std + ages-numerics + ages-constants only. Downstream `ages-world` rebuilds clean against it.

## L16 — ages-conserve: `#[doc(hidden)] pub` ≠ private; gate test-only ctors + split the AC-P0-06 proof (P0-CONSERVE-DEBUG)
- **Root cause (MAJOR, off-book constructor in the SHIPPED API):** `testonly_stock`/`testonly_stock_int`
  were `#[doc(hidden)] pub` but NOT cfg-gated. `#[doc(hidden)]` only hides from rustdoc — the fns are
  fully in the default public API, so any downstream crate could fabricate a `Stock(arbitrary)` with NO
  `transfer`, i.e. exactly the off-book quantity creation AC-P0-06 forbids. **Fix:** gate both helpers
  `#[cfg(any(test, feature = "testonly"))]` + add a NON-default `[features] testonly = []`. In-crate unit
  tests run under `--cfg test` so `crate::testonly_stock` still resolves; the default/production public API
  no longer contains the helpers (a downstream crate without the feature cannot name them).
- **The `seed` cascade (the trap THIS task actually hit):** gating only the `testonly_*` helpers left
  `Stock::seed`/`StockInt::seed` (the `pub(crate)` ctors they call) with NO caller in the default build →
  `-D dead_code` (workspace `-D warnings`) FAILED the default `cargo build`. The lib has no production
  Stock constructor at all by design (construction is crate-private), so `seed` is genuinely dead without
  the feature. **Fix:** gate `seed` with the SAME `#[cfg(any(test, feature = "testonly"))]`. Lesson: when
  you cfg-gate a helper, chase every now-unused private fn it was the sole caller of — the dead-code lint
  fires one level down.
- **AC-P0-06 external proof = TWO complementary parts, neither vacuous:**
  - **Part 1 — construction-impossibility doctests (std-only, dep-free, need NO instance):** from an
    external crate there is (correctly) no public way to construct a `Stock` *at all* — that impossibility
    IS the externally-observable AC-P0-06. Six `compile_fail` doctests on `stock.rs`: `Stock(5.0)` (E0616
    private field), `Stock::new(5.0)` (no such fn), `5.0.into()` (no `From<f64>`), + the StockInt analogues.
    They reference ONLY stable public names, so they CANNOT vacuously resolve a `testonly` symbol — the
    TRAP that naive `#[cfg(test)]`-gating creates (doctests compile as an EXTERNAL crate against the
    NON-test build, so `ages_conserve::testonly_stock` becomes unresolved and the block fails at
    name-resolution, reported `compile fail … ok`, WITHOUT reaching the intended mutation line).
  - **Part 2 — mutation-route `trybuild` harness (feature-gated):** the field-mutation routes
    (`s.0=`, `s+=`, `*s=`, `s.set_value`) need a `Stock` instance, so they live in
    `tests/compile_fail.rs` (`#![cfg(feature = "testonly")]`) + `tests/ui/*.rs`, compiled WITH
    `--features testonly` so they construct a `Stock` via the gated helper. trybuild captures the EXACT
    error in a committed `.stderr` fixture (E0616 private field, E0599 no method, E0368 no `+=`/AddAssign,
    E0614 cannot be dereferenced) → a "wrong reason" failure (unresolved name) is caught by the stderr
    diff. Generate fixtures once with `TRYBUILD=overwrite cargo test -p ages-conserve --features testonly
    --test compile_fail`, then a normal run diffs against them. trybuild (MIT/Apache-2.0) fetched fine and
    is covered by `deny.toml`'s allow-list (`licenses ok`).
- **MINOR fixed:** `transfer_int` rejected a negative `i64` via `NonFiniteAmount{amount: amount as f64}`
  (a category error — `i64` is always finite). Added `ConserveError::NegativeAmount { amount: i64 }` and
  return it for the negative-int case; the one test now matches `NegativeAmount`.
- **NIT fixed:** `testonly_stock` doc no longer claims "AC-P0-06 intact"; it now states it is a
  test/feature-only ctor ABSENT from the shipped default-feature public API.
- Gates ALL green: `cargo build -p ages-conserve` · `clippy --all-targets -- -D warnings` (default AND
  `--features testonly`) · `fmt -p --check` · `test -p` (32 unit + 6 compile_fail doctests) · `test -p
  --features testonly` (32 unit + 1 trybuild test driving 4 ui cases + 6 doctests) · `build --workspace`
  (downstream unaffected) · `deny check` (advisories/bans/licenses/sources ok). `#![forbid(unsafe_code)]`
  intact; no `unwrap/expect/panic/todo` in lib; default public API std-only.

## L17 — ages-world: the shared schema crate — split gate, type-bounded arenas, the Stock-seed gap (P0-WORLD)
- **The `Header` split version gate works by keeping the two keys FIELD-DISJOINT, and the most
  faithful split-gate TEST sets `feed_schema_version` ON THE HEADER directly — NOT via the constants
  table.** `reproduce_key() -> (u16,u64,u64) = (draw_schema_version, constants_content_fp,
  build_platform_fp)`; `render_key() -> u16 = feed_schema_version`. They share no field, so the gate
  cannot be conflated (NF-6). TRAP: `ages-constants` serializes `feed_schema_version` INTO the
  fingerprint (it is a field of the table — L09), so bumping feed *through the table* also moves
  `constants_content_fp` ⇒ reproduce_key changes too, which would make a "feed bump must not perturb
  reproduce" test FAIL spuriously. Resolution: the header carries `feed_schema_version` as its own
  axis-4 field; the layout-only-feed-bump test mutates that header field directly (exactly the
  re-render-only bump the gate must tolerate). The three legs to prove: (1) constants-content change →
  reproduce moves, render stable; (2) feed bump → render moves, reproduce stable; (3) draw-schema bump
  → reproduce moves, render stable. `Header::new(seed, table, radius)` reads draw/feed schema versions
  FROM the embedded table (their single source of truth) and computes `constants_content_fp` via
  `table.constants_content_fingerprint()` (the header RECORDS what constants COMPUTES — L09).
- **`build_platform_fp()` must fold ONLY compile-time `cfg!` info (target_pointer_width, target_endian,
  target_arch) + a `BUILD_ID` const — never runtime machine state** — so it is identical across two
  runs of the SAME binary (the reproduce gate needs that; NF-1 is per-build/platform/version, not
  absolute cross-machine). `cfg!` folds to a constant per build, so the whole fn is a per-build
  constant. The non-x86_64 / 32-/16-bit `cfg!` fallback arms are the ONLY uncovered lines (provably
  unreachable on the pinned x86-64-v2 baseline — same pattern as grid L10 / numerics L13 cfg arms);
  99.2% line / 100% fn cleared the ≥90% bar with margin.
- **Type-level bounded growth = one `FixedCap<T, const N: usize>` boxed-array primitive with NO
  `push`/`insert`/`extend`/`reserve` and a PRIVATE `slots` field.** Every discrete-entity container
  (figures cast, per-cell lineage arena `CellArena<_,K>`, knowledge arena's three arrays, trait vec)
  is built on it; refs are integer newtypes (`NodeId`/`EdgeId`/`RecordRef`), never pointers. The
  grow-route is uncompilable: a `compile_fail` doctest (std-only, no trybuild) proves `cast.push(..)`,
  `cast.extend(..)`, and `cast.slots` (private field) all fail to compile from an external crate.
  Occupancy is the element type's own state (`FigureSlot::Empty`/`Node::Empty`), NEVER a length
  counter — so a full cast blocks promotion (→ `PromotionDeferred`) by array bound, not a runtime
  count. `clippy::pedantic` then DEMANDS `impl IntoIterator for &FixedCap` (iter_without_into_iter) —
  add it or `iter()` won't lint-pass with `--all-targets`.
- **The Stock-seed CONTRACT GAP (resolved, but flag for an ages-conserve follow-up):** `WorldState`'s
  conserved-reservoir cell arrays are `Vec<Stock>` per the FROZEN §3.2 shape, but `ages-conserve`
  (frozen/accepted) exposes NO production `Stock` constructor — `transfer` is the only public
  *mutator*, and after L16 the `testonly_stock` seed ctor is `#[cfg(any(test, feature="testonly"))]`,
  ABSENT from the default API. A reservoir array must EXIST before the first transfer can debit/credit
  it, so world genuinely needs a genesis-construction door. Resolution that touches only world: enable
  `ages-conserve`'s non-default `testonly` feature in world's `Cargo.toml` and seed the genesis zero
  balance via `ages_conserve::testonly_stock(0.0)` in ONE private `seed_zero_stock()` helper. This
  grants NO mutation path (the returned `Stock` still has no `pub` write route → AC-P0-06 intact), but
  it DOES pull a "test-only" symbol into a production dependency — the clean long-term fix is a
  production `Reservoirs::seed`/`Stock::genesis(0.0)` in `ages-conserve`. Documented inline at the
  helper; this is the single place world fabricates a Stock.
- **`Event`/`CommittedEpochClass` live in ages-world, and the epoch class must be a world-LOCAL mirror
  of `ages_schedule::EpochClass`** — `ages-schedule` depends on `ages-world` (§7 DAG), so importing
  `EpochClass` into the keyframe would be a dependency cycle. Define `CommittedEpochClass` with the
  same 5 variants locally; the keyframe carries the committed class only (render-determining),
  EXCLUDING scheduler/pending-integration state ⇒ re-render-only, never a reproduce restart point.
- Gates ALL green: `cargo build -p ages-world` · `clippy -p ages-world --all-targets -- -D warnings` ·
  `fmt -p ages-world --check` · `test -p ages-world` (28 unit + 3 compile_fail doctests) · `build
  --workspace` (engine/record/cli/harness all rebuild clean against the shared schema). Coverage 99.2%
  line / 100% fn (state.rs 100%). `#![forbid(unsafe_code)]` intact; no `unwrap/expect/panic/todo` in
  lib; std + the four foundation crates only.

## L18 — D-010 applied: production `Stock::genesis` for world-init baseline; no production crate enables `testonly` (P0-CONSERVE/WORLD-DEBUG)
- **Root cause (MAJOR, AC-P0-06 re-opened in the SHIPPED binary):** L17's stopgap had `ages-world`
  enable `ages-conserve`'s non-default `testonly` feature to seed genesis reservoir stocks via the
  test-only `testonly_stock(0.0)`. Since `ages-cli` depends (transitively) on `ages-world`, that pulled
  the off-book `testonly_stock`/`testonly_stock_int`/`Stock::seed` constructors INTO the production CLI
  binary — re-opening the exact AC-P0-06 hole L16 closed. Confirmed by `cargo tree -p ages-cli -e
  features` showing `ages-conserve` feature `"testonly"` in the production tree.
- **The decisive distinction (D-010, grounded in build-plan §1.1):** AC-P0-06 forbids off-book
  **MUTATION** of a *committed* stock mid-run — `transfer` is the only `pub` MUTATOR. It does NOT forbid
  **CONSTRUCTION**. Genesis construction at world-init (t=0, setting the header/seed-prior-determined
  initial reservoir value that becomes the "before" of the first per-transition closure check) is
  legitimate and required — the world cannot be bootstrapped without it. L16's critic over-extended "no
  off-book creation" to forbid ALL construction, which is impossible.
- **Fix (spans two crates):** (1) `ages-conserve` gained PRODUCTION, un-gated `Stock::genesis(f64)` /
  `StockInt::genesis(i64)` ctors — distinct NAMED fns (NOT `new`/`From<f64>`/tuple-pub-field), documented
  as the world-init endowment / conservation-baseline ctor, explicitly a constructor NOT a mutator (no
  `pub` setter/`+=`/`DerefMut`/pub field → mutation invariant intact). `testonly_stock*`/`seed` stay
  `#[cfg(any(test, feature="testonly"))]` for the trybuild harness. (2) `ages-world` dropped
  `features = ["testonly"]` (plain path dep), repointed `seed_zero_stock()` to `Stock::genesis(0.0)`, and
  removed the now-unused `ages-numerics` dep (zero refs in src/tests).
- **The AC-P0-06 proofs stay valid and non-vacuous:** the 6 construction-impossibility compile_fail
  doctests (`Stock(5.0)` private field, `Stock::new(5.0)` no fn, `5.0.into()` no `From`, + StockInt
  analogues) remain TRUE because `genesis` is a distinct named fn, not a tuple literal / `new` / `From`.
  The trybuild mutation-route harness (no setter/`+=`/`DerefMut`) is unaffected (genesis is a ctor). Do
  NOT add `new`/`From<f64>`/pub-tuple-field — those would break the doctests and aren't needed.
- **Verify-via-cargo-tree is the gate that proves the leak is closed:** `cargo tree -p ages-cli -e
  features | grep -i testonly` MUST be EMPTY. A feature can leak silently through a single non-test dep
  edge; build/clippy/test all stay green WITH the leak (testonly only adds symbols, removes none), so the
  feature-tree grep is the ONLY gate that catches it. Make it a standing check whenever a crate exposes a
  test-only feature that a sibling could enable.
- Gates ALL green: `cargo build -p ages-conserve/-p ages-world/--workspace` · `clippy -p ages-conserve
  -p ages-world --all-targets -- -D warnings` · `fmt -p … --check` · `test -p ages-conserve` (35 unit
  [32+3 genesis] + 6 compile_fail doctests) · `test -p ages-conserve --features testonly` (trybuild: 4 ui
  cases + 6 doctests) · `test -p ages-world` (28 unit + 3 doctests) · `cargo tree -p ages-cli -e features
  | grep testonly` → **EMPTY** · `cargo deny check` (advisories/bans/licenses/sources ok).
  `#![forbid(unsafe_code)]` intact in both; no `unwrap/expect/panic/todo` in lib (all hits are inside
  `#[cfg(test)]` modules); the production default API of ages-conserve has NO mutation route except
  `transfer` (genesis is construction, not mutation).

## L19 — ages-record: the emission POLICY layer (NOT the Event type) — P0-RECORD
- **Contract split, resolved & verified:** `ages-world` owns the `Event`/`Keyframe`/`BeatKind`/
  `Diagnostic`/`CommittedEpochClass`/`AbortCause`/`StepError` **types** (FROZEN, ARCH §3.8) and
  re-exports `ArmId`/`Invariant` from ages-conserve. `ages-record` does NOT redefine `Event` — it
  `pub use ages_world::{Event, Keyframe, ...}` and adds ONLY policy: `EmissionContext<'h>` (holds
  `&Header`), `EmissionContext::emit_transition(&CommittedTransition, &StepSignals) -> Vec<Event>`,
  `emit_run_end() -> Event`, `emit_run_aborted(&StepError) -> Event`, the free `abort_cause_of`, and
  the cadence (`keyframe_due`, `KEYFRAME_CADENCE`). The record Cargo.toml already had the
  `ages-world`+`ages-constants` path deps from the skeleton — no manifest edit was needed.
- **Keyframe cadence chosen (PROVISIONAL, D-006):** `keyframe_due(prev_epoch, next_epoch, macro_tick)`
  emits a keyframe iff (a) `macro_tick == 0` (genesis anchor — the record must OPEN with a keyframe so
  re-render has a starting state), OR (b) `next_epoch != prev_epoch` (committed epoch transition — a
  render-significant boundary), OR (c) `macro_tick.is_multiple_of(KEYFRAME_CADENCE)` (periodic
  baseline, `KEYFRAME_CADENCE = 64`). Pure fn of committed state + the versioned const → byte-stable.
  Over a quiescent run the keyframe count is `1 + (steps-1)/CADENCE` ⇒ SUB-LINEAR (the NF-4 sparsity
  property AC-P0-07 asserts). Document the const as the migration target: if a `keyframe_cadence`
  field is later added to `ConstantsTable` the cadence becomes a pure fn of (state + that table field)
  with NO policy change.
- **`CommittedTransition` is the policy's INPUT VIEW and is what enforces re-render-only structurally**
  — it carries macro_tick + prev/next committed `CommittedEpochClass` + committed `RenderState` and
  has NO scheduler/sub-step/Δt field. The keyframe is built ONLY from those committed fields, and
  `ages_world::Keyframe` itself has no scheduler field, so "keyframe excludes scheduler state" is a
  COMPILE-TIME guarantee, not a runtime check. The "excludes scheduler state" test documents the
  contract (asserts the carried epoch is the NEXT/committed class); absence is enforced by the schema.
- **Emit order is FIXED & deterministic:** keyframe (iff due) → beats (emit order) → promotion_deferred
  (per civ, emit order) → diagnostics (emit order). `StepSignals` holds `Vec`s (append-only, NEVER a
  HashMap) so the order is the kernel's emit order with no nondeterminism. `RunEnd`/`RunAborted` are
  SEPARATE run-terminal fns (a transition is not a terminal) — do not fold them into `emit_transition`.
- **`AbortCause` (FROZEN, 3 variants) has no "schema" cause** but `StepError` has a `Schema(_)` variant.
  Resolved: `abort_cause_of` maps `Schema(_) → AbortCause::PanicUnwind` (the closest FROZEN "unexpected
  internal abort" cause); `ConservationResidual`/`AdmissibilityExhausted` map to their like-named
  causes. Documented at the fn + crate docs so a reviewer doesn't read it as a bug.
- **Feed/split-gate plumbing:** `EmissionContext::feed_schema_version()` returns `header.render_key()`
  (== `feed_schema_version`) and NOTHING else — the record layout is versioned by the re-render axis
  only; no reproduce axis (draw-schema/constants-content/build) is folded into a keyframe. Test proves
  a feed bump moves it and a draw-schema bump does NOT (NF-6). The gate LOGIC stays in world's
  `render_key`; record just respects the layout-versioning.
- **clippy quirks hit (stable 1.94.1, pedantic via workspace):** `x % K == 0` trips
  `clippy::manual_is_multiple_of` (in `clippy::all`) → use `x.is_multiple_of(K)`; `assert!(CONST > 1)`
  trips `clippy::assertions_on_constants` → wrap as `const { assert!(...) }`. The test module needs
  `#[allow(clippy::panic)]` (match-arm `panic!` assertions trip the crate `#![deny(clippy::panic)]`);
  `count() as u64` did NOT trip a cast lint here (small loop). No `float_cmp` issues (the record is all
  integer/enum/Vec — no f64 compares).
- **Sibling-crate breakage is NOT yours:** `cargo build --workspace` FAILED in `ages-schedule` (an
  in-flight crate with uncommitted edits + untracked `classify.rs`/`nesting.rs` by a parallel agent;
  zero refs to ages-record). Verify YOUR scope with `cargo build -p ages-record` + its dep closure
  (`-p ages-world -p ages-conserve -p ages-constants -p ages-numerics -p ages-grid`) → all clean. Same
  pattern as L10's "fmt/clippy are crate-scoped; don't touch the sibling".
- Gates green: `cargo build -p ages-record` · `clippy -p ages-record --all-targets -- -D warnings` ·
  `fmt -p ages-record -- --check` (exit 0; the nightly imports_granularity warnings are inert, L08) ·
  `test -p ages-record` (18 unit tests). Coverage 98.7% line / 100% fn (cadence.rs 100%/100%); the 4
  missed lines are test-only `panic!` assertion arms (unreachable on green tests). `#![forbid(unsafe_code)]`
  intact; no `unwrap/expect/panic/todo` in lib; std + ages-world + ages-constants only.

## L21 — Agent stall recovery (P0-SCHED): finalize + gate, don't re-dispatch
- A background implementer can **stall/die at finalization** — producing substantively complete,
  gate-passing code (built clean, 36 tests passed) but never running its final `cargo fmt`, never
  appending LEARNINGS, never sending a completion notification. Signature: stale src mtimes (hours
  old) + `fmt` exit 1 + no LEARNINGS entry + no task-completion message.
- **Recovery (orchestrator):** do NOT re-dispatch from scratch (wastes passing work). Sanity-check the
  API is real (not a stub) via grep, run `cargo fmt -p <crate>` to finalize, re-run ALL gates
  (build/clippy/fmt/test/coverage + `--workspace`), commit as a gate-green checkpoint, then dispatch a
  FRESH critic (the dead implementer ≠ critic, so the fresh-eyes rule is preserved). Health checks that
  compare file mtimes vs. `date` are how you DETECT the stall — add this to periodic health sweeps.

## L22 — D-011 is a WHOLE-WORLDSTATE property: every Stock-bearing reservoir must be private + transfer-mediated, and conserved quantity must not live in a `Copy` struct behind a `pub` arena
The engine-host's D-011 closure took THREE fresh-eyes rounds, each finding a real off-book route the
gates (build/clippy/fmt/test) sailed past:
- **R1**: encapsulating the `Stock` TYPE (no pub mutator — AC-P0-06) is NOT enough at the SYSTEM level.
  A `pub nutrient: Vec<Stock>` lets `nutrient[i]=nutrient[j]` duplicate quantity off-book (`Stock: Copy`).
  Fix: PRIVATE array + a `transfer`-mediated accessor only.
- **R1.5 (the moved-hole trap)**: the first fix exposed `pub detach_nutrient/attach_nutrient/NutrientCells`
  — an OPAQUE token with a public detach/attach pair is *also* an off-book route (attach a forged token,
  or move between worlds), and a sum-neutral per-cell redistribution PASSES the global-sum closure check
  silently. Encapsulation that just relocates the pub write surface fails. Fix: a SCOPED accessor
  `WorldState::with_reservoirs(|next, arms| ...)` that detaches/reattaches internally (`mem::take`),
  with `Reservoirs` carrying a PRIVATE ctor — so an engine can neither name nor inject a token. This also
  resolves the frozen `advance(&mut next, &mut arms)` double-`&mut` aliasing WITHOUT unsafe.
- **R2**: D-011 named TWO reservoirs; the fix closed only `nutrient`. `LineageSlot.population: pub Stock`
  inside a `Copy` struct reached via `pub biosphere` + `CellArena::get_mut/set` is off-book-fabricable
  (`slot.population = Stock::genesis(..)`) AND Copy-duplicable (`b.population = a.population`), uncaught
  by a nutrient-only closure check. Fix: pull conserved quantity OUT of the `Copy`/freely-mutable slot
  entirely into its own PRIVATE encapsulated reservoir array; the slot keeps only non-conserved data.
**Rule for every future engine that holds conserved quantity:** (1) the reservoir array is a PRIVATE
field, never `pub`; (2) the ONLY public mutator is a paired `conserve::transfer` route (no pub method
returns `&mut Stock`/`&mut [Stock]`/`get_mut` to it); (3) conserved `Stock` must NOT be a field of any
`Copy`/`Clone` struct exposed through a `pub` arena (Copy/Clone = a silent duplication route); (4) prove
each closed with a trybuild compile-fail fixture; (5) closure checks are GLOBAL-SUM and CANNOT catch a
sum-neutral off-book per-cell move — the compile-time route-closure is the real guarantee, not the runtime
check. When adding a reservoir, AUDIT all of WorldState (`grep` every `Stock`/`StockInt` + every pub
`&mut`-to-quantity), don't just encapsulate the one you added.

## L23 — Don't apply cosmetic NITs that churn an already-accepted, determinism-sensitive crate
A re-critic's cosmetic `Vec::with_capacity` pre-size suggestion, applied inline, provoked a clippy
redundant-closure error and a rustfmt reflow in `ages-schedule` (already accepted, AC-P0-03-bearing).
Per D-009 a NIT may be DISMISSED with rationale. Reverted to the byte-identical critic-reviewed form
rather than fight the toolchain over a no-behavior-change micro-opt. Inline NIT resolution is for edits
that are genuinely trivial AND gate-clean on the first try; if a "cosmetic" edit starts a clippy/fmt
cascade in verified code, dismiss it — the value is negative.

## L24 — Critics must clean up probe scaffolding; orchestrator verifies tree-clean before each commit
A prior critic session left an untracked `crates/engines/tests/zz_critic_probe.rs` in the repo. An untracked
file under a crate's `tests/` dir is compiled by `cargo clippy/test --all-targets`, so a leftover probe can
break the NEXT task's `--all-targets` gate (and `git add -A` would silently COMMIT it into a deliverable).
Mitigations now standard: (1) critic briefs say "use /tmp, delete probes, leave tree clean"; (2) the
orchestrator checks `git status` and inspects any untracked file BEFORE committing — never blindly `git add -A`
a critic's stray scaffolding; (3) prefer path-scoped `git add <owned paths>` for acceptance commits when a
read-only critic is/was active. Caught here (the stray was never committed; a later critic removed it).

## L25 — Scaffold a multi-task crate as pre-declared doc-only module stubs + the FULL per-crate lint header
For a crate split across serialized waves (P15 ledger/stubs/driver/solver), the Wave-A scaffold should: (1)
pre-declare EVERY `pub mod` in `lib.rs` and create each module file as a doc-only (`//!`-only) compiling stub —
a file with just a doc comment is a valid empty module, so later tasks edit ONLY their own file and never collide
on the crate root (the ages-numerics L10 discipline); (2) carry the SAME per-crate lint header every other lib
crate has — `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]` (these are not yet
stable as workspace-lint keys, so each lib sets them locally; all 12 kernel libs carry it). Adding it in the
scaffold means every later wave inherits the no-unwrap/panic/todo discipline for free instead of each re-adding or
silently diverging. A `publish=false` integration-test harness crate needs a real test target: one trivial
`#[test] fn scaffold_compiles(){}` is the minimal way. `cargo build` auto-regenerates `Cargo.lock` with the new
members — expected churn, not a stray artifact.

## L26 — Re-run fmt/clippy YOURSELF; rustfmt `reorder_modules` re-sorts `pub mod` lists
P15-CRATE-SCAFFOLD's implementer self-reported "fmt green" but `cargo fmt --check` actually exited 1: rustfmt's
default `reorder_modules` alphabetically sorts a `pub mod a; pub mod b; ...` block, and the implementer had
written them in dependency-narrative order (ledger, stubs, driver, solver), which rustfmt rewrites to
driver/ledger/solver/stubs. Caught ONLY because the orchestrator independently re-ran the objective gates rather
than trusting the agent's report — exactly the critic-loop rule "OBJECTIVE TOOL CHECKS FIRST, verified by the
orchestrator." Lesson: the order you write `pub mod`/`use` lists is irrelevant (rustfmt owns it); and never accept
an implementer's gate claim without re-running build+clippy+fmt+test yourself before invoking model critics.

## L27 — ages-feasibility ledger core: the LiveDof/SourceConst split is REAL, and the §5 "71" needs a documented 1-row-per-table-line convention (P15-LEDGER-CORE)
- **`ages-feasibility` does NOT depend on `ages-conserve` directly** — it has `ages-world` (+ constants/
  numerics/schedule/engine/engines). `Stock`/`Invariant`/`SpeciesId` and the mode enums
  (`ClimateMode`/`TectonicMode`/`WorldState`) are all RE-EXPORTED at the `ages_world` crate ROOT
  (`pub use ages_world::{...}`), NOT at `ages_world::state::` (the `state` module is private). Import from
  `ages_world::{...}`; `use ages_conserve::...` fails to compile (unresolved crate). A wrong import cascades
  into spurious E0282 "type annotations needed" on `Stock::value()` closures — fix the import first, the
  inference errors evaporate.
- **The honesty split (D-026/D-001) lands cleanly as `Actuation::LiveTableField(TableField)` vs
  `SourceConst`.** Make `TableField` an enum of the genuine `ConstantsTable` scalar slots (array fields
  carry a `usize` index variant; the 7 `caps.*` via a nested `CapField`) with `read(&table)->f64` +
  `perturbed(&table, value)->ConstantsTable` (pure, returns a fresh table) — that IS the "produce a
  perturbed ConstantsTable from a candidate" operation P15-SOLVER needs, with no boxed closure (so the
  ledger stays `Clone`/`Debug`/`PartialEq` and trivially deterministic). The seed's LiveTableField subset
  is EXACTLY the §5.0 substrate rows (8); a test asserts `is_live() == (owner == Substrate)` for every DoF.
- **Transcribing "71 DoF" needs a stated 1-row-per-§5-TABLE-LINE convention, because several §5 lines are
  paired/triple consts** (`DYNAMO_ON_CODE`/`OFF_CODE`, `CARBON_BASELINE`/`NITROGEN_BASELINE`, the albedo
  triple, `LIP_BEAT_BASE`/`LABELS`, `gate_bands[0..4]`). I transcribed ONE DoF per §5 table LINE (collapsing
  a paired const to one DoF on the representative value), which makes the per-owner counts land EXACTLY on
  §5.7's 8/12/9/17/5/10/10 = 71. Pin BOTH the total (`len()==71`) AND the per-owner counts (L09 discipline) —
  the per-owner test is what catches a mis-collapsed pair. Tuned consts: I used the post-D-022 engine-source
  values (RUNAWAY_TEMP=2.2, SNOWBALL_TEMP=0.6, FORCING_SWING=5.0, LIP_THRESHOLD=0.993,
  LIP_TECTONIC_BIAS=0.005), spot-verified against `crates/engines/src/{climate,geology_deep}.rs` — they match §5.
- **`search_bounds` convention (documented, defensible — D-006 grades MEMBERSHIP not numbers):** symmetric
  `±50%` multiplicative around the provisional value, ordered for either sign (a swap branch for `v<0`),
  CLAMPED to `[0,1]` for fraction/probability-valued consts, and a one-sided `(0, 0.5)` for the single
  `0.0`-valued lever. A test asserts `lo <= provisional <= hi` for all 71.
- **Windowed deciding scalars (boom-bust amplitude, quiescent span) need a driver-supplied TRACE, not just
  `&WorldState`.** Resolved with a `ScalarInput<'a> { state, population_trace, activity_trace }` carrier (the
  driver populates the traces; `ScalarInput::from_state` gives empty traces). Windowed readers return a
  documented default (0 / single-sample fallback) on an empty trace, so EVERY reader is a total pure fn
  (NF-1/NF-7). `ScalarSource` is a `Copy` enum of named readers (not a boxed `Fn`) → deterministic + dumpable.
- **clippy `-D pedantic` friction on a doc-heavy ledger:** `doc_markdown` floods on domain jargon
  (`DoF`/`DoFs`, `P15-*`, `P1-PLAN`, `ε_tol`, `center/half_width`) — a module-scoped
  `#![allow(clippy::doc_markdown)]` (with a rationale comment) is the right call vs backticking every prose
  acronym (L08/L23). `format!()`-into-`push_str` trips `format_push_string` → use `writeln!(out, ...)` with
  `use std::fmt::Write` and `let _ =` the infallible Result (no `.unwrap()` — the crate denies it). Two
  100-line `pub fn` seeds trip `too_many_lines` + `vec_init_then_push` → split into per-§5-section helper
  fns returning `vec![...]` and `.extend()` them (also more readable). `&CellArena` IS `IntoIterator` (L17),
  so `for slot in cell.iter()` trips `explicit_iter_loop` → `for slot in cell`.
- Gates ALL green: `cargo build/clippy(-D warnings, pedantic)/fmt --check/test -p ages-feasibility`
  (29 unit tests) · `cargo test --workspace` (543 passed = prior 518 + 25, nothing broken). Coverage 99.73%
  line / 100% fn on ledger.rs (2 uncovered = a defensive all-infinite reservoir fallback + a test-only
  failure-path format arg). Only `crates/feasibility/src/ledger.rs` modified; did NOT touch lib.rs/stubs/
  driver/solver. `#![forbid(unsafe_code)]` (inherited) intact; no unwrap/expect/panic/todo in lib.

## L28 — A partially-applied fixer landing: lib migrated, tests NOT — `cargo build -p` is GREEN but `--all-targets` fails (P15-LEDGER-CORE re-fix)
- **Symptom:** the ledger.rs working tree had the M1/MINOR-2/MINOR-3/m1/m2/n3 resolutions ALREADY applied in
  the LIB body (the `MeanActivity`→`Activity` variant rename, the `PhosphorusArmSum`/`PopulationArmSum` readers
  + their two `arm_balance_constraints`, the `violation_magnitude` method + tightened docs), but the
  `#[cfg(test)]` module still referenced the OLD API (`ScalarSource::MeanActivity` ×3) and asserted the OLD
  totals (`constraints.len() == 16`, "7 arm-balance"). `cargo build -p ages-feasibility` was GREEN (lib only) —
  the breakage ONLY surfaced under `--all-targets` (E0599 no variant `MeanActivity`). LESSON: when a rename /
  count-changing edit is "already applied", grep the WHOLE file (lib AND tests) for the OLD name + the OLD
  magic numbers before declaring done; `build -p` does not compile the test target, so always run
  `build -p <crate> --all-targets` (or `clippy --all-targets`) as the real "does it compile" gate.
- **The two new readers are covered by the EXISTING genesis test for free:** `WorldState::with_dims(n_cells, n_civ)`
  seeds `nutrient: vec![zero; n_cells]` AND `lineage_population: vec![CellArena::filled(zero); n_cells]` (K slots
  per cell, INDEPENDENT of `n_civ`), so at `with_dims(8, 0)` both the `abs_sum(nutrient())` loop and the
  `population_arm_sum` cell×slot loop bodies execute (over zero values) — adding two asserts to the genesis-readers
  test covers the new `evaluate` arms without a populated-state fixture.
- **M1 trap test = assert all THREE agree on infeasibility while the raw residual is negative:** for an
  `AtLeast`/`Floor` band with a scalar BELOW the region, `signed_residual() < 0` (and `<= 0`, the misleading
  predicate) AND `is_satisfied()/contains() == false` AND `violation_magnitude() > 0`. The `<= 0` assert makes the
  "a solver using `residual <= 0` would silently PASS this" trap explicit in the test, not just the doc.
- **Test-module clippy:** the module carries ONLY `#[allow(clippy::float_cmp)]`; the crate denies `expect_used`,
  so a `.expect(...)` in a new test FAILS clippy even though the lib is fine. Keep new test assertions to
  `assert!`/`assert_eq!` over `Option` (`x.map(...)`/`x.and_then(...)` then `assert_eq!(_, Some(_))`) rather than
  `.expect()`/`.unwrap()` to stay inside the existing allow set (no new allow needed).
- Re-fix gates ALL green: `cargo build -p ages-feasibility --all-targets` · `clippy --all-targets -- -D warnings` ·
  `fmt --check` (after `cargo fmt`, L26) · `test -p ages-feasibility` (33 unit = prior 29 + 4) · `test --workspace`
  (all green, 0 fail) · `llvm-cov -p` 99.76% line / 100% fn on ledger.rs (2 uncovered = the same defensive
  fallback + test-only format arg, L27). Only `crates/feasibility/src/ledger.rs` + this LEARNINGS line modified.

## L29 — ages-feasibility crude stubs: ledger hooks pre-landed by Wave B, the `LiveStubParam` arms + a testonly dev-dep were the gaps (P15-STUBS)
- **The additive ledger.rs hooks were ALREADY committed by P15-LEDGER-CORE (Wave B):** `Actuation::LiveStubParam
  { index }` + its `is_live()`/`table_field()`/`stub_param_index()` arms, the `ScalarInput::stub_params` field +
  `from_state` default, and the FIVE `ScalarSource` stub variants (`MindReachability`/`ScienceDiscovery`/
  `IntelligenceRarity`/`RoadAntichainClusters`/`PerPathParityStraddle`) all dispatching to `crate::stubs::*`
  were present in the working tree at task start. P15-STUBS' real ledger work was therefore only (a) WRITING the
  five `crate::stubs::*` free fns the `evaluate()` arms call (the crate did NOT compile until then — E0425), and
  (b) the two arms a new enum variant ALWAYS forces but a doc-only patch forgets: the `Ledger::dump()` `match
  d.actuation` got `LiveStubParam { index } => "LIVE-STUB stub_params[{index}]"`, and the two `#[cfg(test)]`
  `ScalarInput { .. }` STRUCT LITERALS (boom-bust + quiescent-span tests) needed the new `stub_params: &[]` field
  (E0063 missing field). LESSON: when a struct gains a field or an enum a variant "additively", `cargo build -p`
  the LIB may still fail on exhaustive `match`es, and `--all-targets` additionally fails on test struct-literals —
  grep the whole file for every `match <that enum>` and every `<that struct> {` literal (L28's "build -p doesn't
  compile tests" generalized to struct-literal field-completeness).
- **The P1-seed `is_live ⟺ Substrate` invariant was PRESERVED, not weakened, because the stub DoFs live in a
  SEPARATE list.** `stub_dofs()` is its own `Vec<Dof>` (the solver/ledger CONCATENATES it onto `p1_seed_dofs()`);
  `p1_seed_dofs()` is unchanged, so `live_table_field_subset_is_exactly_the_substrate_rows` (which asserts
  `is_live() == (owner==Substrate)` over `p1_seed_dofs()` ONLY) still holds — no stub DoF is in that list. This is
  the "scope the P1 test to `p1_seed_dofs()`" option the task preferred over weakening the invariant; it needed NO
  edit because the test was already scoped to the seed fn (not the concatenated ledger).
- **A populated-biosphere non-vacuity test needs `ages-world`'s `testonly` feature — add it as a DEV-dependency,
  never a runtime one.** The biosphere-based stub readers (`science_discovery`, `intelligence_rarity`) read
  `state.lineage_population()`, which is all-zero at `WorldState::with_dims(...)` genesis, so a lever monotonicity
  test (raise `k_sci`, scalar must rise) is VACUOUS unless the biosphere is seeded. The only genesis seeder,
  `WorldState::seed_lineage_population`, is `#[cfg(any(test, feature="testonly"))]` (D-010 — a legit genesis ctor,
  NOT a mid-run mutator). Enable it via `[dev-dependencies] ages-world = { path="../world", features=["testonly"] }`
  — this leaves the PRODUCTION `[dependencies] ages-world` (default features) untouched, so AC-P0-06 stays intact
  in the shipped crate (L18). `[dev-dependencies]` + `[dependencies]` on the same path crate is a valid Cargo
  feature-union for the TEST build only.
- **Non-vacuity/monotonicity discipline (mirrors the multirate harness):** each `k_*` lever has a test proving it
  MOVES its scalar — the three floor stubs (mind/science via sigmoid, intel/road linear) assert `scalar(k_hi) >
  scalar(k_lo)` AND that a large `k` SATISFIES the band; the straddle stub asserts raising `|k_straddle|` pushes
  the signed scalar OUT of its two-sided gate band (small k IN, large k OUT) — proving the lever is real in BOTH
  band senses. A numerically-stable `sigmoid` (branch on `sign(x)` so neither `e^{x}` nor `e^{-x}` overflows; std
  `f64::exp` per NF-1, the engines' libm path) keeps every reader total in `(0,1)` incl. `±∞`.
- **Stub HONESTY (D-001) is enforced in the IDENTIFIERS, not just docs:** DoF ids are `STUB:k_mind` etc. and
  constraint ids `STUB:mind_reachable` etc. (the `STUB:` prefix), each fn/module doc opens "STUB — abstract
  parametric scalar stand-in, NOT a real engine (D-001); crude is correct, over-building real P2/P3 is OUT
  (M4/M5)". Owner is labelled by nearest real domain (`Owner::Life` for the P2/P5 civ-adjacent stubs) — no new
  `Owner` variant needed (the task's "or a dedicated label" option was unnecessary).
- **Gates (my files clean; the parallel P15-DRIVER mid-flight):** `cargo build -p ages-feasibility` GREEN; clippy
  `--all-targets -D warnings` reports issues ONLY in `driver.rs` (parallel task — `as usize` casts, missing
  backticks, a `.clone()` on Copy, a complex type) — ZERO on stubs.rs/ledger.rs (greppable). `cargo fmt --check`
  fails ONLY in the parallel `tests/zz_driver_probe.rs`; `rustfmt --check` on stubs.rs+ledger.rs = exit 0. `test
  -p` = 54 passed, the 2 fails are both `driver::tests::*` (parallel); stubs:: 17/17 + ledger:: 33/33 green.
  `test --workspace` = one FAILED line, both fails driver.rs. `llvm-cov` (skip the 2 failing driver tests):
  stubs.rs 99.67% line / 100% fn (1 uncovered = a test-only unreachable `panic!` assert arm), ledger.rs 99.54%
  line / 100% fn. Modified: stubs.rs, ledger.rs (additive — dump arm + 2 test literals), Cargo.toml (dev-dep),
  this line. Did NOT touch driver.rs / solver.rs / lib.rs.

## L30 — ages-feasibility reduced-grid driver: engines read constants ONLY via the planned Schedule; population is genesis-zero without the testonly seed door (P15-DRIVER)
- **`run_reduced(constants, seed) -> Result<ReducedOutcome, DriverError>`** drives `full_life_set()`
  through the pure `step_with` kernel on `REDUCED_N_CELLS = 8` cells for `MACRO_TICK_BUDGET = 48` macro
  ticks, sampling one `(population_total, activity)` pair per tick into two `Vec<f64>` traces that MATCH the
  ledger's `ScalarInput { population_trace: &[f64], activity_trace: &[f64] }` element types. `ReducedOutcome
  { state: WorldState, population_trace, activity_trace }`. Determinism (NF-1) is INHERITED from `step_with`
  (no RNG/clock/thread introduced); two calls are byte-identical (final `conserved_arm_magnitudes` bits + both
  traces). Pure fn of `(constants, seed)`; the Header is `Header::new(seed, {constants with n_cells_default =
  REDUCED_N_CELLS}, 1.0)` so it fingerprints the FULL candidate table (D-007) while keeping the grid small.
- **THE KEY FINDING (drives lever-responsiveness): the engines read NO `ConstantsTable` directly.** The frozen
  `Engine::advance(ctx, prev, next, arms, sched, evs)` has NO `&ConstantsTable` param — the table reaches the
  engines ONLY through the `Schedule` (`n_sub`, `dt_macro`, `epoch`). I FIRST drove with a FIXED `Schedule {
  dt_macro: DT_MACRO_BASE, n_sub: 4, .. }` and found NO `TableField` lever moved the committed aggregates
  (PriorSpread/Lambda/NSub/StepFloor/gate-bands all changed 0/30 seeds) — `prior_spread` is in fact read by
  NOBODY (`grep prior_spread crates/{engines,engine,schedule}/src` → no engine reads it; the priors flow only
  through `ages-numerics` quantile expansion the engines don't call). FIX: re-plan the schedule each tick via
  `plan_step(&committed, REDUCED_EPOCH, &header.constants)` (the production CLI path, a pure fn). Then
  `NSub[REDUCED_EPOCH.index()]` moves `Schedule.n_sub` (2→16) → moves the firing structure → moves the
  committed trajectory on 12/12 seeds. LESSON for the solver/P5: a `LiveTableField` is feasibility-actuatable
  ONLY if it shapes the `Schedule` (n_sub / step_floor-shrunk dt) or is read by an engine — most table fields
  (prior_spread, lambda, gate-bands) do NOT surface in a short genesis-zero full-set run. This is the D-026
  honesty split made concrete at the driver.
- **Population is structurally genesis-ZERO in LIBRARY code.** `WorldState::from_header` seeds every lineage
  reservoir to `0.0`; Life's boom-bust needs a SEEDED starter biosphere (the `life.rs` AC-P1-04 test calls
  `seed_lineage_population(c, LIVE_SLOT, 0.2)` + `SEED_SLOT, 1000.0`), but `seed_lineage_population` is
  `#[cfg(any(test, feature="testonly"))]` (the AC-P0-06 firewall, L18) — ABSENT from the default-features API a
  LIBRARY crate sees. So the `population_trace` is honestly flat at 0 on the production path; the `activity`
  channel carries the non-vacuous window signal (a 0.5→1.0 transient, varies on ~29/40 seeds). Do NOT enable
  `ages-world/testonly` as a NON-dev dep of `ages-feasibility` to fake a biosphere — it is a leaf consumer but
  `harness/feasibility` depends on it, and the rule (D-010/L18) is "no PRODUCTION crate enables testonly";
  P15-STUBS already added it ONLY as a `[dev-dependencies]` for its own tests. The trace REPRESENTATION is
  correct, so when P5 runs the solver with a seeded biosphere (under testonly, off the prod tree) the population
  channel becomes non-degenerate for free. Non-vacuity test asserts the `activity` channel moves; documented
  honestly rather than fabricating population.
- **NF-7 error: a driver-local `DriverError { EngineSet(EngineSetError), Step(StepError) }` (with `From` for
  both)** honestly distinguishes the two failure modes — `full_life_set()?` (structurally can't fail, IDs 1..=6)
  vs a macro step's `StepError` (the real path: conservation residual past tol). Do NOT map the engine-set error
  onto `StepError::Schema(SchemaError)` — `Schema` takes a typed `SchemaError` enum (not a `String`) and the
  category is wrong; a small local error enum is the honest shape. The two `From` impls + the error-shape are
  uncovered by a closing run, so a direct unit test of the conversions covers them (a real contract test, not
  padding) → driver.rs 99.25% line / 100% fn (1 uncovered = the `usize::try_from(MACRO_TICK_BUDGET).unwrap_or(0)`
  overflow fallback, unreachable on 64-bit).
- **Gates ALL green** (driver.rs only): `build -p` · `clippy --all-targets -D warnings` (needed a module-scoped
  `#![allow(clippy::doc_markdown)]` for `DoF`/`SoA`/`NF-*` prose per L27, a `type OutcomeBits` alias for the
  test fingerprint's complex tuple, `cast_possible_truncation` in the test-allow set, and `*constants` not
  `.clone()` — `ConstantsTable: Copy`) · `fmt --check` · `test -p` (58 = my 8 driver + 17 stubs + 33 ledger;
  driver:: 8/8) · `test --workspace` (all green, 0 fail) · `llvm-cov` driver.rs 99.25%/100%. Modified ONLY
  `crates/feasibility/src/driver.rs` + this LEARNINGS entry. NOTE: `cargo fmt -p ages-feasibility` formats the
  WHOLE crate (touched stubs.rs cosmetically) — prefer `rustfmt --edition 2021 <file>` on driver.rs alone when a
  parallel task owns sibling files; stubs.rs stayed idempotently fmt-clean so no harm, flagged for the orchestrator.

## L31 — P1.5 driver-fix (D-028): the live n_sub lever needs BOTH re-classification AND a seeded biosphere; boom-bust lives in the LIVE slot, not the conserved total (P15-DRIVER-FIX)
- **The genesis-zero `perturbed_constants_change_the_outcome` test was passing on the OLD fixed-epoch
  code by perturbing `NSub(1)` — but that is NOT the DoF the solver sweeps (the seed exposes `NSub(4)`,
  CatastropheActive), and under the production-faithful per-tick re-classifier the genesis-ZERO run
  visits only epochs 0 and 4 (never 1), so `NSub(1)` becomes inert.** EX-SCHED MAJOR-1 was real. Two
  conditions are BOTH required for the seed's swept `n_sub` lever to genuinely move `run_reduced`:
  (1) **re-classify each tick** via `ages_schedule::classify(prev, prev_epoch, c)` (the CLI path) so the
  run VISITS `CatastropheActive` (index 4) — proven empirically: a seeded biosphere ramps
  Quiescent→Active→Catastrophe and spends 25-46 of 48 ticks at epoch 4; (2) a **seeded biosphere** to
  exercise the full DEMOGRAPHIC channel. CORRECTION (round-2 critic): on the genesis-ZERO world the
  ABIOTIC activity/conserved-arm trajectory DOES respond to `n_sub` (perturbing `NSub(4)` moves ~35/40
  genesis-zero seeds — climate/tectonic still tip to epoch 4 with zero biosphere); only the
  `population_trace` is flat there. So the seeded path is required for the DEMOGRAPHIC responsiveness,
  not for n_sub liveness per se. The responsiveness test runs on a seeded world perturbing the ACTUAL
  `p1_seed_dofs()` n_sub DoF (`NSub(4)`); verified moving on 39/40 seeds. The other 7 substrate levers stay inert
  (engines hardcode consts) — documented per D-028 item 1, NOT made live (P5 engine-wiring is out of scope).
- **Boom-bust is in the LIVE slot ONLY — the conserved Σ-over-all-slots Population total is FLAT by
  construction.** Births move SEED_SLOT→LIVE_SLOT, deaths move LIVE_SLOT→DEATH_SLOT — all WITHIN the
  conserved pool, so `population_arm_sum` (Σ|value| over all slots) is invariant (8001.6 every tick on a
  seeded run) and `BoomBustAmplitude` over it is trivially 0. The driver's `population_trace` therefore
  samples the standing **LIVE cohort** (`Σ value` over LIVE_SLOT=0 of each cell), which oscillates
  (amplitude 13-25 on seeded runs). This DECOUPLES the trace from `standing_population_total` (the
  conserved-total helper, now `#[cfg(test)]` since the run no longer uses it — only a test proves it
  still equals the ledger's `PopulationArmSum` membership reader). LESSON: when a "population trace"
  must show boom-bust, sample the OSCILLATING cohort slot, not the CONSERVED pool total — conservation
  flattens the latter.
- **Injection entry point (D-028 2(b)): `run_reduced_from_state(initial: WorldState, constants, seed)`**
  drives from a caller-supplied state; `run_reduced` is the genesis-zero wrapper (`from_header` →
  delegate). `reduced_header(constants, seed)` is `pub` so the harness sizes its seeded state to the
  SAME `REDUCED_N_CELLS` grid. The LIBRARY never calls `seed_lineage_population` (testonly, AC-P0-06
  firewall L18); the HARNESS / `#[cfg(test)]` tests seed via the `ages-world/testonly` DEV-dep. Verified
  `cargo tree -p ages-cli -e features | grep testonly` stays EMPTY (prod tree clean).
- **`QuiescentSpan` band (D-028 2(c) / MINOR-1):** committed `activity` is MONOTONE non-decreasing and
  sampled POST-step, so genesis-0 is never in the trace and the old `any(a <= 0.0)` is permanently false
  on any tip-at-tick-0 seed. Fixed to "MIN over the trace `<= QUIESCENT_ACTIVITY_MAX` (provisional 0.1,
  D-006)" — robust on the monotone axis, total (a NaN sample doesn't lower the min), order-invariant.
  The min-loop (not `.min()`) avoids `Option`/`float_cmp` and is panic-free. Only the `quiescent_span`
  reader + its doc/const/test changed — no other ScalarSource reader / the 71-DoF seed / other constraints.
- **`#[cfg(test)]` on a lib fn used only by tests:** after the trace switched to the LIVE cohort,
  `standing_population_total` was dead in the lib body → `-D dead_code` failed `cargo build -p` (lib).
  Gate it `#[cfg(test)]` (it now only proves the conserved-total↔reader equivalence in a test). Same
  trap as L16's seed-cascade: when you stop calling a helper, chase the dead-code lint.
- **Gates ALL green:** `build -p` · `clippy --all-targets -D warnings` (clean, no new allows needed) ·
  `rustfmt --edition 2021 driver.rs ledger.rs` (exit 0; `cargo fmt -p --check` exits 1 ONLY on the inert
  nightly `imports_granularity` warning per L08 — per-file rustfmt --check is the real gate) · `test -p`
  62 (driver 12, +4 new: seeded-non-degeneracy, seeded-n_sub-responsiveness, injection-determinism,
  wrapper==injection) · `test --workspace` all green/0 fail · `llvm-cov` driver.rs 99.55% line/100% fn,
  ledger.rs 99.55%/100% (uncovered = pre-existing defensive fallbacks + the unreachable closing-run `?`
  arm). Modified ONLY `crates/feasibility/src/{driver.rs, ledger.rs (QuiescentSpan only)}` + this entry.

## L32 — ages-feasibility solver: the empirical liveness probe compares SCALARS not residuals; the seeded biosphere honestly EmptyRegions the P1 conserved-arm census axes; AC-P15-01 Feasible is the late-gate stub vector (P15-SOLVER)
- **`Verdict` (3 structural variants) + `solve(ledger, initial, seed) -> Verdict` + `full_ledger() -> Ledger`.**
  `Verdict::{Feasible(Assignment), DidNotConverge{iterations}, EmptyRegion{offending_constraint, attainable,
  band}}` — empty-vs-converge is the ENUM (AC-P15-02), never a numeric heuristic. `Assignment{table_fields:
  Vec<(TableField,f64)>, stub_params: Vec<f64>}` records BOTH actuation channels so an INDEPENDENT evaluator can
  re-realize + re-run the point (don't trust the solver's own claim). `full_ledger` assembles the full
  `Ledger` VALUE (`p1_seed_dofs ⧺ stub_dofs`, `p1_seed_constraints ⧺ stub_constraints`) from the public free
  fns — `ledger.rs` exposes no concatenating ctor and is owned by another task (EX-CAL MINOR-3).
- **THE liveness-probe bug to avoid: probe by the deciding SCALAR vector, NOT the band-residual vector.** First
  draft's `active_levers` compared residual (`violation_magnitude`) vectors → a stub FLOOR lever already
  satisfying its band at BOTH `search_bounds` ends shows residual `0.0` at both → wrongly DROPPED as inert (only
  1/5 stub levers survived). A lever is LIVE if it moves the deciding SCALAR, regardless of whether the band
  stays satisfied. Switched the probe to `scalars_equal` (bit-identity) on `eval.scalars` → all 5 stub levers +
  the one `n_sub` table lever come back active, the 7 inert substrate table levers drop (D-028 strategy (a),
  self-validating).
- **THE honest P1.5 finding (report it, don't hide it — D-028): a SEEDED biosphere EmptyRegions the P1 conserved
  arm-balance census axes.** The seed's `ARM_BALANCE_HALF_WIDTH = 0 ± 1` band assumes a near-ZERO Σ|arms|
  balance, but a real seeded biosphere carries large standing reservoirs — `population_arm_balance` Σ|arms| ≈
  8001.6 (the seeded cohort), `carbon`/`deep_volatile` ≈ 2.8 (the biosphere drives the loop) — and NO actuatable
  lever (`n_sub`/`k_*`) moves a conserved Σ|arms| census magnitude. So `solve(full_ledger, seeded, seed)` is
  honestly `EmptyRegion{carbon_arm_balance,..}` — the design-fault signal P1.5 exists to surface (a P5 task must
  widen the band to a defensible magnitude OR add a reservoir-scaling lever). AC-P15-01 (non-vacuous Feasible) is
  therefore demonstrated on the LATE-GATE stub constraint vector (`stub_constraints` over `stub_dofs`) — exactly
  the "prove the FULL late-gate vector is jointly feasible" P1.5 is about (D-028) — where every constraint HAS an
  actuatable lever; verified by an INDEPENDENT re-evaluator (re-run engine + readers from scratch). Watch the
  band SENSE when reading scalars: `STUB:mind_reachable` is `center 0.75 half 0.25 AtLeast` → lower edge is
  **0.5** (center−half), NOT 0.75 — mind=0.73 SATISFIES it (mis-reading the edge cost a wasted descent test).
- **Engine-run cache keyed by the TABLE perturbation ONLY (the D-028 decoupling):** `run_reduced_from_state`
  depends only on the `ConstantsTable`; the stub scalars depend on `(committed aggregates, stub_params)` — so a
  `LiveStubParam`-only change REUSES the cached `ReducedOutcome` and just re-runs the cheap readers. Key =
  `Vec<(format!("{field:?}"), value.to_bits())>` (a `type TableKey` alias — clippy `type_complexity` fires on the
  raw `Vec<(Vec<(String,u64)>, Option<ReducedOutcome>)>` cache field otherwise). A `DriverError` is cached as
  `None` → every constraint at `INFINITY` violation (NF-7 max-violation, never `unwrap`ped).
- **`coordinate_descent`'s mid-loop `Feasible` return (the improvement branch) is reachable ONLY in the
  MULTI-lever case** — for a single active lever the per-axis sweep already finds that axis's global best, so the
  descent's start (the sweep's best) is either already feasible (early-return) or unimprovable (stall→break). To
  100%-cover the descent improvement + mid-loop return, the test needs TWO constraints on TWO levers where the
  provisional violates both, NO single-axis sweep node fixes both (each sweep holds the OTHER lever at its
  violating provisional), and only descent combining BOTH coordinates reaches feasibility.
- **`#[cfg(test)]`-gate a lib helper used only by tests + its import:** `scalar_at` (used only by the independent
  re-check tests) tripped `-D dead_code` on the lib build → gate it `#[cfg(test)]`; then its `Constraint` import
  becomes unused on the production lib → make THAT import `#[cfg(test)] use` too (the L16/L31 dead-code cascade).
- **Gates ALL green (solver.rs only):** `build -p` / `build -p --all-targets` (the real compile gate — `build -p`
  alone skips tests, L28) · `clippy --all-targets -D warnings` (clean: `type TableKey` alias, `let-else` for the
  cache miss, `#![allow(doc_markdown)]` for `DoF`/`k_*`/`n_sub` prose per L27) · `rustfmt --edition 2021 --check
  solver.rs` rc=0 (per-file is the real gate; `cargo fmt -p --check` exits 1 ONLY on the inert nightly
  `imports_granularity` warning, L08/L31) · `test -p` 84 unit (solver 23) · `test --workspace` 602 pass / 0 fail
  · `llvm-cov` solver.rs 96.68% line / 100% fn, the verdict-decision fn `decide` 100% covered (the 11 uncovered
  lib lines are defensive `get_mut` None-arms + the `R<=1` const guard + the NF-7 driver-error fallback + a
  `break`-line attribution artifact, the L10/L27/L31 acceptable-uncovered category) · `cargo tree -p ages-cli -e
  features | grep testonly` → EMPTY (the seeded-biosphere fixture uses `ages-world/testonly` as a `#[cfg(test)]`
  DEV-dep only, AC-P0-06 firewall intact). Modified ONLY `crates/feasibility/src/solver.rs` + this entry.

## L33 — D-029: the 9 arm-balance constraints grade conservation CLOSURE (residual≈0), NOT Σ|arms| magnitude — flips the seeded FULL ledger EmptyRegion→Feasible; AC-P15-01 genuinely met (P15-D029-FIX)
- **The fault L32 surfaced was a SCALAR-CHOICE design fault, not an unreachable region.** The 9 `*ArmSum`
  readers read `abs_sum(arms)` = Σ|arms| (inventory/throughput, which GROWS with a populated world:
  population≈8001.6, carbon/deep-volatile≈2.8 on the seeded cohort) but graded it against `center(0,
  ARM_BALANCE_HALF_WIDTH=1)` — demanding "near-zero quantity", which any living world violates, and NO
  actuatable lever moves a CONSERVED magnitude → spurious EmptyRegion. D-029 reframes them to the CORRECT
  census meaning: **conservation CLOSURE** (does the invariant's SIGNED net total survive the deep-time run).
- **Signed total, NOT Σ|arms| — `Stock::value()` IS signed despite the `conserved_arm_magnitudes` name.**
  `WorldState::conserved_arm_magnitudes()` maps `Stock::value` (signed) per invariant, returning 9 arms in a
  FIXED order (Phosphorus, Energy, AngMom, Volatile(0), Carbon, Nitrogen, Volatile(1), Redox, Population) —
  exactly the 9 the arm-balance constraints grade. The driver captures `signed_total = Σ value` per invariant
  BEFORE the run and AFTER, stores `residual = after − before` in `ReducedOutcome.conservation_residual:
  Vec<(Invariant,f64)>`. For ANY COMPLETED run this is ≈0 (`step_with` asserts closure per committed
  transition to ε_tol, NF-2, or returns `StepError`→`DriverError` and never produces an outcome). Observed:
  the seeded reduced run's residuals are ≈0 to far below the band on every invariant (carbon/population close).
- **The ledger reader reframe + band:** `ScalarInput` gains an ADDITIVE `conservation_residual: &'a
  [(Invariant,f64)]` (empty in `from_state`); the 9 `*ArmSum` `evaluate` arms now return
  `closure_residual_magnitude(self, input)` = `|residual|` looked up by `self.invariant()`, defaulting `0.0`
  (closure-clean) when absent (a bare membership probe over a static state, OR an invariant the driver didn't
  supply). The band is `center(0, CONSERVATION_CLOSURE_TOL=1e-3)` — a defensible small closure tolerance (the
  seeded per-tick totals are O(1e3), so 1e-3 is ~1e-6 relative; tight enough to fail an injected non-closing
  residual, loose enough for honest f64 round-off across 48 ticks). The OLD Σ|arms| MAGNITUDE axis is RETAINED
  but DEFERRED to P5: a `ScalarSource::arm_magnitude(&ScalarInput)->Option<f64>` accessor still reads
  `abs_sum`/`population_arm_sum` (keeps them live; lets a P5 magnitude-calibration consumer read inventory) —
  but the CONSTRAINT grades closure. Count UNCHANGED (still 9 arm-balance, 18 seed constraints, 71-DoF seed
  untouched).
- **NON-VACUITY is the critic's #1 check and it's a REAL test, not a tautology:** `injected_non_closing_
  residual_violates_the_closure_band` feeds a fabricated `(Carbon, 0.05)` residual (≫1e-3) → the reader
  returns 0.05 → `carbon_arm_balance.is_satisfied == false` AND `violation_magnitude > 0` (both signs of the
  residual fail, since |·| is graded). A non-closing run genuinely FAILS the closure axes; satisfied-by-
  construction for a CLOSING run is the honest NF-2 property, not a constant-true.
- **THE OBSERVED VERDICT (honest, the milestone result):** after wiring, `solve(&full_ledger(),
  &seeded_biosphere, 7)` returns `Verdict::Feasible(Assignment{ table_fields:[], stub_params:[1,1,1,1,0] })` —
  the spurious magnitude EmptyRegion is GONE, the FULL constraint vector is jointly feasible, AC-P15-01 is
  GENUINELY met (verified by an INDEPENDENT re-evaluator re-running engine+readers from scratch: all 23 full-
  ledger constraints satisfied, the 9 closure axes at residual≈0). The probe RETAINS its power: the synthetic
  AC-P15-02 empty/converge cases still pass, and a genuinely-unreachable axis still EmptyRegions.
- **The ONE forced cross-file touch:** adding the additive `ScalarInput` field mechanically breaks every
  positional struct literal (Rust has no per-field default for literals), including ONE `#[cfg(test)]` helper
  in stubs.rs (`input_with`). That single literal needed `conservation_residual: &[]` added — unavoidable for
  an additive field, same pattern as L29's `stub_params` add. Driver/solver literals wire the REAL
  `&outcome.conservation_residual` (the SOLVER path ALWAYS supplies it, incl. the independent re-evaluator).
- **Gates ALL green:** `build -p --all-targets` · `clippy --all-targets -D warnings` (the ledger test module
  allows ONLY `float_cmp` — a new `.expect()` trips `expect_used`; use `.unwrap_or_else(|| con(..))` instead,
  L28) · `fmt`/`rustfmt --check` rc=0 (per-file; cargo-fmt reformats the whole crate, L31) · `test -p` 88
  unit (+5 D-029 tests) · `test --workspace` all green/0 fail · `llvm-cov` ledger 98.99% line/99% fn, driver
  99.60%/100%, solver 96.53%/100% (verdict `decide` 100%) · `cargo tree -p ages-cli -e features | grep -c
  testonly` = 0. Modified `crates/feasibility/src/{ledger,driver,solver}.rs` + the one stubs.rs test literal +
  this entry. (driver.rs `ReducedOutcome.conservation_residual` + `signed_conserved_totals`/`closure_residual`
  were pre-landed by the same wave; this fix completed the ledger reader + band + solver test.)

## L34 — ages-harness-feasibility (P15-HARNESS): drive the PUBLIC API from a SEPARATE crate; a harness LIB target cannot see `[dev-dependencies]`, so seeding helpers live in `tests/common/mod.rs`
- **The PUBLIC `ages-feasibility` surface is SUFFICIENT for the full end-to-end harness — no missing
  `pub` item.** AC-P15-02's synthetic `Ledger`s are constructible directly because `Ledger`/`Constraint`/
  `Dof`/`Band`/`ScalarInput` all have `pub` FIELDS (struct literals work cross-crate), and
  `ScalarSource`/`BandSense`/`Owner`/`StubParam`/`Verdict`/`Assignment` are `pub` enums. The harness
  MIRRORS the solver's own `#[cfg(test)]` fixtures (`seeded_biosphere`, `independent_eval`, the
  empty/converge/relax synthetic ledgers) from the harness crate via the public free fns
  (`full_ledger`/`solve`/`run_reduced_from_state`/`reduced_header`/`stub_dofs`/`p1_seed_dofs`/
  `Ledger::dump`). Did NOT touch `crates/feasibility/**`.
- **THE structural trap (cost a rebuild): a `publish=false` harness crate's `src/lib.rs` is the LIBRARY
  target and CANNOT use `[dev-dependencies]`.** I first put the biosphere-seeding helpers (which need
  `ages-world/testonly`'s `seed_lineage_population`) in `src/lib.rs` → E0432/E0433 "unresolved crate
  `ages_world`/`ages_feasibility`" because those are dev-deps. The `testonly` seeder is a DEV feature
  (AC-P0-06 firewall, L18/L29) and MUST stay dev-only, so the helpers belong in the TEST target.
  **Fix:** shared seeding fixtures live in `tests/common/mod.rs` (a non-`#[test]` module each `tests/*.rs`
  declares via `mod common;`), which IS compiled into the integration-test target and sees the dev-deps.
  `src/lib.rs` stays a documented stub (promoting the dev-deps to runtime `[dependencies]` would pull
  `testonly` into the lib target — the exact AC-P0-06 leak we must avoid). Each test file that uses only
  SOME helpers needs `#[allow(dead_code)]` on the unused ones (a `tests/common` mod is recompiled per
  test target, so a helper unused by one file is dead there).
- **`mod common;` ordering vs the `#![allow(...)]` inner attribute:** integration-test inner attributes
  (`#![allow(clippy::doc_markdown)]`, `#![allow(clippy::float_cmp)]`) must precede ALL items incl. the
  `mod common;` declaration — put them right after the `//!` module doc, before any `use`/`mod`.
- **Clippy pedantic on a doc-heavy harness (same as L27/L32):** `doc_markdown` floods on `DoF`/`AC-P*`/
  `NF-*`/`Verdict`-variant prose → module-scoped `#![allow(clippy::doc_markdown)]` per file (the lib +
  every `tests/*.rs` is its OWN crate root, so each needs its own inner allow). `assert_eq!` on an exact
  f64 band-center we set ourselves trips `float_cmp` → `#![allow(clippy::float_cmp)]` on that test file
  (L15 test discipline). `for x in v.iter_mut()` trips `explicit_iter_loop` → `for x in &mut v`. A
  `let _x = con.field;` no-effect binding trips `no_effect_underscore_binding` → read the field
  MEANINGFULLY (evaluate the scalar over a `ScalarInput::from_state`) instead of a throwaway bind.
- **The independent-evaluator NON-VACUITY guard is the critic's #1 check + a real test:** `independent_
  eval` re-runs the engine + readers from scratch (does NOT trust `solve`'s verdict — the AC-P15-01
  discipline); a companion test drives a DELIBERATELY infeasible assignment (all stub `k_*` = −50) and
  asserts the independent eval REPORTS a failure, proving the evaluator isn't a rubber-stamp. AC-P15-01's
  margin check uses a `band_margin(band, scalar)` helper (positive = inside-with-slack, per band sense)
  asserted `> 0` on the 5 stub axes + the 9 closure axes — the non-vacuous-demonstration standard (D-028).
- **OBSERVED VERDICTS (the milestone result, re-proven end-to-end from the harness):** seeded full
  ledger → `Feasible` (all 23 constraints independently satisfied incl. the 9 arm-balance closure axes at
  residual ≈ 0, D-029); seeded late-gate stub axes clear bands WITH MARGIN; AC-P15-02 synthetic
  EmptyRegion (band@1000 vs Activity≈<10) → `EmptyRegion{SYNTH:activity_unreachable_band}`, relaxed →
  `Feasible`; jointly-hard straddle → `DidNotConverge`, widened → `Feasible`; `solve` twice → field-equal
  `Verdict` (NF-1); `run_reduced` byte-identical across two runs. genesis-zero full ledger → EmptyRegion
  on a demographic axis (the honest D-028 signal — NOT exercised as a harness AC, the seeded path is).
- **Gates ALL green:** `build -p` · `clippy --all-targets -D warnings` · `rustfmt --check` (per-file rc=0;
  `cargo fmt -p --check` exits 1 ONLY on the inert nightly `imports_granularity`/`group_imports` warnings,
  L08/L26/L31 — stdout has ZERO diff) · `test -p` 16 (4 per AC file × ac_p15_01/02/p1_06/determinism) ·
  `test --workspace` 621 pass / 0 fail · `cargo tree -p ages-cli -e features | grep -c testonly` = **0**
  (the `testonly` DEV-dep on this publish=false crate does NOT leak to the production tree). `Cargo.lock`
  churn is expected (the prior scaffold lockfile listed 4 stale unused deps — engine/engines/numerics/
  schedule — that the real Cargo.toml never declared; the build regenerated it to the actual 3 dev-deps).
  Created `tests/{ac_p15_01,ac_p15_02,ac_p1_06,determinism}.rs` + `tests/common/mod.rs`; replaced the
  trivial `tests/scaffold.rs` (DELETED, L24 tree-clean); `src/lib.rs` documented stub; Cargo.toml carries
  the `ages-world/testonly` dev-dep. Did NOT touch `crates/feasibility/**` or any other crate.
