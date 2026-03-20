// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Fired whenever an undefined error related to the MediaObject has occurred
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorEvent {
    /// Textual description of the error
    pub description: String,
    /// Server side integer error code
    #[serde(rename = "errorCode")]
    pub error_code: i32,
    /// Integer code as a String
    #[serde(rename = "type")]
    pub r#type: String,
}
