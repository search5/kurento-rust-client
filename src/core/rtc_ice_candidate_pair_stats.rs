// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RTCIceCandidatePairStats {
    /// It is a unique identifier that is associated to the object that was inspected to produce the RTCTransportStats associated with this candidate pair.
    #[serde(rename = "transportId")]
    pub transport_id: String,
    /// It is a unique identifier that is associated to the object that was inspected to produce the RTCIceCandidateAttributes for the local candidate associated with this candidate pair.
    #[serde(rename = "localCandidateId")]
    pub local_candidate_id: String,
    /// It is a unique identifier that is associated to the object that was inspected to produce the RTCIceCandidateAttributes for the remote candidate associated with this candidate pair.
    #[serde(rename = "remoteCandidateId")]
    pub remote_candidate_id: String,
    /// Represents the state of the checklist for the local and remote candidates in a pair.
    pub state: RTCStatsIceCandidatePairState,
    /// Calculated from candidate priorities as defined in [RFC5245] section 5.7.2.
    pub priority: i64,
    /// Related to updating the nominated flag described in Section 7.1.3.2.4 of [RFC5245].
    pub nominated: bool,
    /// Has gotten ACK to an ICE request.
    pub writable: bool,
    /// Has gotten a valid incoming ICE request.
    pub readable: bool,
    /// Represents the total number of payload bytes sent on this candidate pair, i.e., not including headers or padding.
    #[serde(rename = "bytesSent")]
    pub bytes_sent: i64,
    /// Represents the total number of payload bytes received on this candidate pair, i.e., not including headers or padding.
    #[serde(rename = "bytesReceived")]
    pub bytes_received: i64,
    /// Represents the RTT computed by the STUN connectivity checks
    #[serde(rename = "roundTripTime")]
    pub round_trip_time: f64,
    /// Measured in Bits per second, and is implementation dependent. It may be calculated by the underlying congestion control.
    #[serde(rename = "availableOutgoingBitrate")]
    pub available_outgoing_bitrate: f64,
    /// Measured in Bits per second, and is implementation dependent. It may be calculated by the underlying congestion control.
    #[serde(rename = "availableIncomingBitrate")]
    pub available_incoming_bitrate: f64,
}
