// AUTO-GENERATED from elements.kmd.json — do not edit manually
#[allow(unused_imports)]
use serde_json::Value;

use crate::client::KurentoClient;
use crate::error::KurentoResult;
#[allow(unused_imports)]
use super::*;

/// A **Hub** that mixes the `MediaType.AUDIO` stream of its connected sources and constructs a grid with the `MediaType.VIDEO` streams of its connected sources into its sink
pub struct Composite {
    client: KurentoClient,
    object_id: String,
}

impl Composite {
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

    /// Create for the given pipeline
    pub async fn create(
        client: &KurentoClient,
        media_pipeline: &str,
        width: Option<i32>,
        height: Option<i32>,
        framerate: Option<i32>,
    ) -> KurentoResult<Self> {
        let mut params = serde_json::Map::new();
        params.insert("mediaPipeline".into(), serde_json::Value::String(media_pipeline.to_string()));
        if let Some(ref v) = width {
            params.insert("width".into(), serde_json::to_value(v).unwrap());
        }
        if let Some(ref v) = height {
            params.insert("height".into(), serde_json::to_value(v).unwrap());
        }
        if let Some(ref v) = framerate {
            params.insert("framerate".into(), serde_json::to_value(v).unwrap());
        }
        let object_id = client.create("Composite", params).await?;
        Ok(Self::new(client.clone(), object_id))
    }
}
