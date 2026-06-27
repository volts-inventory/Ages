//! The `/ws` WebSocket handler: on connect, send the one-shot cell geometry, then stream the live
//! kernel feed line-by-line until the run ends or the browser disconnects.
//!
//! The handler splits the socket into a send half and a receive half so it can `select!` between
//! "forward the next feed line" and "the client closed / sent a control message". On disconnect it
//! sets the run's stop flag and drops the receiver, so the kernel thread unwinds promptly instead of
//! computing an unobserved world to completion.

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::Query;
use axum::response::Response;
use futures_util::{SinkExt, StreamExt};

use crate::feed::{geometry_envelope, spawn_live_run, Envelope, StreamParams, FEED_CHANNEL_BOUND};

/// The `/ws` route: upgrade to a WebSocket and stream the run described by the query params
/// (`?seed=&cells=&years=&realistic=`).
pub async fn ws_handler(ws: WebSocketUpgrade, Query(params): Query<StreamParams>) -> Response {
    ws.on_upgrade(move |socket| stream_run(socket, params))
}

/// Serialize an envelope to a WebSocket text frame (a serialization failure is impossible for these
/// plain structs, but stay total: drop the frame rather than panic).
fn envelope_frame(env: &Envelope) -> Option<Message> {
    serde_json::to_string(env).ok().map(Message::Text)
}

/// Drive one live run over an upgraded socket.
async fn stream_run(socket: WebSocket, params: StreamParams) {
    let header = params.header();
    let cap = params.years;

    let (mut sender, mut receiver) = socket.split();

    // 1. The one-shot geometry envelope LEADS, before any feed line, so the browser can place cells
    //    on the map as soon as the first keyframe arrives.
    if let Some(frame) = envelope_frame(&geometry_envelope(&header)) {
        if sender.send(frame).await.is_err() {
            return;
        }
    }

    // 2. Spawn the kernel; it forwards each complete NDJSON line into `rx`.
    let (tx, mut rx) = tokio::sync::mpsc::channel::<String>(FEED_CHANNEL_BOUND);
    let run = spawn_live_run(header, cap, tx);

    // 3. Pump feed lines to the client until the kernel finishes or the client goes away.
    loop {
        tokio::select! {
            line = rx.recv() => {
                match line {
                    Some(l) => {
                        if sender.send(Message::Text(l)).await.is_err() {
                            break; // client gone
                        }
                    }
                    None => break, // kernel thread finished (channel closed)
                }
            }
            incoming = receiver.next() => {
                match incoming {
                    // The client closed, errored, or the stream ended → stop streaming.
                    Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                    // Other client frames (ping/pong/text) are ignored for now — the run is driven by
                    // the query params, and display pacing is a pure client-side concern.
                    Some(Ok(_)) => {}
                }
            }
        }
    }

    // 4. Teardown: request a clean stop, drop the receiver (releases a kernel blocked on a full
    //    channel), join the thread, then send a transport-level stream-end marker (best-effort).
    run.request_stop();
    drop(rx);
    // Joining is blocking; hop to a blocking thread so we never stall the async runtime.
    let _ = tokio::task::spawn_blocking(move || run.join()).await;
    if let Some(frame) = envelope_frame(&Envelope::StreamEnd) {
        let _ = sender.send(frame).await;
    }
    let _ = sender.close().await;
}
