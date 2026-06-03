//! [`FeedWriter`] — the normative NDJSON sink (ARCHITECTURE §3.9, AC-P0-07).
//!
//! Exactly one JSON object per newline-terminated UTF-8 line. [`FeedWriter::write_header`] emits the
//! LEADING line; [`FeedWriter::write_event`] emits each event in emit order. Both go through the ONE
//! shared projection (`crate::projection`), so the live feed (point this at stdout) and the on-disk
//! record (point this at a file) are the SAME bytes — no dual-write.
//!
//! The writer is generic over `&mut impl Write`, so the CALLER chooses the sink (file OR stdout OR an
//! in-memory `Vec<u8>` in tests). I/O failures are returned as `io::Result` values (NF-7); the writer
//! never panics.

use std::io::{self, Write};

use crate::projection::{project_event, project_header};
use ages_world::{Event, Header};

/// The NDJSON feed writer over an arbitrary byte sink `W: Write`.
///
/// Holds the sink by value. The CLI constructs one over a `File` (the on-disk record) or `Stdout`
/// (the live feed); tests construct one over a `Vec<u8>`. The same projection serves every sink.
pub struct FeedWriter<W: Write> {
    sink: W,
    /// `true` once [`Self::write_header`] has run — guards the "header leads" invariant.
    header_written: bool,
}

impl<W: Write> FeedWriter<W> {
    /// Wrap a byte sink in a feed writer (no I/O yet).
    #[must_use]
    pub fn new(sink: W) -> Self {
        Self {
            sink,
            header_written: false,
        }
    }

    /// Write the LEADING header line (ARCHITECTURE §3.9): the projected [`Header`] as ONE
    /// newline-terminated JSON object. Must be called before any [`Self::write_event`].
    ///
    /// # Errors
    /// Returns an [`io::Error`] if serialization or the underlying write fails, or
    /// [`io::ErrorKind::Other`] if the header was already written (the header leads exactly once).
    pub fn write_header(&mut self, h: &Header) -> io::Result<()> {
        if self.header_written {
            return Err(io::Error::other(
                "feed header already written (the header must lead the stream exactly once)",
            ));
        }
        self.write_json_line(&project_header(h))?;
        self.header_written = true;
        Ok(())
    }

    /// Write ONE event line in emit order (sparse — NF-4): the projected [`Event`] as a single
    /// newline-terminated JSON object.
    ///
    /// # Errors
    /// Returns an [`io::Error`] if serialization or the underlying write fails, or
    /// [`io::ErrorKind::Other`] if called before [`Self::write_header`] (the header must lead).
    pub fn write_event(&mut self, e: &Event) -> io::Result<()> {
        if !self.header_written {
            return Err(io::Error::other(
                "feed event written before the leading header line",
            ));
        }
        self.write_json_line(&project_event(e))
    }

    /// Flush the underlying sink (best-effort durability at the edge).
    ///
    /// # Errors
    /// Returns the underlying sink's flush [`io::Error`].
    pub fn flush(&mut self) -> io::Result<()> {
        self.sink.flush()
    }

    /// Consume the writer and return the wrapped sink (test/inspection convenience).
    #[must_use]
    pub fn into_inner(self) -> W {
        self.sink
    }

    /// Serialize a DTO to ONE newline-terminated UTF-8 line via `serde_json`.
    ///
    /// `serde_json::to_writer` emits compact JSON (no embedded newlines for a struct/enum of
    /// scalars), and we append exactly one `\n` — i.e. one object per line, the normative NDJSON
    /// framing. A serialization error is mapped to an `io::Error` (returned, never panicked — NF-7).
    fn write_json_line<T: serde::Serialize>(&mut self, value: &T) -> io::Result<()> {
        serde_json::to_writer(&mut self.sink, value).map_err(io::Error::from)?;
        self.sink.write_all(b"\n")
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use ages_constants::ConstantsTable;
    use ages_world::{BeatKind, Diagnostic};

    fn header() -> Header {
        Header::new(7, ConstantsTable::provisional(), 1.0)
    }

    #[test]
    fn header_must_lead_and_only_once() {
        let mut w = FeedWriter::new(Vec::<u8>::new());
        // An event before the header is rejected (the header must lead).
        let early = w.write_event(&Event::RunEnd);
        assert!(early.is_err(), "event before header must error");
        // The header writes once; a second header write is rejected.
        w.write_header(&header()).expect("first header ok");
        assert!(
            w.write_header(&header()).is_err(),
            "the header must lead exactly once"
        );
        // After the header, events are accepted.
        w.write_event(&Event::RunEnd)
            .expect("event after header ok");
        let bytes = w.into_inner();
        // Exactly two newline-terminated lines: header + RunEnd.
        let text = std::str::from_utf8(&bytes).expect("utf-8");
        assert_eq!(text.lines().count(), 2);
        assert!(text.ends_with('\n'), "every line is newline-terminated");
    }

    #[test]
    fn every_event_variant_serializes_to_one_line() {
        let mut w = FeedWriter::new(Vec::<u8>::new());
        w.write_header(&header()).expect("header");
        let events = [
            Event::Beat(BeatKind { archetype_label: 1 }),
            Event::PromotionDeferred { civ: 2 },
            Event::Diagnostic(Diagnostic { code: 3 }),
            Event::RunEnd,
            Event::RunAborted(ages_world::AbortCause::ConservationResidual),
        ];
        for e in &events {
            w.write_event(e).expect("event line");
        }
        let bytes = w.into_inner();
        let text = std::str::from_utf8(&bytes).expect("utf-8");
        // header + 5 events, each a parseable JSON object on its own line.
        let parsed: Vec<serde_json::Value> = text
            .lines()
            .map(|l| serde_json::from_str(l).expect("valid json line"))
            .collect();
        assert_eq!(parsed.len(), 6);
        assert_eq!(parsed[0]["record"], "header");
        assert_eq!(parsed[5]["type"], "RunAborted");
    }
}
