# Ages

**Give it a number. Get a world.**

Ages grows the entire deep-time history of a single planet from one integer seed —
accretion, a cooling interior, climate and oceans, the origin and evolution of life,
the rise of senses and minds, science, belief, and civilizations — and lets you watch
it unfold live in your browser, or read it back as prose. Same seed, same world,
every time. No machine learning, and a kernel with no network: every world and every
history is a pure, reproducible function of a seed and a set of versioned run constants.

It is a finished, working Rust application: a deterministic, offline simulation kernel
streamed through a thin local web server (`ages serve`) to an interactive 7-tab browser
dashboard, plus an out-of-process prose storyteller. The kernel runs entirely offline;
the server is the only network surface and only ever forwards the kernel's bytes.

```sh
cargo build --release
cd web && npm install && npm run build && cd ..   # build the browser UI once
./target/release/ages serve                       # then open http://127.0.0.1:8080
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
| `ages serve [--port N …]` | Launch the local web server and watch worlds evolve live in your browser. |
| `ages run --seed N …` | Run a seed headlessly and write its NDJSON record. |
| `ages reproduce <record>` | Rebuild a byte-identical record from another record's header alone. |
| `ages render <record>` | Re-render a stored record into a *telling* — a human-readable rendering of a run (written history, live view, or prose). Never re-runs the kernel. |
| `ages` (no args) / `ages help` | Print usage. |

The fastest way to see something:

```sh
cd web && npm install && npm run build && cd ..   # one-time UI build
./target/release/ages serve                       # open the printed URL
```

Open the URL it prints (default `http://127.0.0.1:8080`), type a seed, and click
**Grow world**. If you haven't built the browser UI yet, `ages serve` still runs and
serves a small built-in landing page (with a live feed probe) telling you how.

---

## Watch a world — the browser dashboard

```sh
./target/release/ages serve [--host <addr>] [--port <n>] [--web-dir <path>] [--base-path <path>]
```

`ages serve` boots a small local HTTP/WebSocket server (default `127.0.0.1:8080`) and
serves the built browser UI. You choose the run *in the browser* — enter a seed, then
**Grow world** — and the server drives a fresh kernel and streams its live feed to the
page over a WebSocket. The kernel runs on its own FP-owning thread, exactly as a
headless `ages run` does, so the bytes the browser draws are **byte-identical** to a
stored record of the same seed.

### The run form

Set per run, in the control bar at the top:

| Field | Meaning |
| --- | --- |
| **Seed** | The run seed (the form pre-fills `7`). A live badge shows the seed's closed-form viability as you type — its baseline luminosity, and whether it is *provably doomed* (climate-latched or a sub-census grid). |
| **Cells** | Grid cell count (default `10242`, an equal-area geodesic count; floor `64`, capped at `131072`). |
| **Years** | Run-length cap in macro-ticks. Empty ⇒ open-ended until you stop. |

Every world runs the single **rare-emergence census**: life and civilizations are the exception, not
the rule — most seeds stay lifeless. **🎲 Generate random** rolls a seed that isn't *provably* doomed
(a closed-form, necessary-condition filter — never a guarantee), and **Generate good (civ / life)**
draws a seed that grew a civilization / bore life in the background seed scan (a selected sample, honestly
labelled — the census runs at 64 cells, so a bigger grid may differ).

### Transport

Pause / resume, single-step one keyframe, and a speed slider sit beside the run form.
Pacing is purely a *view* concern, driven by the kernel's own backpressure: pausing
stops draining the feed so the kernel blocks at the edge, and the underlying record is
byte-identical at any speed. A live **chronicle** down the right edge logs beats,
diagnostics, and the terminal line as the history is written.

### The seven tabs

| # | Tab | View |
| --- | --- | --- |
| 1 | World | The world map (a selectable per-cell layer — land/sea, temperature, productivity, population, minerals, civilization), plus a planet-at-a-glance card. |
| 2 | Civ | Per-civilization list with a detail panel (development bands, collapse pressures, belief). |
| 3 | Planet | The planet card — radius, day length, year, axial tilt, moons — plus climate, interior, and atmosphere. |
| 4 | Science | The knowledge graph: confirmed / proposed / overturned hypotheses, dependency depth, distortion. |
| 5 | Technology | Per-civ tooling and capability spread. |
| 6 | Culture | Belief and worldview + the directional diplomacy matrix. |
| 7 | Life | Ecology, the trophic web, and the notable-figures cast. |

The map places every cell at its true `(lat, lon)` centroid (an equirectangular
projection of the equal-area grid) and colors it by the selected layer.

> **Pace.** The displayed clock is the simulation's macro-tick ("year"). The default
> grid (10,242 cells) is large, so the kernel is compute-bound and the world advances at
> a deliberate wall-clock pace — a long run unfolds over minutes. The speed slider paces
> the *view*, not the kernel; the underlying record is byte-identical at any speed.

### Building & developing the UI

The frontend is a Vite + React + TypeScript app under [`web/`](./web). Build it once
(`cd web && npm install && npm run build`) and `ages serve` will serve the built
`web/dist`. During UI work, run `npm run dev` for a hot-reloading dev server that
proxies `/ws` and `/api` to a locally-running `ages serve`.

All backend communication goes through a single API layer (`web/src/api/`): on load the
UI fetches `GET /api/config` for the backend's defaults, limits, and capabilities (so it
hardcodes nothing the kernel owns), then opens the live `GET /ws` WebSocket through the
same module. The server exposes `/api/config`, `/api/health`, and `/ws`.

### Serving under a sub-path

`--base-path /ages` (or `AGES_BASE_PATH=/ages`) mounts the whole app under a prefix, so
it can share one origin with other apps — no subdomain, and no path rewriting in the
proxy. **It must match the frontend's Vite base**, which is baked in at build time, so
set the same value in both places:

```sh
cd web && AGES_BASE_PATH=/ages npm run build    # bakes the base into the assets
AGES_BASE_PATH=/ages ages serve --host 0.0.0.0  # serves everything under /ages
```

Mismatch them and the page loads but its assets 404. With it set, the UI's asset, API
and WebSocket URLs all carry the prefix — the live feed moves from `/ws` to `/ages/ws`
— and requests outside the prefix 404. Unset (the default) is the root mount, unchanged.

> A reverse proxy in front of this must forward the WebSocket upgrade at
> `<base>/ws` untouched. If it also runs a sub-request auth check (Caddy's
> `forward_auth`, nginx's `auth_request`), strip `Connection`/`Upgrade` from *that*
> check — otherwise the handshake makes the auth endpoint see an upgrade on an
> ordinary route and the connection dies before it reaches Ages.

**`ages serve` has no authentication, by design.** No login, no token, no accounts,
no per-user state — every route, including the `/ws` feed, answers anyone who can
reach the port. That's the right shape for what it serves: a deterministic
simulation with no secrets, no writes, and nothing to spend. It also means running
it straight from this repo needs no setup at all.

If you want it guarded, that's a job for whatever sits in front — put it behind a
proxy that authenticates and let the proxy own logins entirely. Nothing needs to
change in Ages, and nothing here reads an identity header if one is forwarded.

---

## Run a world — headless

```sh
# Expand a seed into a run and write its NDJSON record (stdout if --out is omitted).
# A provably-doomed config (climate-latched, or a grid below the census floor of 64) is refused
# with a reason; pass --force to run it anyway.
./target/release/ages run --seed <N> [--cells <n>] [--steps <n>] [--force] [--out <path>]

# Rebuild a byte-identical record from an existing record's header alone:
./target/release/ages reproduce <record.ndjson>

# Render a telling of a record — re-render only, never re-runs the kernel:
./target/release/ages render <record.ndjson> [--telling {history|live|prose}] [--lineage <tag>]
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
# Render prose from a stored record (skips the simulation — no network, no LLM):
./target/release/ages render <record.ndjson> --telling prose
```

The prose narrator reads only a record's header + events and is a **pure function of the
record** — deterministic per build/platform/version, never a re-run. (The live-prose and
interactive replay-scrub *modes* were terminal-hosted and were retired with the TUI in the
web reframe; the prose itself is unchanged and is produced by `ages render --telling prose`
over any record.)

### Technology lineages — the same world, another civilization's words

The kernel has no authored tech tree ("combustion is not a menu entry"): a capability
is an emergent property of the knowledge subgraph a civilization actually confirmed
(its relation *form* × dependency *depth* × bound observation *channel*), and the world
eras are an abstract developmental ratchet. "The Industrial Age" and "metallurgy" were
only ever one faithful vocabulary for those facts — the road Earth happened to walk.

A **lineage** renders the same record under another road's vocabulary, via the same flag:

```sh
./target/release/ages render <record.ndjson> --telling prose --lineage resonant
```

Tags: `terran` (default — byte-identical to the un-themed telling) | `resonant`
(sound/lattice: tuning halls, the Phononic Age) | `chemotroph` (reagent/catalysis) |
`bioelectric` (fields/discharge) | `ember` (heat gradients) | `cultivated` (everything
grown) | `rhythmic` (kept time). Display-only: the record bytes, label ids, and kernel
are untouched. The browser dashboard has the same seven vocabularies in its **Lineage**
picker, plus **Auto**, which classifies each civilization from the road it actually
walked (the dominant relation form of its realized capability bits).

---

## The contract

These properties hold end to end — they are the reason the project exists, not
afterthoughts:

- **Determinism.** The same seed and run constants, on the same build / platform /
  version, produce the same world, history, and narration — down to the byte.
  `ages reproduce` rebuilds an identical record from a header alone, and re-rendering a
  record is deterministic by construction.
- **One projection, no divergence.** The browser dashboard, the headless frame dump
  (`ages render --telling live`), and the rendered tellings are all the *same*
  deterministic projection over the *same* event stream — the live feed the server
  forwards equals the re-projected record (no dual-write).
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
- **View layer** — `tellings` (the no-LLM render layer: one shared renderer behind both
  the live map and the written history) and `server` (the web seam: a thin axum/tokio
  HTTP+WebSocket server that drives the kernel through the `cli` run seam, streams its
  feed to the browser, and hosts the unified `ages` binary). The React browser UI lives
  under [`web/`](./web).

The kernel is built under a strict **no-LLM / no-network discipline**, enforced
structurally: a firewall test (`crates/cli/tests/firewall.rs`) asserts that no network
crate (reqwest / hyper / tokio / ureq / async-std) and no LLM/AI crate (openai / llama /
ggml / torch / tensorflow / onnx) is reachable in the kernel-drive seam's dependency
tree. The `server` crate sits *outside* that firewall — it is the project's only
network surface, and it only forwards the kernel's bytes, never re-projecting or
influencing a run.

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
that accelerates keyframe-seek reconstruction; when the sidecar is absent or doesn't
match, seeking falls back to byte-identical reconstruction from genesis. It is
feature-gated so the default build stays serde-free and byte-identical:

```sh
cargo build --release --features checkpoint
```

---

## Specs & docs

- [`REQUIREMENTS.md`](./REQUIREMENTS.md) — the conceptual specification and the single
  source of truth. Its "Tellings, feed & narrator contract" section holds the shared-projection,
  map, and narrator clauses (consolidated from the former `REQUIREMENTS-TUI.md`, whose interactive
  terminal dashboard was replaced by the browser UI).
- [`build/CODEMAP.md`](./build/CODEMAP.md) — the crate-by-crate codebase index.
- [`docs/engine-diagram.md`](./docs/engine-diagram.md) and
  [`docs/architecture-build-plan.md`](./docs/architecture-build-plan.md) — the engine
  order and the build plan.
