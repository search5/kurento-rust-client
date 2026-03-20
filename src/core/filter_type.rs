// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Type of filter to be created.
/// Can take the values AUDIO, VIDEO or AUTODETECT.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FilterType {
    #[serde(rename = "AUDIO")]
    AUDIO,
    #[serde(rename = "AUTODETECT")]
    AUTODETECT,
    #[serde(rename = "VIDEO")]
    VIDEO,
}
