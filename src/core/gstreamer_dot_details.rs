// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Details of gstreamer dot graphs
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GstreamerDotDetails {
    #[serde(rename = "SHOW_MEDIA_TYPE")]
    SHOW_MEDIA_TYPE,
    #[serde(rename = "SHOW_CAPS_DETAILS")]
    SHOW_CAPS_DETAILS,
    #[serde(rename = "SHOW_NON_DEFAULT_PARAMS")]
    SHOW_NON_DEFAULT_PARAMS,
    #[serde(rename = "SHOW_STATES")]
    SHOW_STATES,
    #[serde(rename = "SHOW_FULL_PARAMS")]
    SHOW_FULL_PARAMS,
    #[serde(rename = "SHOW_ALL")]
    SHOW_ALL,
    #[serde(rename = "SHOW_VERBOSE")]
    SHOW_VERBOSE,
}
