// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// A dictionary that represents the stats gathered.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaLatencyStat {
    /// The identifier of the media stream
    pub name: String,
    /// Type of media stream
    #[serde(rename = "type")]
    pub r#type: MediaType,
    /// The average time that buffers take to get on the input pad of this element
    pub avg: f64,
}
