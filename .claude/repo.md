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
- `cargo build --release` — runtime unmeasured
- `cargo test -p ages-harness-census -- --ignored` — 64-world census ~30-50 s; M_smoke=256 corpus ~7 min; `census-deep` feature 4096 corpus ~1.75 h

## Learned
- A lever that ships ON in `provisional()` must also be zeroed in `neutral_header` (crates/world/src/state.rs tests) or `from_header(neutral) == with_dims` breaks — `chemosynthesis_strength` was missed and left `ages-world` tests red.
- Cargo can mark a path crate `Fresh` after a branch switch even though its source changed (stale mtimes), giving bogus "no field" errors downstream; `touch` the crate's `src/lib.rs` to force a rebuild.
