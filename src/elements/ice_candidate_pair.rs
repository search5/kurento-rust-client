// AUTO-GENERATED from elements.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// The ICE candidate pair used by the ICE library, for a certain stream.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IceCandidatePair {
    /// Stream ID of the ICE connection
    #[serde(rename = "streamId")]
    pub stream_id: String,
    /// Component ID of the ICE connection
    #[serde(rename = "componentId")]
    pub component_id: i32,
    /// The local candidate used by the ICE library.
    #[serde(rename = "localCandidate")]
    pub local_candidate: String,
    /// The remote candidate used by the ICE library.
    #[serde(rename = "remoteCandidate")]
    pub remote_candidate: String,
}
