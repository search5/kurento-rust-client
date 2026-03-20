// AUTO-GENERATED from filters.kmd.json — do not edit manually
#[allow(unused_imports)]
use serde_json::Value;

use crate::client::KurentoClient;
use crate::error::KurentoResult;
#[allow(unused_imports)]
use super::*;

/// ImageOverlayFilter interface. This type of **Filter** draws an image in a configured position over a video feed.
pub struct ImageOverlayFilter {
    client: KurentoClient,
    object_id: String,
}

impl ImageOverlayFilter {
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

    /// ImageOverlayFilter interface. This type of **Filter** draws an image in a configured position over a video feed.
    pub async fn create(
        client: &KurentoClient,
        media_pipeline: &str,
    ) -> KurentoResult<Self> {
        let mut params = serde_json::Map::new();
        params.insert("mediaPipeline".into(), serde_json::Value::String(media_pipeline.to_string()));
        let object_id = client.create("ImageOverlayFilter", params).await?;
        Ok(Self::new(client.clone(), object_id))
    }

    /// Remove the image with the given ID.
    pub async fn remove_image(
        &self,
        id: &str,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        params.insert("id".into(), serde_json::Value::String(id.to_string()));
        self.client.invoke(&self.object_id, "removeImage", params).await
    }

    /// Add an image to be used as overlay.
    pub async fn add_image(
        &self,
        id: &str,
        uri: &str,
        offset_x_percent: f32,
        offset_y_percent: f32,
        width_percent: f32,
        height_percent: f32,
        keep_aspect_ratio: bool,
        center: bool,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        params.insert("id".into(), serde_json::Value::String(id.to_string()));
        params.insert("uri".into(), serde_json::Value::String(uri.to_string()));
        params.insert("offsetXPercent".into(), serde_json::to_value(offset_x_percent).unwrap());
        params.insert("offsetYPercent".into(), serde_json::to_value(offset_y_percent).unwrap());
        params.insert("widthPercent".into(), serde_json::to_value(width_percent).unwrap());
        params.insert("heightPercent".into(), serde_json::to_value(height_percent).unwrap());
        params.insert("keepAspectRatio".into(), serde_json::to_value(keep_aspect_ratio).unwrap());
        params.insert("center".into(), serde_json::to_value(center).unwrap());
        self.client.invoke(&self.object_id, "addImage", params).await
    }
}
