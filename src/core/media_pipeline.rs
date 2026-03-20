// AUTO-GENERATED from core.kmd.json — do not edit manually
#[allow(unused_imports)]
use serde_json::Value;

use crate::client::KurentoClient;
use crate::error::KurentoResult;
#[allow(unused_imports)]
use super::*;

/// A pipeline is a container for a collection of **MediaElements**.
/// It offers the methods needed to control the creation and connection of elements inside a certain pipeline.
pub struct MediaPipeline {
    client: KurentoClient,
    object_id: String,
}

impl MediaPipeline {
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

    /// Create a **MediaPipeline**
    pub async fn create(
        client: &KurentoClient,
    ) -> KurentoResult<Self> {
        let mut params = serde_json::Map::new();
        let object_id = client.create("MediaPipeline", params).await?;
        Ok(Self::new(client.clone(), object_id))
    }

    /// If statistics about pipeline latency are enabled for all mediaElements
    pub async fn get_latency_stats(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getLatencyStats", serde_json::Map::new()).await
    }

    pub async fn set_latency_stats(&self, value: Value) -> KurentoResult<()> {
        let mut params = serde_json::Map::new();
        params.insert("latencyStats".into(), value);
        self.client.invoke(&self.object_id, "setLatencyStats", params).await?;
        Ok(())
    }

    /// Returns a string in dot (graphviz) format that represents the gstreamer elements inside the pipeline
    pub async fn get_gstreamer_dot(
        &self,
        details: Option<GstreamerDotDetails>,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        if let Some(ref v) = details {
            params.insert("details".into(), serde_json::to_value(v).unwrap());
        }
        self.client.invoke(&self.object_id, "getGstreamerDot", params).await
    }

    /// If GST_DEBUG_DUMP_DOT_DIR  environment variable is defined dumps in that directoy a file with the GStreamer dot of the pipeline
    pub async fn dump_gstreamer_dot(
        &self,
        details: Option<GstreamerDotDetails>,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        if let Some(ref v) = details {
            params.insert("details".into(), serde_json::to_value(v).unwrap());
        }
        self.client.invoke(&self.object_id, "dumpGstreamerDot", params).await
    }
}
