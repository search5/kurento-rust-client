// AUTO-GENERATED from elements.kmd.json — do not edit manually
#[allow(unused_imports)]
use serde_json::Value;

use crate::client::KurentoClient;
use crate::error::KurentoResult;
#[allow(unused_imports)]
use super::*;

/// A **Hub** that mixes the `MediaType.AUDIO` stream of its connected sources and constructs one output with `MediaType.VIDEO` streams of its connected sources into its sink
pub struct AlphaBlending {
    client: KurentoClient,
    object_id: String,
}

impl AlphaBlending {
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

    /// Create for the given pipeline
    pub async fn create(
        client: &KurentoClient,
        media_pipeline: &str,
    ) -> KurentoResult<Self> {
        let mut params = serde_json::Map::new();
        params.insert("mediaPipeline".into(), serde_json::Value::String(media_pipeline.to_string()));
        let object_id = client.create("AlphaBlending", params).await?;
        Ok(Self::new(client.clone(), object_id))
    }

    /// Sets the source port that will be the master entry to the mixer
    pub async fn set_master(
        &self,
        source: &str,
        z_order: i32,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        params.insert("source".into(), serde_json::Value::String(source.to_string()));
        params.insert("zOrder".into(), serde_json::to_value(z_order).unwrap());
        self.client.invoke(&self.object_id, "setMaster", params).await
    }

    /// Configure the blending mode of one port.
    pub async fn set_port_properties(
        &self,
        relative_x: f32,
        relative_y: f32,
        z_order: i32,
        relative_width: f32,
        relative_height: f32,
        port: &str,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        params.insert("relativeX".into(), serde_json::to_value(relative_x).unwrap());
        params.insert("relativeY".into(), serde_json::to_value(relative_y).unwrap());
        params.insert("zOrder".into(), serde_json::to_value(z_order).unwrap());
        params.insert("relativeWidth".into(), serde_json::to_value(relative_width).unwrap());
        params.insert("relativeHeight".into(), serde_json::to_value(relative_height).unwrap());
        params.insert("port".into(), serde_json::Value::String(port.to_string()));
        self.client.invoke(&self.object_id, "setPortProperties", params).await
    }
}
