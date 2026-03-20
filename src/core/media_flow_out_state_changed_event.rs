// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Fired when the outgoing media flow begins or ends. The event contains:
///
/// - State: whether the endpoint is sending media (FLOWING) or not (NOT_FLOWING).
/// - padName. The name of the pad that changed state.
/// - MediaType: The type of media flowing.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaFlowOutStateChangedEvent {
    /// Current media state
    pub state: MediaFlowState,
    /// Name of the pad which has media
    #[serde(rename = "padName")]
    pub pad_name: String,
    /// Type of media that is flowing
    #[serde(rename = "mediaType")]
    pub media_type: MediaType,
}
