// AUTO-GENERATED from elements.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Event fired when a data channel is closed.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataChannelClosedEvent {
    /// The channel identifier
    #[serde(rename = "channelId")]
    pub channel_id: i32,
}
