// AUTO-GENERATED from core.kmd.json — do not edit manually
#[allow(unused_imports)]
use serde_json::Value;

use crate::client::KurentoClient;
use crate::error::KurentoResult;
#[allow(unused_imports)]
use super::*;

/// This **MediaElement** specifies a connection with a **Hub**
pub struct HubPort {
    client: KurentoClient,
    object_id: String,
}

impl HubPort {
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

    /// Creates a **HubPort** for the given **Hub**
    pub async fn create(
        client: &KurentoClient,
        hub: &str,
    ) -> KurentoResult<Self> {
        let mut params = serde_json::Map::new();
        params.insert("hub".into(), serde_json::Value::String(hub.to_string()));
        let object_id = client.create("HubPort", params).await?;
        Ok(Self::new(client.clone(), object_id))
    }
}
