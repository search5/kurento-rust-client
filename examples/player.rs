//! Player example: stream a media file to a browser via PlayerEndpoint + WebRTC.
//!
//! A PlayerEndpoint reads from a URI (file, HTTP, or RTSP) and feeds the
//! media into a WebRtcEndpoint, which delivers it to the remote browser.
//!
//! # Topology
//!
//! ```text
//! Media File  ---->  PlayerEndpoint  ---->  WebRtcEndpoint  <---->  Browser
//! ```
//!
//! # Running
//!
//! ```bash
//! cargo run --example player
//! ```

use kurento_client::client::KurentoClient;
use kurento_client::core::MediaPipeline;
use kurento_client::elements::{PlayerEndpoint, WebRtcEndpoint};
use serde_json::json;

const KMS_URL: &str = "ws://localhost:8888/kurento";

/// Source media URI. This file ships with Kurento's Docker image by default.
/// Replace with any accessible file://, http://, or rtsp:// URI.
const MEDIA_URI: &str =
    "https://raw.githubusercontent.com/niccokunzmann/open-media/master/sample.webm";

/// Simulated SDP offer from the receiving browser.
const BROWSER_SDP_OFFER: &str = "\
v=0\r\n\
o=- 0 0 IN IP4 127.0.0.1\r\n\
s=-\r\n\
t=0 0\r\n\
m=video 9 UDP/TLS/RTP/SAVPF 96\r\n\
c=IN IP4 0.0.0.0\r\n\
a=rtpmap:96 VP8/90000\r\n\
a=recvonly\r\n\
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
    // 2. Create PlayerEndpoint.
    //    - uri: the media source.
    //    - use_encoded_media: None (let KMS decide).
    //    - network_cache: None (use default buffering).
    // -----------------------------------------------------------------------
    let player = PlayerEndpoint::create(
        &client,
        pipeline.id(),
        MEDIA_URI,
        None, // useEncodedMedia
        None, // networkCache
    )
    .await?;
    println!("Created PlayerEndpoint: {}", player.id());
    println!("  Source: {MEDIA_URI}");

    // -----------------------------------------------------------------------
    // 3. Create WebRtcEndpoint (sends media to the browser).
    // -----------------------------------------------------------------------
    let webrtc = WebRtcEndpoint::create(
        &client,
        pipeline.id(),
        None, None, None, None, None,
    )
    .await?;
    println!("Created WebRtcEndpoint: {}", webrtc.id());

    // -----------------------------------------------------------------------
    // 4. Connect PlayerEndpoint -> WebRtcEndpoint.
    //    Media read from the source file will be sent to the browser.
    // -----------------------------------------------------------------------
    let mut connect_params = serde_json::Map::new();
    connect_params.insert("sink".into(), json!(webrtc.id()));
    client
        .invoke(player.id(), "connect", connect_params)
        .await?;
    println!("Connected: PlayerEndpoint -> WebRtcEndpoint");

    // -----------------------------------------------------------------------
    // 5. Subscribe to EndOfStream on the player.
    //    This fires when the entire file has been played.
    // -----------------------------------------------------------------------
    player
        .on_end_of_stream(|event| {
            println!("Event: EndOfStream received: {event}");
        })
        .await?;
    println!("Subscribed to EndOfStream event.");

    // -----------------------------------------------------------------------
    // 6. SDP negotiation.
    // -----------------------------------------------------------------------
    let answer = webrtc.process_offer(BROWSER_SDP_OFFER).await?;
    println!(
        "SDP answer generated ({} bytes)",
        answer.as_str().unwrap_or("").len()
    );

    // -----------------------------------------------------------------------
    // 7. Start ICE gathering.
    // -----------------------------------------------------------------------
    webrtc.gather_candidates().await?;
    println!("ICE gathering started.");

    // -----------------------------------------------------------------------
    // 8. Start playback.
    //    Media begins flowing from the source through the pipeline.
    // -----------------------------------------------------------------------
    player.play().await?;
    println!("Playback started.");

    // Let it play for a while. In a real app, you keep the pipeline alive
    // until the EndOfStream event fires or the user stops playback.
    println!("Playing for 10 seconds (simulated) ...");
    tokio::time::sleep(std::time::Duration::from_secs(10)).await;

    // -----------------------------------------------------------------------
    // 9. Cleanup.
    // -----------------------------------------------------------------------
    pipeline.release().await?;
    client.close().await;
    println!("Done.");

    Ok(())
}
