// AUTO-GENERATED from elements.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoInfo {
    /// Seek is possible in video source
    #[serde(rename = "isSeekable")]
    pub is_seekable: bool,
    /// First video position to do seek in ms
    #[serde(rename = "seekableInit")]
    pub seekable_init: i64,
    /// Last video position to do seek in ms
    #[serde(rename = "seekableEnd")]
    pub seekable_end: i64,
    /// Video duration in ms
    pub duration: i64,
}
