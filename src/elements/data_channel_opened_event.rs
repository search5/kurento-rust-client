// AUTO-GENERATED from elements.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Event fired when a new data channel is created.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataChannelOpenedEvent {
    /// The channel identifier
    #[serde(rename = "channelId")]
    pub channel_id: i32,
}
