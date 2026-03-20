// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Statistics related to the peer connection.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RTCPeerConnectionStats {
    /// Represents the number of unique datachannels opened.
    #[serde(rename = "dataChannelsOpened")]
    pub data_channels_opened: i64,
    /// Represents the number of unique datachannels closed.
    #[serde(rename = "dataChannelsClosed")]
    pub data_channels_closed: i64,
}
