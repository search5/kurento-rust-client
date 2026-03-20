//! Recording example: WebRTC stream recorded to a file via RecorderEndpoint.
//!
//! A WebRtcEndpoint receives media from a browser and forwards it to a
//! RecorderEndpoint, which writes the stream to a WebM file on the KMS host.
//!
//! # Topology
//!
//! ```text
//! Browser  <---->  WebRtcEndpoint  ---->  RecorderEndpoint
//!                                           (file:///tmp/recording.webm)
//! ```
//!
//! # Running
//!
//! ```bash
//! cargo run --example recording
//! ```

use kurento_client::client::KurentoClient;
use kurento_client::core::MediaPipeline;
use kurento_client::elements::{MediaProfileSpecType, RecorderEndpoint, WebRtcEndpoint};
use serde_json::json;

const KMS_URL: &str = "ws://localhost:8888/kurento";

/// Destination file URI on the KMS host filesystem.
const RECORDING_URI: &str = "file:///tmp/kurento_recording.webm";

/// Simulated SDP offer from a browser.
const BROWSER_SDP_OFFER: &str = "\
v=0\r\n\
o=- 0 0 IN IP4 127.0.0.1\r\n\
s=-\r\n\
t=0 0\r\n\
m=audio 9 UDP/TLS/RTP/SAVPF 111\r\n\
c=IN IP4 0.0.0.0\r\n\
a=rtpmap:111 opus/48000/2\r\n\
a=sendrecv\r\n\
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
    // 1. Create pipeline.
    // -----------------------------------------------------------------------
    let pipeline = MediaPipeline::create(&client).await?;
    println!("Created pipeline: {}", pipeline.id());

    // -----------------------------------------------------------------------
    // 2. Create WebRtcEndpoint (receives media from the browser).
    // -----------------------------------------------------------------------
    let webrtc = WebRtcEndpoint::create(
        &client,
        pipeline.id(),
        None, None, None, None, None,
    )
    .await?;
    println!("Created WebRtcEndpoint: {}", webrtc.id());

    // -----------------------------------------------------------------------
    // 3. Create RecorderEndpoint.
    //    - uri: where to store the recording.
    //    - media_profile: WEBM for VP8 video + Opus audio.
    //    - stop_on_end_of_stream: automatically stop when the source ends.
    // -----------------------------------------------------------------------
    let recorder = RecorderEndpoint::create(
        &client,
        pipeline.id(),
        RECORDING_URI,
        Some(MediaProfileSpecType::WEBM),  // VP8 + Opus
        Some(true),                         // stop recording on EOS
    )
    .await?;
    println!("Created RecorderEndpoint: {}", recorder.id());
    println!("  Recording to: {RECORDING_URI}");

    // -----------------------------------------------------------------------
    // 4. Connect WebRtcEndpoint -> RecorderEndpoint.
    //    The incoming WebRTC stream will be fed into the recorder.
    // -----------------------------------------------------------------------
    let mut connect_params = serde_json::Map::new();
    connect_params.insert("sink".into(), json!(recorder.id()));
    client
        .invoke(webrtc.id(), "connect", connect_params)
        .await?;
    println!("Connected: WebRtcEndpoint -> RecorderEndpoint");

    // -----------------------------------------------------------------------
    // 5. SDP negotiation: browser sends offer, KMS answers.
    // -----------------------------------------------------------------------
    let answer = webrtc.process_offer(BROWSER_SDP_OFFER).await?;
    println!(
        "SDP answer generated ({} bytes)",
        answer.as_str().unwrap_or("").len()
    );

    // -----------------------------------------------------------------------
    // 6. Start ICE gathering.
    // -----------------------------------------------------------------------
    webrtc.gather_candidates().await?;
    println!("ICE gathering started.");

    // -----------------------------------------------------------------------
    // 7. Start recording.
    //    In a real app, you would wait for MediaFlowInStateChanged to confirm
    //    that media is actually flowing before starting the recorder.
    // -----------------------------------------------------------------------
    recorder.record().await?;
    println!("Recording started.");

    // Simulate recording for a short period.
    println!("Recording for 5 seconds (simulated) ...");
    tokio::time::sleep(std::time::Duration::from_secs(5)).await;

    // -----------------------------------------------------------------------
    // 8. Stop recording gracefully.
    //    stop_and_wait() blocks until all buffered data is flushed to disk.
    // -----------------------------------------------------------------------
    recorder.stop_and_wait().await?;
    println!("Recording stopped. File written to {RECORDING_URI}");

    // -----------------------------------------------------------------------
    // 9. Cleanup.
    // -----------------------------------------------------------------------
    pipeline.release().await?;
    client.close().await;
    println!("Done.");

    Ok(())
}
