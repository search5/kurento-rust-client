// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// State of the media.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MediaState {
    #[serde(rename = "DISCONNECTED")]
    DISCONNECTED,
    #[serde(rename = "CONNECTED")]
    CONNECTED,
}
