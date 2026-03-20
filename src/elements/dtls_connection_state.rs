// AUTO-GENERATED from elements.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// States of a DTLS connection.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DtlsConnectionState {
    #[serde(rename = "NEW")]
    NEW,
    #[serde(rename = "CLOSED")]
    CLOSED,
    #[serde(rename = "FAILED")]
    FAILED,
    #[serde(rename = "CONNECTING")]
    CONNECTING,
    #[serde(rename = "CONNECTED")]
    CONNECTED,
}
