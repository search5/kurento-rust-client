// AUTO-GENERATED from elements.kmd.json — do not edit manually
#[allow(unused_imports)]
use serde_json::Value;

use crate::client::KurentoClient;
use crate::error::KurentoResult;
#[allow(unused_imports)]
use super::*;

/// Retrieves content from external sources.
///
///   PlayerEndpoint will access the given resource, read all available data, and
///   inject it into Kurento. Once this is is done, the injected video or audio will
///   be available for passing through any other Filter or Endpoint to which the
///   PlayerEndpoint gets connected.
///
///   The source can provide either seekable or non-seekable media; this will
///   dictate whether the PlayerEndpoint is able (or not) to seek through the file,
///   for example to jump to any given timestamp.
///
/// The **Source URI** supports these formats:
///
/// - File: A file path that will be read from the local file system. Example:
///
///   - `file:/
///
/// - HTTP: Any file available in an HTTP server. Examples:
///
///   - http(s)://host/path/to/file`
///   - `http(s)://username:password@host:port/path/to/file`
///
/// - RTSP: Typically used to capture a feed from an IP Camera. Examples:
///
///   - `rtsp://host`
///   - `rtsp://username:password@host:port/path/to/file?key=value&key=value`
///
/// - **NOTE: Special characters must be [URL-encoded](https://en.wikipedia.org/wiki/Query_string#URL_encoding) in `username` and `password` fields.**
///
///
///
///
///
///
///
///   Note that
///   **PlayerEndpoint requires read permissions to the source**
///   ; otherwise, the media server won't be able to retrieve any data, and an
///   **Error** will be fired. Make sure your application subscribes to this
///   event, otherwise troubleshooting issues will be difficult.
///
/// The list of valid operations is:
///
/// - **`play`** : Starts streaming media. If invoked after pause, it will resume playback.
/// - **`stop`** : Stops streaming media. If play is invoked afterwards, the file will be streamed from the beginning.
/// - **`pause`** : Pauses media streaming. Play must be invoked in order to resume playback.
/// - **`seek`** : If the source supports seeking to a different time position, then the PlayerEndpoint can:
///
///   - **`setPosition`** : Allows to set the position in the file.
///   - **`getPosition`** : Returns the current position being streamed.
///
///
///
///
///
///
/// ## Events fired
///
/// - **EndOfStreamEvent**: If the file is streamed completely.
pub struct PlayerEndpoint {
    client: KurentoClient,
    object_id: String,
}

impl PlayerEndpoint {
    /// Creates a new wrapper around an existing server object.
    pub fn new(client: KurentoClient, object_id: String) -> Self {
        Self { client, object_id }
    }

    /// Returns the server-side object ID.
    pub fn id(&self) -> &str {
        &self.object_id
    }

    /// Releases this object on the server.
    pub async fn release(&self) -> KurentoResult<()> {
        self.client.release(&self.object_id).await
    }

    /// Create a PlayerEndpoint
    pub async fn create(
        client: &KurentoClient,
        media_pipeline: &str,
        uri: &str,
        use_encoded_media: Option<bool>,
        network_cache: Option<i32>,
    ) -> KurentoResult<Self> {
        let mut params = serde_json::Map::new();
        params.insert("mediaPipeline".into(), serde_json::Value::String(media_pipeline.to_string()));
        params.insert("uri".into(), serde_json::Value::String(uri.to_string()));
        if let Some(ref v) = use_encoded_media {
            params.insert("useEncodedMedia".into(), serde_json::to_value(v).unwrap());
        }
        if let Some(ref v) = network_cache {
            params.insert("networkCache".into(), serde_json::to_value(v).unwrap());
        }
        let object_id = client.create("PlayerEndpoint", params).await?;
        Ok(Self::new(client.clone(), object_id))
    }

    /// Returns info about the source being played
    pub async fn get_video_info(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getVideoInfo", serde_json::Map::new()).await
    }

    /// Returns the GStreamer DOT string for this element's private pipeline
    pub async fn get_element_gstreamer_dot(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getElementGstreamerDot", serde_json::Map::new()).await
    }

    /// Get or set the actual position of the video in ms. .. note:: Setting the position only works for seekable videos
    pub async fn get_position(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getPosition", serde_json::Map::new()).await
    }

    pub async fn set_position(&self, value: Value) -> KurentoResult<()> {
        let mut params = serde_json::Map::new();
        params.insert("position".into(), value);
        self.client.invoke(&self.object_id, "setPosition", params).await?;
        Ok(())
    }

    /// Starts reproducing the media, sending it to the **MediaSource**. If the endpoint
    ///
    ///           has been connected to other endpoints, those will start receiving media.
    pub async fn play(
        &self,
    ) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "play", serde_json::Map::new()).await
    }

    /// Subscribe to [`EndOfStream`] events.
    pub async fn on_end_of_stream(
        &self,
        callback: impl Fn(Value) + Send + Sync + 'static,
    ) -> KurentoResult<String> {
        self.client.subscribe(&self.object_id, "EndOfStream", callback).await
    }

    /// Unsubscribe from a previously subscribed event.
    pub async fn unsubscribe(&self, subscription_id: &str) -> KurentoResult<()> {
        self.client.unsubscribe(&self.object_id, subscription_id).await
    }
}
