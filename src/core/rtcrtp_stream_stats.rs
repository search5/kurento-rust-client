// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Statistics for the RTP stream
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RTCRTPStreamStats {
    /// The synchronized source SSRC
    pub ssrc: String,
    /// The associateStatsId is used for looking up the corresponding (local/remote) RTCStats object for a given SSRC.
    #[serde(rename = "associateStatsId")]
    pub associate_stats_id: String,
    /// false indicates that the statistics are measured locally, while true indicates that the measurements were done at the remote endpoint and reported in an RTCP RR/XR.
    #[serde(rename = "isRemote")]
    pub is_remote: bool,
    /// Track identifier.
    #[serde(rename = "mediaTrackId")]
    pub media_track_id: String,
    /// It is a unique identifier that is associated to the object that was inspected to produce the RTCTransportStats associated with this RTP stream.
    #[serde(rename = "transportId")]
    pub transport_id: String,
    /// The codec identifier
    #[serde(rename = "codecId")]
    pub codec_id: String,
    /// Count the total number of Full Intra Request (FIR) packets received by the sender. This metric is only valid for video and is sent by receiver.
    #[serde(rename = "firCount")]
    pub fir_count: i64,
    /// Count the total number of Packet Loss Indication (PLI) packets received by the sender and is sent by receiver.
    #[serde(rename = "pliCount")]
    pub pli_count: i64,
    /// Count the total number of Negative ACKnowledgement (NACK) packets received by the sender and is sent by receiver.
    #[serde(rename = "nackCount")]
    pub nack_count: i64,
    /// Count the total number of Slice Loss Indication (SLI) packets received by the sender. This metric is only valid for video and is sent by receiver.
    #[serde(rename = "sliCount")]
    pub sli_count: i64,
    /// The Receiver Estimated Maximum Bitrate (REMB). This metric is only valid for video.
    pub remb: i64,
    /// Total number of RTP packets lost for this SSRC.
    #[serde(rename = "packetsLost")]
    pub packets_lost: i64,
    /// The fraction packet loss reported for this SSRC.
    #[serde(rename = "fractionLost")]
    pub fraction_lost: f64,
}
