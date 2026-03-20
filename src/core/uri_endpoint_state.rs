// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// State of the endpoint
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum UriEndpointState {
    #[serde(rename = "STOP")]
    STOP,
    #[serde(rename = "START")]
    START,
    #[serde(rename = "PAUSE")]
    PAUSE,
}
