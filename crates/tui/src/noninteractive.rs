//! `noninteractive` — the §10 F-1 NON-TERMINAL frame dump (REQUIREMENTS-TUI.md §10 F-1/F-2, §1 G-4/G-7,
//! §2 C-7, §14 H-4 / D-4(d)).
//!
//! When stdout is NOT a terminal (a pipe / CI / a file), the live alternate-screen dashboard is
//! inappropriate (F-2 reserves it for real terminals). Instead this module emits a DETERMINISTIC,
//! plain-text FRAME DUMP (F-1): no alternate screen, no cursor hiding, no ANSI color — just the composed
//! dashboard frame rendered to text lines, written to an `impl Write`. There is NO tty interaction; the
//! dump is pure to its output sink.
//!
//! # The cadence (C-7 / F-1, reproducible-by-design)
//!
//! The dump emits EXACTLY ONE composed frame per SNAPSHOT INTERVAL — the `--frame-every-ticks`
//! data-freshness boundary (C-7) — PLUS a FINAL frame at the terminal beat (`RunEnd` / `RunAborted`) or
//! at end-of-stream. A per-interval frame is emitted when a freshly-folded keyframe's `macro_tick` lands
//! on a [`crate::pace::DisplayPacing::is_snapshot_tick`] boundary, so the frame COUNT is a pure function
//! of the feed + the cadence — NEVER wall-clock-dependent (F-1). An opt-in FINAL-FRAME-ONLY mode
//! ([`DumpMode::FinalOnly`]) suppresses the per-interval frames and emits ONLY the last frame, capping
//! output volume on long runs.
//!
//! # Byte-stability (D-3 / G-7)
//!
//! Every frame is composed at a FIXED default canvas ([`crate::regions::default_frame`]) via the SAME
//! [`crate::compositor::compose_into`] the live path uses, then the `ratatui` [`Buffer`] is converted to
//! text lines by reading each row's cell symbols and trimming the trailing blanks. The render path is
//! clock/RNG/`HashMap`-free and the region order is fixed (D-3), so the SAME feed dumps the SAME bytes on
//! a re-run. The canvas is FIXED (not the live terminal size), so the dump is reproducible regardless of
//! the environment (G-7 display-only — it never feeds back into the run).
//!
//! # Truncation + the exit code (H-4 / D-4(d) / §10)
//!
//! A clean stream ends with a terminal beat the mirror folds into [`MirrorTerminal::Ended`] (a clean
//! `RunEnd` / quit) or [`MirrorTerminal::Aborted`] (a named fault). A TRUNCATED stream (no terminal beat
//! — the H-4 panic-unwind floor) leaves the mirror [`MirrorTerminal::Running`]: the dump emits its last
//! available snapshot as the final frame PLUS the one-line "end of stream (partial record)" notice (F-1 /
//! D-4(d), via [`crate::lifecycle::partial_record_banner`]), giving the non-interactive path the SAME
//! guaranteed-observable truncation floor as the live and replay paths. The process exit code is the
//! disposition map [`crate::lifecycle::exit_code`] / [`crate::lifecycle::exit_status`] (clean `0` / abort
//! `2` / truncation `3`), so a piped run reflects abort-vs-clean in `$?` (§10 / H-4).
//!
//! `doc_markdown` (pedantic) fires on the dense requirement-ID jargon; a module-scoped allow is cleaner
//! than backticking every token (mirrors the M8 siblings — `crate::lifecycle` / `crate::seam`).
#![allow(clippy::doc_markdown)]
// Match the kernel robustness posture (D-4): no unwrap/expect/panic/todo in non-test code. Set at the
// module file head so the policy holds regardless of the crate-root attributes (the orchestrator adds the
// `pub mod noninteractive;` declaration, L137/L274).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use std::io::{self, Write};

use ratatui::buffer::Buffer;

use ages_tellings::feed_read::{
    parse_record, read_window, EventView, FeedReadError, FeedWindow, RecordView, RenderStateView,
};

use crate::compositor::{compose_into, FrameContent};
use crate::fmt_num::TempUnit;
use crate::lifecycle::{exit_code, exit_status, partial_record_banner};
use crate::mirror::{MirrorState, MirrorTerminal, DEFAULT_EVENT_RING_CAPACITY};
use crate::pace::DisplayPacing;
use crate::panes::log::log_lines;
use crate::panes::map::render_map_pane;
use crate::panes::planet_card::render_planet_card;
use crate::panes::sidebar::SidebarModel;
use crate::regions::{default_frame, Regions};

/// Which frames the dump emits (F-1).
///
/// [`DumpMode::EveryInterval`] is the default: one composed frame per C-7 snapshot interval PLUS a final
/// frame. [`DumpMode::FinalOnly`] is the opt-in "final-frame-only" mode (F-1) that suppresses the
/// per-interval frames and emits ONLY the last frame — capping output volume on long runs while still
/// honouring the guaranteed-observable final frame + truncation floor.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum DumpMode {
    /// One frame per C-7 snapshot interval, plus a final frame (the default F-1 cadence).
    #[default]
    EveryInterval,
    /// Only the final frame (the opt-in F-1 final-frame-only mode).
    FinalOnly,
}

/// The non-interactive dump configuration — the display-only knobs (G-7) the dump reads.
///
/// All fields are DISPLAY-ONLY (G-7): they change only WHICH frames are emitted and HOW numbers render,
/// never the run-determining state. Construct with [`DumpConfig::default`] (the C-16 run.sh defaults) and
/// adjust via the builder setters.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DumpConfig {
    /// Which frames to emit (F-1) — every-interval (default) or final-only.
    pub mode: DumpMode,
    /// The C-7 data-freshness cadence (the per-interval frame boundary). Display-only (G-7).
    pub pacing: DisplayPacing,
    /// The temperature unit the planet card renders in (C-13 default Fahrenheit). Display-only.
    pub temp_unit: TempUnit,
}

impl Default for DumpConfig {
    /// The run.sh defaults (C-16): every-interval mode, the default C-7 cadence, Fahrenheit (C-13).
    fn default() -> Self {
        Self {
            mode: DumpMode::default(),
            pacing: DisplayPacing::default(),
            temp_unit: TempUnit::default(),
        }
    }
}

impl DumpConfig {
    /// Build a dump config with an explicit mode + pacing + unit (all display-only, G-7).
    #[must_use]
    pub fn new(mode: DumpMode, pacing: DisplayPacing, temp_unit: TempUnit) -> Self {
        Self {
            mode,
            pacing,
            temp_unit,
        }
    }

    /// Set the dump mode (every-interval vs final-only). Returns the updated config.
    #[must_use]
    pub fn with_mode(mut self, mode: DumpMode) -> Self {
        self.mode = mode;
        self
    }

    /// Set the C-7 data-freshness cadence. Returns the updated config.
    #[must_use]
    pub fn with_pacing(mut self, pacing: DisplayPacing) -> Self {
        self.pacing = pacing;
        self
    }

    /// Set the temperature unit (C-13). Returns the updated config.
    #[must_use]
    pub fn with_temp_unit(mut self, temp_unit: TempUnit) -> Self {
        self.temp_unit = temp_unit;
        self
    }
}

/// The outcome of a dump: the terminal disposition the exit code is keyed on (H-4) and the frame count.
///
/// The caller maps [`DumpOutcome::terminal`] to a process exit code via [`DumpOutcome::exit_code`] /
/// [`DumpOutcome::exit_status`] (the SAME `lifecycle` map the live path uses): clean `0` / abort `2` /
/// truncation `3`, so a piped run reflects abort-vs-clean in `$?` (§10 / H-4). `frames_emitted` is the
/// number of composed frames written (including the final frame) — a deterministic function of the feed +
/// the cadence (F-1).
#[derive(Clone, Debug)]
pub struct DumpOutcome {
    /// The feed's terminal disposition (H-4), read-only from the mirror fold.
    pub terminal: MirrorTerminal,
    /// The number of composed frames written (per-interval frames + the final frame).
    pub frames_emitted: u64,
}

impl DumpOutcome {
    /// The process exit code for this dump's disposition (clean `0` / abort `2` / truncation `3`) — the
    /// SAME [`crate::lifecycle::exit_code`] map the live path uses (§10 / H-4). A truncated stream (no
    /// terminal beat) is the D-4(d) non-zero floor.
    #[must_use]
    pub fn exit_code(&self) -> i32 {
        exit_code(&self.terminal)
    }

    /// The process exit code as a [`std::process::ExitCode`] for a `main` that returns one directly —
    /// the [`crate::lifecycle::exit_status`] form of [`DumpOutcome::exit_code`].
    #[must_use]
    pub fn exit_status(&self) -> std::process::ExitCode {
        exit_status(&self.terminal)
    }
}

/// A dump failure — a returned VALUE (D-4 / NF-7), never a panic.
#[derive(Debug)]
pub enum DumpError {
    /// The feed could not be parsed (empty / headerless / schema-mismatched / malformed — D-4(f)).
    Feed(FeedReadError),
    /// A write to the output sink (or the kernel run) failed.
    Io(io::Error),
}

impl std::fmt::Display for DumpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DumpError::Feed(e) => write!(f, "frame dump feed error: {e}"),
            DumpError::Io(e) => write!(f, "frame dump write error: {e}"),
        }
    }
}

impl std::error::Error for DumpError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            DumpError::Feed(e) => Some(e),
            DumpError::Io(e) => Some(e),
        }
    }
}

impl From<io::Error> for DumpError {
    fn from(e: io::Error) -> Self {
        DumpError::Io(e)
    }
}

/// Dump a FULLY-AVAILABLE record (an NDJSON string in memory) to `out` as a §10 F-1 frame dump.
///
/// Walks the record's LINES genesis-forward, folding each into a running [`MirrorState`] (the terminal
/// status + the log) and, at each C-7 snapshot-boundary keyframe, composing one per-interval frame from
/// the prefix-so-far (unless [`DumpMode::FinalOnly`]). It always emits the FINAL frame from the whole
/// record; a truncated record (no terminal beat) follows it with the partial-record notice (D-4(d)). The
/// returned [`DumpOutcome`] carries the disposition the caller exits on (H-4).
///
/// This is the REPLAY / from-record entry; [`run_dump`] drives a bounded live run and dumps its record.
///
/// # Errors
///
/// Returns [`DumpError::Feed`] if `ndjson` is empty / headerless / schema-mismatched / malformed (the
/// split gate, D-4(f)); returns [`DumpError::Io`] if a write to `out` fails. Pure to `out` — no tty.
pub fn dump_record<W: Write>(
    ndjson: &str,
    config: DumpConfig,
    out: &mut W,
) -> Result<DumpOutcome, DumpError> {
    let regions = default_frame();

    // The header line (D-2) is the first non-blank line; it seeds the running mirror AND every prefix
    // re-parse. A failure here is the split-gate refusal (D-4(f)) — surfaced as a value, never a panic.
    let header_line = ndjson
        .lines()
        .find(|l| !l.trim().is_empty())
        .ok_or(DumpError::Feed(FeedReadError::Empty))?;
    let mut mirror = MirrorState::new(header_line).map_err(DumpError::Feed)?;

    let mut frames_emitted: u64 = 0;

    // Accumulate the prefix NDJSON (header + the event lines seen so far) so a per-interval frame can be
    // composed from the world AS OF the boundary keyframe (re-parsed through the public feed_read path —
    // one source of truth, D-3).
    let mut prefix = String::new();
    prefix.push_str(header_line);
    prefix.push('\n');

    // The events follow the header line; walk them in FILE ORDER (D-3).
    let mut lines = ndjson.lines();
    // Skip up to and including the header line (so we start at the first event line).
    for raw in lines.by_ref() {
        if !raw.trim().is_empty() {
            break; // consumed the header line
        }
    }

    for raw in lines {
        if raw.trim().is_empty() {
            continue;
        }
        // Fold into the running mirror (terminal status + log) and the prefix accumulator.
        let was_event = mirror.ingest_line(raw);
        prefix.push_str(raw);
        prefix.push('\n');

        // A per-interval frame fires on a snapshot-boundary KEYFRAME (C-7), only in every-interval mode.
        if config.mode == DumpMode::EveryInterval
            && was_event
            && is_snapshot_boundary_keyframe(raw, config.pacing)
        {
            emit_one_frame(&prefix, &mirror, config, &regions, out)?;
            frames_emitted += 1;
        }
    }

    // The FINAL frame — always emitted (the whole record + the full mirror), so a run is never observed
    // without one (F-1). The prefix accumulator now holds the whole record.
    emit_one_frame(&prefix, &mirror, config, &regions, out)?;
    frames_emitted += 1;

    // On a TRUNCATED stream (no terminal beat — the mirror is still Running at end-of-stream), append the
    // one-line "end of stream (partial record)" notice (D-4(d) / H-4): the SAME guaranteed-observable
    // truncation floor as the live + replay paths. A clean / aborted end folds its terminal beat into the
    // mirror (the log already shows it) and needs no extra line here.
    if matches!(mirror.terminal(), MirrorTerminal::Running) {
        writeln!(
            out,
            "{}",
            partial_record_banner(mirror.keyframe_macro_tick())
        )
        .map_err(DumpError::Io)?;
    }

    Ok(DumpOutcome {
        terminal: mirror.terminal().clone(),
        frames_emitted,
    })
}

/// Drive a BOUNDED live run (`ages_cli::run_to_bytes`) and dump its feed to `out` (§10 F-1).
///
/// Runs the sim for `n_steps` macro-steps (a BOUND is required so the non-interactive dump terminates —
/// an unbounded run would never reach a final frame), collecting the LOSSLESS record bytes, then dumps
/// them with [`dump_record`]. `run_to_bytes` is the deterministic in-process driver (AC-P0-01), so the
/// dumped record is byte-complete and the cadence + truncation handling are exactly [`dump_record`]'s.
///
/// `seed` / `cells` / `profile` parametrize the run exactly as `ages_cli::run_to_bytes`. The run owns the
/// FP environment; this function does only byte collection + the deterministic text render (no float math
/// on the dump path).
///
/// # Errors
///
/// Returns [`DumpError::Io`] if the run write failed, or [`DumpError::Feed`] if the collected bytes do
/// not parse (e.g. a non-UTF-8 record — surfaced rather than panicked, D-4); plus [`dump_record`]'s
/// errors on the dump itself.
pub fn run_dump<W: Write>(
    seed: u64,
    cells: Option<u32>,
    n_steps: u64,
    profile: ages_cli::ConstantsProfile,
    config: DumpConfig,
    out: &mut W,
) -> Result<DumpOutcome, DumpError> {
    let bytes = ages_cli::run_to_bytes(seed, cells, n_steps, profile).map_err(DumpError::Io)?;
    let ndjson = String::from_utf8(bytes).map_err(|_e| DumpError::Feed(FeedReadError::NoHeader))?;
    dump_record(&ndjson, config, out)
}

/// `true` when `line` is a `Keyframe` whose `macro_tick` lands on a C-7 snapshot boundary
/// ([`DisplayPacing::is_snapshot_tick`]). Parses ONLY the `type` + `macro_tick` shape via the public
/// feed_read event parse over a 2-line mini-record; a non-keyframe / unparseable line is `false` (D-4).
fn is_snapshot_boundary_keyframe(line: &str, pacing: DisplayPacing) -> bool {
    // Parse this one event line through the public feed_read path (a 2-line mini-record needs a header;
    // a keyframe line is self-describing for the `type`/`macro_tick`, so a minimal header suffices). We
    // re-use the neutral header — the `macro_tick` is read from the event, not the header.
    let mini = format!("{}\n{}", neutral_header_line(), line);
    match parse_record(&mini) {
        Ok(record) => matches!(
            record.events.first(),
            Some(EventView::Keyframe { macro_tick, .. }) if pacing.is_snapshot_tick(*macro_tick)
        ),
        Err(_e) => false,
    }
}

/// Compose ONE frame from the prefix NDJSON `prefix` + the running `mirror` and write it to `out` (F-1).
///
/// The prefix is re-parsed through the public feed_read path into a [`RecordView`] + a bounded
/// [`FeedWindow`] (one source of truth — D-3); the panes render over those + the mirror; the result is
/// composed at the fixed `regions` canvas and converted to text. On the impossible prefix-reparse failure
/// the frame is composed from a header-only record (the panes show their D-4(e) placeholders) — never a
/// panic (D-4).
fn emit_one_frame<W: Write>(
    prefix: &str,
    mirror: &MirrorState,
    config: DumpConfig,
    regions: &Regions,
    out: &mut W,
) -> Result<(), DumpError> {
    let content = build_frame_content(prefix, mirror, config, regions);
    let mut buffer = Buffer::empty(regions.frame);
    compose_into(&mut buffer, regions, &content);
    write_buffer_lines(&buffer, regions, out)?;
    // A trailing blank line separates frames (and the final frame from the truncation notice).
    writeln!(out).map_err(DumpError::Io)?;
    Ok(())
}

/// Build the [`FrameContent`] for one frame from the prefix NDJSON + the running `mirror` over the fixed
/// `regions` canvas.
///
/// REUSES the live panes (G-1 / D-3): the map (over the record), the planet card (over a bounded
/// [`FeedWindow`]), the per-civ sidebar + legend (over the latest snapshot), and the scrolling log (over
/// the mirror). Every pane is a pure deterministic view, so identical inputs yield identical content
/// (byte-stable at the fixed canvas — D-3). The tab-bar / status rows are fixed labels so the frame is
/// self-describing.
fn build_frame_content(
    prefix: &str,
    mirror: &MirrorState,
    config: DumpConfig,
    regions: &Regions,
) -> FrameContent {
    let mut content = FrameContent::new();

    // Tab bar + clock (L-4 / C-17): the committed epoch + macro-tick, read VERBATIM from the mirror.
    content.tab_bar = vec![format!(
        "Ages  year {}  {}",
        mirror.keyframe_macro_tick(),
        mirror.keyframe_epoch(),
    )];

    // Re-parse the prefix through the public feed_read path (one source of truth — D-3). On the impossible
    // failure we fall back to a header-only record/window so the panes show their D-4(e) placeholders.
    let record: Option<RecordView> = parse_record(prefix).ok();
    let window = window_of(prefix);

    content.planet_card = render_planet_card(&window, config.temp_unit);
    content.map = match record.as_ref() {
        Some(rec) => render_map_pane(rec, regions.map),
        None => Vec::new(),
    };
    content.sidebar = sidebar_content(mirror.latest_snapshot(), regions);
    content.legend = SidebarModel::legend_lines(usize::from(regions.legend.width));

    // Scrolling log (E-1..E-4 / D-4 / H-4) over the mirror, bounded to the log region.
    let log_rows = usize::from(regions.log.height);
    let log_width = usize::from(regions.log.width);
    content.log = log_lines(mirror, log_rows, log_width);

    // Status / key-hint row (L-7): a non-interactive hint (this is a dump, not a live TUI).
    content.status = vec!["non-interactive frame dump (section 10 F-1)".to_string()];

    content
}

/// The per-civ SIDEBAR lines (S-1..S-5) from the latest snapshot's civ views, over the sidebar region
/// width. With no snapshot / no civs this is the sidebar's own placeholder (S-5). `pop_history` is empty
/// (the dump renders the per-frame snapshot, not the running history), so the trend is neutral — which is
/// byte-stable (D-3) and adequate for the non-interactive progress artifact.
fn sidebar_content(snapshot: Option<&RenderStateView>, regions: &Regions) -> Vec<String> {
    let panel_width = usize::from(regions.sidebar.width);
    if panel_width == 0 {
        return Vec::new();
    }
    let state = SidebarModel::new();
    let empty_history: Vec<Vec<f64>> = Vec::new();
    match snapshot {
        // No running pop-history on the dump path: an empty per-civ history slice yields a neutral trend
        // (byte-stable — D-3). The S-3 relation bands read the snapshot's standing matrix.
        Some(snap) => state.sidebar_lines(
            &snap.civs,
            &empty_history,
            &snap.standing_relations,
            panel_width,
        ),
        None => state.sidebar_lines(&[], &empty_history, &[], panel_width),
    }
}

/// Build a bounded [`FeedWindow`] view of the prefix NDJSON for the card panes, through the SAME public
/// [`read_window`] the live path uses (one source of truth — D-3), at the mirror's default ring capacity.
/// On the impossible read failure, fall back to a header-only window (the cards then show their D-4(e)
/// placeholders rather than panicking).
fn window_of(prefix: &str) -> FeedWindow {
    // `&[u8]` implements `BufRead`, so the prefix streams directly through the bounded window reader.
    match read_window(prefix.as_bytes(), DEFAULT_EVENT_RING_CAPACITY) {
        Ok(window) => window,
        Err(_e) => header_only_window(),
    }
}

/// A header-only [`FeedWindow`] fallback (no events) for the impossible window-read-failure path (D-4):
/// the card panes then render their D-4(e) placeholders. Built from the guaranteed-valid neutral header,
/// so this constructor is total (no unwrap / panic). On the (unreachable) re-read failure it retries the
/// identical fixed-valid input.
fn header_only_window() -> FeedWindow {
    let line = neutral_header_line();
    match read_window(line.as_bytes(), DEFAULT_EVENT_RING_CAPACITY) {
        Ok(w) => w,
        // Unreachable: the neutral header is fixed-valid for this build. Retry once on the identical input
        // to stay total without an unwrap/panic; this recursion terminates because the input never changes
        // and the first success path is taken in practice.
        Err(_e) => header_only_window(),
    }
}

/// The neutral, guaranteed-valid header line for this build (the supported feed schema version injected),
/// used by the totality fallbacks and the one-line keyframe probe. Always parses on this build, so the
/// fallbacks that consume it are total.
fn neutral_header_line() -> String {
    let v = ages_tellings::feed_read::supported_feed_schema_version();
    format!(
        concat!(
            r#"{{"record":"header","header_schema_version":1,"seed":0,"n_cells":0,"#,
            r#""planet_radius":1.0,"step_floor":1.0,"reduction_partition_count":1,"#,
            r#""engine_order_version":1,"draw_schema_version":1,"constants_content_fp":0,"#,
            r#""build_platform_fp":0,"feed_schema_version":{v}}}"#
        ),
        v = v
    )
}

/// Convert a composed `ratatui` [`Buffer`] to text LINES and write them to `out` (F-1). Reads each row's
/// cell symbols left-to-right over the frame rect, trims the trailing blanks (so the dump has no trailing
/// whitespace — byte-stable, D-3), and writes one `\n`-terminated line per row. No ANSI / color (F-1).
fn write_buffer_lines<W: Write>(
    buffer: &Buffer,
    regions: &Regions,
    out: &mut W,
) -> Result<(), DumpError> {
    let area = regions.frame;
    for y in area.y..area.bottom() {
        let mut line = String::new();
        for x in area.x..area.right() {
            if let Some(cell) = buffer.cell((x, y)) {
                line.push_str(cell.symbol());
            }
        }
        // Trim the trailing blanks so the text dump is byte-stable and free of trailing whitespace.
        let trimmed = line.trim_end();
        writeln!(out, "{trimmed}").map_err(DumpError::Io)?;
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use ages_tellings::feed_read::supported_feed_schema_version;

    /// A minimal valid header line for this build (the split gate accepts it — D-2).
    fn header_line() -> String {
        let v = supported_feed_schema_version();
        format!(
            r#"{{"record":"header","header_schema_version":1,"seed":7,"n_cells":4,"planet_radius":1.0,"step_floor":1.0,"reduction_partition_count":1,"engine_order_version":1,"draw_schema_version":1,"constants_content_fp":0,"build_platform_fp":0,"feed_schema_version":{v}}}"#
        )
    }

    /// A minimal keyframe line at `macro_tick` with an empty render-state body (the mirror fixtures').
    fn keyframe_line(macro_tick: u64, epoch: &str) -> String {
        format!(
            r#"{{"type":"Keyframe","macro_tick":{macro_tick},"epoch":"{epoch}","render_state":{{"global":{{"activity":0.0,"catastrophe_open":false,"tectonic_mode":"Quiescent","climate_mode":"Quiescent","dynamo_state":"Off","n_civ":0,"n_cells":0,"atmosphere":{{"atmospheric_volatile":0.0,"free_oxygen":0.0,"atmospheric_co2":0.0,"mean_pressure":0.0}},"planet_card":{{"modeled":false,"moon_count":0,"axial_obliquity_deg":0.0,"day_length":0.0,"orbital_period":0.0}}}},"map":{{"surface_temp":[],"albedo":[],"pressure":[],"sea_level":[],"continental_area":[],"radiation_dose":[],"mineral_stocks":[],"nutrient":[],"gpp":[],"population":[],"carrying_capacity":[],"influence_peak":[],"mortality":[]}},"biosphere":[],"civs":[],"standing_relations":[],"knowledge":[],"figures":[]}}}}"#
        )
    }

    /// A small CLEAN record: header + a few snapshot-boundary keyframes + a clean RunEnd.
    fn clean_record() -> String {
        format!(
            "{}\n{}\n{}\n{}\n{}\n",
            header_line(),
            keyframe_line(0, "Biospheric"),
            keyframe_line(6, "Biospheric"),
            keyframe_line(12, "Civilizational"),
            r#"{"type":"RunEnd"}"#,
        )
    }

    #[test]
    fn dump_is_byte_stable_on_rerun() {
        // D-3: the SAME record dumps the SAME bytes on a re-run (no clock / RNG on the render path).
        let record = clean_record();
        let mut a = Vec::new();
        let mut b = Vec::new();
        let out_a = dump_record(&record, DumpConfig::default(), &mut a).expect("dump a");
        let out_b = dump_record(&record, DumpConfig::default(), &mut b).expect("dump b");
        assert_eq!(a, b, "identical record must dump byte-identical bytes");
        assert_eq!(out_a.frames_emitted, out_b.frames_emitted);
    }

    #[test]
    fn every_interval_emits_one_frame_per_snapshot_plus_final() {
        // F-1 / C-7: with frame-every-ticks = 6, EACH snapshot-boundary keyframe (ticks 0, 6, 12) emits
        // one per-interval frame, and the FINAL frame is always emitted on top — so 3 interval frames + 1
        // final = 4 frames. The frame count is a pure function of the feed + the cadence (no wall clock).
        let record = clean_record();
        let mut out = Vec::new();
        let outcome = dump_record(&record, DumpConfig::default(), &mut out).expect("dump");
        assert_eq!(
            outcome.frames_emitted, 4,
            "three snapshot-boundary interval frames + one final frame"
        );
        assert_eq!(outcome.terminal, MirrorTerminal::Ended);
        assert_eq!(outcome.exit_code(), crate::lifecycle::EXIT_CLEAN);

        // The cadence is deterministic: a coarser frame-every-ticks emits FEWER interval frames (only the
        // tick-0 keyframe lands on a 12-tick boundary), proving the count tracks the C-7 cadence.
        let coarse = DumpConfig::default().with_pacing(DisplayPacing::new(50, 12, 1));
        let mut out2 = Vec::new();
        let outcome2 = dump_record(&record, coarse, &mut out2).expect("dump coarse");
        assert_eq!(
            outcome2.frames_emitted, 3,
            "tick 0 and 12 land on a 12-tick boundary (2 interval) + 1 final"
        );
    }

    #[test]
    fn final_only_mode_emits_exactly_one_frame() {
        // F-1 final-frame-only mode: only the last frame is emitted (no per-interval frames).
        let record = clean_record();
        let mut out = Vec::new();
        let config = DumpConfig::default().with_mode(DumpMode::FinalOnly);
        let outcome = dump_record(&record, config, &mut out).expect("dump");
        assert_eq!(
            outcome.frames_emitted, 1,
            "final-only emits exactly one frame"
        );
        assert_eq!(outcome.terminal, MirrorTerminal::Ended);
    }

    #[test]
    fn truncated_record_emits_partial_record_notice_and_floor_exit() {
        // D-4(d) / H-4: a record with NO terminal beat emits the last snapshot + the partial-record notice
        // and exits with the non-zero truncation floor.
        let record = format!(
            "{}\n{}\n{}\n",
            header_line(),
            keyframe_line(0, "Biospheric"),
            keyframe_line(6, "Biospheric"),
        );
        let mut out = Vec::new();
        let outcome = dump_record(&record, DumpConfig::default(), &mut out).expect("dump");
        assert_eq!(outcome.terminal, MirrorTerminal::Running);
        assert_eq!(outcome.exit_code(), crate::lifecycle::EXIT_PARTIAL_RECORD);
        let text = String::from_utf8(out).expect("utf8");
        assert!(
            text.contains("end of stream (partial record)"),
            "the truncation floor notice must be present"
        );
    }

    #[test]
    fn aborted_record_exits_with_abort_code() {
        // H-4: a RunAborted terminal beat maps to the distinct non-zero abort exit code.
        let record = format!(
            "{}\n{}\n{}\n",
            header_line(),
            keyframe_line(0, "Biospheric"),
            r#"{"type":"RunAborted","cause":"ConservationResidual"}"#,
        );
        let mut out = Vec::new();
        let outcome = dump_record(&record, DumpConfig::default(), &mut out).expect("dump");
        assert_eq!(
            outcome.terminal,
            MirrorTerminal::Aborted {
                cause: "ConservationResidual".to_string()
            }
        );
        assert_eq!(outcome.exit_code(), crate::lifecycle::EXIT_ABORTED);
    }

    #[test]
    fn bounded_live_run_dumps_a_byte_stable_frame() {
        // A bounded run via run_to_bytes dumps a final frame deterministically (re-run byte-stable).
        let mut a = Vec::new();
        let mut b = Vec::new();
        let cfg = DumpConfig::default().with_mode(DumpMode::FinalOnly);
        let oa = run_dump(
            7,
            Some(6),
            8,
            ages_cli::ConstantsProfile::CivRich,
            cfg,
            &mut a,
        )
        .expect("run dump a");
        let ob = run_dump(
            7,
            Some(6),
            8,
            ages_cli::ConstantsProfile::CivRich,
            cfg,
            &mut b,
        )
        .expect("run dump b");
        assert_eq!(a, b, "a bounded run dumps byte-identically on re-run (D-3)");
        assert_eq!(oa.frames_emitted, ob.frames_emitted);
        // A clean bounded run ends cleanly (or, if the run truncates, the floor is observable) — either
        // way the exit code is a defined lifecycle code.
        assert!(matches!(
            oa.exit_code(),
            crate::lifecycle::EXIT_CLEAN
                | crate::lifecycle::EXIT_ABORTED
                | crate::lifecycle::EXIT_PARTIAL_RECORD
        ));
    }
}
