// AUTO-GENERATED from elements.kmd.json — do not edit manually
#[allow(unused_imports)]
use serde_json::Value;

use crate::client::KurentoClient;
use crate::error::KurentoResult;
#[allow(unused_imports)]
use super::*;

/// An **HttpPostEndpoint** contains SINK pads for AUDIO and VIDEO, which provide access to an HTTP file upload function
///
///    This type of endpoint provide unidirectional communications. Its MediaSource are accessed through the HTTP POST method.
pub struct HttpPostEndpoint {
    client: KurentoClient,
    object_id: String,
}

impl HttpPostEndpoint {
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

    /// Builder for the **HttpPostEndpoint**.
    pub async fn create(
        client: &KurentoClient,
        media_pipeline: &str,
        disconnection_timeout: Option<i32>,
        use_encoded_media: Option<bool>,
    ) -> KurentoResult<Self> {
        let mut params = serde_json::Map::new();
        params.insert("mediaPipeline".into(), serde_json::Value::String(media_pipeline.to_string()));
        if let Some(ref v) = disconnection_timeout {
            params.insert("disconnectionTimeout".into(), serde_json::to_value(v).unwrap());
        }
        if let Some(ref v) = use_encoded_media {
            params.insert("useEncodedMedia".into(), serde_json::to_value(v).unwrap());
        }
        let object_id = client.create("HttpPostEndpoint", params).await?;
        Ok(Self::new(client.clone(), object_id))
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
