// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Represents the state of the RTCDataChannel
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RTCDataChannelState {
    #[serde(rename = "connecting")]
    connecting,
    #[serde(rename = "open")]
    open,
    #[serde(rename = "closing")]
    closing,
    #[serde(rename = "closed")]
    closed,
}
