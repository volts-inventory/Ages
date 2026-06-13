//! The SCREEN lifecycle surface — the recompose + render facade the (later) event loop drives (L-5).
//!
//! [`Screen`] ties together the three pieces a live frame needs: the current `(width, height)`, the
//! live [`Regions`] (the L-1..L-8 layout for that size), and the [`Compositor`] that diff-paints
//! content onto the terminal. It exposes exactly two operations the loop calls:
//!
//! * [`Screen::resize_to`] — RECOMPOSE: recompute the regions for a new size via [`Regions::compute`]
//!   (the pure layout fn), after the resize debounce settles (resize.rs). No layout math here.
//! * [`Screen::render`] — COMPOSE: blit a [`FrameContent`] through the compositor's flicker-free
//!   diff-paint (compositor.rs). In [`DegradeMode::Banner`] it paints the L-6 banner (degrade.rs).
//!
//! # What this is NOT
//!
//! It does NOT own the input loop, the frame clock, or the kernel feed (INPUT-FOCUS / PACE-CLOCK /
//! THREAD-SEAM wire those later). It provides the recompose+render SURFACE those wire AROUND — the
//! single place "the size changed, redraw" funnels through. It also does not own the [`TerminalGuard`]
//! RAII: the guard's lifetime spans the whole session and is held by the loop; the screen borrows a
//! `ratatui::Terminal` built over the guard's writer (lib.rs), which the [`Compositor`] owns.
//!
//! # Generic over the backend (tests)
//!
//! [`Screen`] is generic over the `ratatui` [`Backend`](ratatui::backend::Backend) exactly like
//! [`Compositor`], so tests drive it headless over `ratatui::backend::TestBackend` while production
//! uses the crossterm [`Backend`](crate::Backend) — the same code path either way.
//!
//! # Display-only (G-7)
//!
//! Everything here is display: the screen holds layout rects and paints content. It touches no
//! run-determining state; resizing re-bins the projection (M-1) but never the world (G-3 / G-7).
//
// `doc_markdown` (pedantic): dense domain jargon (L-5, L-6, G-7, FrameContent, TerminalGuard, ratatui)
// — a module-scoped allow is cleaner than backticking every token (mirrors lib.rs / the M8 siblings).
#![allow(clippy::doc_markdown)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use ratatui::backend::Backend;
use ratatui::Terminal;

use crate::compositor::{Compositor, FrameContent};
use crate::degrade;
use crate::regions::{DegradeMode, LayoutFlags, Regions};

/// The screen lifecycle surface: current size + live [`Regions`] + the [`Compositor`] (L-5).
///
/// Construct it once with the startup size, then drive [`Screen::resize_to`] on a settled resize and
/// [`Screen::render`] each frame. Generic over the backend `B` so tests use `TestBackend` and
/// production uses the crossterm [`Backend`](crate::Backend).
pub struct Screen<B>
where
    B: Backend,
{
    /// The flicker-free off-screen compositor that owns the `ratatui` terminal (G-4).
    compositor: Compositor<B>,
    /// The live layout for the current size + flags — recomputed only on [`Screen::resize_to`] (L-5).
    regions: Regions,
    /// The display-only layout knobs (G-7) the layout is computed under; held so a resize recomputes
    /// against the SAME flags without the caller re-passing them every frame.
    flags: LayoutFlags,
    /// The current terminal size `(width, height)` the `regions` were computed for.
    size: (u16, u16),
}

impl<B> Screen<B>
where
    B: Backend,
{
    /// Build a screen for an initial `(width, height)` under display-only `flags`, taking ownership of
    /// the `ratatui` `terminal` (the compositor drives it). The initial [`Regions`] are computed
    /// immediately via [`Regions::compute`], so the screen is ready to [`Screen::render`] at once.
    #[must_use]
    pub fn new(terminal: Terminal<B>, width: u16, height: u16, flags: LayoutFlags) -> Self {
        Self {
            compositor: Compositor::new(terminal),
            regions: Regions::compute(width, height, flags),
            flags,
            size: (width, height),
        }
    }

    /// RECOMPOSE for a new settled size (L-5). Recomputes the [`Regions`] from [`Regions::compute`] for
    /// `(width, height)` under the held `flags` — the pure layout fn, no math duplicated here. Idempotent
    /// for an unchanged size (recompute yields identical regions — D-3), so a redundant call is cheap.
    pub fn resize_to(&mut self, width: u16, height: u16) {
        self.size = (width, height);
        self.regions = Regions::compute(width, height, self.flags);
    }

    /// Swap the display-only [`LayoutFlags`] (e.g. the user toggled `--no-planet-card` live) and
    /// recompose at the CURRENT size so the change takes effect immediately (G-7: display-only).
    pub fn set_flags(&mut self, flags: LayoutFlags) {
        self.flags = flags;
        let (w, h) = self.size;
        self.regions = Regions::compute(w, h, flags);
    }

    /// RENDER one flicker-free frame (G-4): compose `content` into the live regions via the compositor.
    /// In [`DegradeMode::Banner`] the supplied `content`'s region fields are skipped by the compositor
    /// and only its `banner` line is painted; if `content.banner` is EMPTY this paints a BLANK too-small
    /// screen (no message). Prefer [`Screen::render_auto_banner`] in Banner mode — it fills the "terminal
    /// too small" banner from the current size, so the user always sees why the frame is blank.
    ///
    /// # Errors
    ///
    /// Returns the backend [`io::Error`](std::io::Error) if the compositor's diff-paint flush fails
    /// (e.g. the tty went away) — propagated from [`Compositor::compose`].
    pub fn render(&mut self, content: &FrameContent) -> std::io::Result<()> {
        self.compositor.compose(&self.regions, content)
    }

    /// RENDER with the L-6 banner auto-filled in banner mode (degrade.rs). When the layout degraded to
    /// [`DegradeMode::Banner`], paints the "terminal too small" banner naming the minimum + current
    /// size; otherwise renders the supplied `content` unchanged. The convenience the event loop calls
    /// so it need not special-case the too-small terminal.
    ///
    /// # Errors
    ///
    /// Returns the backend [`io::Error`](std::io::Error) if the compositor's diff-paint flush fails.
    pub fn render_auto_banner(&mut self, content: &FrameContent) -> std::io::Result<()> {
        if let Some(banner) = degrade::banner_for(&self.regions, self.flags) {
            self.compositor.compose(&self.regions, &banner)
        } else {
            self.compositor.compose(&self.regions, content)
        }
    }

    /// The live [`Regions`] for the current size — panes read this to know their rects.
    #[must_use]
    pub fn regions(&self) -> &Regions {
        &self.regions
    }

    /// The current degrade verdict (L-6) — `Banner` means render the banner, not panes.
    #[must_use]
    pub fn degrade(&self) -> DegradeMode {
        self.regions.degrade
    }

    /// The current terminal size `(width, height)` the regions were computed for.
    #[must_use]
    pub fn size(&self) -> (u16, u16) {
        self.size
    }

    /// The display-only [`LayoutFlags`] the layout is computed under.
    #[must_use]
    pub fn flags(&self) -> LayoutFlags {
        self.flags
    }

    /// Borrow the underlying compositor (e.g. to inspect the terminal in tests).
    #[must_use]
    pub fn compositor(&self) -> &Compositor<B> {
        &self.compositor
    }

    /// Mutably borrow the underlying compositor.
    #[must_use]
    pub fn compositor_mut(&mut self) -> &mut Compositor<B> {
        &mut self.compositor
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::regions::{DEFAULT_HEIGHT, DEFAULT_WIDTH};
    use ratatui::backend::TestBackend;

    /// A `Screen` over a headless `TestBackend` of the given size — no tty needed.
    fn screen_of(width: u16, height: u16) -> Screen<TestBackend> {
        let backend = TestBackend::new(width, height);
        let terminal = Terminal::new(backend).expect("test backend terminal");
        Screen::new(terminal, width, height, LayoutFlags::default())
    }

    #[test]
    fn resize_to_recomputes_regions_to_the_new_size() {
        let mut screen = screen_of(DEFAULT_WIDTH, DEFAULT_HEIGHT);
        assert_eq!(screen.size(), (DEFAULT_WIDTH, DEFAULT_HEIGHT));
        assert_eq!(screen.degrade(), DegradeMode::Full);

        // Resize to a larger frame: the regions must match a fresh compute at the new size (L-5).
        screen.resize_to(100, 50);
        assert_eq!(screen.size(), (100, 50));
        assert_eq!(
            *screen.regions(),
            Regions::compute(100, 50, LayoutFlags::default()),
            "resize_to must recompose via Regions::compute"
        );
        assert_eq!(screen.regions().frame.width, 100);
        assert_eq!(screen.regions().frame.height, 50);
    }

    #[test]
    fn render_composes_without_error() {
        // The TestBackend must terminal-size match the buffer ratatui draws into, so size the screen to
        // the backend it was built over.
        let mut screen = screen_of(DEFAULT_WIDTH, DEFAULT_HEIGHT);
        let mut content = FrameContent::new();
        content.status = vec!["q quit".to_string()];
        content.map = vec!["####".to_string()];
        screen.render(&content).expect("render composes");
    }

    #[test]
    fn a_tiny_size_yields_banner_mode_and_render_still_succeeds() {
        // L-6: below the floor, the layout degrades to Banner and render must NOT fail.
        let mut screen = screen_of(20, 12);
        assert_eq!(screen.degrade(), DegradeMode::Banner);

        // Even with real pane content supplied, render succeeds (the compositor skips the regions in
        // banner mode); the auto-banner variant fills the banner from the current size.
        let mut content = FrameContent::new();
        content.map = vec!["SHOULD NOT APPEAR".to_string()];
        screen.render(&content).expect("render in banner mode");
        screen
            .render_auto_banner(&content)
            .expect("auto-banner render");

        // The auto-banner path painted the L-6 message naming the current size (read it back).
        let buf = screen
            .compositor_mut()
            .terminal_mut()
            .backend_mut()
            .buffer();
        let mut first_row = String::new();
        for x in 0..buf.area.width {
            if let Some(cell) = buf.cell((x, 0)) {
                first_row.push_str(cell.symbol());
            }
        }
        assert!(
            first_row.contains("too small"),
            "banner painted on the first row: {first_row:?}"
        );
    }

    #[test]
    fn set_flags_recomposes_at_the_current_size() {
        let mut screen = screen_of(DEFAULT_WIDTH, DEFAULT_HEIGHT);
        let with_card = screen.regions().planet_card.height;
        assert_eq!(with_card, 6, "planet card present at default flags");

        // Hide the planet card live — recompose at the same size frees its rows (display-only, G-7).
        screen.set_flags(LayoutFlags {
            no_planet_card: true,
            ..LayoutFlags::default()
        });
        assert_eq!(screen.size(), (DEFAULT_WIDTH, DEFAULT_HEIGHT));
        assert_eq!(screen.regions().planet_card.height, 0);
    }
}
