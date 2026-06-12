//! `ages-tui` — thin binary shell over the [`ages_tui`] library.
//!
//! M8.1 keeps this minimal: it announces the entry path and calls the [`ages_tui::launch`] stub (which
//! does NO tty interaction yet — see the lib's M8.1 scope note). The REAL dispatch (the `ages` CLI
//! routing into the TUI on `--cli viewport` when stdout is a tty) is a LATER M8 task; this bin is a
//! placeholder entry point until then.
//
// `doc_markdown` (pedantic) fires on the domain jargon here (M8.1 / M8.6, `--cli viewport`); a
// crate-scoped allow is cleaner than backticking every token (mirroring lib.rs).
#![allow(clippy::doc_markdown)]

use std::io::{self, Write};

fn main() -> io::Result<()> {
    // The interactive loop lands in M8.6; until the `ages --cli viewport` dispatch is wired, this bin
    // just announces the entry path on stderr and returns the infallible launch stub's result.
    writeln!(
        io::stderr(),
        "ages-tui: launched via `ages --cli viewport` (interactive loop lands in M8.6)"
    )?;
    ages_tui::launch()
}
