# Ages

**Give it a number. Get a world.**

Ages grows the entire deep-time history of a single planet from one integer seed —
accretion, a cooling interior, climate and oceans, the origin and evolution of life,
the rise of senses and minds, science, belief, and civilizations — and lets you watch
it unfold live in your terminal, or read it back as prose. Same seed, same world,
every time. No machine learning, no network, no external services: every world and
every history is a pure, reproducible function of a seed and a set of versioned run
constants.

It is a finished, working Rust application: a deterministic simulation kernel under an
interactive 7-tab terminal dashboard and an out-of-process prose storyteller. One
binary, no daemon, fully offline.

```sh
cargo build --release
./target/release/ages tui --seed 7      # watch seed 7's world evolve, live
```

---

## Quickstart

Requires Rust **1.94.1** (pinned in `Cargo.toml`). Build the single `ages` binary:

```sh
cargo build --release
```

Then pick a mode — `ages`'s first argument is the subcommand:

| Command | What it does |
| --- | --- |
| `ages tui [--seed N …]` | Launch the live interactive dashboard — also the entry point for prose narration and replay (see below). |
| `ages run --seed N …` | Run a seed headlessly and write its NDJSON record. |
| `ages reproduce <record>` | Rebuild a byte-identical record from another record's header alone. |
| `ages render <record>` | Re-render a stored record into a *telling* — a human-readable rendering of a run (written history, live view, or prose). Never re-runs the kernel. |
| `ages` (no args) / `ages help` | Print usage. |

The fastest way to see something:

```sh
./target/release/ages tui --seed 7
```

On a terminal this opens the live dashboard. Piped or redirected (no TTY) the same
command prints a non-interactive frame dump instead — the identical projection,
emitted as text frames — so it composes in pipelines and tests.

---

## Watch a world — the dashboard

```sh
./target/release/ages tui --seed <N> [--cells <N>] [--years <N>]
```

By default the dashboard runs **continuously**, advancing the world until you quit.
A bare seed works too: `ages tui 7`.

Here is one frame of the non-interactive text dump (what you get when stdout isn't a
terminal) — seed 42, two years in, civilizations rising as a catastrophe unfolds:

```text
Ages  year 2  catastrophe_active
                   ,                    Civilizations  1/15
 ,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,   >A Civ A → advanced  t4 c10 ⚔
 ,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,    B Civ B → developed t6 c3  ⚔
 ,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,    C Civ C → developed t1 c4  ⚔
 ,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,    E Civ E → advanced  t6 c9  ⚔
 ,,,,,,,,,,,,,,,│,,,,,,,,,,,,,,,,,,,,    F Civ F → developed t7 c4  ⚔
 │,,,,,,,,,,┼,,,,,│,,│╌,,,,,,,,─,,╌,,    G Civ G → developed t9 c4  ⚔
 ─┼╌,,,,,,,,,,,,,─,,,,,╌,,,,,,,,┼,,,,    H Civ H → developed t3 c4  ⚔

@k0 technology: capability-rung emergence
```

On a real terminal the live dashboard adds the seven-tab bar, the planet and species
cards, scrollable side panels, and color. The territory glyphs (`│ ─ ┼ ╌`) are
true geographic borders between civilizations.

### Flags

**Run-determining** — these change *which world* you get:

| Flag | Meaning |
| --- | --- |
| `--seed <u64>` | The run seed (default `0`). |
| `--cells <n>` | Grid cell count (default `10242`, an equal-area geodesic count; capped at `131072`). |
| `--years <n>` / `--ticks <n>` | Two spellings of the same run-length cap. Omitted ⇒ open-ended until you quit. |
| `--realistic` | Use the rare-emergence census profile. The default is the *every-world-civ* profile — any seed grows a habitable, civ-developing world. |

**Display-only** — these change *how it looks*, never the world itself (a run is
byte-identical at any value):

| Group | Flags |
| --- | --- |
| Speed | `--tick-rate-ms`, `--ticks-per-sec` / `--tps`, `--frame-every-ticks` |
| Layout | `--grid-width`, `--grid-height` (the map canvas's *minimum* — it grows to fill a larger terminal), `--viewport-log-lines`, `--no-planet-card`, `--no-viewport-compact` |
| Color & units | `--no-color`, `--temperature-unit {c\|f\|k}` |

### The seven tabs

Press a number, or `Tab` / `Shift-Tab` to cycle:

| # | Tab | View |
| --- | --- | --- |
| 1 | World | The terrain / biome / temperature world map, with a live narration chronicle alongside it on a wide terminal. |
| 2 | Civ | Per-civilization sidebar + detail. |
| 3 | Planet | Planet and species cards. |
| 4 | Science | Knowledge-state summary. |
| 5 | Technology | Capability / tooling summary. |
| 6 | Culture | Belief / culture + the diplomacy matrix. |
| 7 | Life | Lineages, ecology, and notable figures. |

On a wide terminal the **World** tab lays out as three full-height columns — civ
sidebar · map · narration chronicle — and the map re-bins to fill the available
space in both directions (so a bigger window shows a higher-resolution map). On a
narrower terminal the narration column drops, the layout falls back to map · sidebar,
and the scrolling event log returns to the bottom. It is purely a display choice: the
underlying record and the simulation are unaffected at any size.

### Keys

| Keys | Action |
| --- | --- |
| `1`–`9` · `Tab` · `Shift-Tab` | Jump to / cycle tabs. |
| `↑`/`↓` or `k`/`j` · `Enter` · `Esc` | Two-level focus: move the highlight, `Enter` engages a pane, `Esc` disengages (`Esc` is never quit). |
| `←`/`→` or `-`/`+` | Slow down / speed up along a fixed display-speed ladder. |
| `Space` | Pause / resume. |
| `s` or `.` | Single-step one tick, then auto-pause. |
| `h`/`l` · `[`/`]` · `f` | Move a matrix column · page the civ list · set the focal lineage/civ. |
| `PgUp`/`PgDn` · `Home`/`End` | Scroll the focused pane. |
| `d` | Toggle map density. |
| `q` · `Ctrl-C` · `Ctrl-D` | Quit (clean shutdown of the sim thread). |

> **Pace.** The displayed clock is the simulation's macro-tick ("year"). The default
> grid (10,242 cells) is large, so the kernel is compute-bound and the world advances at
> a deliberate wall-clock pace — a long run unfolds over minutes. The speed keys and
> `--tps` pace the *view*, not the kernel; the underlying record is byte-identical at any
> speed.

---

## Run a world — headless

```sh
# Expand a seed into a run and write its NDJSON record (stdout if --out is omitted):
./target/release/ages run --seed <N> [--cells <n>] [--steps <n>] [--realistic] [--out <path>]

# Rebuild a byte-identical record from an existing record's header alone:
./target/release/ages reproduce <record.ndjson>

# Render a telling of a record — re-render only, never re-runs the kernel:
./target/release/ages render <record.ndjson> [--telling {history|live|prose}]
```

A **record** is a single NDJSON file: a versioned header line (the seed, constants
fingerprint, and everything needed to reproduce the run) followed by the run's event
stream and periodic keyframe snapshots. That header is all `ages reproduce` needs to
rebuild the whole record byte-for-byte.

`ages run` requires `--seed` and defaults to `--steps 192`; the run length is
header-encoded, so the record reproduces bit-for-bit at any value. `ages render`
defaults to the `history` telling (written history + maps); `live` is the terminal view
and `prose` is the template/grammar narration.

---

## Read a world — prose narration

```sh
# Live prose as a fresh run unfolds:
./target/release/ages tui --seed <N> --narration

# Re-render prose from a stored record (skips the simulation):
./target/release/ages tui --replay-narration <record.ndjson>

# The standalone, out-of-process narrator — stdlib-only Python, no network/LLM:
python3 narrate.py <record.ndjson>
```

`narrate.py` is the normative cross-implementation narrator: it reads only a record's
header + events and emits the **byte-for-byte same prose** the Rust narrator produces —
a check that the storytelling is a pure function of the record, never a re-run.

### Replay scrub

```sh
./target/release/ages tui --replay <record.ndjson>
```

Re-render a stored record with keyframe seeking: `<` / `>` step keyframes, `g` / `G`
jump to first / last; the current keyframe index and total show in the status line.
(Accelerated by the optional `checkpoint` feature — see below — and byte-identical
either way.)

---

## The contract

These properties hold end to end — they are the reason the project exists, not
afterthoughts:

- **Determinism.** The same seed and run constants, on the same build / platform /
  version, produce the same world, history, and narration — down to the byte.
  `ages reproduce` rebuilds an identical record from a header alone, and re-rendering a
  record is deterministic by construction.
- **One projection, no divergence.** The live dashboard, the non-interactive frame
  dump, and the rendered tellings are all the *same* deterministic projection over the
  *same* event stream — the live feed equals the re-projected record (no dual-write).
- **Conservation.** Every flux is a paired debit/credit on a mass-closed reservoir;
  nothing conserved is created or destroyed off-book.
- **Aggregate granularity.** State is per-cell aggregate or a once-per-run world
  description — never per-individual.
- **Composition discipline.** A fixed inter-engine evaluation order plus
  read-old/write-new makes every mutual coupling order-independent.
- **The full range stays reachable.** The spec's outcome distribution — including the
  spectacular extremes — is a requirement, not an aspiration.

---

## Architecture

A 16-crate Cargo workspace under `crates/`, with calibration and acceptance harnesses
under `harness/`:

- **Deterministic kernel** — `numerics`, `constants`, `grid`, `conserve`, `schedule`,
  `world`, `engine`: coordinate RNG, canonical reductions and a fixed FP environment,
  an equal-area cell grid, paired-transfer conservation, the multi-rate scheduler, and
  the world state / event types.
- **Engines + edge** — `engines` (the fixed-order engine set that drives the world
  forward), `edge` (the I/O seam: the FP-owning kernel thread + the one shared
  projection), `record` (the NDJSON feed), `classifier`, and `cli` (the run / reproduce
  / render library).
- **Feasibility + science** — `feasibility` (the degrees-of-freedom-vs-constraint
  ledger) and `science` (the pure-logic sensing / knowing leaf).
- **View leaves** — `tellings` (the no-LLM render layer: one shared renderer behind both
  the live map and the written history) and `tui` (the interactive dashboard + storyteller,
  a read-only pure view over the feed that never mutates it, and the home of the unified
  `ages` binary).

The whole thing is built under a strict **no-LLM / no-network discipline**, enforced
structurally: a firewall test (`crates/tui/tests/firewall.rs`) asserts that no network
crate (reqwest / hyper / tokio / ureq / async-std) and no LLM/AI crate (openai / llama /
ggml / torch / tensorflow / onnx) is reachable in the dependency tree.

---

## Develop & test

All gates run **locally** — there is no CI, by design.

```sh
cargo test   --workspace
cargo clippy --all-targets
cargo fmt    --check
cargo deny   check
```

The workspace pins deterministic floating-point codegen (`codegen-units = 1`, no
fast-math, `overflow-checks = true`) in `Cargo.toml`.

### The `checkpoint` feature

An opt-in disk checkpoint store (off by default). It writes a `<record>.ckpt` sidecar
that accelerates `ages tui --replay` keyframe seeking; when the sidecar is absent or
doesn't match, replay falls back to byte-identical reconstruction from genesis. It is
feature-gated so the default build stays serde-free and byte-identical:

```sh
cargo build --release --features checkpoint
```

---

## Specs & docs

- [`REQUIREMENTS.md`](./REQUIREMENTS.md) — the conceptual specification and the single
  source of truth.
- [`REQUIREMENTS-TUI.md`](./REQUIREMENTS-TUI.md) — the dashboard + narrator contract:
  the flag semantics (§2), the keybindings, and the byte-identity guarantees.
- [`build/CODEMAP.md`](./build/CODEMAP.md) — the crate-by-crate codebase index.
- [`docs/engine-diagram.md`](./docs/engine-diagram.md) and
  [`docs/architecture-build-plan.md`](./docs/architecture-build-plan.md) — the engine
  order and the build plan.
