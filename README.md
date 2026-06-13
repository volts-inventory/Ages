# Ages

A deterministic, offline, terminal-based simulator of a single planet across deep
time — from accretion through interior, climate, geology, the origin and evolution
of life, senses and minds, science, belief, and civilizations — rendered as a live
dashboard and as prose tellings. No machine learning, no network, no external
services: every world and every history is a reproducible function of a seed and a
set of versioned run constants.

This repository is now a **built, working Rust application**. The full engine
(milestones M1–M7.6) and the complete interactive TUI dashboard (M8) are implemented
and operational: a deterministic simulation kernel, an interactive 7-tab terminal
dashboard, and out-of-process prose tellings. The sections below cover how to build,
run, and develop it. For the conceptual specification and the design rationale, see
the specs linked under [Architecture](#architecture).

## Build

Requires Rust **1.94.1** (pinned in `Cargo.toml`).

```sh
cargo build --release
```

This produces a single binary, **`ages`**, in `target/release/`. Its first argument
selects the mode:

- `ages tui` — the interactive live terminal dashboard + the prose storyteller.
- `ages run` / `ages reproduce` / `ages render` — the headless CLI: run a seed to an
  NDJSON record, reproduce a record bit-for-bit, and render its tellings.
- `ages` with no arguments prints usage.

## Run

### The interactive dashboard

```sh
./target/release/ages tui --seed <N> --cells <N> [--years <N>]
```

On a TTY this launches the live 7-tab dashboard. With a non-tty / piped stdout it
instead emits the §10 non-interactive frame dump (the same projection, dumped as
frames). A bare positional seed also works: `ages tui <seed>`.

**Run-determining flags** (these change the simulated world):

| Flag | Meaning |
| --- | --- |
| `--seed <u64>` | The run seed (default `0`). |
| `--cells <n>` | Grid cell count. |
| `--years <n>` / `--ticks <n>` | Two spellings of the same macro-step run-length cap. Omitted ⇒ a continuous, open-ended run until you quit. |
| `--realistic` | Opt in to the rare-emergence census profile. Default is the every-world-civ profile (any seed → a unique habitable, civ-developing world). |

**Display-only flags** (these are display knobs — they NEVER change the simulated
world; only the seed, cells, and run length do):

`--tick-rate-ms`, `--ticks-per-sec` / `--tps` (a friendly alias for the step cadence:
`tick-rate-ms = round(1000 / tps)`), `--frame-every-ticks`, `--viewport-log-lines`,
`--no-color`, `--no-planet-card`, `--no-viewport-compact`, `--grid-width`,
`--grid-height`, `--temperature-unit {c|f|k}`.

**The 7 tabs** (number keys 1–7, or `Tab` / `Shift-Tab` to cycle):

1. World — map-centric view
2. Civilizations — per-civ sidebar + detail
3. Planet — planet + species cards
4. Science — knowledge-state summary
5. Technology — capability / tool summary
6. Culture — belief / culture + diplomacy matrix
7. Life — lineages / ecology / figures summary

**Key controls:**

- `1`–`7` / `Tab` / `Shift-Tab` — switch / cycle tabs.
- `Enter` / `Esc` / arrow keys — two-level pane focus: arrows move the highlight at
  the NAV level, `Enter` engages a pane, `Esc` disengages (cancel/disengage — `Esc`
  is never quit).
- `Space` — pause / resume.
- `s` (or `.`) — single-step one tick, then auto-pause.
- `Left` / `Right` (or `+` / `-`) — slow down / speed up along a fixed ladder.
- `q` / `Ctrl-C` / `Ctrl-D` — quit (clean shutdown of the sim thread).

### Prose narration

```sh
# Live prose narration of a fresh run:
./target/release/ages tui --seed <N> --narration

# Re-render prose from a stored record (skips the sim):
./target/release/ages tui --replay-narration <record.ndjson>

# The standalone out-of-process narrator (stdlib-only Python, no network/LLM):
python3 narrate.py <record.ndjson>
```

`narrate.py` is the normative out-of-process storyteller: it re-renders the SAME
prose the Rust narrator produces, byte-for-byte, reading only the NDJSON record's
header + events (never re-running the simulation).

### The `ages` CLI

```sh
# Expand a seed into a run and write its NDJSON record (stdout if --out omitted):
./target/release/ages run --seed <N> [--cells <n>] [--steps <n>] [--out <path>]

# Re-run from an existing record's header alone, byte-identically:
./target/release/ages reproduce <record.ndjson>

# Render a telling of a record (re-render only — never re-runs the kernel):
./target/release/ages render <record.ndjson> [--telling {history|live|prose}]
```

`ages run` defaults to `--steps 192`; the run length is header-encoded so the record
reproduces bit-for-bit at any value. `ages render` defaults to the `history` telling.

### Replay scrub

```sh
./target/release/ages tui --replay <record.ndjson>
```

Re-renders a stored record with keyframe seeking: `<` / `>` step keyframes, `g` / `G`
jump to first / last. The current keyframe index and total are shown in the status
line. (Checkpoint-accelerated when the `checkpoint` feature is built — see below.)

## Determinism

- Any seed (plus the versioned run constants) yields a **unique, reproducible** world
  and history.
- A record is a **byte-identical** function of the seed + constants on the same
  build/platform/version. `ages reproduce` reconstructs an identical record from a
  record's header alone.
- The live feed equals the re-projected record (H-2): the dashboard, the §10 frame
  dump, and the rendered tellings are all the SAME deterministic projection over the
  SAME event stream — no dual-write, no divergence.

## Architecture

A 16-crate Cargo workspace under `crates/` (plus calibration/acceptance harnesses
under `harness/`):

- **Deterministic kernel:** `constants`, `numerics`, `grid`, `conserve`, `schedule`,
  `world`, `engine`.
- **Engines + edge:** `engines` (the fixed-order engine set), `edge` (the
  kernel-drive seam), `record` (the NDJSON feed), `classifier`, `cli`.
- **Feasibility + science:** `feasibility` (the DoF-vs-constraint ledger),
  `science` (the pure-logic sensing/knowing leaf).
- **View leaves:** `tellings` (the no-LLM render layer — one shared renderer for the
  live map and the history report) and `tui` (the interactive dashboard + storyteller,
  a READ-ONLY pure view over the feed that never mutates it).

The whole thing is built under a strict **no-LLM / no-network discipline**: there is a
structural firewall asserting no network crate (reqwest/hyper/tokio/ureq/async-std)
and no LLM/AI crate (openai/llama/ggml/torch/tensorflow/onnx) is reachable in the
dependency tree (`crates/tui/tests/firewall.rs`).

For the codebase index see [`build/CODEMAP.md`](./build/CODEMAP.md). For the depth:
[`REQUIREMENTS.md`](./REQUIREMENTS.md) (the conceptual spec — the single source of
truth), [`REQUIREMENTS-TUI.md`](./REQUIREMENTS-TUI.md) (the dashboard + narrator
contract, including the flag semantics §2 and the keybindings §K), and
[`docs/engine-diagram.md`](./docs/engine-diagram.md) /
[`docs/architecture-build-plan.md`](./docs/architecture-build-plan.md).

## Develop / test

All gates run **locally** — there is no CI by design.

```sh
cargo test  --workspace
cargo clippy --all-targets
cargo fmt --check
cargo deny check
```

The workspace pins deterministic FP codegen (`codegen-units = 1`, no fast-math,
`overflow-checks = true`) in `Cargo.toml`.

### The `checkpoint` feature

An opt-in disk checkpoint store (off by default). It writes a `<record>.ckpt` sidecar
that accelerates `ages tui --replay` keyframe seeking; it is an acceleration-only
accelerator that falls back to byte-identical genesis reconstruction. It is
feature-gated off so the default kernel build stays serde-free and byte-identical:

```sh
cargo build --release --features checkpoint   # e.g. via the cli / tui crate
```

## The non-negotiables

Preserved end to end:

- **Determinism.** Same seed + run constants, same build/platform/version ⇒ the same
  world, history, and narration. Re-rendering a stored record is deterministic by
  construction.
- **Conservation.** Every flux is a paired debit/credit on a mass-closed reservoir;
  nothing conserved is created or destroyed off-book.
- **Aggregate granularity.** State is per-cell aggregate or once-per-run world
  description — never per-individual.
- **Composition discipline.** A fixed inter-engine evaluation order plus
  read-old/write-new makes every mutual coupling order-independent.
- **The full range stays reachable.** The spec's outcome distribution — including the
  spectacular extremes — is a requirement, not an aspiration.
</content>
</invoke>
