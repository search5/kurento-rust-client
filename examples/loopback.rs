//! WebRTC loopback example: a single WebRtcEndpoint connected to itself.
//!
//! Media sent by the remote peer is looped back so the peer sees (and hears)
//! its own stream. This is the classic "mirror" test for verifying that
//! end-to-end WebRTC connectivity through KMS works correctly.
//!
//! # Topology
//!
//! ```text
//! Browser  <------>  WebRtcEndpoint
//!                      |       ^
//!                      +-------+
//!                     (loopback)
//! ```
//!
//! # Running
//!
//! ```bash
//! cargo run --example loopback
//! ```

use kurento_client::client::KurentoClient;
use kurento_client::core::MediaPipeline;
use kurento_client::elements::WebRtcEndpoint;
use serde_json::json;

const KMS_URL: &str = "ws://localhost:8888/kurento";

/// A fake SDP offer that a browser would normally generate.
/// In production, this comes from the remote peer via your signaling server.
const FAKE_SDP_OFFER: &str = "\
v=0\r\n\
o=- 0 0 IN IP4 127.0.0.1\r\n\
s=-\r\n\
t=0 0\r\n\
m=video 9 UDP/TLS/RTP/SAVPF 96\r\n\
c=IN IP4 0.0.0.0\r\n\
a=rtpmap:96 VP8/90000\r\n\
a=sendrecv\r\n\
";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Connecting to KMS at {KMS_URL} ...");
    let client = KurentoClient::connect(KMS_URL).await?;

    // Create pipeline and endpoint.
    let pipeline = MediaPipeline::create(&client).await?;
    let webrtc = WebRtcEndpoint::create(
        &client,
        pipeline.id(),
        None, None, None, None, None,
    )
    .await?;
    println!("Created WebRtcEndpoint: {}", webrtc.id());

    // -----------------------------------------------------------------------
    // Connect the endpoint to itself (loopback).
    // MediaElement::connect(sink) is inherited but not directly on the typed
    // wrapper, so we use the low-level client.invoke() API.
    // -----------------------------------------------------------------------
    let mut connect_params = serde_json::Map::new();
    connect_params.insert("sink".into(), json!(webrtc.id()));
    client
        .invoke(webrtc.id(), "connect", connect_params)
        .await?;
    println!("Connected endpoint to itself (loopback).");

    // -----------------------------------------------------------------------
    // SDP negotiation: browser acts as offerer, KMS as answerer.
    // In a real app, the offer arrives from the browser via signaling.
    // -----------------------------------------------------------------------
    let answer = webrtc.process_offer(FAKE_SDP_OFFER).await?;
    println!("Processed SDP offer, generated answer.");
    if let Some(sdp) = answer.as_str() {
        for line in sdp.lines().take(5) {
            println!("  {line}");
        }
        println!("  ...");
    }

    // -----------------------------------------------------------------------
    // Start ICE candidate gathering.
    // In a real application, you would subscribe to IceCandidateFound events
    // *before* calling gather_candidates(), and forward each candidate to the
    // remote peer via signaling. See the `events` example for details.
    // -----------------------------------------------------------------------
    webrtc.gather_candidates().await?;
    println!("ICE candidate gathering started.");

    // In a real application the program would keep running to serve media.
    // Here we just demonstrate the setup, then clean up.
    println!("\nLoopback pipeline is ready. Press Ctrl+C in a real app.");
    println!("Cleaning up...");

    // Cleanup: releasing the pipeline releases all child elements.
    pipeline.release().await?;
    client.close().await;
    println!("Done.");

    Ok(())
}
