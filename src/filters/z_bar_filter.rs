// AUTO-GENERATED from filters.kmd.json — do not edit manually
#[allow(unused_imports)]
use serde_json::Value;

use crate::client::KurentoClient;
use crate::error::KurentoResult;
#[allow(unused_imports)]
use super::*;

/// This filter detects QR codes in a video feed. When a code is found, the filter raises a **CodeFound** event.
pub struct ZBarFilter {
    client: KurentoClient,
    object_id: String,
}

impl ZBarFilter {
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

    /// Builder for the **ZBarFilter**.
    pub async fn create(
        client: &KurentoClient,
        media_pipeline: &str,
    ) -> KurentoResult<Self> {
        let mut params = serde_json::Map::new();
        params.insert("mediaPipeline".into(), serde_json::Value::String(media_pipeline.to_string()));
        let object_id = client.create("ZBarFilter", params).await?;
        Ok(Self::new(client.clone(), object_id))
    }

    /// Subscribe to [`CodeFound`] events.
    pub async fn on_code_found(
        &self,
        callback: impl Fn(Value) + Send + Sync + 'static,
    ) -> KurentoResult<String> {
        self.client.subscribe(&self.object_id, "CodeFound", callback).await
    }

    /// Unsubscribe from a previously subscribed event.
    pub async fn unsubscribe(&self, subscription_id: &str) -> KurentoResult<()> {
        self.client.unsubscribe(&self.object_id, subscription_id).await
    }
}
