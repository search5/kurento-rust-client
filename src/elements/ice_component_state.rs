// AUTO-GENERATED from elements.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// States of an ICE component.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum IceComponentState {
    #[serde(rename = "DISCONNECTED")]
    DISCONNECTED,
    #[serde(rename = "GATHERING")]
    GATHERING,
    #[serde(rename = "CONNECTING")]
    CONNECTING,
    #[serde(rename = "CONNECTED")]
    CONNECTED,
    #[serde(rename = "READY")]
    READY,
    #[serde(rename = "FAILED")]
    FAILED,
}
