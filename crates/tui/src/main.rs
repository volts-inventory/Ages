//! `ages-tui` — thin binary shell over the [`ages_tui`] library.
//!
//! Parses an optional `<seed>` (first positional arg; default `0`) and drives the interactive dashboard
//! ([`ages_tui::launch`]) over the every-world-civ (`CivRich`) profile, CONTINUOUS open-ended run (cap
//! `None`, runs until quit — CONT-LOOP). The process exits with the run's exit code (T-4/H-4: 0 clean /
//! 2 named-abort / 3 truncated). The full `ages run --cli viewport` flag plumbing (display knobs,
//! `--realistic`, `--years`/`--ticks`) is wired at the CLI dispatch; this bin is the direct entry.
//
// `doc_markdown` (pedantic) fires on the domain jargon here (CivRich / CONT-LOOP / `--cli viewport`); a
// crate-scoped allow is cleaner than backticking every token (mirroring lib.rs).
#![allow(clippy::doc_markdown)]

use std::io::{self, Write};
use std::process::ExitCode;

use ages_cli::ConstantsProfile;
use ages_tui::fmt_num::TempUnit;
use ages_tui::pace::DisplayPacing;
use ages_tui::paint::RunParams;
use ages_tui::regions::LayoutFlags;

fn main() -> ExitCode {
    // First positional arg = the seed (default 0). The richer flag surface is the CLI dispatch's job.
    let seed = std::env::args()
        .nth(1)
        .and_then(|a| a.parse::<u64>().ok())
        .unwrap_or(0);
    let params = RunParams {
        seed,
        cells: None,
        cap: None, // CONTINUOUS open-ended run until quit (CONT-LOOP).
        profile: ConstantsProfile::CivRich,
        pacing: DisplayPacing::default(),
        flags: LayoutFlags::default(),
        temp_unit: TempUnit::default(),
    };
    match ages_tui::launch(params) {
        Ok(code) => ExitCode::from(u8::try_from(code).unwrap_or(1)),
        Err(e) => {
            // The terminal guard has already restored the screen by the time we return here.
            let _ = writeln!(io::stderr(), "ages-tui: {e}");
            ExitCode::from(1)
        }
    }
}
