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
}

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RunError::OpenOutput { path, source } => {
                write!(f, "cannot open output `{path}`: {source}")
            }
            RunError::Write(e) => write!(f, "writing record failed: {e}"),
        }
    }
}

impl std::error::Error for RunError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            RunError::OpenOutput { source, .. } => Some(source),
            RunError::Write(e) => Some(e),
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
    let header = header_for(seed, cells, n_steps, profile);
    // The closure must be `Send + 'static`, so it owns its own clones of everything it reads. The
    // header is also borrowed by `run_to_writer` for the leading line — clone it into the kernel.
    let kernel_header = header.clone();
    run_to_writer(&header, writer, move |sink| {
        kernel(&kernel_header, n_steps, sink)
    })
}

/// The pure step loop, run ON the edge's FP-owning thread (`FnOnce(&EventSink) -> Result<(),
/// StepError>`).
///
/// For each macro-step `0..n_steps`: classify → plan → step → emit. An `EmitClosed` from the sink
/// means the edge tore down (its own write error is already recorded) ⇒ stop emitting and return
/// `Ok(())` (do NOT map it to a `StepError`). A `StepError` from `step_with` returns `Err` so the
/// edge writes `RunAborted` with the mapped cause.
fn kernel(header: &Header, n_steps: u64, sink: &EventSink) -> Result<(), StepError> {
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

    let mut world = WorldState::from_header(header);
    let mut epoch = EpochClass::SterileQuiescent;

    // Build the real equal-area 2-D cell grid ONCE per run from the header's grid params (D-048#4 /
    // OQ-2) and lend `&grid` into every macro-step's `StepCtx` so the Civilizations influence flux
    // advances over the real neighbor adjacency (F-M5-3). Built once here (not per macro-step) — the
    // topology is fixed for the run. `Grid::new` clamps its args (no panic, NF-7).
    let grid = Grid::new(header.grid.n_cells as usize, header.grid.planet_radius);

    let context = EmissionContext::new(header);

    // `macro_tick` IS the iteration index here (one committed transition per macro-step), so it reads
    // directly off the loop variable — the committed coordinate, not a side-counter.
    for macro_tick in 0..n_steps {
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
        let transition = CommittedTransition::new(
            macro_tick,
            epoch.into(),
            next_epoch.into(),
            RenderState::from_committed(&next_world),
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

/// Map the `--realistic` flag to a [`ConstantsProfile`]. M76-MODES (D-105/D-104): the DEFAULT is the
/// every-world-civ `CivRich` profile; `--realistic` OPTS IN to the demoted rare-emergence `Default`
/// (provisional) census. The choice is header-encoded so reproduce reconstructs it from the header alone
/// (NF-1) — independent of the flag at reproduce time.
#[must_use]
pub fn profile_for(realistic: bool) -> ConstantsProfile {
    if realistic {
        ConstantsProfile::Default
    } else {
        ConstantsProfile::CivRich
    }
}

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
    let profile = profile_for(args.realistic);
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

    #[test]
    fn execute_to_stdout_sink_matches_core_bytes() {
        // PLUMBING test (stdout sink == core bytes) — profile-agnostic, so use `--realistic` (the fast
        // Default/provisional profile) to keep the unit suite quick; the default→CivRich profile MAPPING
        // is covered cheaply by `default_run_selects_civ_rich_profile` (no full sim). M76-MODES.
        let args = RunArgs {
            seed: 77,
            cells: Some(TEST_CELLS),
            steps: None,
            out: None,
            realistic: true,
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
        // PLUMBING test (file sink == stdout/core bytes) — profile-agnostic, so use `--realistic` (the fast
        // Default/provisional profile) to keep the unit suite quick; the default→CivRich profile MAPPING is
        // covered cheaply by `default_run_selects_civ_rich_profile` (no full sim). M76-MODES.
        let args = RunArgs {
            seed: 88,
            cells: Some(TEST_CELLS),
            steps: None,
            out: Some(path_str.clone()),
            realistic: true,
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
    fn default_run_selects_civ_rich_profile() {
        // M76-MODES: the CLI DEFAULT (`--realistic` absent) is the every-world-civ `CivRich` profile;
        // `--realistic` opts in to the demoted rare-emergence `Default` (provisional) census. Asserted on
        // the pure mapping (no full sim) so the unit suite stays fast.
        assert_eq!(profile_for(false), ConstantsProfile::CivRich);
        assert_eq!(profile_for(true), ConstantsProfile::Default);
    }

    #[test]
    fn open_output_error_is_value_not_panic() {
        let args = RunArgs {
            seed: 1,
            cells: None,
            steps: None,
            out: Some("/this/path/should/not/exist/r.ndjson".to_string()),
            realistic: false,
        };
        let mut out = Vec::<u8>::new();
        match execute(&args, &mut out) {
            Err(RunError::OpenOutput { .. }) => {}
            other => panic!("expected OpenOutput error, got {other:?}"),
        }
    }
}
