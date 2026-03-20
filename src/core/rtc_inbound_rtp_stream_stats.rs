// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Statistics that represents the measurement metrics for the incoming media stream.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RTCInboundRTPStreamStats {
    /// Total number of RTP packets received for this SSRC.
    #[serde(rename = "packetsReceived")]
    pub packets_received: i64,
    /// Total number of bytes received for this SSRC.
    #[serde(rename = "bytesReceived")]
    pub bytes_received: i64,
    /// Packet Jitter measured in seconds for this SSRC.
    pub jitter: f64,
}
