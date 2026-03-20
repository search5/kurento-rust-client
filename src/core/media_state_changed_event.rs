// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// This event is fired when the media connection between two peers changes, based on the RTCP packet flow. It contains the old and the new state. Possible values are
///
/// - CONNECTED
/// - DISCONNECTED
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaStateChangedEvent {
    /// The previous state
    #[serde(rename = "oldState")]
    pub old_state: MediaState,
    /// The new state
    #[serde(rename = "newState")]
    pub new_state: MediaState,
}
