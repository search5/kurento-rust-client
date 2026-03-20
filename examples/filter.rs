//! Filter example: insert a GStreamerFilter between two WebRtcEndpoints.
//!
//! This demonstrates how to apply real-time video processing using an
//! arbitrary GStreamer element. The example uses `clockoverlay`, which
//! renders a timestamp on top of the video feed.
//!
//! # Topology
//!
//! ```text
//! Browser A  <---->  WebRtcEndpoint A
//!                         |
//!                         v
//!                   GStreamerFilter (clockoverlay)
//!                         |
//!                         v
//!                    WebRtcEndpoint B  <---->  Browser B
//! ```
//!
//! Browser A sends video, it passes through the clock overlay filter, and
//! Browser B receives the processed video with the timestamp burned in.
//!
//! # Running
//!
//! ```bash
//! # Ensure the gstreamer1.0-x package is installed on the KMS host
//! # for overlay elements.
//! cargo run --example filter
//! ```

use kurento_client::client::KurentoClient;
use kurento_client::core::MediaPipeline;
use kurento_client::elements::WebRtcEndpoint;
use kurento_client::filters::GStreamerFilter;
use serde_json::json;

const KMS_URL: &str = "ws://localhost:8888/kurento";

/// Simulated SDP offer from Browser A (sender).
const SENDER_SDP_OFFER: &str = "\
v=0\r\n\
o=sender 0 0 IN IP4 127.0.0.1\r\n\
s=-\r\n\
t=0 0\r\n\
m=video 9 UDP/TLS/RTP/SAVPF 96\r\n\
c=IN IP4 0.0.0.0\r\n\
a=rtpmap:96 VP8/90000\r\n\
a=sendrecv\r\n\
";

/// Simulated SDP offer from Browser B (receiver).
const RECEIVER_SDP_OFFER: &str = "\
v=0\r\n\
o=receiver 0 0 IN IP4 127.0.0.1\r\n\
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
    // 1. Create pipeline.
    // -----------------------------------------------------------------------
    let pipeline = MediaPipeline::create(&client).await?;
    println!("Created pipeline: {}", pipeline.id());

    // -----------------------------------------------------------------------
    // 2. Create the sender (Browser A) endpoint.
    // -----------------------------------------------------------------------
    let sender_ep = WebRtcEndpoint::create(
        &client,
        pipeline.id(),
        None, None, None, None, None,
    )
    .await?;
    println!("Created sender WebRtcEndpoint: {}", sender_ep.id());

    // -----------------------------------------------------------------------
    // 3. Create the GStreamerFilter.
    //    `clockoverlay` renders the current time on top of the video.
    //    The command string follows gst-launch syntax (single element only).
    //    filter_type is None to let KMS infer from the element.
    // -----------------------------------------------------------------------
    let filter = GStreamerFilter::create(
        &client,
        pipeline.id(),
        "clockoverlay font-desc=\"Sans 24\" valignment=top halignment=left",
        None, // filterType
    )
    .await?;
    println!("Created GStreamerFilter: {}", filter.id());

    // -----------------------------------------------------------------------
    // 4. Create the receiver (Browser B) endpoint.
    // -----------------------------------------------------------------------
    let receiver_ep = WebRtcEndpoint::create(
        &client,
        pipeline.id(),
        None, None, None, None, None,
    )
    .await?;
    println!("Created receiver WebRtcEndpoint: {}", receiver_ep.id());

    // -----------------------------------------------------------------------
    // 5. Build the pipeline chain: sender -> filter -> receiver.
    // -----------------------------------------------------------------------

    // sender -> filter
    let mut params = serde_json::Map::new();
    params.insert("sink".into(), json!(filter.id()));
    client.invoke(sender_ep.id(), "connect", params).await?;
    println!("Connected: sender -> GStreamerFilter");

    // filter -> receiver
    let mut params = serde_json::Map::new();
    params.insert("sink".into(), json!(receiver_ep.id()));
    client.invoke(filter.id(), "connect", params).await?;
    println!("Connected: GStreamerFilter -> receiver");

    // -----------------------------------------------------------------------
    // 6. SDP negotiation for both browser endpoints.
    // -----------------------------------------------------------------------
    let sender_answer = sender_ep.process_offer(SENDER_SDP_OFFER).await?;
    println!(
        "Sender SDP answer: {} bytes",
        sender_answer.as_str().unwrap_or("").len()
    );

    let receiver_answer = receiver_ep.process_offer(RECEIVER_SDP_OFFER).await?;
    println!(
        "Receiver SDP answer: {} bytes",
        receiver_answer.as_str().unwrap_or("").len()
    );

    // -----------------------------------------------------------------------
    // 7. Start ICE gathering on both endpoints.
    // -----------------------------------------------------------------------
    sender_ep.gather_candidates().await?;
    receiver_ep.gather_candidates().await?;
    println!("ICE gathering started on both endpoints.");

    // -----------------------------------------------------------------------
    // 8. Optionally update a filter property at runtime.
    //    For example, change the overlay text format.
    // -----------------------------------------------------------------------
    filter
        .set_element_property("time-format", "%H:%M:%S")
        .await?;
    println!("Updated clockoverlay time-format property.");

    println!("\nFilter pipeline is ready.");
    println!("Cleaning up...");

    // -----------------------------------------------------------------------
    // 9. Cleanup.
    // -----------------------------------------------------------------------
    pipeline.release().await?;
    client.close().await;
    println!("Done.");

    Ok(())
}
