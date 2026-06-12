//! Live resize ingestion (L-5) — a thin adapter over the EXISTING [`ResizeDebounce`].
//!
//! The interactive event loop (a later M8 task) reads `crossterm` events and ticks a frame clock. This
//! module is the seam that turns a stream of `crossterm::event::Event::Resize(cols, rows)` (or a polled
//! [`crossterm::terminal::size`]) into the coalesced `(width, height)` the compositor recomposes
//! against. Rapid drag-resize is COALESCED so the compositor does not thrash (L-5): a burst of
//! intermediate sizes collapses to the LAST one, surfaced exactly once when the loop flushes.
//!
//! # Reuse, not reimplementation
//!
//! The actual debounce — keep-latest + a dirty flag — lives in [`ResizeDebounce`] (compositor.rs). This
//! module owns ZERO debounce state of its own; it only [`ResizeDebounce::record`]s ingested events and
//! [`ResizeDebounce::take`]s the settled size. The startup query is a one-line wrap of
//! [`crossterm::terminal::size`] so the loop has a single place to seed the debounce from.
//!
//! # Display-only (G-7)
//!
//! A terminal size is a DISPLAY quantity (G-7): it re-bins the map projection (M-1) and re-splits the
//! frame (L-1..L-8), but never feeds back into the simulation's cell count or any world quantity. The
//! plumbing here moves `(u16, u16)` pairs; it touches no run-determining state.
//
// `doc_markdown` (pedantic) fires on the domain jargon this crate's prose carries (L-5, G-7, M8,
// crossterm) — a module-scoped allow is cleaner than backticking every token (mirrors lib.rs / the
// sibling M8 modules). The unwrap/expect/panic/todo deny matches the crate idiom (pace.rs / seam.rs).
#![allow(clippy::doc_markdown)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use std::io;

use crossterm::event::Event;

use crate::compositor::ResizeDebounce;

/// Query the live terminal size at startup (L-5: "query terminal size at startup") and seed a fresh
/// [`ResizeDebounce`] from it. The returned debounce begins CLEAN — the seeded size is the baseline
/// against which later resize events are diffed, so a no-op resize to the same size does not thrash.
///
/// # Errors
///
/// Returns the [`io::Error`] from [`crossterm::terminal::size`] if the terminal size cannot be queried
/// (e.g. stdout is not a tty). The caller decides how to proceed (a headless fallback size, or abort).
pub fn startup_debounce() -> io::Result<ResizeDebounce> {
    let (width, height) = crossterm::terminal::size()?;
    Ok(ResizeDebounce::new(width, height))
}

/// Feed one polled `crossterm` event into the resize flow (L-5). A [`Event::Resize`] records the new
/// size into `debounce` (coalescing — the debounce keeps only the latest and flags dirty); any other
/// event is ignored here (the loop routes keys / focus / paste elsewhere — INPUT-FOCUS, a later task).
///
/// Returns `true` when the event was a resize that was ingested, so the caller can cheaply tell whether
/// a recompose may now be pending. The actual `(w, h)` is read later via [`settled_size`] when the loop
/// flushes, so a drag burst of many `Resize` events still yields ONE recompose.
pub fn ingest_event(debounce: &mut ResizeDebounce, event: &Event) -> bool {
    // Match by reference: `crossterm::event::Event` is NOT `Copy` in this build (the `bracketed-paste`
    // feature, pulled in by ratatui's crossterm default features, adds a `Paste(String)` arm), so we
    // bind the resize dimensions through `&` rather than moving out of the borrowed event.
    if let Event::Resize(cols, rows) = event {
        debounce.record(*cols, *rows);
        true
    } else {
        false
    }
}

/// Record an explicit size into the resize flow (L-5: the "per-frame size re-query" path). Equivalent
/// to ingesting a [`Event::Resize`]; provided for loops that poll [`crossterm::terminal::size`] each
/// tick instead of (or alongside) reading resize events. Coalesces through [`ResizeDebounce::record`].
pub fn record_size(debounce: &mut ResizeDebounce, width: u16, height: u16) {
    debounce.record(width, height);
}

/// Take the SETTLED size if a recompose is pending (L-5 flush point). Returns `Some((w, h))` exactly
/// once per coalesced burst — when the debounce is dirty — and clears the pending flag; returns `None`
/// when nothing changed since the last flush, so the loop skips a redundant recompose.
///
/// This is the coalescing payoff: between flushes the debounce may have recorded many drag-resize
/// sizes, but only the LATEST surfaces here, and only when it actually differs from the last flush.
#[must_use]
pub fn settled_size(debounce: &mut ResizeDebounce) -> Option<(u16, u16)> {
    if debounce.is_dirty() {
        Some(debounce.take())
    } else {
        None
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn a_drag_burst_of_resize_events_coalesces_to_the_last_size() {
        // L-5: a rapid drag emits many Resize events; they must collapse to ONE settled (w, h).
        let mut deb = ResizeDebounce::new(80, 24);
        // No resize yet -> nothing settled.
        assert_eq!(settled_size(&mut deb), None);

        // A burst of intermediate sizes mid-drag, fed as crossterm Resize events.
        for (w, h) in [(81u16, 24u16), (85, 30), (92, 36), (100, 40)] {
            let consumed = ingest_event(&mut deb, &Event::Resize(w, h));
            assert!(consumed, "a Resize event must be ingested");
        }
        // The loop flushes once: it sees ONLY the latest size, not every intermediate (no thrash).
        assert_eq!(settled_size(&mut deb), Some((100, 40)));
        // And the pending flag is cleared — a second flush with no new event settles nothing.
        assert_eq!(settled_size(&mut deb), None);
    }

    #[test]
    fn non_resize_events_are_ignored_and_settle_nothing() {
        use crossterm::event::{KeyCode, KeyEvent};

        let mut deb = ResizeDebounce::new(74, 40);
        let key = Event::Key(KeyEvent::from(KeyCode::Char('q')));
        assert!(!ingest_event(&mut deb, &key), "a key event is not a resize");
        assert_eq!(settled_size(&mut deb), None, "no resize -> nothing pending");
    }

    #[test]
    fn record_size_drives_the_per_frame_requery_path() {
        // L-5 alternate path: a loop that polls terminal::size() each tick records directly.
        let mut deb = ResizeDebounce::new(74, 40);
        record_size(&mut deb, 74, 40); // unchanged -> no recompose
        assert_eq!(settled_size(&mut deb), None);
        record_size(&mut deb, 120, 50); // changed -> one recompose
        assert_eq!(settled_size(&mut deb), Some((120, 50)));
    }

    #[test]
    fn startup_debounce_seeds_clean_from_a_size() {
        // The startup query seeds the baseline; we can't assume a tty in CI, so exercise the seeding
        // invariant directly through the same constructor startup_debounce() uses: a freshly seeded
        // debounce is CLEAN, so a no-op resize to the seeded size settles nothing.
        let mut deb = ResizeDebounce::new(74, 40);
        assert_eq!(settled_size(&mut deb), None, "freshly seeded -> clean");
        // If a tty is present, the real startup path returns a clean debounce too; tolerate its
        // absence (headless CI) without failing the test.
        if let Ok(mut live) = startup_debounce() {
            assert_eq!(
                settled_size(&mut live),
                None,
                "startup debounce begins clean"
            );
        }
    }
}
