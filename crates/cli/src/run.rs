//! The `run` subcommand: expand a seed into a `Header` + initial `WorldState`, drive the real
//! FULL twelve-engine chain (D-036) under the scheduler via the edge's FP-owning thread, and write
//! the NDJSON record with the live committed render projection on each keyframe.
//!
//! The run loop lives in [`run_to_writer_for`] over a generic `impl Write`, so tests drive a seed
//! into an in-memory `Vec<u8>` ([`run_to_bytes`]) and assert on bytes (AC-P0-01). `execute` is the
//! thin file-or-stdout sink choice.

use std::fmt;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use ages_constants::{ConstantsProfile, ConstantsTable};
use ages_edge::{run_to_writer, EventSink, FeedWriter};
use ages_engine::{step_with_grid, Grid, RunCtx};
use ages_engines::full_p3_set;
use ages_record::{CommittedTransition, EmissionContext, StepSignals};
use ages_schedule::{classify, plan_step, EpochClass};
use ages_world::{Event, Header, RenderState, SchemaError, StepError, WorldState};

use crate::args::RunArgs;

pub use crate::args::DEFAULT_STEPS;

/// The fixed P0 planet radius (Earth radius, metres) the seed expands into the `Header`'s grid.
///
/// PROVISIONAL (DECISIONS D-006): `planet_radius` is a seed-prior-expanded value in P1+; P0 pins it
/// to a single documented constant so the run is fully determined by `(seed, n_cells, n_steps)` and a
/// reproduce from the header alone is exact. Matches the value used across the workspace's tests.
pub const PLANET_RADIUS: f64 = 6.371e6;

/// A `run` failure — a returned VALUE (NF-7). The only failure mode here is I/O (opening the output
/// file or writing the feed); a kernel `StepError` is NOT an error here — the edge records it as a
/// `RunAborted` line and the run is considered written.
#[derive(Debug)]
pub enum RunError {
    /// Failed to create/open the `--out` file.
    OpenOutput {
        /// The path that could not be opened.
        path: String,
        /// The underlying I/O error.
        source: io::Error,
    },
    /// Failed while writing the NDJSON feed (header, an event line, or the terminal).
    Write(io::Error),
    /// The closed-form pre-flight viability gate rejected the config as provably doomed (roadmap #8).
    /// Refused BEFORE any world is built; re-runnable with `--force`. Carries the human-readable reason.
    Doomed {
        /// Why the config is provably doomed (climate-latched or sub-census grid).
        reason: String,
    },
}

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RunError::OpenOutput { path, source } => {
                write!(f, "cannot open output `{path}`: {source}")
            }
            RunError::Write(e) => write!(f, "writing record failed: {e}"),
            RunError::Doomed { reason } => write!(
                f,
                "refusing to run a provably-doomed config: {reason}\n\
                 (pass --force to run it anyway — the world is still deterministic and reproducible)"
            ),
        }
    }
}

impl std::error::Error for RunError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            RunError::OpenOutput { source, .. } => Some(source),
            RunError::Write(e) => Some(e),
            RunError::Doomed { .. } => None,
        }
    }
}

/// Build the canonical P0 [`Header`] for a run from its `(seed, cells, n_steps, profile)` inputs.
///
/// Starts from the constants table for the requested [`ConstantsProfile`] (`Default` =
/// `provisional()`, `CivRich` = `civ_rich()` — M75-RECALIBRATE / D-103), overrides `n_cells_default`
/// when `--cells` is given, expands via [`Header::new`], pins the header-encoded run length `n_steps`
/// (M75-TICK-BUDGET) AND the header-encoded profile selector (so the projected header line records both,
/// recoverable for a bit-identical reproduce at any length and either profile). Pure / total. This is
/// the SINGLE place a run's header is constructed, so the `run` and `reproduce` paths agree by
/// construction (AC-P0-01).
#[must_use]
pub fn header_for(
    seed: u64,
    cells: Option<u32>,
    n_steps: u64,
    profile: ConstantsProfile,
) -> Header {
    let mut constants = ConstantsTable::from_profile(profile);
    if let Some(n) = cells {
        constants.n_cells_default = n;
    }
    validated_header(seed, constants, PLANET_RADIUS)
        .with_n_steps(n_steps)
        .with_profile(profile)
}

/// Build a [`Header`] from a constants table, FAIL-FASTING on a malformed (zero/non-finite-drain)
/// table before any world is built.
///
/// FAIL-FAST construction guard (D-077 intent / M7-CONSTANTS-FREEZE checkpoint LOW fold-in): the
/// zero-drain [`ConstantsTable::validate`] guard (D-077/D-079 — a zero/non-finite leaky-accumulator
/// erosion drain unbounds the rarity ceiling) was previously exposed + tested but UNCALLED on any real
/// construction path. Wire it HERE, on the SINGLE production header-build path (NOT in the shared
/// `WorldState::from_header`/`Header::new` constructors, which the OD-7 neutral-header test fixtures
/// deliberately drive with ZERO drains for byte-identity — `validate()` correctly REJECTS a zero-drain
/// table, L99, so a guard there would trip the legitimate neutral oracle). A `debug_assert!` so debug +
/// test builds catch a malformed PRODUCTION table before a world is built, WITHOUT making the
/// infallible API fallible (release keeps the total NF-7 signature). `persistence_damping` /
/// `senescence_persistence` are NOT drains and are not floored by `validate()`.
#[must_use]
// The `ConstantsTable` is large (one full table, ~576 bytes) and is MOVED into the owning `Header`
// (`Header::new` takes it by value), so passing by value is correct — a reference would force a clone.
#[allow(clippy::large_types_passed_by_value)]
fn validated_header(seed: u64, constants: ConstantsTable, planet_radius: f64) -> Header {
    debug_assert!(
        constants.validate().is_ok(),
        "production ConstantsTable::validate() failed in validated_header \
         (a zero/non-finite leaky-accumulator drain unbounds the rarity ceiling — D-077/D-079): {:?}",
        constants.validate()
    );
    Header::new(seed, constants, planet_radius)
}

/// Drive a full run into `writer` (the generic-sink core — AC-P0-01).
///
/// Builds the header from `(seed, cells)`, the initial `WorldState` from that header, the real
/// full twelve-engine `EngineSet`, and runs `n_steps` macro-steps through the edge's FP-owning thread
/// ([`run_to_writer`]). The edge writes the leading header line and the run-terminal itself; the
/// kernel closure (below) only emits the per-transition events.
///
/// # Errors
///
/// Returns an [`io::Error`] if writing the feed fails. A kernel `StepError` is written as a
/// `RunAborted` line by the edge and is NOT returned as an error (the run was recorded).
pub fn run_to_writer_for<W: Write>(
    seed: u64,
    cells: Option<u32>,
    n_steps: u64,
    profile: ConstantsProfile,
    writer: &mut FeedWriter<W>,
) -> io::Result<()> {
    // The historical FINITE path: a hard cap of exactly `n_steps` committed transitions and NO
    // cooperative stop. CONT-LOOP makes this one point on the open-ended driver — `Some(n_steps)` with a
    // never-firing stop is byte-identical to the old `for _ in 0..n_steps` loop (NF-1), so every golden
    // / reproduce / determinism test that drives this path is unaffected.
    let header = header_for(seed, cells, n_steps, profile);
    drive(
        &header,
        Some(n_steps),
        |_tick| false,
        None,
        no_checkpoint(),
        writer,
    )
}

/// The no-op checkpoint observer (the finite + continuous paths take no checkpoints). A named helper so
/// the closure's `FnMut(u64, &WorldState, EpochClass)` type is inferred once, not re-spelled per caller.
fn no_checkpoint() -> impl FnMut(u64, &WorldState, EpochClass) + Send + 'static {
    |_tick, _world, _epoch| {}
}

/// Drive a run SEGMENT from `header` to `cap` (or until `stop`) — the checkpoint-model reproduce
/// primitive (CONT-REPRODUCE). When `resume` is `Some`, the loop starts at `resume.tick` from the
/// checkpointed `(world, epoch)` and recomputes only the segment `[resume.tick, cap)`; when `None`, it
/// runs from genesis to `cap` (a prefix run). Because `(tick, world, epoch)` is the complete
/// loop-carried state and everything else rebuilds from `header`, the emitted segment is BIT-FOR-BIT
/// identical to the same tick range of the original full run (NF-1). `header` MUST be the original run's
/// header (build it with [`header_for`] from the record's own inputs) so the leading line and all draw
/// coordinates match.
///
/// # Errors
///
/// Returns an [`io::Error`] if writing the feed fails (a kernel `StepError` is recorded as `RunAborted`,
/// not returned — same contract as [`run_to_writer_for`]).
pub fn run_segment_to_writer<W: Write>(
    header: &Header,
    resume: Option<ResumePoint>,
    cap: Option<u64>,
    stop: Arc<AtomicBool>,
    writer: &mut FeedWriter<W>,
) -> io::Result<()> {
    drive(
        header,
        cap,
        move |_tick| stop.load(Ordering::Relaxed),
        resume,
        no_checkpoint(),
        writer,
    )
}

/// The macro-step run length recorded in the header for a CONTINUOUS (uncapped) run. CONT-LOOP: an
/// open-ended run has no fixed length, so its header carries this sentinel rather than a real count.
/// Reproduce-from-header of a continuous record is NOT supported by the whole-record model (it would
/// attempt an unbounded re-run) — the CHECKPOINT reproduce model (CONT-REPRODUCE) supersedes it. The
/// FINITE path is untouched, so existing reproduce stays exact.
pub const CONTINUOUS_RUN: u64 = u64::MAX;

/// Drive an OPEN-ENDED run into `writer` — the run-until-stop driver (CONT-LOOP).
///
/// Advances tick-by-tick until EITHER the optional macro-step `cap` is reached OR the cooperative
/// `stop` flag fires (whichever comes first); `cap == None` runs CONTINUOUSLY until `stop`. The
/// per-tick computation is IDENTICAL to the finite path — only the termination test differs — so a
/// `cap` with a never-firing stop is byte-identical to [`run_to_writer_for`] at the same length (NF-1).
/// The `stop` flag is read at the TOP of each macro-step (before any draw), so a continuous run ends
/// cleanly on a tick boundary and the record always closes with a proper `RunEnd` terminal.
///
/// `stop` is shared (an [`Arc`]) so a caller on another thread — a CLI signal handler, the TUI event
/// loop (M8), a streaming reader (CONT-STREAMING) — can request a clean stop while the kernel runs on
/// the edge's FP-owning thread.
///
/// # Errors
///
/// Returns an [`io::Error`] if writing the feed fails. A kernel `StepError` is written as a
/// `RunAborted` line by the edge and is NOT returned as an error (the run was recorded).
pub fn run_until_stop_to_writer<W: Write>(
    seed: u64,
    cells: Option<u32>,
    cap: Option<u64>,
    profile: ConstantsProfile,
    stop: Arc<AtomicBool>,
    writer: &mut FeedWriter<W>,
) -> io::Result<()> {
    let header = header_for(seed, cells, cap.unwrap_or(CONTINUOUS_RUN), profile);
    drive(
        &header,
        cap,
        move |_tick| stop.load(Ordering::Relaxed),
        None,
        no_checkpoint(),
        writer,
    )
}

/// The committed loop-carried state of a run between macro-steps — the CONT-REPRODUCE checkpoint payload.
///
/// `(tick, world, epoch)` is EVERYTHING the open-ended kernel carries across iterations that is NOT a
/// pure function of the [`Header`]: the engine set, the cell grid, the emission context and the
/// constants all rebuild deterministically FROM the header. So resuming a run from a `ResumePoint`
/// reproduces the original trajectory from `tick` onward BIT-FOR-BIT (NF-1) — the per-segment
/// determinism guarantee the checkpoint model rests on. A genesis start is the implicit
/// `tick = 0`, `world = WorldState::from_header`, `epoch = SterileQuiescent`.
#[derive(Clone, Debug)]
pub struct ResumePoint {
    /// The macro-tick at which this committed state holds (the next step executes AT this tick).
    pub tick: u64,
    /// The committed world at `tick` (the pre-step state — the next step transforms it).
    pub world: WorldState,
    /// The epoch committed going INTO `tick` (fed to `classify` as the prior epoch). `EpochClass` is
    /// `Copy`, carried so the resumed first transition's `from`-epoch matches the original exactly.
    pub epoch: EpochClass,
}

/// Shared open-ended run plumbing: build the kernel closure over `(cap, should_stop, resume,
/// checkpoint)` and hand it to the edge's FP-owning thread. `should_stop` is a pure fn of the macro-tick
/// so a finite cap and an external [`Arc<AtomicBool>`] stop reduce to the same loop; `resume` seeds the
/// loop from a [`ResumePoint`] (genesis when `None`); `checkpoint` observes `(tick, &world, epoch)` at
/// the TOP of each step so a caller can snapshot a resume point (CONT-REPRODUCE) — it is a no-op on the
/// finite/continuous paths.
fn drive<W: Write, S, C>(
    header: &Header,
    cap: Option<u64>,
    should_stop: S,
    resume: Option<ResumePoint>,
    checkpoint: C,
    writer: &mut FeedWriter<W>,
) -> io::Result<()>
where
    S: FnMut(u64) -> bool + Send + 'static,
    C: FnMut(u64, &WorldState, EpochClass) + Send + 'static,
{
    // The closure must be `Send + 'static`, so it owns its own clones of everything it reads. The
    // header is also borrowed by `run_to_writer` for the leading line — clone it into the kernel.
    let kernel_header = header.clone();
    run_to_writer(header, writer, move |sink| {
        kernel(&kernel_header, cap, should_stop, resume, checkpoint, sink)
    })
}

/// The pure step loop, run ON the edge's FP-owning thread (`FnOnce(&EventSink) -> Result<(),
/// StepError>`).
///
/// Open-ended (CONT-LOOP): each macro-step classifies → plans → steps → emits, then advances, UNTIL the
/// termination test at the top of the loop fires — the optional `cap` is reached OR `should_stop(tick)`
/// returns true. The historical fixed loop was exactly `cap = Some(n_steps)` with `should_stop = |_|
/// false`, so that case is byte-identical (NF-1). An `EmitClosed` from the sink means the edge tore down
/// (its own write error is already recorded) ⇒ stop emitting and return `Ok(())` (do NOT map it to a
/// `StepError`). A `StepError` from `step_with` returns `Err` so the edge writes `RunAborted` with the
/// mapped cause.
fn kernel<S, C>(
    header: &Header,
    cap: Option<u64>,
    mut should_stop: S,
    resume: Option<ResumePoint>,
    mut checkpoint: C,
    sink: &EventSink,
) -> Result<(), StepError>
where
    S: FnMut(u64) -> bool,
    C: FnMut(u64, &WorldState, EpochClass),
{
    let constants = &header.constants;
    // Build the real FULL twelve-engine chain (D-036) — Star(1)+Interior(2)+Climate(3)+GeologyDeep(4)+
    // GeologySurface(5)+Life(6)+SensesMinds(7)+Science(8)+Belief(9)+Civilizations(10)+Technology(11)+
    // Knowledge(12), in canonical ID order (its trait-object slots are not `Send`, so it is constructed
    // HERE on the FP thread, not moved in). `full_p3_set` returns an `EngineSetError` only on a
    // registration bug that this fixed in-range/distinct-ID set cannot trigger (ids 1..=12 distinct),
    // but a failure must still be a VALUE (NF-7), never a panic — surface it as an internal-abort
    // `StepError::Schema` (the edge maps it to the `PanicUnwind` "unexpected internal abort"
    // terminal). The carried version is the header's own schema version (the closest schema datum to
    // the failed construction).
    let engines = full_p3_set().map_err(|_e| {
        StepError::Schema(SchemaError::UnsupportedHeaderSchema {
            found: header.header_schema_version,
        })
    })?;

    // CONT-REPRODUCE: seed the loop from a checkpoint when resuming, else from genesis. `(world, epoch,
    // macro_tick)` is the COMPLETE loop-carried state — everything else below rebuilds from the header —
    // so a resumed run reproduces the original from `tick` onward bit-for-bit (NF-1).
    let (mut world, mut epoch, start_tick) = match resume {
        Some(rp) => (rp.world, rp.epoch, rp.tick),
        None => (
            WorldState::from_header(header),
            EpochClass::SterileQuiescent,
            0,
        ),
    };

    // Build the real equal-area 2-D cell grid ONCE per run from the header's grid params (D-048#4 /
    // OQ-2) and lend `&grid` into every macro-step's `StepCtx` so the Civilizations influence flux
    // advances over the real neighbor adjacency (F-M5-3). Built once here (not per macro-step) — the
    // topology is fixed for the run. `Grid::new` clamps its args (no panic, NF-7).
    let grid = Grid::new(header.grid.n_cells as usize, header.grid.planet_radius);

    let context = EmissionContext::new(header);

    // `macro_tick` IS the iteration index here (one committed transition per macro-step), so it reads
    // directly off the loop variable — the committed coordinate, not a side-counter. CONT-LOOP: the
    // loop is open-ended; the termination test (top of the loop) is the ONLY change from the historical
    // `0..n_steps` bound.
    let mut macro_tick: u64 = start_tick;
    // The DISCRETE render fingerprint of the current committed `world`, carried across steps so a
    // WITHIN-epoch render change (a tool unlock, a civ founding/collapse, a territory/era shift) can
    // emit an extra keyframe and keep the live panels tracking the chronicle (the panels-vs-chronicle
    // fix). Cheap (bounded by n_civ), so carrying it never clones the fat projection. Seeded from the
    // genesis/resume world so a resumed run computes the SAME trigger sequence (deterministic, NF-1).
    let mut prev_render_digest = RenderState::from_committed(&world).render_digest();
    loop {
        // 0a. observe the pre-step committed state — a caller may snapshot it as a `ResumePoint` for
        //     the checkpoint model (CONT-REPRODUCE). No-op on the finite/continuous paths. Called BEFORE
        //     the termination test so the final-tick state is observable too.
        checkpoint(macro_tick, &world, epoch);
        // 0b. terminate: stop after reaching the `cap` tick, or when the cooperative `should_stop`
        //     predicate fires — checked BEFORE any draw, so the count is exact (a capped run does
        //     precisely `cap - start_tick` transitions, byte-identical to the old loop when start=0) and
        //     a continuous run ends on a clean tick boundary. The edge writes `RunEnd` after `Ok(())`.
        if cap.is_some_and(|cap| macro_tick >= cap) || should_stop(macro_tick) {
            break;
        }
        // 1. classify the committed world into its next epoch.
        let next_epoch = classify(&world, epoch, constants);
        // 2. plan the macro-step under that epoch.
        let schedule = plan_step(&world, next_epoch, constants);
        // 3. step the lower-half engine set (a StepError aborts the run via the edge terminal). The host
        //    threads its run coordinate (seed/draw-schema from the Header + this committed macro tick)
        //    so the engine makes time-addressed draws (D-014); the engine no longer holds the seed.
        let run = RunCtx::from_header(header, macro_tick);
        let (next_world, events) = step_with_grid(&world, &schedule, &engines, run, &grid)?;
        // 4. extract the engine-emitted beats into the per-step signals (in emit order).
        let beats = events
            .iter()
            .filter_map(|ev| match ev {
                Event::Beat(beat) => Some(*beat),
                _ => None,
            })
            .collect();
        let signals = StepSignals {
            beats,
            ..StepSignals::default()
        };
        // 5. build the committed-transition view (epoch → CommittedEpochClass via `From`). The
        //    keyframe carries the LIVE committed render projection — a pure read-only mirror of the
        //    just-committed `next_world` (D-036 / P4-FEED-SCHEMA), non-empty once the world bears
        //    biosphere / civ / science state. `from_committed` holds only scalar COPIES, moves no
        //    conserved quantity, and is a deterministic fn of committed state (NF-1 / §C).
        let next_render = RenderState::from_committed(&next_world);
        // A DISCRETE within-epoch render change (vs the previous committed state) forces an extra
        // keyframe so the live panels refresh the moment the story moves — see `RenderDigest`.
        let next_render_digest = next_render.render_digest();
        let render_significant = next_render_digest != prev_render_digest;
        let transition = CommittedTransition::new(
            macro_tick,
            epoch.into(),
            next_epoch.into(),
            next_render,
            render_significant,
        );
        // 6. emit the policy's events in emit order; a closed sink means the edge tore down.
        for ev in context.emit_transition(&transition, &signals) {
            if sink.emit(ev).is_err() {
                return Ok(());
            }
        }
        // 7. advance.
        world = next_world;
        epoch = next_epoch;
        prev_render_digest = next_render_digest;
        macro_tick += 1;
    }
    // Clean end — the edge writes `RunEnd`.
    Ok(())
}

/// Run a seed entirely into an in-memory `Vec<u8>` (the test/determinism handle — AC-P0-01).
///
/// # Errors
///
/// Returns an [`io::Error`] only if the in-memory write fails (it does not in practice); kept as a
/// `Result` so the core and the file path share one signature.
pub fn run_to_bytes(
    seed: u64,
    cells: Option<u32>,
    n_steps: u64,
    profile: ConstantsProfile,
) -> io::Result<Vec<u8>> {
    let mut writer = FeedWriter::new(Vec::<u8>::new());
    run_to_writer_for(seed, cells, n_steps, profile, &mut writer)?;
    Ok(writer.into_inner())
}

/// The single production run profile: the physically-honest rare-emergence `Default` (`provisional`)
/// census. The former every-world-civ `CivRich` mode was removed — it saturated `CIV_CEILING` on small
/// grids (a degenerate artifact) and its `luminosity_spread = 0.10` defeated the climate-viability
/// filter. The `CivRich` profile constructor still exists in `ages-constants` (some kernel tests use
/// it) and old `CivRich` records still reproduce from their header, but no production run selects it.
pub const RUN_PROFILE: ConstantsProfile = ConstantsProfile::Default;

/// Execute the `run` subcommand: pick the sink (file when `--out` is set, else `stdout`) and drive
/// the run. The SAME projection serves both sinks (edge invariant), so stdout and file are byte-equal.
///
/// # Errors
///
/// Returns a [`RunError`] if the output file cannot be opened or the feed write fails.
pub fn execute<O: Write>(args: &RunArgs, stdout: &mut O) -> Result<(), RunError> {
    // M75-TICK-BUDGET: the run length is the OPTIONAL `--steps` override (default `DEFAULT_STEPS` =
    // 192). It is HEADER-ENCODED (`n_steps`), so the length is recoverable from the header alone and
    // the reproduce path is byte-identical at ANY length (AC-P0-01); a bare `ages run` (steps omitted)
    // is byte-identical to the historical fixed-192 behavior.
    let n_steps = args.steps.unwrap_or(DEFAULT_STEPS);
    let profile = RUN_PROFILE;

    // Roadmap #8: closed-form pre-flight viability gate. Refuse a PROVABLY-doomed config (climate
    // latched dead by its baseline luminosity, or a sub-census grid) BEFORE building any world — unless
    // `--force`. This changes NO physics (it reads the engines' own thresholds) and is a NECESSARY-
    // condition filter, not a guarantee. Only `execute` gates: the library run/reproduce/census paths
    // stay ungated so reproduce-from-header and the harnesses are unaffected.
    if !args.force {
        let constants = ConstantsTable::from_profile(profile);
        let cells = args.cells.unwrap_or(constants.n_cells_default);
        let viability = ages_seedbank::viable_config(args.seed, cells, &constants);
        if let Some(reason) = viability.reason() {
            return Err(RunError::Doomed { reason });
        }
    }
    if let Some(path) = &args.out {
        let file = File::create(path).map_err(|source| RunError::OpenOutput {
            path: path.clone(),
            source,
        })?;
        let mut writer = FeedWriter::new(BufWriter::new(file));
        run_to_writer_for(args.seed, args.cells, n_steps, profile, &mut writer)
            .map_err(RunError::Write)
    } else {
        let mut writer = FeedWriter::new(stdout);
        run_to_writer_for(args.seed, args.cells, n_steps, profile, &mut writer)
            .map_err(RunError::Write)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// A SMALL cell count for the test suite (perf, not a constants change). Determinism (AC-P0-01)
    /// holds at ANY fixed cell count, and the per-cell `WorldState` allocation is ~16 KiB, so the
    /// full-path tests run a handful of cells instead of the production `n_cells_default` (`10_242`) to
    /// keep the suite in the SECONDS range. `DEFAULT_STEPS` is unchanged (reproduce-from-header- and
    /// sparsity-critical), so keyframe sparsity still has its full step span.
    const TEST_CELLS: u32 = 16;

    fn lines(bytes: &[u8]) -> Vec<serde_json::Value> {
        let text = std::str::from_utf8(bytes).expect("utf-8");
        text.lines()
            .map(|l| serde_json::from_str::<serde_json::Value>(l).expect("each line is valid JSON"))
            .collect()
    }

    /// A `RunArgs` for the gate tests (a sub-census grid is provably doomed on the grid floor).
    fn doomed_grid_args(force: bool) -> RunArgs {
        RunArgs {
            seed: 7,
            cells: Some(TEST_CELLS), // 16 < MIN_VIABLE_CELLS (64) ⇒ doomed by the grid floor
            steps: Some(2),
            out: None,
            force,
        }
    }

    #[test]
    fn execute_refuses_a_provably_doomed_config() {
        // Roadmap #8: the pre-flight gate refuses a sub-census grid BEFORE building any world, and
        // writes NOTHING to the sink.
        let mut sink = Vec::<u8>::new();
        let err = execute(&doomed_grid_args(false), &mut sink).expect_err("must refuse");
        assert!(matches!(err, RunError::Doomed { .. }));
        assert!(sink.is_empty(), "a refused run writes no record");
        let msg = err.to_string();
        assert!(msg.contains("grid too small"), "reason was: {msg}");
    }

    #[test]
    fn force_bypasses_the_viability_gate() {
        // `--force` runs the same doomed config anyway and produces a real record.
        let mut sink = Vec::<u8>::new();
        execute(&doomed_grid_args(true), &mut sink).expect("--force runs a doomed config");
        assert!(!sink.is_empty(), "a forced run writes a record");
        // The record is well-formed NDJSON (header leads).
        assert!(!lines(&sink).is_empty());
    }

    #[test]
    fn viable_config_passes_the_gate() {
        // A climate-viable, ample-grid config passes the gate and runs. Under the sole provisional
        // profile (spread 0.40) only ~25% of seeds are in-band, so pick a genuinely viable one
        // closed-form rather than hardcoding (a doomed seed would be correctly refused).
        let constants = ConstantsTable::from_profile(RUN_PROFILE);
        let seed = (0u64..10_000)
            .find(|&s| ages_seedbank::viable_config(s, 64, &constants).is_viable())
            .expect("a viable seed exists in the first 10k");
        let args = RunArgs {
            seed,
            cells: Some(64), // at/above the census floor
            steps: Some(2),
            out: None,
            force: false,
        };
        let mut sink = Vec::<u8>::new();
        execute(&args, &mut sink).expect("a viable config runs");
        assert!(!sink.is_empty());
    }

    #[test]
    fn header_for_builds_a_valid_production_table() {
        // The production header-build path passes the zero-drain validate() guard at the provisional
        // table (positive drains). A normal `header_for` does not panic.
        let h = header_for(
            7,
            Some(TEST_CELLS),
            DEFAULT_STEPS,
            ConstantsProfile::Default,
        );
        assert!(h.constants.validate().is_ok());
        // M75-TICK-BUDGET: header_for pins the header-encoded run length onto the schedule.
        assert_eq!(h.schedule.n_steps, DEFAULT_STEPS);
        assert_eq!(
            header_for(7, Some(TEST_CELLS), 1000, ConstantsProfile::Default)
                .schedule
                .n_steps,
            1000
        );
    }

    #[test]
    #[should_panic(expected = "validate")]
    fn validated_header_trips_on_a_zero_drain_table() {
        // FAIL-FAST guard (D-077/D-079 fold-in): a malformed table with a zero leaky-accumulator drain
        // (which unbounds the rarity ceiling) must trip the construction-time debug_assert BEFORE a
        // world is built. (`debug_assert!` fires under `cargo test`, which is a debug build.)
        let mut bad = ConstantsTable::provisional();
        bad.emergence.abiogenesis_drain = 0.0;
        let _ = validated_header(1, bad, PLANET_RADIUS);
    }

    #[test]
    fn same_seed_is_byte_identical() {
        // AC-P0-01: two runs of the SAME seed produce byte-identical records.
        let a = run_to_bytes(
            0xABCD_EF01_2345_6789,
            Some(TEST_CELLS),
            DEFAULT_STEPS,
            ConstantsProfile::Default,
        )
        .unwrap();
        let b = run_to_bytes(
            0xABCD_EF01_2345_6789,
            Some(TEST_CELLS),
            DEFAULT_STEPS,
            ConstantsProfile::Default,
        )
        .unwrap();
        assert_eq!(a, b, "same seed ⇒ byte-identical record");
    }

    #[test]
    fn different_seed_or_cells_changes_header() {
        let a = run_to_bytes(1, Some(TEST_CELLS), 4, ConstantsProfile::Default).unwrap();
        let b = run_to_bytes(2, Some(TEST_CELLS), 4, ConstantsProfile::Default).unwrap();
        // The header line carries the seed, so different seeds differ at minimum there.
        assert_ne!(a, b);
        let c = run_to_bytes(1, Some(TEST_CELLS + 1), 4, ConstantsProfile::Default).unwrap();
        assert_ne!(a, c, "a --cells override changes the header n_cells");
    }

    #[test]
    fn ndjson_header_leads_and_terminal_ends() {
        // AC-P0-07: header line 1, every later line a valid JSON object, ends with a terminal.
        let bytes = run_to_bytes(
            7,
            Some(TEST_CELLS),
            DEFAULT_STEPS,
            ConstantsProfile::Default,
        )
        .unwrap();
        assert_eq!(bytes.last(), Some(&b'\n'), "every line newline-terminated");
        let parsed = lines(&bytes);
        assert!(parsed.len() >= 2);
        assert_eq!(parsed[0]["record"], "header", "header LEADS");
        assert_eq!(parsed[0]["seed"], 7u64);
        let terminal = parsed.last().unwrap();
        let ty = terminal["type"].as_str().unwrap();
        assert!(
            ty == "RunEnd" || ty == "RunAborted",
            "stream ends with a run-terminal, got {ty}"
        );
    }

    #[test]
    fn stream_is_sparse_keyframes_not_one_per_step() {
        // AC-P0-07 sparsity: keyframe count is far below the step count (cadence, not per-step).
        let n_steps = DEFAULT_STEPS;
        let bytes =
            run_to_bytes(123, Some(TEST_CELLS), n_steps, ConstantsProfile::Default).unwrap();
        let parsed = lines(&bytes);
        let keyframes = parsed.iter().filter(|l| l["type"] == "Keyframe").count() as u64;
        assert!(
            keyframes < n_steps,
            "sparse: {keyframes} keyframes for {n_steps} steps"
        );
    }

    #[test]
    fn every_non_header_line_is_one_json_object() {
        let bytes = run_to_bytes(55, Some(50), 16, ConstantsProfile::Default).unwrap();
        // `lines()` already parses each line via serde_json; reaching here means all parsed.
        let parsed = lines(&bytes);
        for line in &parsed[1..] {
            assert!(line.get("type").is_some(), "each event line has a `type`");
        }
    }

    #[test]
    fn steps_count_affects_record_length_monotonically() {
        let short =
            lines(&run_to_bytes(9, Some(TEST_CELLS), 4, ConstantsProfile::Default).unwrap()).len();
        let long =
            lines(&run_to_bytes(9, Some(TEST_CELLS), 64, ConstantsProfile::Default).unwrap()).len();
        assert!(long >= short);
    }

    #[test]
    fn zero_steps_is_header_plus_terminal_only() {
        let bytes = run_to_bytes(3, Some(TEST_CELLS), 0, ConstantsProfile::Default).unwrap();
        let parsed = lines(&bytes);
        assert_eq!(parsed.len(), 2, "header + RunEnd only");
        assert_eq!(parsed[0]["record"], "header");
        assert_eq!(parsed[1]["type"], "RunEnd");
    }

    /// Drive the OPEN-ENDED kernel (`cap`, `should_stop`) into an in-memory record — the test handle
    /// for the run-until-stop driver, mirroring `run_to_bytes` for the finite path. CONT-LOOP.
    fn drive_to_bytes<S>(
        seed: u64,
        cells: Option<u32>,
        cap: Option<u64>,
        n_steps_header: u64,
        should_stop: S,
    ) -> Vec<u8>
    where
        S: FnMut(u64) -> bool + Send + 'static,
    {
        let header = header_for(seed, cells, n_steps_header, ConstantsProfile::Default);
        let mut writer = FeedWriter::new(Vec::<u8>::new());
        drive(
            &header,
            cap,
            should_stop,
            None,
            no_checkpoint(),
            &mut writer,
        )
        .unwrap();
        writer.into_inner()
    }

    #[test]
    fn capped_driver_matches_the_finite_path() {
        // CONT-LOOP / NF-1: the open-ended driver with `cap = Some(N)` and a never-firing stop is
        // byte-identical to the historical finite `run_to_bytes(N)`. Termination changed; per-tick
        // computation did not.
        const N: u64 = 12;
        let finite = run_to_bytes(31, Some(TEST_CELLS), N, ConstantsProfile::Default).unwrap();
        let driven = drive_to_bytes(31, Some(TEST_CELLS), Some(N), N, |_tick| false);
        assert_eq!(
            driven, finite,
            "capped open-ended driver == finite path bytes"
        );
    }

    #[test]
    fn continuous_run_stopped_at_k_matches_cap_at_k() {
        // CONT-LOOP / NF-1: a CONTINUOUS run (`cap = None`) halted by a stop predicate at tick K is
        // byte-identical to a finite run capped at K — two expressions of "stop after K transitions"
        // coincide, so termination is the ONLY axis the driver changes. The header carries the SAME
        // `n_steps` in both (K) so the leading line matches; only the loop bound differs.
        const K: u64 = 9;
        let finite = run_to_bytes(64, Some(TEST_CELLS), K, ConstantsProfile::Default).unwrap();
        let stopped = drive_to_bytes(64, Some(TEST_CELLS), None, K, move |tick| tick >= K);
        assert_eq!(
            stopped, finite,
            "continuous-stopped-at-K == capped-at-K bytes"
        );
    }

    #[test]
    fn prearmed_stop_halts_before_any_transition() {
        // CONT-LOOP: a stop that is already armed when the run starts ends it cleanly at tick 0 — the
        // record is header + RunEnd with zero transitions, exactly the zero-step finite run. Proves the
        // cooperative stop is honored at the top of the loop (the liveness wiring for the CLI/TUI stop).
        let stop = Arc::new(AtomicBool::new(true));
        let mut writer = FeedWriter::new(Vec::<u8>::new());
        run_until_stop_to_writer(
            5,
            Some(TEST_CELLS),
            None,
            ConstantsProfile::Default,
            stop,
            &mut writer,
        )
        .unwrap();
        let parsed = lines(&writer.into_inner());
        assert_eq!(parsed.len(), 2, "pre-armed stop ⇒ header + RunEnd only");
        assert_eq!(parsed[0]["record"], "header");
        assert_eq!(parsed[1]["type"], "RunEnd");
    }

    #[test]
    fn resume_from_a_checkpoint_reproduces_the_segment_bit_for_bit() {
        // CONT-REPRODUCE / NF-1: a full genesis→N run, with the committed `(world, epoch)` captured at
        // tick C, then RESUMED from that checkpoint to N, must emit a record TAIL byte-identical to the
        // [C, N) slice of the full run. This is the per-segment determinism the checkpoint model rests
        // on — `(tick, world, epoch)` is the complete loop-carried state, so recomputing only the
        // segment reproduces it exactly.
        use std::sync::Mutex;
        const N: u64 = 14;
        const C: u64 = 6;
        let header = header_for(202, Some(TEST_CELLS), N, ConstantsProfile::Default);

        // Full run to N, snapshotting the pre-step state at tick C as a ResumePoint.
        let captured: Arc<Mutex<Option<ResumePoint>>> = Arc::new(Mutex::new(None));
        let sink = Arc::clone(&captured);
        let mut full_w = FeedWriter::new(Vec::<u8>::new());
        drive(
            &header,
            Some(N),
            |_tick| false,
            None,
            move |tick, world, epoch| {
                if tick == C {
                    *sink.lock().unwrap() = Some(ResumePoint {
                        tick,
                        world: world.clone(),
                        epoch,
                    });
                }
            },
            &mut full_w,
        )
        .unwrap();
        let full = full_w.into_inner();
        let resume = captured
            .lock()
            .unwrap()
            .take()
            .expect("checkpoint at C captured");

        // Resume from the checkpoint to N — recomputes only the segment [C, N).
        let mut tail_w = FeedWriter::new(Vec::<u8>::new());
        drive(
            &header,
            Some(N),
            |_tick| false,
            Some(resume),
            no_checkpoint(),
            &mut tail_w,
        )
        .unwrap();
        let tail = tail_w.into_inner();

        // Compare the event lines (drop each record's leading header line). The resumed tail's events
        // (ticks C..N + RunEnd) must be a BYTE-suffix of the full run's events (ticks 0..N + RunEnd).
        let full_text = std::str::from_utf8(&full).unwrap();
        let tail_text = std::str::from_utf8(&tail).unwrap();
        let full_events: Vec<&str> = full_text.lines().skip(1).collect();
        let tail_events: Vec<&str> = tail_text.lines().skip(1).collect();
        assert!(
            tail_events.len() < full_events.len(),
            "the segment is a strict tail (C > 0)"
        );
        let suffix = &full_events[full_events.len() - tail_events.len()..];
        assert_eq!(
            tail_events, suffix,
            "resumed segment [C,N) is byte-identical to the full run's [C,N) slice (NF-1)"
        );
    }

    #[test]
    fn execute_to_stdout_sink_matches_core_bytes() {
        // PLUMBING test (stdout sink == core bytes). `execute` now always drives the sole `RUN_PROFILE`
        // (Default/provisional), so the core comparison uses `ConstantsProfile::Default` too.
        let args = RunArgs {
            seed: 77,
            cells: Some(TEST_CELLS),
            steps: None,
            out: None,
            force: true, // TEST_CELLS (16) is below the census floor; --force keeps this fast plumbing test viable
        };
        let mut out = Vec::<u8>::new();
        execute(&args, &mut out).unwrap();
        let direct = run_to_bytes(
            77,
            Some(TEST_CELLS),
            DEFAULT_STEPS,
            ConstantsProfile::Default,
        )
        .unwrap();
        assert_eq!(out, direct, "stdout path == core path bytes");
    }

    #[test]
    fn execute_to_file_matches_stdout_bytes() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("ages_run_test_{}.ndjson", std::process::id()));
        let path_str = path.to_string_lossy().to_string();
        // PLUMBING test (file sink == stdout/core bytes). `execute` always drives the sole `RUN_PROFILE`
        // (Default/provisional), matched by the `ConstantsProfile::Default` core comparison below.
        let args = RunArgs {
            seed: 88,
            cells: Some(TEST_CELLS),
            steps: None,
            out: Some(path_str.clone()),
            force: true, // TEST_CELLS (16) is below the census floor; --force keeps this fast plumbing test viable
        };
        let mut sink = Vec::<u8>::new();
        execute(&args, &mut sink).unwrap();
        assert!(sink.is_empty(), "the file path writes nothing to stdout");
        let file_bytes = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        let stdout_bytes = run_to_bytes(
            88,
            Some(TEST_CELLS),
            DEFAULT_STEPS,
            ConstantsProfile::Default,
        )
        .unwrap();
        assert_eq!(file_bytes, stdout_bytes, "file and stdout are byte-equal");
    }

    #[test]
    fn run_profile_is_the_sole_provisional_census() {
        // The every-world-civ CivRich mode was removed: every production run drives the rare-emergence
        // provisional/Default census (the physically-honest profile). Asserted on the constant (no sim).
        assert_eq!(RUN_PROFILE, ConstantsProfile::Default);
    }

    #[test]
    fn open_output_error_is_value_not_panic() {
        // `--force` bypasses the viability gate so this test exercises the OUTPUT-open error path
        // regardless of whether seed 1 is climate-viable under the provisional profile.
        let args = RunArgs {
            seed: 1,
            cells: None,
            steps: None,
            out: Some("/this/path/should/not/exist/r.ndjson".to_string()),
            force: true,
        };
        let mut out = Vec::<u8>::new();
        match execute(&args, &mut out) {
            Err(RunError::OpenOutput { .. }) => {}
            other => panic!("expected OpenOutput error, got {other:?}"),
        }
    }
}
