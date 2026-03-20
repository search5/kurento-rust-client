// AUTO-GENERATED from core.kmd.json — do not edit manually
#[allow(unused_imports)]
use serde_json::Value;

use crate::client::KurentoClient;
use crate::error::KurentoResult;
#[allow(unused_imports)]
use super::*;

/// Base interface used to manage capabilities common to all Kurento elements.
///
/// ## Properties
///
/// - **id**: unique identifier assigned to this `MediaObject` at instantiation time. **MediaPipeline** IDs are generated with a GUID followed by suffix `_kurento.MediaPipeline`. **MediaElement** IDs are also a GUID with suffix `_kurento.{ElementType}` and prefixed by parent's ID. *MediaPipeline ID example* `907cac3a-809a-4bbe-a93e-ae7e944c5cae_kurento.MediaPipeline` *MediaElement ID example* `907cac3a-809a-4bbe-a93e-ae7e944c5cae_kurento.MediaPipeline/403da25a-805b-4cf1-8c55-f190588e6c9b_kurento.WebRtcEndpoint`
/// - **name**: free text intended to provide a friendly name for this `MediaObject`. Its default value is the same as the ID.
/// - **tags**: key-value pairs intended for applications to associate metadata to this `MediaObject` instance.
///
///
///
///
///
/// ## Events
///
/// - ****Error****: reports asynchronous error events. It is recommended to always subscribe a listener to this event, as regular error from the pipeline will be notified through it, instead of through an exception when invoking a method.
pub struct MediaObject {
    client: KurentoClient,
    object_id: String,
}

impl MediaObject {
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

    /// **MediaPipeline** to which this `MediaObject` belongs. It returns itself when invoked for a pipeline object.
    pub async fn get_media_pipeline(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getMediaPipeline", serde_json::Map::new()).await
    }

    /// Parent of this `MediaObject`.
    ///
    ///   The parent of a **Hub** or a **MediaElement** is its
    ///   **MediaPipeline**. A **MediaPipeline** has no parent, so this
    ///   property will be null.
    pub async fn get_parent(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getParent", serde_json::Map::new()).await
    }

    /// Unique identifier of this `MediaObject`.
    ///
    ///   It's a synthetic identifier composed by a GUID and
    ///   `MediaObject` type. The ID is prefixed with the parent ID when the
    ///   object has parent: *ID_parent/ID_media-object*.
    pub async fn get_id(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getId", serde_json::Map::new()).await
    }

    /// Children of this `MediaObject`.
    pub async fn get_children(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getChildren", serde_json::Map::new()).await
    }

    /// This `MediaObject`'s name.
    ///
    ///   This is just sugar to simplify developers' life debugging, it is not used
    ///   internally for indexing nor identifying the objects. By default, it's the
    ///   object's ID.
    pub async fn get_name(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getName", serde_json::Map::new()).await
    }

    pub async fn set_name(&self, value: Value) -> KurentoResult<()> {
        let mut params = serde_json::Map::new();
        params.insert("name".into(), value);
        self.client.invoke(&self.object_id, "setName", params).await?;
        Ok(())
    }

    /// Flag activating or deactivating sending the element's tags in fired events.
    pub async fn get_send_tags_in_events(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getSendTagsInEvents", serde_json::Map::new()).await
    }

    pub async fn set_send_tags_in_events(&self, value: Value) -> KurentoResult<()> {
        let mut params = serde_json::Map::new();
        params.insert("sendTagsInEvents".into(), value);
        self.client.invoke(&self.object_id, "setSendTagsInEvents", params).await?;
        Ok(())
    }

    /// `MediaObject` creation time in seconds since Epoch.
    pub async fn get_creation_time(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getCreationTime", serde_json::Map::new()).await
    }

    /// Adds a new tag to this `MediaObject`.
    /// If the tag is already present, it changes the value.
    pub async fn add_tag(
        &self,
        key: &str,
        value: &str,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        params.insert("key".into(), serde_json::Value::String(key.to_string()));
        params.insert("value".into(), serde_json::Value::String(value.to_string()));
        self.client.invoke(&self.object_id, "addTag", params).await
    }

    /// Removes an existing tag.
    /// Exists silently with no error if tag is not defined.
    pub async fn remove_tag(
        &self,
        key: &str,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        params.insert("key".into(), serde_json::Value::String(key.to_string()));
        self.client.invoke(&self.object_id, "removeTag", params).await
    }

    /// Returns the value of given tag, or MEDIA_OBJECT_TAG_KEY_NOT_FOUND if tag is not defined.
    pub async fn get_tag(
        &self,
        key: &str,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        params.insert("key".into(), serde_json::Value::String(key.to_string()));
        self.client.invoke(&self.object_id, "getTag", params).await
    }

    /// Returns all tags attached to this `MediaObject`.
    pub async fn get_tags(
        &self,
    ) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getTags", serde_json::Map::new()).await
    }

    /// Subscribe to [`Error`] events.
    pub async fn on_error(
        &self,
        callback: impl Fn(Value) + Send + Sync + 'static,
    ) -> KurentoResult<String> {
        self.client.subscribe(&self.object_id, "Error", callback).await
    }

    /// Unsubscribe from a previously subscribed event.
    pub async fn unsubscribe(&self, subscription_id: &str) -> KurentoResult<()> {
        self.client.unsubscribe(&self.object_id, subscription_id).await
    }
}
