// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Format for video media
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoCaps {
    /// Video codec
    pub codec: VideoCodec,
    /// Framerate
    pub framerate: Fraction,
}
