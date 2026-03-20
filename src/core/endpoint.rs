// AUTO-GENERATED from core.kmd.json — do not edit manually
#[allow(unused_imports)]
use serde_json::Value;

use crate::client::KurentoClient;
use crate::error::KurentoResult;
#[allow(unused_imports)]
use super::*;

/// Base interface for all end points.
///
///   An Endpoint is a **MediaElement** that allows Kurento to exchange
///   media contents with external systems, supporting different transport protocols
///   and mechanisms, such as RTP, WebRTC, HTTP(s), ``file://`` URLs, etc.
///
///   An ``Endpoint`` may contain both sources and sinks for different media types,
///   to provide bidirectional communication.
pub struct Endpoint {
    client: KurentoClient,
    object_id: String,
}

impl Endpoint {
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
}
