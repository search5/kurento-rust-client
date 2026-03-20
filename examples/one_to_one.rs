//! One-to-one WebRTC call: two WebRtcEndpoints connected bidirectionally.
//!
//! This simulates a video call between two peers (Alice and Bob), both going
//! through Kurento Media Server. Each peer has its own WebRtcEndpoint, and
//! the two endpoints are connected so that media flows in both directions.
//!
//! # Topology
//!
//! ```text
//! Alice (Browser)  <---->  WebRtcEndpoint A
//!                                |     ^
//!                                v     |
//!                          WebRtcEndpoint B  <---->  Bob (Browser)
//! ```
//!
//! # Running
//!
//! ```bash
//! cargo run --example one_to_one
//! ```

use kurento_client::client::KurentoClient;
use kurento_client::core::MediaPipeline;
use kurento_client::elements::WebRtcEndpoint;
use serde_json::json;

const KMS_URL: &str = "ws://localhost:8888/kurento";

/// Simulated SDP offer from Alice's browser.
const ALICE_SDP_OFFER: &str = "\
v=0\r\n\
o=alice 0 0 IN IP4 127.0.0.1\r\n\
s=-\r\n\
t=0 0\r\n\
m=video 9 UDP/TLS/RTP/SAVPF 96\r\n\
c=IN IP4 0.0.0.0\r\n\
a=rtpmap:96 VP8/90000\r\n\
a=sendrecv\r\n\
";

/// Simulated SDP offer from Bob's browser.
const BOB_SDP_OFFER: &str = "\
v=0\r\n\
o=bob 0 0 IN IP4 127.0.0.1\r\n\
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

    // -----------------------------------------------------------------------
    // 1. Create a shared pipeline. Both endpoints live in the same pipeline.
    // -----------------------------------------------------------------------
    let pipeline = MediaPipeline::create(&client).await?;
    println!("Created pipeline: {}", pipeline.id());

    // -----------------------------------------------------------------------
    // 2. Create two WebRtcEndpoints: one for Alice, one for Bob.
    // -----------------------------------------------------------------------
    let alice_ep = WebRtcEndpoint::create(
        &client,
        pipeline.id(),
        None, None, None, None, None,
    )
    .await?;
    println!("Created Alice endpoint: {}", alice_ep.id());

    let bob_ep = WebRtcEndpoint::create(
        &client,
        pipeline.id(),
        None, None, None, None, None,
    )
    .await?;
    println!("Created Bob endpoint:   {}", bob_ep.id());

    // -----------------------------------------------------------------------
    // 3. Connect the endpoints bidirectionally.
    //    Alice -> Bob: Alice's outgoing media reaches Bob.
    //    Bob -> Alice: Bob's outgoing media reaches Alice.
    // -----------------------------------------------------------------------
    let mut params_a2b = serde_json::Map::new();
    params_a2b.insert("sink".into(), json!(bob_ep.id()));
    client
        .invoke(alice_ep.id(), "connect", params_a2b)
        .await?;
    println!("Connected: Alice -> Bob");

    let mut params_b2a = serde_json::Map::new();
    params_b2a.insert("sink".into(), json!(alice_ep.id()));
    client
        .invoke(bob_ep.id(), "connect", params_b2a)
        .await?;
    println!("Connected: Bob -> Alice");

    // -----------------------------------------------------------------------
    // 4. SDP negotiation for both peers (each browser is the offerer).
    // -----------------------------------------------------------------------
    let alice_answer = alice_ep.process_offer(ALICE_SDP_OFFER).await?;
    println!(
        "Alice: SDP answer generated ({} bytes)",
        alice_answer.as_str().unwrap_or("").len()
    );

    let bob_answer = bob_ep.process_offer(BOB_SDP_OFFER).await?;
    println!(
        "Bob:   SDP answer generated ({} bytes)",
        bob_answer.as_str().unwrap_or("").len()
    );

    // -----------------------------------------------------------------------
    // 5. Start ICE gathering on both endpoints.
    // -----------------------------------------------------------------------
    alice_ep.gather_candidates().await?;
    bob_ep.gather_candidates().await?;
    println!("ICE gathering started on both endpoints.");

    // -----------------------------------------------------------------------
    // In a real application:
    // - Subscribe to IceCandidateFound on each endpoint.
    // - Forward discovered candidates to the corresponding browser.
    // - Call add_ice_candidate() when the browser sends its candidates.
    // - The call stays active until one side hangs up.
    // -----------------------------------------------------------------------
    println!("\nOne-to-one call pipeline is ready.");
    println!("Cleaning up...");

    // Releasing the pipeline releases both endpoints automatically.
    pipeline.release().await?;
    client.close().await;
    println!("Done.");

    Ok(())
}
