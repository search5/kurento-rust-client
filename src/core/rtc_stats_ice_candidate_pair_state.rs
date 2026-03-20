// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Represents the state of the checklist for the local and remote candidates in a pair.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RTCStatsIceCandidatePairState {
    #[serde(rename = "frozen")]
    frozen,
    #[serde(rename = "waiting")]
    waiting,
    #[serde(rename = "inprogress")]
    inprogress,
    #[serde(rename = "failed")]
    failed,
    #[serde(rename = "succeeded")]
    succeeded,
    #[serde(rename = "cancelled")]
    cancelled,
}
