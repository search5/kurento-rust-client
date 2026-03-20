// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Statistics that represents the measurement metrics for the outgoing media stream.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RTCOutboundRTPStreamStats {
    /// Total number of RTP packets sent for this SSRC.
    #[serde(rename = "packetsSent")]
    pub packets_sent: i64,
    /// Total number of bytes sent for this SSRC.
    #[serde(rename = "bytesSent")]
    pub bytes_sent: i64,
    /// Presently configured bitrate target of this SSRC, in bits per second.
    #[serde(rename = "targetBitrate")]
    pub target_bitrate: f64,
    /// Estimated round trip time (seconds) for this SSRC based on the RTCP timestamp.
    #[serde(rename = "roundTripTime")]
    pub round_trip_time: f64,
}
