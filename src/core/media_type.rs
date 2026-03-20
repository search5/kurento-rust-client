// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Type of media stream to be exchanged.
/// Can take the values AUDIO, DATA or VIDEO.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MediaType {
    #[serde(rename = "AUDIO")]
    AUDIO,
    #[serde(rename = "DATA")]
    DATA,
    #[serde(rename = "VIDEO")]
    VIDEO,
}
