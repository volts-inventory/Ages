//! The run driver: the dedicated FP-owning kernel thread, the `catch_unwind` panic net, edge-side
//! backpressure, and header+event NDJSON writing through the ONE shared projection (ARCHITECTURE
//! §3.9 / §4, AC-P0-05, AC-P0-07, NF-7).
//!
//! # What this module owns (the I/O boundary, the ONLY place these live)
//!
//! 1. **A dedicated FP-owning kernel thread.** [`run_to_writer`] spawns a `std::thread` that FIRST
//!    calls [`ages_numerics::enter_kernel_fp_env`] (pins per-thread MXCSR to round-to-nearest-even and
//!    asserts FTZ/DAZ are off — the per-thread control word is why the committed record is
//!    byte-identical regardless of how many threads exist, AC-P0-05) and THEN runs the pure step
//!    kernel closure. The kernel never does I/O and never touches the FP env itself (that wiring is
//!    the edge's job — see `ages_engine` crate docs).
//!
//! 2. **The `catch_unwind` panic net (NF-7).** The kernel closure runs inside
//!    [`std::panic::catch_unwind`]. The deny-lints make a panic unreachable in our own code, but a
//!    dependency or an arithmetic edge could still trip one; the net converts a caught panic into a
//!    terminal `RunAborted(AbortCause::PanicUnwind)` event — the panic is NEVER propagated past the
//!    edge. A clean run ends with `RunEnd`; a returned `StepError` maps to the matching
//!    [`ages_world::AbortCause`].
//!
//! 3. **Backpressure at the edge, not in the kernel.** Events flow from the FP thread to the edge
//!    over a *bounded* [`std::sync::mpsc::sync_channel`]. The kernel blocks on the channel (the edge's
//!    write rate), never on I/O directly — backpressure lives here. The edge drains the channel and
//!    writes each event through [`FeedWriter`], i.e. the SAME projection that serves the live feed.

use std::io::{self, Write};
use std::panic::{self, AssertUnwindSafe};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::thread;

use ages_world::{AbortCause, Event, Header, StepError};

use crate::writer::FeedWriter;

/// The bounded-channel capacity for edge backpressure (events in flight from the kernel thread to
/// the edge). A small fixed bound: the kernel blocks on `send` when the edge is behind, so I/O
/// backpressure stays at the edge and never in the kernel. Determinism is unaffected — the channel is
/// a single-producer single-consumer FIFO, so events arrive in exactly the emit order the kernel
/// produced them.
const EVENT_CHANNEL_BOUND: usize = 64;

/// Map a returned [`StepError`] to the terminal [`AbortCause`] the edge renders (NF-7). Total / pure.
///
/// This is the edge-local mirror of `ages_record::abort_cause_of`; it is duplicated here (a 3-arm
/// match) rather than taking an `ages-record` dependency for one mapping, keeping the edge's run
/// driver self-contained. A `Schema` mismatch has no dedicated `AbortCause` (the FROZEN set has
/// three causes), so it surfaces as the unexpected-internal-abort terminal `PanicUnwind`, exactly as
/// `ages-record` resolves it.
#[must_use]
pub fn abort_cause_of(error: &StepError) -> AbortCause {
    match error {
        StepError::ConservationResidual { .. } => AbortCause::ConservationResidual,
        StepError::AdmissibilityExhausted { .. } => AbortCause::AdmissibilityExhaustion,
        StepError::Schema(_) => AbortCause::PanicUnwind,
    }
}

/// The outcome the FP-owning kernel thread reports back to the edge after the event stream is done.
///
/// The kernel sends its events over the bounded channel as it produces them (backpressure at the
/// edge); this value is the run-terminal verdict the thread returns from its join handle once the
/// channel is closed. The edge turns it into the terminal NDJSON line.
enum KernelOutcome {
    /// The kernel ran to completion cleanly ⇒ a terminal `RunEnd`.
    Clean,
    /// The kernel returned a [`StepError`] value ⇒ a terminal `RunAborted(cause)`.
    Aborted(AbortCause),
    /// The kernel PANICKED and `catch_unwind` caught it ⇒ a terminal
    /// `RunAborted(AbortCause::PanicUnwind)`. The panic is NEVER propagated past the edge (NF-7).
    Panicked,
}

impl KernelOutcome {
    /// The terminal [`Event`] this outcome renders as (always exactly one run-terminal line).
    fn terminal_event(&self) -> Event {
        match self {
            KernelOutcome::Clean => Event::RunEnd,
            KernelOutcome::Aborted(cause) => Event::RunAborted(*cause),
            KernelOutcome::Panicked => Event::RunAborted(AbortCause::PanicUnwind),
        }
    }
}

/// Run a P0 kernel closure on a dedicated FP-owning thread and write its NDJSON feed (ARCHITECTURE
/// §3.9 / §4).
///
/// The CLI (next task) calls this: it builds the [`Header`] from the seed/constants and supplies the
/// `kernel` closure (the pure step loop over the placeholder engine). This fn:
///
/// 1. writes the LEADING header line through the ONE shared projection,
/// 2. spawns a dedicated thread that FIRST pins the FP env ([`ages_numerics::enter_kernel_fp_env`])
///    and THEN runs `kernel` inside [`std::panic::catch_unwind`], streaming each emitted [`Event`]
///    over a bounded channel (edge backpressure),
/// 3. drains the channel on THIS (edge) thread, writing each event in emit order through the same
///    projection,
/// 4. writes the terminal line (`RunEnd`, or `RunAborted(cause)` from a returned `StepError`, or
///    `RunAborted(PanicUnwind)` from a caught panic) and does a best-effort flush.
///
/// The `kernel` closure is `FnOnce(&EventSink) -> Result<(), StepError>`: it pushes events through
/// the supplied [`EventSink`] in emit order and returns `Ok(())` for a clean run or `Err(StepError)`
/// to abort. It runs ON the FP-owning thread, so it must be `Send` (and `'static`). It MUST NOT do
/// I/O (the edge owns I/O); a violation is a design error, not enforced here.
///
/// # Determinism (AC-P0-05)
///
/// The bytes written are a pure function of the committed values: the kernel runs under a pinned FP
/// env on its own thread, the channel is an in-order FIFO, and every line goes through the single
/// struct-based projection (declaration-order keys, no `HashMap`). Thread COUNT does not affect the
/// committed record.
///
/// # Errors
///
/// Returns an [`io::Error`] if writing the header, an event line, or the terminal line fails. A
/// kernel `StepError` or a caught panic is NOT an `io::Error` — it is written as a `RunAborted` line
/// and the fn returns `Ok(())` (the run was recorded, not an I/O failure).
pub fn run_to_writer<W, K>(header: &Header, writer: &mut FeedWriter<W>, kernel: K) -> io::Result<()>
where
    W: Write,
    K: FnOnce(&EventSink) -> Result<(), StepError> + Send + 'static,
{
    // 1. Header leads the stream (the ONE shared projection — same bytes for any sink).
    writer.write_header(header)?;

    // 2. Bounded channel = edge backpressure. The kernel thread sends events; this thread drains.
    let (tx, rx): (SyncSender<Event>, Receiver<Event>) = sync_channel(EVENT_CHANNEL_BOUND);

    // 3. Spawn the dedicated FP-owning kernel thread. It pins the FP env FIRST, then runs the kernel
    //    inside catch_unwind, streaming events over `tx`. The join handle yields the run-terminal
    //    verdict. The panic net means a kernel panic becomes a value here, never an unwound thread.
    let handle = thread::spawn(move || -> KernelOutcome {
        // Pin the per-thread FP control word (RNE; assert FTZ/DAZ off) for the kernel's lifetime.
        // The guard restores the prior control word on drop (end of this closure). We deliberately
        // do NOT abort on an FpEnvError here in P0: the determinism contract is recorded by the
        // header's build/platform fingerprint, and a degraded (non-x86-64) env is `Unsupported`; the
        // P0 placeholder kernel does no float work whose rounding could differ. A later task may
        // surface `guard.status()` as a diagnostic. The guard MUST outlive the kernel run.
        let _fp_guard = ages_numerics::enter_kernel_fp_env();

        let sink = EventSink { tx };
        // The kernel runs inside catch_unwind: a panic (from a dep or arithmetic edge — our own code
        // is panic-free by the deny-lints) is caught and converted to a terminal value, NEVER
        // propagated past the edge (NF-7). `AssertUnwindSafe` is sound: on a caught panic we discard
        // the kernel's partial state entirely and only emit a terminal `RunAborted` line.
        let result = panic::catch_unwind(AssertUnwindSafe(|| kernel(&sink)));

        match result {
            Ok(Ok(())) => KernelOutcome::Clean,
            Ok(Err(err)) => KernelOutcome::Aborted(abort_cause_of(&err)),
            Err(_payload) => KernelOutcome::Panicked,
        }
        // `sink` (and its `tx`) drops here, closing the channel so the edge's drain loop ends.
    });

    // 4. Drain the channel on the EDGE thread, writing each event in emit order through the SAME
    //    projection (no dual-write). The loop ends when the kernel thread drops its sender.
    for event in rx {
        writer.write_event(&event)?;
    }

    // 5. Join the kernel thread for its terminal verdict. A join error means the thread's own stack
    //    panicked OUTSIDE the caught region (it should not — the kernel body is fully wrapped); we
    //    treat that residual case as a PanicUnwind terminal too (best-effort, never propagate).
    let outcome = handle.join().unwrap_or(KernelOutcome::Panicked);

    // 6. Write the single terminal line and best-effort flush (durability at the edge).
    writer.write_event(&outcome.terminal_event())?;
    writer.flush()
}

/// The kernel's event-emission handle: the kernel pushes [`Event`]s through this in emit order; they
/// flow over the bounded channel to the edge for writing (backpressure at the edge).
///
/// Construct is private to this module — the kernel only ever receives a `&EventSink` from
/// [`run_to_writer`]. [`EventSink::emit`] blocks when the channel is full (the edge is behind): that
/// is the backpressure, and it lives HERE, never in the kernel's own logic.
pub struct EventSink {
    tx: SyncSender<Event>,
}

impl EventSink {
    /// Emit one [`Event`] in emit order. Blocks if the edge is behind (bounded-channel backpressure).
    ///
    /// Returns `Err(EmitClosed)` only if the edge dropped the receiver (the run is being torn down);
    /// the kernel may treat that as a signal to stop. Total / no-panic (NF-7): a closed channel is a
    /// returned value, never a panic.
    ///
    /// # Errors
    ///
    /// Returns [`EmitClosed`] if the edge receiver has been dropped (the feed is no longer consumed).
    pub fn emit(&self, event: Event) -> Result<(), EmitClosed> {
        self.tx.send(event).map_err(|_| EmitClosed)
    }
}

/// The edge stopped consuming the feed (the receiver was dropped) — returned from [`EventSink::emit`]
/// as a value (NF-7), never a panic.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct EmitClosed;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use ages_constants::ConstantsTable;
    use ages_world::{BeatKind, Diagnostic};

    fn header() -> Header {
        Header::new(
            0x0123_4567_89ab_cdef,
            ConstantsTable::provisional(),
            6.371e6,
        )
    }

    /// Drive a clean kernel that emits a few events, capture the NDJSON into a `Vec<u8>`.
    fn run_to_bytes<K>(kernel: K) -> Vec<u8>
    where
        K: FnOnce(&EventSink) -> Result<(), StepError> + Send + 'static,
    {
        let mut writer = FeedWriter::new(Vec::<u8>::new());
        run_to_writer(&header(), &mut writer, kernel).expect("run writes ok");
        writer.into_inner()
    }

    fn lines(bytes: &[u8]) -> Vec<serde_json::Value> {
        let text = std::str::from_utf8(bytes).expect("utf-8");
        // Every line is newline-terminated, so the trailing split element is empty — drop it.
        text.lines()
            .map(|l| serde_json::from_str::<serde_json::Value>(l).expect("each line is valid JSON"))
            .collect()
    }

    #[test]
    fn ndjson_framing_header_leads_then_events_then_terminal() {
        // (a) NDJSON framing: header is line 1, each event one newline-terminated valid-JSON line,
        // sparse (only what the kernel emitted + the terminal), terminal is RunEnd.
        let bytes = run_to_bytes(|sink| {
            sink.emit(Event::Beat(BeatKind { archetype_label: 3 }))
                .unwrap();
            sink.emit(Event::Diagnostic(Diagnostic { code: 7 }))
                .unwrap();
            Ok(())
        });
        // Trailing newline on every line ⇒ the byte stream ends in '\n'.
        assert_eq!(
            bytes.last(),
            Some(&b'\n'),
            "every line is newline-terminated"
        );
        let parsed = lines(&bytes);
        assert_eq!(parsed.len(), 4, "header + 2 events + terminal RunEnd");
        assert_eq!(parsed[0]["record"], "header", "header LEADS the stream");
        assert_eq!(parsed[0]["seed"], 0x0123_4567_89ab_cdef_u64);
        assert_eq!(parsed[1]["type"], "Beat");
        assert_eq!(parsed[1]["archetype_label"], 3);
        assert_eq!(parsed[2]["type"], "Diagnostic");
        assert_eq!(parsed[3]["type"], "RunEnd");
        // Sparse: no dense per-step dump — exactly the 2 emitted events + 1 terminal.
        let events = parsed.len() - 1;
        assert_eq!(events, 3);
    }

    #[test]
    fn live_and_on_disk_sinks_are_byte_identical_one_projection() {
        // (b) The SAME projection bytes for the "live" sink and the "on-disk" sink — no dual-write
        // divergence. Two independent runs of the identical kernel into two Vec<u8> sinks.
        let mk = || {
            |sink: &EventSink| -> Result<(), StepError> {
                sink.emit(Event::Beat(BeatKind {
                    archetype_label: 42,
                }))
                .unwrap();
                sink.emit(Event::PromotionDeferred { civ: 5 }).unwrap();
                Ok(())
            }
        };
        let live = run_to_bytes(mk());
        let on_disk = run_to_bytes(mk());
        assert_eq!(
            live, on_disk,
            "live feed and on-disk record are the SAME bytes"
        );
    }

    #[test]
    fn determinism_same_input_twice_byte_identical() {
        // (d) Determinism: running the same input twice yields byte-identical NDJSON (also exercises
        // the FP-owning thread path on each run — AC-P0-05).
        let mk = || {
            |sink: &EventSink| -> Result<(), StepError> {
                for label in 0u16..5 {
                    sink.emit(Event::Beat(BeatKind {
                        archetype_label: label,
                    }))
                    .unwrap();
                }
                Ok(())
            }
        };
        assert_eq!(run_to_bytes(mk()), run_to_bytes(mk()));
    }

    #[test]
    fn returned_step_error_yields_terminal_run_aborted_line() {
        // (c.1) A returned StepError becomes the terminal RunAborted line with the mapped cause.
        let bytes = run_to_bytes(|sink| {
            sink.emit(Event::Beat(BeatKind { archetype_label: 1 }))
                .unwrap();
            Err(StepError::ConservationResidual {
                inv: ages_world::Invariant::Phosphorus,
                residual: 1.0,
                tol: 0.0,
            })
        });
        let parsed = lines(&bytes);
        let last = parsed.last().expect("a terminal line");
        assert_eq!(last["type"], "RunAborted");
        assert_eq!(last["cause"], "conservation_residual");
    }

    #[test]
    fn admissibility_error_maps_to_admissibility_exhaustion() {
        let bytes = run_to_bytes(|_sink| {
            Err(StepError::AdmissibilityExhausted {
                arm: ages_world::ArmId::reservoir(ages_world::Invariant::Phosphorus, 0),
            })
        });
        let parsed = lines(&bytes);
        assert_eq!(parsed.last().unwrap()["cause"], "admissibility_exhaustion");
    }

    #[test]
    fn schema_error_maps_to_panic_unwind_cause() {
        let bytes = run_to_bytes(|_sink| {
            Err(StepError::Schema(
                ages_world::SchemaError::UnsupportedHeaderSchema { found: 99 },
            ))
        });
        let parsed = lines(&bytes);
        assert_eq!(parsed.last().unwrap()["cause"], "panic_unwind");
    }

    #[test]
    fn caught_panic_yields_terminal_panic_unwind_line() {
        // (c.2) A forced panic in the kernel is caught by the catch_unwind net and written as the
        // terminal RunAborted(PanicUnwind) line — the panic is NEVER propagated past the edge.
        let bytes = run_to_bytes(|sink| {
            sink.emit(Event::Beat(BeatKind { archetype_label: 9 }))
                .unwrap();
            panic!("kernel exploded (a dependency or arithmetic edge)");
        });
        let parsed = lines(&bytes);
        // The pre-panic event was streamed and written before the net fired.
        assert_eq!(parsed[1]["type"], "Beat");
        let last = parsed.last().expect("terminal line");
        assert_eq!(last["type"], "RunAborted");
        assert_eq!(last["cause"], "panic_unwind");
    }

    #[test]
    fn fp_thread_path_is_exercised_and_outcome_clean() {
        // (e) The run goes through the spawned enter_kernel_fp_env thread (the FP guard is taken on
        // the kernel thread). A no-emit clean run still produces exactly header + RunEnd.
        let bytes = run_to_bytes(|_sink| Ok(()));
        let parsed = lines(&bytes);
        assert_eq!(parsed.len(), 2, "header + RunEnd only");
        assert_eq!(parsed[0]["record"], "header");
        assert_eq!(parsed[1]["type"], "RunEnd");
    }

    #[test]
    fn abort_cause_mapping_is_total() {
        // The pure mapping fn agrees for every StepError shape.
        assert_eq!(
            abort_cause_of(&StepError::ConservationResidual {
                inv: ages_world::Invariant::Phosphorus,
                residual: 1.0,
                tol: 0.0,
            }),
            AbortCause::ConservationResidual
        );
        assert_eq!(
            abort_cause_of(&StepError::AdmissibilityExhausted {
                arm: ages_world::ArmId::reservoir(ages_world::Invariant::Phosphorus, 0),
            }),
            AbortCause::AdmissibilityExhaustion
        );
        assert_eq!(
            abort_cause_of(&StepError::Schema(
                ages_world::SchemaError::UnsupportedConstantsSchema { found: 7 }
            )),
            AbortCause::PanicUnwind
        );
    }

    #[test]
    fn emit_after_receiver_dropped_returns_closed_value() {
        // EventSink::emit is total: a closed channel is a returned EmitClosed value, never a panic.
        let (tx, rx) = sync_channel::<Event>(1);
        let sink = EventSink { tx };
        drop(rx);
        assert_eq!(sink.emit(Event::RunEnd), Err(EmitClosed));
    }

    #[test]
    fn many_events_exercise_bounded_channel_backpressure() {
        // More events than the channel bound: the kernel blocks on send while the edge drains, so
        // backpressure is exercised at the edge. All events still arrive in emit order.
        // 4x the channel bound, as a u16 literal so the kernel blocks on `send` repeatedly.
        const N: u16 = 256;
        const _: () = assert!(N as usize == EVENT_CHANNEL_BOUND * 4);
        let bytes = run_to_bytes(move |sink| {
            for civ in 0..N {
                sink.emit(Event::PromotionDeferred { civ }).unwrap();
            }
            Ok(())
        });
        let parsed = lines(&bytes);
        let n = N as usize;
        assert_eq!(parsed.len(), 1 + n + 1, "header + n events + terminal");
        // Order preserved: the civ ids appear in the exact emit order.
        for civ in 0..N {
            assert_eq!(parsed[1 + civ as usize]["civ"], u64::from(civ));
        }
    }
}
