//! Events example: subscribe to ICE and connection state events.
//!
//! Demonstrates how to use the event subscription API to monitor the
//! lifecycle of a WebRTC connection. Events covered:
//!
//! - **IceCandidateFound**: a new ICE candidate was discovered locally.
//!   In a real application, each candidate must be forwarded to the remote
//!   peer via the signaling channel.
//!
//! - **IceGatheringDone**: all local ICE candidates have been discovered.
//!
//! - **IceComponentStateChanged**: the ICE connectivity state changed
//!   (DISCONNECTED, GATHERING, CONNECTING, CONNECTED, READY, FAILED).
//!
//! - **NewCandidatePairSelected**: a new ICE candidate pair was chosen for
//!   the media connection.
//!
//! - **MediaFlowInStateChanged**: media is (or is not) flowing into the
//!   endpoint from the pipeline.
//!
//! # Topology
//!
//! ```text
//! Browser  <---->  WebRtcEndpoint  (loopback)
//!                  ^ subscribed events
//! ```
//!
//! # Running
//!
//! ```bash
//! cargo run --example events
//! ```

use kurento_client::client::KurentoClient;
use kurento_client::core::MediaPipeline;
use kurento_client::elements::WebRtcEndpoint;
use serde_json::json;

const KMS_URL: &str = "ws://localhost:8888/kurento";

/// Simulated SDP offer.
const BROWSER_SDP_OFFER: &str = "\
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

    let pipeline = MediaPipeline::create(&client).await?;
    let webrtc = WebRtcEndpoint::create(
        &client,
        pipeline.id(),
        None, None, None, None, None,
    )
    .await?;
    println!("Created WebRtcEndpoint: {}", webrtc.id());

    // Connect to itself for loopback.
    let mut params = serde_json::Map::new();
    params.insert("sink".into(), json!(webrtc.id()));
    client.invoke(webrtc.id(), "connect", params).await?;

    // -----------------------------------------------------------------------
    // Subscribe to events BEFORE starting ICE gathering.
    // This ensures no candidates are missed.
    // -----------------------------------------------------------------------

    // 1. IceCandidateFound — fired for each discovered local candidate.
    //    In production, serialize the candidate and send it to the remote peer.
    let ice_found_sub = webrtc
        .on_ice_candidate_found(|event| {
            // Extract the candidate string from the event data.
            let candidate = event
                .pointer("/data/candidate/candidate")
                .and_then(|v| v.as_str())
                .unwrap_or("<unknown>");
            let sdp_mid = event
                .pointer("/data/candidate/sdpMid")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            println!(
                "  [IceCandidateFound] sdpMid={sdp_mid} candidate={candidate}"
            );
        })
        .await?;
    println!("Subscribed to IceCandidateFound (sub={ice_found_sub})");

    // 2. IceGatheringDone — all candidates discovered.
    let ice_done_sub = webrtc
        .on_ice_gathering_done(|_event| {
            println!("  [IceGatheringDone] All candidates gathered.");
        })
        .await?;
    println!("Subscribed to IceGatheringDone (sub={ice_done_sub})");

    // 3. IceComponentStateChanged — connectivity state transitions.
    let ice_state_sub = webrtc
        .on_ice_component_state_changed(|event| {
            let state = event
                .pointer("/data/state")
                .and_then(|v| v.as_str())
                .unwrap_or("<unknown>");
            let component = event
                .pointer("/data/componentId")
                .and_then(|v| v.as_i64())
                .unwrap_or(-1);
            println!(
                "  [IceComponentStateChanged] component={component} state={state}"
            );
        })
        .await?;
    println!("Subscribed to IceComponentStateChanged (sub={ice_state_sub})");

    // 4. NewCandidatePairSelected — the final candidate pair for the session.
    let pair_sub = webrtc
        .on_new_candidate_pair_selected(|event| {
            let local = event
                .pointer("/data/candidatePair/localCandidate")
                .and_then(|v| v.as_str())
                .unwrap_or("<unknown>");
            let remote = event
                .pointer("/data/candidatePair/remoteCandidate")
                .and_then(|v| v.as_str())
                .unwrap_or("<unknown>");
            println!(
                "  [NewCandidatePairSelected] local={local} remote={remote}"
            );
        })
        .await?;
    println!("Subscribed to NewCandidatePairSelected (sub={pair_sub})");

    // 5. MediaFlowInStateChanged — media flow status (via low-level API).
    //    This event is defined on MediaElement (the parent), so we use
    //    client.subscribe() directly.
    let media_flow_sub = client
        .subscribe(webrtc.id(), "MediaFlowInStateChanged", |event| {
            let state = event
                .pointer("/data/state")
                .and_then(|v| v.as_str())
                .unwrap_or("<unknown>");
            let media_type = event
                .pointer("/data/mediaType")
                .and_then(|v| v.as_str())
                .unwrap_or("<unknown>");
            println!(
                "  [MediaFlowInStateChanged] mediaType={media_type} state={state}"
            );
        })
        .await?;
    println!("Subscribed to MediaFlowInStateChanged (sub={media_flow_sub})");

    // -----------------------------------------------------------------------
    // SDP negotiation and ICE gathering.
    // -----------------------------------------------------------------------
    let _answer = webrtc.process_offer(BROWSER_SDP_OFFER).await?;
    println!("SDP answer generated.");

    webrtc.gather_candidates().await?;
    println!("ICE gathering initiated. Waiting for events...\n");

    // In a real application, this is where you would keep the connection alive.
    // Events fire asynchronously on the recv loop task.
    tokio::time::sleep(std::time::Duration::from_secs(10)).await;

    // -----------------------------------------------------------------------
    // Unsubscribe from events (optional — releasing the pipeline also works).
    // -----------------------------------------------------------------------
    println!("\nUnsubscribing from events...");
    client.unsubscribe(webrtc.id(), &ice_found_sub).await?;
    client.unsubscribe(webrtc.id(), &ice_done_sub).await?;
    client.unsubscribe(webrtc.id(), &ice_state_sub).await?;
    client.unsubscribe(webrtc.id(), &pair_sub).await?;
    client.unsubscribe(webrtc.id(), &media_flow_sub).await?;
    println!("All subscriptions removed.");

    // -----------------------------------------------------------------------
    // Cleanup.
    // -----------------------------------------------------------------------
    pipeline.release().await?;
    client.close().await;
    println!("Done.");

    Ok(())
}
