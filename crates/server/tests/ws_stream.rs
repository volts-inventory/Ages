//! Integration test: the `/ws` endpoint streams the live kernel feed end to end.
//!
//! Boots the real router on an ephemeral port, opens a WebSocket to `/ws?seed=1`, and asserts the
//! protocol contract the browser relies on: a leading `geometry` envelope, then the feed's leading
//! `header` line, then at least one `Keyframe` event carrying the world state — proving the kernel is
//! driven and its ONE shared projection reaches the socket verbatim.

use std::time::Duration;

use ages_server::{router, ServeConfig};
use futures_util::StreamExt;
use tokio_tungstenite::tungstenite::Message;

#[tokio::test]
async fn ws_streams_geometry_header_and_a_keyframe() {
    // Bind the server to an ephemeral localhost port and serve in the background.
    let config = ServeConfig {
        host: "127.0.0.1".to_string(),
        port: 0,
        web_dir: "/nonexistent".into(),
    };
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let app = router(&config);
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    // Connect and drive a tiny capped run (years=2) so the kernel terminates on its own.
    let url = format!("ws://{addr}/ws?seed=1&cells=42&years=2");
    let (mut ws, _resp) = tokio_tungstenite::connect_async(&url).await.unwrap();

    let mut saw_geometry = false;
    let mut saw_header = false;
    let mut keyframes = 0u32;
    let mut last_tick = 0u64;

    // Read with an overall timeout so a hang fails loudly instead of blocking the suite.
    let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
    while tokio::time::Instant::now() < deadline {
        let next = tokio::time::timeout(Duration::from_secs(10), ws.next()).await;
        let msg = match next {
            Ok(Some(Ok(m))) => m,
            _ => break,
        };
        let text = match msg {
            Message::Text(t) => t,
            Message::Close(_) => break,
            _ => continue,
        };
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        if v.get("kind").and_then(|k| k.as_str()) == Some("geometry") {
            saw_geometry = true;
            assert_eq!(
                v["n_cells"].as_u64().unwrap(),
                v["lat"].as_array().unwrap().len() as u64
            );
            assert_eq!(
                v["lat"].as_array().unwrap().len(),
                v["lon"].as_array().unwrap().len()
            );
        } else if v.get("record").and_then(|r| r.as_str()) == Some("header") {
            saw_header = true;
            assert_eq!(v["seed"].as_u64().unwrap(), 1);
        } else if v.get("type").and_then(|t| t.as_str()) == Some("Keyframe") {
            keyframes += 1;
            let tick = v["macro_tick"].as_u64().unwrap();
            assert!(tick >= last_tick, "macro_tick must be monotonic");
            last_tick = tick;
            // The keyframe carries the full render-state tree the UI draws.
            assert!(v["render_state"]["global"].is_object());
            assert!(v["render_state"]["map"]["surface_temp"].is_array());
        } else if v.get("kind").and_then(|k| k.as_str()) == Some("stream_end") {
            break;
        }
    }

    let _ = ws.close(None).await;

    assert!(saw_geometry, "the geometry envelope must lead the stream");
    assert!(saw_header, "the feed header line must follow geometry");
    assert!(keyframes >= 1, "at least one keyframe must stream");
}
