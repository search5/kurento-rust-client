// AUTO-GENERATED from filters.kmd.json — do not edit manually
#[allow(unused_imports)]
use serde_json::Value;

use crate::client::KurentoClient;
use crate::error::KurentoResult;
#[allow(unused_imports)]
use super::*;

/// FaceOverlayFilter interface. This type of **Filter** detects faces in a video feed. The face is then overlaid with an image.
pub struct FaceOverlayFilter {
    client: KurentoClient,
    object_id: String,
}

impl FaceOverlayFilter {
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

    /// FaceOverlayFilter interface. This type of **Filter** detects faces in a video feed. The face is then overlaid with an image.
    pub async fn create(
        client: &KurentoClient,
        media_pipeline: &str,
    ) -> KurentoResult<Self> {
        let mut params = serde_json::Map::new();
        params.insert("mediaPipeline".into(), serde_json::Value::String(media_pipeline.to_string()));
        let object_id = client.create("FaceOverlayFilter", params).await?;
        Ok(Self::new(client.clone(), object_id))
    }

    /// Clear the image to be shown over each detected face. Stops overlaying the faces.
    pub async fn unset_overlayed_image(
        &self,
    ) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "unsetOverlayedImage", serde_json::Map::new()).await
    }

    /// Sets the image to use as overlay on the detected faces.
    pub async fn set_overlayed_image(
        &self,
        uri: &str,
        offset_x_percent: f32,
        offset_y_percent: f32,
        width_percent: f32,
        height_percent: f32,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        params.insert("uri".into(), serde_json::Value::String(uri.to_string()));
        params.insert("offsetXPercent".into(), serde_json::to_value(offset_x_percent).unwrap());
        params.insert("offsetYPercent".into(), serde_json::to_value(offset_y_percent).unwrap());
        params.insert("widthPercent".into(), serde_json::to_value(width_percent).unwrap());
        params.insert("heightPercent".into(), serde_json::to_value(height_percent).unwrap());
        self.client.invoke(&self.object_id, "setOverlayedImage", params).await
    }
}
