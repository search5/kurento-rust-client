// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Description of the media server
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerInfo {
    /// MediaServer version
    pub version: String,
    /// Descriptor of all modules loaded by the server
    pub modules: Vec<ModuleInfo>,
    /// Describes the type of media server
    #[serde(rename = "type")]
    pub r#type: ServerType,
    /// Describes the capabilities that this server supports
    pub capabilities: Vec<String>,
}
