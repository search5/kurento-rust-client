// AUTO-GENERATED from elements.kmd.json — do not edit manually
#[allow(unused_imports)]
use serde_json::Value;

use crate::client::KurentoClient;
use crate::error::KurentoResult;
#[allow(unused_imports)]
use super::*;

/// A **Hub** that allows routing between arbitrary port pairs
pub struct Dispatcher {
    client: KurentoClient,
    object_id: String,
}

impl Dispatcher {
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

    /// Create a **Dispatcher** belonging to the given pipeline.
    pub async fn create(
        client: &KurentoClient,
        media_pipeline: &str,
    ) -> KurentoResult<Self> {
        let mut params = serde_json::Map::new();
        params.insert("mediaPipeline".into(), serde_json::Value::String(media_pipeline.to_string()));
        let object_id = client.create("Dispatcher", params).await?;
        Ok(Self::new(client.clone(), object_id))
    }

    /// Connects each corresponding **MediaType** of the given source port with the sink port.
    pub async fn connect(
        &self,
        source: &str,
        sink: &str,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        params.insert("source".into(), serde_json::Value::String(source.to_string()));
        params.insert("sink".into(), serde_json::Value::String(sink.to_string()));
        self.client.invoke(&self.object_id, "connect", params).await
    }
}
