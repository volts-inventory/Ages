//! `ages` — the unified binary (web reframe).
//!
//! `argv[1]` selects the subcommand:
//! - `serve` → boot the web server ([`run_serve`]): a browser UI driven by the live kernel feed.
//! - `run` | `reproduce` | `render` | `help` | (no args) | anything else → DELEGATED verbatim to
//!   [`ages_cli::run_cli`], which owns the CLI parse / dispatch / usage / exit code.
//!
//! This binary lives in `crates/server` because `ages_cli` cannot depend on `ages_server` (a
//! build-graph cycle), while `ages_server` already deps `ages_cli` — so the only crate that can
//! dispatch BOTH the CLI verbs and `serve` is this one (the same shape the former TUI binary had).

use std::io::{self, Write as _};
use std::path::PathBuf;
use std::process::ExitCode;

use ages_server::ServeConfig;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("serve") => run_serve(&args[1..]),
        _ => delegate_to_cli(&args),
    }
}

/// Delegate the full arg list to [`ages_cli::run_cli`] (run/reproduce/render/help/no-args/unknown),
/// mapping its numeric code to a process [`ExitCode`] exactly as the CLI binary did.
fn delegate_to_cli(args: &[String]) -> ExitCode {
    let stdout = io::stdout();
    let stderr = io::stderr();
    let mut out = stdout.lock();
    let mut err = stderr.lock();
    let code = ages_cli::run_cli(args, &mut out, &mut err);
    let _ = out.flush();
    let _ = err.flush();
    if code == ages_cli::EXIT_OK {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(u8::try_from(code).unwrap_or(1))
    }
}

/// Usage for the `serve` subcommand.
const SERVE_USAGE: &str = "\
ages serve — watch worlds evolve in your browser

USAGE:
    ages serve [--host <addr>] [--port <n>] [--web-dir <path>] [--base-path <path>]

OPTIONS:
    --host <addr>       Bind address (default 127.0.0.1)
    --port <n>          Bind port (default 8080)
    --web-dir <path>    Built frontend directory (default $AGES_WEB_DIR or web/dist)
    --base-path <path>  Mount the app under a sub-path, e.g. /ages (default $AGES_BASE_PATH or root).
                        Must match the frontend's Vite base (build the UI with the same AGES_BASE_PATH).
    -h, --help          Print this help

The run itself (seed, cells, years) is chosen in the browser UI per stream.
";

/// Parse the `serve` flags (everything after `serve`) and run the server on a Tokio runtime.
fn run_serve(args: &[String]) -> ExitCode {
    let mut config = ServeConfig::default();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print!("{SERVE_USAGE}");
                return ExitCode::SUCCESS;
            }
            "--host" => match iter.next() {
                Some(v) => config.host = v.clone(),
                None => return serve_arg_error("--host requires a value"),
            },
            "--port" => match iter.next().map(|v| v.parse::<u16>()) {
                Some(Ok(p)) => config.port = p,
                Some(Err(_)) => return serve_arg_error("--port must be a number in 0..=65535"),
                None => return serve_arg_error("--port requires a value"),
            },
            "--web-dir" => match iter.next() {
                Some(v) => config.web_dir = PathBuf::from(v),
                None => return serve_arg_error("--web-dir requires a value"),
            },
            "--base-path" => match iter.next() {
                Some(v) => config.base_path = ages_server::normalize_base_path(v),
                None => return serve_arg_error("--base-path requires a value"),
            },
            other => return serve_arg_error(&format!("unknown flag `{other}` (try `ages serve --help`)")),
        }
    }

    // Build the multi-threaded Tokio runtime here (NOT via #[tokio::main]) so the delegated CLI verbs
    // never spin one up. The kernel still runs on its own std thread, off the runtime's workers.
    let runtime = match tokio::runtime::Runtime::new() {
        Ok(rt) => rt,
        Err(e) => return serve_arg_error(&format!("could not start the async runtime: {e}")),
    };
    match runtime.block_on(ages_server::serve(config)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            let _ = writeln!(io::stderr(), "ages serve: {e}");
            ExitCode::from(1)
        }
    }
}

/// Emit a clean stderr line + a non-zero exit for a bad `serve` invocation (never a panic).
fn serve_arg_error(msg: &str) -> ExitCode {
    let _ = writeln!(io::stderr(), "ages serve: {msg}");
    ExitCode::from(2)
}
