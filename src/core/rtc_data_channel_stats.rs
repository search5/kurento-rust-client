// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Statistics related to RTC data channels.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RTCDataChannelStats {
    /// The RTCDatachannel label.
    pub label: String,
    /// The protocol used.
    pub protocol: String,
    /// The RTCDatachannel identifier.
    pub datachannelid: i64,
    /// The state of the RTCDatachannel.
    pub state: RTCDataChannelState,
    /// Represents the total number of API 'message' events sent.
    #[serde(rename = "messagesSent")]
    pub messages_sent: i64,
    /// Represents the total number of payload bytes sent on this RTCDatachannel, i.e., not including headers or padding.
    #[serde(rename = "bytesSent")]
    pub bytes_sent: i64,
    /// Represents the total number of API 'message' events received.
    #[serde(rename = "messagesReceived")]
    pub messages_received: i64,
    /// Represents the total number of bytes received on this RTCDatachannel, i.e., not including headers or padding.
    #[serde(rename = "bytesReceived")]
    pub bytes_received: i64,
}
