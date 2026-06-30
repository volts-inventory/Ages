//! The `/ws` WebSocket handler: on connect, send the one-shot cell geometry, then stream the live
//! kernel feed line-by-line until the run ends or the browser disconnects.
//!
//! The handler splits the socket into a send half and a receive half so it can `select!` between
//! "forward the next feed line" and "a client control message arrived". Pacing is driven by the
//! kernel's own backpressure: while PAUSED the handler stops draining the feed channel, the bounded
//! channel fills, and the kernel blocks on its next emit — a true pause with no busy-loop and no
//! buffering. `step` releases exactly one more keyframe; `speed` inserts a per-keyframe delay.
//!
//! On disconnect the run's stop flag is set and the kernel thread is joined, so a compute-bound kernel
//! does not run an unobserved world to completion.

use std::time::Duration;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::Query;
use axum::response::Response;
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;

use crate::feed::{geometry_envelope, spawn_live_run, Envelope, StreamParams, FEED_CHANNEL_BOUND};

/// The `/ws` route: upgrade to a WebSocket and stream the run described by the query params
/// (`?seed=&cells=&years=&realistic=`).
pub async fn ws_handler(ws: WebSocketUpgrade, Query(params): Query<StreamParams>) -> Response {
    ws.on_upgrade(move |socket| stream_run(socket, params))
}

/// A pacing command the browser sends as a JSON text frame: `{"cmd":"pause"}`,
/// `{"cmd":"resume"}`, `{"cmd":"step"}`, or `{"cmd":"speed","value":<ms-per-keyframe>}`.
#[derive(Debug, Deserialize)]
struct Command {
    cmd: String,
    #[serde(default)]
    value: Option<f64>,
}

/// The handler's pacing state.
struct Pacing {
    /// While true, the feed channel is not drained (the kernel backpressures to a halt).
    paused: bool,
    /// Number of additional keyframes to release while paused (the `step` budget).
    steps: u64,
    /// Per-keyframe delay during normal play (the `speed` slider), in milliseconds.
    delay_ms: u64,
}

impl Pacing {
    fn new() -> Self {
        Self {
            paused: false,
            steps: 0,
            delay_ms: 0,
        }
    }

    /// Whether the feed channel should be drained right now: playing, or a step is owed.
    fn forwarding(&self) -> bool {
        !self.paused || self.steps > 0
    }

    /// Apply a parsed control command.
    fn apply(&mut self, c: &Command) {
        match c.cmd.as_str() {
            "pause" => self.paused = true,
            "resume" => {
                self.paused = false;
                self.steps = 0;
            }
            "step" => self.steps += 1,
            "speed" => {
                // Clamp to a sane range so a hostile/garbled value can't wedge the stream.
                let ms = c.value.unwrap_or(0.0).clamp(0.0, 5_000.0);
                self.delay_ms = ms as u64;
            }
            _ => {}
        }
    }
}

/// Whether a feed line is a keyframe (the pacing unit). The `EventLine` projection emits the `type`
/// tag first, so a keyframe line begins with this exact prefix (a cheap, allocation-free check).
fn is_keyframe(line: &str) -> bool {
    line.starts_with("{\"type\":\"Keyframe\"")
}

/// Serialize an envelope to a WebSocket text frame (impossible to fail for these plain structs; stay
/// total by dropping the frame rather than panicking).
fn envelope_frame(env: &Envelope) -> Option<Message> {
    serde_json::to_string(env).ok().map(Message::Text)
}

/// Drive one live run over an upgraded socket.
async fn stream_run(socket: WebSocket, params: StreamParams) {
    let header = params.header();
    let cap = params.years;

    let (mut sender, mut receiver) = socket.split();

    // 1. The one-shot geometry envelope LEADS, before any feed line.
    if let Some(frame) = envelope_frame(&geometry_envelope(&header)) {
        if sender.send(frame).await.is_err() {
            return;
        }
    }

    // 2. Spawn the kernel; it forwards each complete NDJSON line into `rx`.
    let (tx, mut rx) = tokio::sync::mpsc::channel::<String>(FEED_CHANNEL_BOUND);
    let run = spawn_live_run(header, cap, tx);
    let mut pacing = Pacing::new();

    // 3. Pump feed lines to the client, honoring pause/step/speed, until the kernel finishes or the
    //    client goes away. The forward branch is GUARDED by `pacing.forwarding()`: while paused with
    //    no step owed, we never poll `rx`, so the kernel backpressures to a clean halt.
    loop {
        tokio::select! {
            line = rx.recv(), if pacing.forwarding() => {
                match line {
                    Some(l) => {
                        let keyframe = is_keyframe(&l);
                        if sender.send(Message::Text(l)).await.is_err() {
                            break; // client gone
                        }
                        if keyframe {
                            // A keyframe consumes a step budget (so `step` advances exactly one), and
                            // paces the next during normal play (the `speed` delay).
                            if pacing.steps > 0 {
                                pacing.steps -= 1;
                            } else if pacing.delay_ms > 0 {
                                tokio::time::sleep(Duration::from_millis(pacing.delay_ms)).await;
                            }
                        }
                    }
                    None => break, // kernel thread finished (channel closed)
                }
            }
            incoming = receiver.next() => {
                match incoming {
                    Some(Ok(Message::Text(t))) => {
                        if let Ok(cmd) = serde_json::from_str::<Command>(&t) {
                            pacing.apply(&cmd);
                        }
                    }
                    // The client closed, errored, or the stream ended → stop streaming.
                    Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                    // Ping/pong/binary are ignored.
                    Some(Ok(_)) => {}
                }
            }
        }
    }

    // 4. Teardown: request a clean stop, drop the receiver (releases a kernel blocked on a full
    //    channel), join the thread, then send a transport-level stream-end marker (best-effort).
    run.request_stop();
    drop(rx);
    let _ = tokio::task::spawn_blocking(move || run.join()).await;
    if let Some(frame) = envelope_frame(&Envelope::StreamEnd) {
        let _ = sender.send(frame).await;
    }
    let _ = sender.close().await;
}
