// AUTO-GENERATED from elements.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Event fired when a new pair of ICE candidates is used by the ICE library.
/// This could also happen in the middle of a session, though not likely.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewCandidatePairSelectedEvent {
    /// The new pair of candidates
    #[serde(rename = "candidatePair")]
    pub candidate_pair: IceCandidatePair,
}
