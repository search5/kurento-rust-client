// AUTO-GENERATED from filters.kmd.json — do not edit manually
#[allow(unused_imports)]
use serde_json::Value;

use crate::client::KurentoClient;
use crate::error::KurentoResult;
#[allow(unused_imports)]
use super::*;

/// A generic filter that allows injecting a single GStreamer element.
///
///   The current implementation of GStreamerFilter only allows single elements to
///   be injected; one cannot indicate more than one at the same time; use several
///   GStreamerFilters if you need to inject more than one element into the
///   pipeline.
///
///   Note that usage of some popular GStreamer elements requires installation of
///   additional packages. For example, overlay elements such as
///   *timeoverlay* or *textoverlay* require installation of the
///   **gstreamer1.0-x** package, which will also install the
///   *Pango* rendering library.
pub struct GStreamerFilter {
    client: KurentoClient,
    object_id: String,
}

impl GStreamerFilter {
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

    /// Create a **GStreamerFilter**.
    pub async fn create(
        client: &KurentoClient,
        media_pipeline: &str,
        command: &str,
        filter_type: Option<FilterType>,
    ) -> KurentoResult<Self> {
        let mut params = serde_json::Map::new();
        params.insert("mediaPipeline".into(), serde_json::Value::String(media_pipeline.to_string()));
        params.insert("command".into(), serde_json::Value::String(command.to_string()));
        if let Some(ref v) = filter_type {
            params.insert("filterType".into(), serde_json::to_value(v).unwrap());
        }
        let object_id = client.create("GStreamerFilter", params).await?;
        Ok(Self::new(client.clone(), object_id))
    }

    /// String used to instantiate the GStreamer element, as in gst-launch (https://gstreamer.freedesktop.org/documentation/tools/gst-launch.html).
    pub async fn get_command(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getCommand", serde_json::Map::new()).await
    }

    /// Provide a value to one of the GStreamer element's properties.
    pub async fn set_element_property(
        &self,
        property_name: &str,
        property_value: &str,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        params.insert("propertyName".into(), serde_json::Value::String(property_name.to_string()));
        params.insert("propertyValue".into(), serde_json::Value::String(property_value.to_string()));
        self.client.invoke(&self.object_id, "setElementProperty", params).await
    }
}
