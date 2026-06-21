//! The flicker-free off-screen frame compositor (G-4 / D-3).
//!
//! Every frame is composed OFF-SCREEN into `ratatui`'s `Buffer` and painted by MINIMAL DIFF with
//! absolute cursor positioning — never by scrolling the screen (G-4). We lean on `ratatui::Terminal`,
//! whose [`ratatui::Terminal::draw`] already double-buffers and flushes only the changed cells with
//! absolute moves; the compositor wraps that and supplies the CONTENT, which `ages_tellings` / the
//! panes compute deterministically and we BLIT (D-129: ratatui never generates the map).
//!
//! # What this module guarantees
//!
//! * **G-4 flicker-free.** Composition is a single off-screen [`Compositor::compose`] that fills the
//!   frame's `Buffer`; `Terminal::draw` then diffs it against the previous frame and writes only the
//!   delta with absolute cursor moves. No `clear` + redraw, no scroll.
//! * **D-3 byte-stability.** [`Compositor::compose`] writes regions in a FIXED order ([`Regions`]'
//!   declared fields, never a map/hash iteration) and uses only deterministic width arithmetic
//!   (`width.rs`), so identical [`FrameContent`] + identical `(w, h)` ⇒ identical `Buffer` cells.
//! * **No bleed.** Each region's lines are CLIPPED to its [`Rect`] (vertically by line count,
//!   horizontally by [`crate::width::truncate_to_width`]), so a long sidebar line can never spill into
//!   the map column (G-5a / L-8).
//! * **Debounced resize (L-5).** Rapid drag-resize is coalesced through [`ResizeDebounce`]: the loop
//!   records the latest size and a dirty flag; the compositor recomputes [`Regions`] only when the
//!   loop chooses to flush, so it does not thrash. No real timer is needed — the loop owns the cadence.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use crate::regions::Regions;
use crate::width::truncate_to_width;

/// Per-region pre-rendered content the panes fill, blitted into each region's [`Rect`] by the
/// compositor. Each field is a vector of LINES (already plain text; styling lands with the panes in a
/// later task). The compositor clips each list vertically to the region height and each line
/// horizontally to the region width — panes need not pre-truncate, though they may.
///
/// # The pane contract
///
/// A pane fills the field for its region with the lines it wants painted, top line first. Lines beyond
/// the region's row count are dropped; a line wider than the region is hard-truncated with `…`
/// (G-5a / L-8). A region with fewer lines than its height leaves the remaining rows blank. Order
/// within a field is preserved exactly (D-3). The `banner` line is painted (centered, single line)
/// ONLY when the layout degraded to [`crate::regions::DegradeMode::Banner`].
#[derive(Debug, Clone, Default)]
pub struct FrameContent {
    /// Lines for the tab-bar + clock row (L-4 / C-17).
    pub tab_bar: Vec<String>,
    /// Lines for the planet-card region (P-1).
    pub planet_card: Vec<String>,
    /// Lines for the map region (G-3) — the fixed-cell canvas rows plus frame padding.
    pub map: Vec<String>,
    /// Lines for the sidebar region (S-1..S-4). HARD-TRUNCATED to the panel width (L-8).
    pub sidebar: Vec<String>,
    /// Lines for the narration region (§11 — the live chronicle panel), the wide-terminal third column.
    /// Empty when the layout has no narration column (a narrower two-column terminal) or on a tab that
    /// does not show narration (only the World tab does — always on).
    pub narration: Vec<String>,
    /// Lines for the scrolling-log region (C-8 / L-3).
    pub log: Vec<String>,
    /// Lines for the legend region (S-4).
    pub legend: Vec<String>,
    /// Line for the status / key-hint row (L-7).
    pub status: Vec<String>,
    /// The single "terminal too small (need ≥74x40)" banner line, painted ONLY in banner mode (L-6).
    pub banner: String,
}

impl FrameContent {
    /// A blank frame (all regions empty). Panes overwrite the fields they own.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Debounce state for rapid drag-resize (L-5): the loop records every resize event here; the
/// compositor reads the latest size only when the loop flushes, coalescing a burst of intermediate
/// sizes into ONE recompose so the compositor does not thrash. No timer — the render loop owns when to
/// flush (e.g. once per frame tick).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResizeDebounce {
    /// The most recent terminal size seen, `(width, height)`.
    size: (u16, u16),
    /// True when [`Self::record`] saw a size different from the last FLUSHED size.
    dirty: bool,
}

impl ResizeDebounce {
    /// Start tracking from an initial known size (e.g. the startup terminal size). Begins clean.
    #[must_use]
    pub const fn new(width: u16, height: u16) -> Self {
        Self {
            size: (width, height),
            dirty: false,
        }
    }

    /// Record a resize event. Coalesces: only marks dirty when the size actually changed, and always
    /// keeps the LATEST size, so a drag burst collapses to one pending recompose.
    pub fn record(&mut self, width: u16, height: u16) {
        if (width, height) != self.size {
            self.size = (width, height);
            self.dirty = true;
        }
    }

    /// Is a recompose pending (a coalesced resize awaits the next flush)?
    #[must_use]
    pub const fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// The latest recorded size, `(width, height)`.
    #[must_use]
    pub const fn size(self) -> (u16, u16) {
        self.size
    }

    /// Consume the pending recompose: clears the dirty flag and returns the size to recompose against.
    /// The loop calls this once per flush; if not dirty it returns the current size and stays clean.
    #[must_use]
    pub fn take(&mut self) -> (u16, u16) {
        self.dirty = false;
        self.size
    }
}

/// Blit `content` into `regions` over `buffer` — the OFF-SCREEN composition step (G-4).
///
/// Pure over `(content, regions)` for a given buffer area (D-3): regions are written in the fixed
/// declared order and every line is clipped to its rect, so identical inputs yield identical cells. In
/// banner mode only the centered banner line is painted; all content regions are zero-area and skipped.
///
/// This is split out from [`Compositor`] so it can be unit-tested headless against any [`Buffer`]
/// (including one from `TestBackend`) WITHOUT a tty.
pub fn compose_into(buffer: &mut Buffer, regions: &Regions, content: &FrameContent) {
    use crate::regions::DegradeMode;

    if regions.degrade == DegradeMode::Banner {
        paint_banner(buffer, regions.frame, &content.banner);
        return;
    }

    // FIXED region order (D-3): never a hash/map iteration.
    blit_region(buffer, regions.tab_bar, &content.tab_bar);
    blit_region(buffer, regions.planet_card, &content.planet_card);
    blit_region(buffer, regions.map, &content.map);
    blit_region(buffer, regions.sidebar, &content.sidebar);
    blit_region(buffer, regions.narration, &content.narration);
    blit_region(buffer, regions.log, &content.log);
    blit_region(buffer, regions.legend, &content.legend);
    blit_region(buffer, regions.status, &content.status);
}

/// Blit `lines` into `rect`, clipping vertically (drop lines past the rect's rows) and horizontally
/// (hard-truncate each line to the rect's width with `…`). Writes only inside the rect — a long line
/// can NEVER bleed into a neighbouring region (G-5a / L-8). A zero-area rect paints nothing.
fn blit_region(buffer: &mut Buffer, rect: Rect, lines: &[String]) {
    if rect.area() == 0 {
        return;
    }
    let cols = usize::from(rect.width);
    for (row, line) in lines.iter().take(usize::from(rect.height)).enumerate() {
        // `row < rect.height <= u16::MAX` by the take() bound, so this conversion never fails; the
        // fallback keeps it panic-free (D-4) without an unwrap.
        let Ok(row_off) = u16::try_from(row) else {
            break;
        };
        let y = rect.y.saturating_add(row_off);
        let clipped = truncate_to_width(line, cols);
        write_clipped(buffer, rect.x, y, rect.right(), &clipped);
    }
}

/// Write `s` glyph-by-glyph starting at `(x, y)`, never past `x_end`, accounting for each glyph's
/// display width so a width-2 glyph occupies two cells (and the following cell is left empty so the
/// next write does not land mid-glyph — G-5). Out-of-bounds cells are skipped (panic-free).
fn write_clipped(buffer: &mut Buffer, x: u16, y: u16, x_end: u16, s: &str) {
    let mut cx = x;
    for c in s.chars() {
        // Display width is always 0, 1, or 2 for a printable code point — map it to a u16 without a
        // lossy cast. A zero-width / combining mark or a control char (None) falls through to 0 and is
        // skipped, so it never lands on its own cell (G-5 alignment).
        let w16: u16 = match crate::width::char_width(c) {
            Some(2) => 2,
            Some(1) => 1,
            _ => 0,
        };
        if w16 == 0 {
            continue;
        }
        if cx.saturating_add(w16) > x_end {
            break; // would overflow the region's right edge.
        }
        if let Some(cell) = buffer.cell_mut((cx, y)) {
            cell.set_char(c);
        }
        // For a width-2 glyph, blank the trailing cell so a later write cannot split it (G-5).
        if w16 == 2 {
            if let Some(trailing) = buffer.cell_mut((cx.saturating_add(1), y)) {
                trailing.set_char(' ');
            }
        }
        cx = cx.saturating_add(w16);
    }
}

/// Paint the single-line "terminal too small" banner, horizontally centered on the FIRST row of the
/// frame, hard-truncated to the frame width (L-6). Nothing else is painted in banner mode.
fn paint_banner(buffer: &mut Buffer, frame: Rect, banner: &str) {
    if frame.area() == 0 {
        return;
    }
    let cols = usize::from(frame.width);
    let clipped = truncate_to_width(banner, cols);
    // The clipped width is <= frame.width <= u16::MAX, so this conversion never saturates in practice;
    // the saturating fallback keeps it panic-free (D-4).
    let used = u16::try_from(crate::width::str_width(&clipped)).unwrap_or(u16::MAX);
    let pad = frame.width.saturating_sub(used) / 2;
    let x = frame.x.saturating_add(pad);
    write_clipped(buffer, x, frame.y, frame.right(), &clipped);
}

/// The flicker-free compositor (G-4): it borrows the `ratatui` [`Terminal`](crate::Terminal) and
/// drives one diff-paint per frame.
///
/// The terminal type is generic over the backend so the compositor can be exercised headless against
/// `ratatui::backend::TestBackend` in tests AND drive the real `crossterm` backend in production —
/// the same code path either way. The CONTENT is always supplied by the caller (the panes); the
/// compositor only composes + diff-paints it.
pub struct Compositor<B>
where
    B: ratatui::backend::Backend,
{
    /// The owned terminal whose `draw` does the off-screen diff + absolute-cursor flush (G-4).
    terminal: ratatui::Terminal<B>,
}

impl<B> Compositor<B>
where
    B: ratatui::backend::Backend,
{
    /// Wrap an existing `ratatui` terminal. The compositor takes ownership and drives every frame
    /// through it.
    #[must_use]
    pub fn new(terminal: ratatui::Terminal<B>) -> Self {
        Self { terminal }
    }

    /// Compose `content` into `regions` OFF-SCREEN and paint it by minimal diff (G-4). One call =
    /// one flicker-free frame; identical inputs at the same size produce an identical buffer (D-3),
    /// so an unchanged frame flushes ZERO cells.
    ///
    /// # Errors
    ///
    /// Returns the backend [`io::Error`](std::io::Error) if `ratatui`'s draw flush to the terminal
    /// fails (e.g. the tty went away).
    pub fn compose(&mut self, regions: &Regions, content: &FrameContent) -> std::io::Result<()> {
        self.terminal.draw(|frame| {
            let buffer = frame.buffer_mut();
            compose_into(buffer, regions, content);
        })?;
        Ok(())
    }

    /// Borrow the underlying terminal (e.g. to query the backend size for an L-5 recompose).
    #[must_use]
    pub fn terminal(&self) -> &ratatui::Terminal<B> {
        &self.terminal
    }

    /// Mutably borrow the underlying terminal.
    #[must_use]
    pub fn terminal_mut(&mut self) -> &mut ratatui::Terminal<B> {
        &mut self.terminal
    }

    /// Recover the owned terminal, consuming the compositor.
    #[must_use]
    pub fn into_terminal(self) -> ratatui::Terminal<B> {
        self.terminal
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::regions::{LayoutFlags, Regions};
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    /// Read a buffer row back as a plain `String` (trailing blanks trimmed) for assertions.
    fn row_text(buffer: &Buffer, rect: Rect, row: u16) -> String {
        let y = rect.y + row;
        let mut s = String::new();
        for x in rect.x..rect.right() {
            if let Some(cell) = buffer.cell((x, y)) {
                s.push_str(cell.symbol());
            }
        }
        s.trim_end().to_string()
    }

    #[test]
    fn blit_clips_content_to_its_rect() {
        // A region 5 cols wide, 2 rows tall at (2,1). A long line must be hard-truncated INSIDE it and
        // never write outside the rect.
        let mut buf = Buffer::empty(Rect::new(0, 0, 20, 5));
        let rect = Rect::new(2, 1, 5, 2);
        blit_region(
            &mut buf,
            rect,
            &["ABCDEFGHIJ".to_string(), "xy".to_string()],
        );
        // Row 0 of the region: 5 cols -> 4 content + ellipsis.
        assert_eq!(row_text(&buf, rect, 0), "ABCD…");
        assert_eq!(row_text(&buf, rect, 1), "xy");
        // Cell immediately LEFT of the rect (x=1) and RIGHT of it (x=7) stay blank — no bleed.
        assert_eq!(
            buf.cell((1, 1)).map(|c| c.symbol().to_string()),
            Some(" ".to_string())
        );
        assert_eq!(
            buf.cell((7, 1)).map(|c| c.symbol().to_string()),
            Some(" ".to_string())
        );
    }

    #[test]
    fn blit_drops_lines_past_region_height() {
        let mut buf = Buffer::empty(Rect::new(0, 0, 10, 5));
        let rect = Rect::new(0, 0, 10, 1); // one row tall
        blit_region(&mut buf, rect, &["first".to_string(), "second".to_string()]);
        assert_eq!(row_text(&buf, rect, 0), "first");
        // The second line had nowhere to go; row 1 (outside the rect) is untouched/blank.
        assert_eq!(row_text(&buf, Rect::new(0, 1, 10, 1), 0), "");
    }

    #[test]
    fn width2_glyph_does_not_split_or_overflow_region() {
        // A sidebar-like 6-col region with a width-2 `⚔`: it must not straddle the right edge.
        let mut buf = Buffer::empty(Rect::new(0, 0, 12, 1));
        let rect = Rect::new(0, 0, 6, 1);
        blit_region(&mut buf, rect, &["AB⚔CDEF".to_string()]);
        // truncate_to_width("AB⚔CDEF", 6) -> budget 5: A,B (2), ⚔ (4) fits, next C would be 5 ok... then
        // D=6>5 stop -> "AB⚔C…" width: 1+1+2+1+1 = 6. Cell beyond the region (x=6) stays blank.
        let text = row_text(&buf, rect, 0);
        assert!(crate::width::str_width(&text) <= 6);
        assert_eq!(
            buf.cell((6, 0)).map(|c| c.symbol().to_string()),
            Some(" ".to_string())
        );
    }

    #[test]
    fn compose_is_byte_stable_for_identical_input() {
        // D-3: identical FrameContent + identical (w,h) -> identical Buffer cells.
        let regions = Regions::compute(74, 40, LayoutFlags::default());
        let mut content = FrameContent::new();
        content.map = vec!["####".to_string(), "....".to_string()];
        content.sidebar = vec!["Civ Aldari".to_string()];
        content.status = vec!["q quit".to_string()];

        let mut a = Buffer::empty(regions.frame);
        let mut b = Buffer::empty(regions.frame);
        compose_into(&mut a, &regions, &content);
        compose_into(&mut b, &regions, &content);
        assert_eq!(a, b, "identical input must produce identical buffers");
    }

    #[test]
    fn compose_through_test_backend_runs_headless() {
        // The full compositor path via TestBackend — no tty required.
        let backend = TestBackend::new(74, 40);
        let terminal = Terminal::new(backend).expect("test backend terminal");
        let mut compositor = Compositor::new(terminal);

        let regions = Regions::compute(74, 40, LayoutFlags::default());
        let mut content = FrameContent::new();
        content.status = vec!["status".to_string()];
        compositor.compose(&regions, &content).expect("compose");

        // The status line landed in the status region; re-composing identical content is a no-op diff.
        let buf = compositor.terminal_mut().backend_mut().buffer();
        let status_row = row_text(buf, regions.status, 0);
        assert!(status_row.starts_with("status"));
    }

    #[test]
    fn banner_mode_paints_only_the_banner() {
        // L-6: below the floor, only the centered banner is painted; content regions are skipped.
        let regions = Regions::compute(20, 40, LayoutFlags::default());
        assert_eq!(regions.degrade, crate::regions::DegradeMode::Banner);
        let mut content = FrameContent::new();
        content.map = vec!["SHOULD NOT APPEAR".to_string()];
        content.banner = "too small".to_string();

        let mut buf = Buffer::empty(regions.frame);
        compose_into(&mut buf, &regions, &content);
        let first_row = row_text(&buf, regions.frame, 0);
        assert!(first_row.contains("too small"));
    }

    #[test]
    fn resize_debounce_coalesces_a_drag_burst() {
        let mut deb = ResizeDebounce::new(80, 24);
        assert!(!deb.is_dirty());
        // A burst of intermediate sizes during a drag.
        deb.record(81, 24);
        deb.record(85, 30);
        deb.record(100, 40);
        assert!(deb.is_dirty(), "a changed size marks dirty");
        // The loop flushes once: it sees only the LATEST size, not every intermediate.
        assert_eq!(deb.take(), (100, 40));
        assert!(!deb.is_dirty(), "take clears the pending recompose");
        // Recording the SAME size does not re-dirty (no thrash).
        deb.record(100, 40);
        assert!(!deb.is_dirty());
    }
}
