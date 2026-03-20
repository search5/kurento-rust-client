// AUTO-GENERATED from elements.kmd.json — do not edit manually
#[allow(unused_imports)]
use serde_json::Value;

use crate::client::KurentoClient;
use crate::error::KurentoResult;
#[allow(unused_imports)]
use super::*;

/// A **Hub** that sends a given source to all the connected sinks
pub struct DispatcherOneToMany {
    client: KurentoClient,
    object_id: String,
}

impl DispatcherOneToMany {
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

    /// Create a **DispatcherOneToMany** belonging to the given pipeline.
    pub async fn create(
        client: &KurentoClient,
        media_pipeline: &str,
    ) -> KurentoResult<Self> {
        let mut params = serde_json::Map::new();
        params.insert("mediaPipeline".into(), serde_json::Value::String(media_pipeline.to_string()));
        let object_id = client.create("DispatcherOneToMany", params).await?;
        Ok(Self::new(client.clone(), object_id))
    }

    /// Sets the source port that will be connected to the sinks of every **HubPort** of the dispatcher
    pub async fn set_source(
        &self,
        source: &str,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        params.insert("source".into(), serde_json::Value::String(source.to_string()));
        self.client.invoke(&self.object_id, "setSource", params).await
    }

    /// Remove the source port and stop the media pipeline.
    pub async fn remove_source(
        &self,
    ) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "removeSource", serde_json::Map::new()).await
    }
}
