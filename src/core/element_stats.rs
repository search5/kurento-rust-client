// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// A dictionary that represents the stats gathered in the media element.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElementStats {
    /// The average time that buffers take to get on the input pads of this element in nano seconds
    #[serde(rename = "inputLatency")]
    pub input_latency: Vec<MediaLatencyStat>,
}
