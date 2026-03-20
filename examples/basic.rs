//! Basic Kurento example: connect, create pipeline, create WebRtcEndpoint,
//! generate an SDP offer, and release all resources.
//!
//! This is the simplest possible interaction with Kurento Media Server,
//! demonstrating the lifecycle of media objects: creation, usage, and cleanup.
//!
//! # Running
//!
//! ```bash
//! # Start Kurento Media Server (e.g. via Docker):
//! # docker run -d --rm -p 8888:8888 kurento/kurento-media-server:7
//!
//! cargo run --example basic
//! ```

use kurento_client::client::KurentoClient;
use kurento_client::core::MediaPipeline;
use kurento_client::elements::WebRtcEndpoint;

/// Default KMS WebSocket URL.
const KMS_URL: &str = "ws://localhost:8888/kurento";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Connecting to KMS at {KMS_URL} ...");
    let client = KurentoClient::connect(KMS_URL).await?;
    println!("Connected.");

    // -----------------------------------------------------------------------
    // 1. Create a MediaPipeline — the container for all media elements.
    // -----------------------------------------------------------------------
    let pipeline = MediaPipeline::create(&client).await?;
    println!("Created pipeline: {}", pipeline.id());

    // -----------------------------------------------------------------------
    // 2. Create a WebRtcEndpoint inside the pipeline.
    //    All optional constructor parameters are set to None.
    // -----------------------------------------------------------------------
    let webrtc = WebRtcEndpoint::create(
        &client,
        pipeline.id(),
        None, // recvonly
        None, // sendonly
        None, // useDataChannels
        None, // certificateKeyType
        None, // qosDscp
    )
    .await?;
    println!("Created WebRtcEndpoint: {}", webrtc.id());

    // -----------------------------------------------------------------------
    // 3. Generate an SDP offer.
    //    In a real application this offer would be sent to a remote WebRTC
    //    peer (e.g. a browser) via a signaling channel.
    // -----------------------------------------------------------------------
    let offer = webrtc.generate_offer(None).await?;
    println!("Generated SDP offer ({} bytes):", offer.as_str().unwrap_or("").len());
    // Print first few lines of the SDP for inspection.
    if let Some(sdp) = offer.as_str() {
        for line in sdp.lines().take(5) {
            println!("  {line}");
        }
        println!("  ...");
    }

    // -----------------------------------------------------------------------
    // 4. Cleanup: release the endpoint and pipeline, then close the client.
    //    Releasing the pipeline automatically releases all child elements,
    //    but we release the endpoint explicitly here for demonstration.
    // -----------------------------------------------------------------------
    webrtc.release().await?;
    println!("Released WebRtcEndpoint.");

    pipeline.release().await?;
    println!("Released pipeline.");

    client.close().await;
    println!("Connection closed. Done.");

    Ok(())
}
