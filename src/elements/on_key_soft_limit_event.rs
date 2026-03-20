// AUTO-GENERATED from elements.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Fired when encryption is used and any stream reached the soft key usage limit, which means it will expire soon.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnKeySoftLimitEvent {
    /// The media stream
    #[serde(rename = "mediaType")]
    pub media_type: MediaType,
}
