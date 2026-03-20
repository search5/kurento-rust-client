// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Flowing state of the media.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MediaFlowState {
    #[serde(rename = "FLOWING")]
    FLOWING,
    #[serde(rename = "NOT_FLOWING")]
    NOT_FLOWING,
}
