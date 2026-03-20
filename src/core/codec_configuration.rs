// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Defines specific configuration for codecs
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodecConfiguration {
    /// Name of the codec. Must follow this format: `encoding name/clock rate[encoding parameters]`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// String used for tuning codec properties
    #[serde(skip_serializing_if = "Option::is_none")]
    pub properties: Option<std::collections::HashMap<String, String>>,
}
