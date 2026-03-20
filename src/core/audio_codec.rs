// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Codec used for transmission of audio.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AudioCodec {
    #[serde(rename = "OPUS")]
    OPUS,
    #[serde(rename = "PCMU")]
    PCMU,
    #[serde(rename = "PCMA")]
    PCMA,
    #[serde(rename = "RAW")]
    RAW,
}
