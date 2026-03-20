// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Types of candidates
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RTCStatsIceCandidateType {
    #[serde(rename = "host")]
    host,
    #[serde(rename = "serverreflexive")]
    serverreflexive,
    #[serde(rename = "peerreflexive")]
    peerreflexive,
    #[serde(rename = "relayed")]
    relayed,
}
