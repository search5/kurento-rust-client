// AUTO-GENERATED from elements.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Event fired when and ICE component state changes.
/// See **IceComponentState** for a list of possible states.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IceComponentStateChangedEvent {
    /// The ID of the stream
    #[serde(rename = "streamId")]
    pub stream_id: i32,
    /// The ID of the component
    #[serde(rename = "componentId")]
    pub component_id: i32,
    /// The state of the component
    pub state: IceComponentState,
}
