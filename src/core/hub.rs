// AUTO-GENERATED from core.kmd.json — do not edit manually
#[allow(unused_imports)]
use serde_json::Value;

use crate::client::KurentoClient;
use crate::error::KurentoResult;
#[allow(unused_imports)]
use super::*;

/// A Hub is a routing **MediaObject**.
/// It connects several **endpoints ** together
pub struct Hub {
    client: KurentoClient,
    object_id: String,
}

impl Hub {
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

    /// Returns a string in dot (graphviz) format that represents the gstreamer elements inside the pipeline
    pub async fn get_gstreamer_dot(
        &self,
        details: Option<GstreamerDotDetails>,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        if let Some(ref v) = details {
            params.insert("details".into(), serde_json::to_value(v).unwrap());
        }
        self.client.invoke(&self.object_id, "getGstreamerDot", params).await
    }

    /// If GST_DEBUG_DUMP_DOT_DIR  environment variable is defined dumps in that directoy a file with the GStreamer dot of the Hub.
    ///
    ///
    /// The element can be queried for certain type of data:
    ///
    /// - SHOW_ALL: default value
    /// - SHOW_CAPS_DETAILS
    /// - SHOW_FULL_PARAMS
    /// - SHOW_MEDIA_TYPE
    /// - SHOW_NON_DEFAULT_PARAMS
    /// - SHOW_STATES
    /// - SHOW_VERBOSE
    pub async fn dump_gstreamer_dot(
        &self,
        details: Option<GstreamerDotDetails>,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        if let Some(ref v) = details {
            params.insert("details".into(), serde_json::to_value(v).unwrap());
        }
        self.client.invoke(&self.object_id, "dumpGstreamerDot", params).await
    }
}
