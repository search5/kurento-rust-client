// AUTO-GENERATED from elements.kmd.json — do not edit manually
#[allow(unused_imports)]
use serde_json::Value;

use crate::client::KurentoClient;
use crate::error::KurentoResult;
#[allow(unused_imports)]
use super::*;

/// Endpoint that enables Kurento to work as an HTTP server, allowing peer HTTP clients to access media.
pub struct HttpEndpoint {
    client: KurentoClient,
    object_id: String,
}

impl HttpEndpoint {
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

    /// Obtains the URL associated to this endpoint
    pub async fn get_url(
        &self,
    ) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getUrl", serde_json::Map::new()).await
    }
}
