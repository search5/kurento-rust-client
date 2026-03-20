// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Description of a loaded modules
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleInfo {
    /// Module version
    pub version: String,
    /// Module name
    pub name: String,
    /// Time that this module was generated
    #[serde(rename = "generationTime")]
    pub generation_time: String,
    /// Module available factories
    pub factories: Vec<String>,
}
