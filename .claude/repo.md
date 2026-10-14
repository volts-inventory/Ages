# Per-repo facts — DO NOT copy this file to other repos

Everything here is specific to this repository. When setting up a new repo,
copy CLAUDE.md and the rest of `.claude/` but NOT this file; the
`repo-bootstrap` skill regenerates it from the new repo's real commands.

## Dev commands

Toolchain pinned to Rust 1.94.1 (`rust-toolchain.toml`). No CI — all gates are local.

Fast (run unprompted after a change):
- `cargo fmt --check`
- `cargo clippy -p <crate> --all-targets` (clippy all+pedantic, warnings denied)
- `cargo test -p <crate>` — e.g. `-p ages-engines`, `-p ages-world`, `-p ages-constants`
- `cargo test -p <crate> <test_name>` — single test
- `cargo test -p ages-harness-determinism --test <file>` — single harness file (also `ages-harness-conservation`, `-multirate`, `-render`, `-oracle`, `-feasibility`)
- `cd web && npm run build` — UI typecheck/build (after `npm install` once)

Slow (needs the user's go-ahead):
- `cargo test --workspace` — full suite, runtime unmeasured
- `cargo clippy --all-targets` / `cargo deny check` — whole workspace, runtime unmeasured
- `cargo build --release` — ~1.3 min cold (4 cores)
- `cargo test --release -p ages-harness-census --test <file> -- --ignored` — per file (4 cores, 2026-10): ac_p5_standing 1 min, smoke (M_smoke=256) 4 min, ladder_integration 4.5 min, m76_civ_guarantee 1 min, biology_levers 1 min, climate_verdict_soundness 3 min; m76_habitability_guarantee >15 min (stopped, not finished); `census-deep` 4096 corpus ~1.75 h. Running all files at once (skipping the deep test) is ~16 min and cargo stops at the first failing file

## Learned
- `pkill -f <name>` from a Bash call kills that call's own shell when the command line contains `<name>`; kill by PID instead.
- A lever that ships ON in `provisional()` must also be zeroed in `neutral_header` (crates/world/src/state.rs tests) or `from_header(neutral) == with_dims` breaks — `chemosynthesis_strength` was missed and left `ages-world` tests red.
- Cargo can mark a path crate `Fresh` after a branch switch even though its source changed (stale mtimes), giving bogus "no field" errors downstream; `touch` the crate's `src/lib.rs` to force a rebuild.
- Production hosts plan with `plan_step`, which feeds the scheduler NO engine fluxes; `propose_fluxes` dt-shrink never runs outside tests, so every Population debit must be pre-clamped to the in-progress `next` stock (Life dispersal was not, and drove LIVE negative — D-136 S9).
