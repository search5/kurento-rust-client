// AUTO-GENERATED from elements.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Notifies a new local candidate.
/// These candidates should be sent to the remote peer, to complete the ICE negotiation process.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IceCandidateFoundEvent {
    /// New local candidate
    pub candidate: IceCandidate,
}
