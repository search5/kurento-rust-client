// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Transcoding state for a media.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MediaTranscodingState {
    #[serde(rename = "TRANSCODING")]
    TRANSCODING,
    #[serde(rename = "NOT_TRANSCODING")]
    NOT_TRANSCODING,
}
