// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Statistics related to the media stream.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RTCMediaStreamStats {
    /// Stream identifier.
    #[serde(rename = "streamIdentifier")]
    pub stream_identifier: String,
    /// This is the id of the stats object, not the track.id.
    #[serde(rename = "trackIds")]
    pub track_ids: Vec<String>,
}
