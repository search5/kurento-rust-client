// AUTO-GENERATED from core.kmd.json — do not edit manually
#[allow(unused_imports)]
use serde_json::Value;

use crate::client::KurentoClient;
use crate::error::KurentoResult;
#[allow(unused_imports)]
use super::*;

/// Interface for endpoints the require a URI to work.
/// An example of this, would be a **PlayerEndpoint** whose URI property could be used to locate a file to stream.
pub struct UriEndpoint {
    client: KurentoClient,
    object_id: String,
}

impl UriEndpoint {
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

    /// The uri for this endpoint.
    pub async fn get_uri(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getUri", serde_json::Map::new()).await
    }

    /// State of the endpoint
    pub async fn get_state(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getState", serde_json::Map::new()).await
    }

    /// Pauses the feed
    pub async fn pause(
        &self,
    ) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "pause", serde_json::Map::new()).await
    }

    /// Stops the feed
    pub async fn stop(
        &self,
    ) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "stop", serde_json::Map::new()).await
    }

    /// Subscribe to [`UriEndpointStateChanged`] events.
    pub async fn on_uri_endpoint_state_changed(
        &self,
        callback: impl Fn(Value) + Send + Sync + 'static,
    ) -> KurentoResult<String> {
        self.client.subscribe(&self.object_id, "UriEndpointStateChanged", callback).await
    }

    /// Unsubscribe from a previously subscribed event.
    pub async fn unsubscribe(&self, subscription_id: &str) -> KurentoResult<()> {
        self.client.unsubscribe(&self.object_id, subscription_id).await
    }
}
