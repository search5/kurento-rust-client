// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Format for audio media
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioCaps {
    /// Audio codec
    pub codec: AudioCodec,
    /// Bitrate
    pub bitrate: i32,
}
