//! `ages` — the single terminal binary (DECISIONS D-006 OQ-1). A THIN arg-parse + dispatch shell over
//! the `ages_cli` library; all run/reproduce/render logic (and its tests) live in the library so the
//! determinism property (AC-P0-01) is asserted on in-memory bytes without spawning a process.
//!
//! The CLI does argument parsing + file I/O + calls the edge; the kernel run itself stays pure
//! (driven via the edge's FP-owning thread). I/O and usage errors are VALUES mapped to a non-zero
//! exit code + a one-line stderr message — never a panic (NF-7).
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use std::io::Write;
use std::process::ExitCode;

fn main() -> ExitCode {
    // Skip argv[0] (the program name); the parser sees only the subcommand + flags.
    let args: Vec<String> = std::env::args().skip(1).collect();

    let stdout = std::io::stdout();
    let stderr = std::io::stderr();
    let mut out = stdout.lock();
    let mut err = stderr.lock();

    let code = ages_cli::run_cli(&args, &mut out, &mut err);

    // Best-effort flush before exit (durability at the edge; a flush failure cannot be reported any
    // more usefully than the exit code already does).
    let _ = out.flush();
    let _ = err.flush();

    // Map the numeric exit code to a process `ExitCode` (0 ⇒ success, non-zero ⇒ failure).
    if code == ages_cli::EXIT_OK {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(u8::try_from(code).unwrap_or(1))
    }
}
