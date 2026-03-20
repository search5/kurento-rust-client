// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Indicates that an element has been disconnected from another
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElementDisconnectedEvent {
    /// sink element in previous connection
    pub sink: String,
    /// Media type of the previous connection
    #[serde(rename = "mediaType")]
    pub media_type: MediaType,
    /// Description of the source media
    #[serde(rename = "sourceMediaDescription")]
    pub source_media_description: String,
    /// Description of the sink media
    #[serde(rename = "sinkMediaDescription")]
    pub sink_media_description: String,
}
