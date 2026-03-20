// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Event fired when an incoming media begins and codec transcoding is either required or not.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaTranscodingStateChangedEvent {
    /// Current transcoding state; either enabled or disabled.
    pub state: MediaTranscodingState,
    /// Name of the GStreamer bin which is processing the media.
    #[serde(rename = "binName")]
    pub bin_name: String,
    /// Type of media that is being processed; either audio or video.
    #[serde(rename = "mediaType")]
    pub media_type: MediaType,
}
