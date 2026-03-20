// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Base for all events raised by elements in the Kurento media server.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaEvent {
    /// Type of event that was raised
    #[serde(rename = "type")]
    pub r#type: String,
}
