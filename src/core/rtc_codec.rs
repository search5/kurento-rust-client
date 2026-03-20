// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// RTC codec statistics
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RTCCodec {
    /// Payload type as used in RTP encoding.
    #[serde(rename = "payloadType")]
    pub payload_type: i64,
    /// e.g., video/vp8 or equivalent.
    pub codec: String,
    /// Represents the media sampling rate.
    #[serde(rename = "clockRate")]
    pub clock_rate: i64,
    /// Use 2 for stereo, missing for most other cases.
    pub channels: i64,
    /// From the SDP description line.
    pub parameters: String,
}
