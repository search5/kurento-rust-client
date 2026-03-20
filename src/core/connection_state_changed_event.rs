// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// This event is raised when the connection between two peers changes. It contains the old and the new state. Possible values are
///
/// - CONNECTED
/// - DISCONNECTED
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionStateChangedEvent {
    /// The previous state
    #[serde(rename = "oldState")]
    pub old_state: ConnectionState,
    /// The new state
    #[serde(rename = "newState")]
    pub new_state: ConnectionState,
}
