// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Statistics related to RTC data channels.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RTCTransportStats {
    /// Represents the total number of payload bytes sent on this PeerConnection, i.e., not including headers or padding.
    #[serde(rename = "bytesSent")]
    pub bytes_sent: i64,
    /// Represents the total number of bytes received on this PeerConnection, i.e., not including headers or padding.
    #[serde(rename = "bytesReceived")]
    pub bytes_received: i64,
    /// If RTP and RTCP are not multiplexed, this is the id of the transport that gives stats for the RTCP component, and this record has only the RTP component stats.
    #[serde(rename = "rtcpTransportStatsId")]
    pub rtcp_transport_stats_id: String,
    /// Set to true when transport is active.
    #[serde(rename = "activeConnection")]
    pub active_connection: bool,
    /// It is a unique identifier that is associated to the object that was inspected to produce the RTCIceCandidatePairStats associated with this transport.
    #[serde(rename = "selectedCandidatePairId")]
    pub selected_candidate_pair_id: String,
    /// For components where DTLS is negotiated, give local certificate.
    #[serde(rename = "localCertificateId")]
    pub local_certificate_id: String,
    /// For components where DTLS is negotiated, give remote certificate.
    #[serde(rename = "remoteCertificateId")]
    pub remote_certificate_id: String,
}
