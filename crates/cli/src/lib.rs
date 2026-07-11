//! `ages_cli` — the testable library behind the `ages` binary (BACKLOG P0-CLI, AC-P0-01 / AC-P0-07).
//!
//! The run/reproduce/render logic lives here as functions over a generic `impl Write` (or returning
//! `Vec<u8>`), so tests drive a seed into an in-memory sink and assert on the BYTES without spawning
//! a process. `main.rs` is a thin arg-parse + dispatch shell over this crate.
//!
//! # Subcommand surface (OQ-1, DECISIONS D-006; the `ages` USAGE in `args.rs`)
//!
//! - `ages run --seed <u64> [--cells <n>] [--out <path>]` — expand the seed into a
//!   `Header` + initial `WorldState`, run the real lower-half engine set under the scheduler via the
//!   edge's FP-owning thread, and persist the NDJSON record (stdout when `--out` is omitted).
//! - `ages reproduce <record>` — read the header from an existing record, reconstruct the run from
//!   THAT header alone (gated on `Header::reproduce_key`), re-run, and emit a byte-identical record.
//! - `ages render <record> [--telling {history|live|prose}]` — re-render one of the three tellings of
//!   an existing record (history+maps / live view / prose+highlights), dispatching into
//!   `ages-tellings` (re-render only, never re-runs the kernel — D-067; default `history`). The P0
//!   outcome-census core (`render::classify_at`) stays public for the census harness.
//!
//! # Determinism (AC-P0-01)
//!
//! The bytes a run produces are a pure function of `(seed, n_cells)` expanded into the
//! `Header` and driven through the edge's single projection. Two runs of the same inputs produce a
//! byte-identical `Vec<u8>`; the reproduce path proves that from the recorded header alone.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

pub mod args;
// M8-CHECKPOINT-SERDE (D-124): the sidecar checkpoint store (`write_checkpoint`/`read_checkpoint` +
// the `reproduce_to_tick`-acceleration helper). Compiled ONLY behind the opt-in `checkpoint` feature
// (which also turns on `ages-world/checkpoint` + `serde_json`); the default CLI build never sees it,
// so the shipped binary is UNCHANGED and serde-free (D-003/D-124).
#[cfg(feature = "checkpoint")]
pub mod checkpoint;
pub mod render;
pub mod reproduce;
pub mod run;

pub use args::{ArgError, Command, RunArgs, Telling, MAX_CELLS};
// M8-CHECKPOINT-SERDE (D-124): re-export the sidecar store surface under the `checkpoint` feature.
#[cfg(feature = "checkpoint")]
pub use checkpoint::{
    checkpoint_sidecar_path, read_checkpoint, reproduce_to_tick_via_checkpoint, write_checkpoint,
    CheckpointError,
};
// Re-export the constants PROFILE selector (M75-RECALIBRATE, D-103) so callers of `run_to_bytes` /
// `run_to_writer_for` can name the profile without a direct `ages-constants` dependency.
pub use ages_constants::ConstantsProfile;
pub use render::{render_record, RenderError};
pub use reproduce::{
    reproduce_record, reproduce_to_tick, reproduce_to_tick_to_writer, ReproduceError,
};
pub use run::{
    header_for, run_segment_to_writer, run_to_bytes, run_to_writer_for, run_until_stop_to_writer,
    ResumePoint, RunError, CONTINUOUS_RUN, DEFAULT_STEPS, PLANET_RADIUS,
};

use std::io::Write;

/// The process exit code for a clean run (the only success code).
pub const EXIT_OK: i32 = 0;
/// The process exit code for any returned error (usage, I/O, reproduce-key refusal). Non-zero so a
/// shell sees the failure; the specific cause is written to stderr by the caller.
pub const EXIT_ERR: i32 = 1;

/// Top-level dispatch error — the union the binary turns into an exit code + a stderr message.
///
/// Every variant is a VALUE (NF-7): arg-parse failures, I/O failures, and reproduce-key refusals are
/// all returned, never panicked.
#[derive(Debug)]
pub enum CliError {
    /// Argument parsing / usage failure (missing `--seed`, unknown flag, bad subcommand, …).
    Args(ArgError),
    /// A `run` subcommand failure (I/O while writing the record).
    Run(RunError),
    /// A `reproduce` subcommand failure (I/O, malformed header, or a reproduce-key mismatch).
    Reproduce(ReproduceError),
    /// A `render` subcommand failure (I/O while reading the record).
    Render(RenderError),
}

impl std::fmt::Display for CliError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CliError::Args(e) => write!(f, "{e}"),
            CliError::Run(e) => write!(f, "{e}"),
            CliError::Reproduce(e) => write!(f, "{e}"),
            CliError::Render(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for CliError {}

impl From<ArgError> for CliError {
    fn from(e: ArgError) -> Self {
        CliError::Args(e)
    }
}
impl From<RunError> for CliError {
    fn from(e: RunError) -> Self {
        CliError::Run(e)
    }
}
impl From<ReproduceError> for CliError {
    fn from(e: ReproduceError) -> Self {
        CliError::Reproduce(e)
    }
}
impl From<RenderError> for CliError {
    fn from(e: RenderError) -> Self {
        CliError::Render(e)
    }
}

/// Run the CLI over already-split arguments (everything AFTER the program name), writing the run/
/// render output to `out` and any human message to `err`. Returns the process exit code.
///
/// This is the single testable entry point the binary's `main` calls with `std::env::args` and the
/// real stdout/stderr; tests call it with `Vec<u8>` sinks and assert on bytes + exit code. Total /
/// no-panic (NF-7): every failure is mapped to [`EXIT_ERR`] and a one-line stderr message.
pub fn run_cli<O: Write, E: Write>(args: &[String], out: &mut O, err: &mut E) -> i32 {
    match dispatch(args, out) {
        Ok(()) => EXIT_OK,
        Err(e) => {
            // Best-effort stderr; if stderr itself fails there is nothing more to do but exit non-zero.
            let _ = writeln!(err, "ages: {e}");
            EXIT_ERR
        }
    }
}

/// Parse + execute. Separated from [`run_cli`] so the error mapping to an exit code is trivial.
fn dispatch<O: Write>(args: &[String], out: &mut O) -> Result<(), CliError> {
    match args::parse(args)? {
        Command::Run(run_args) => {
            run::execute(&run_args, out)?;
            Ok(())
        }
        Command::Reproduce { record } => {
            reproduce::execute(&record, out)?;
            Ok(())
        }
        Command::Render {
            record,
            telling,
            lineage,
        } => {
            render::execute_telling_in(&record, telling, lineage, out)?;
            Ok(())
        }
        Command::Help => {
            // Usage is informational success: write it to the chosen output sink.
            let _ = out.write_all(args::USAGE.as_bytes());
            Ok(())
        }
    }
}
