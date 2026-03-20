// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Indicates that an object has been destroyed on the media server
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectDestroyedEvent {
    /// The id of the object that has been destroyed
    #[serde(rename = "objectId")]
    pub object_id: String,
}
