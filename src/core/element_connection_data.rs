// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElementConnectionData {
    /// The source element in the connection
    pub source: String,
    /// The sink element in the connection
    pub sink: String,
    /// MediaType of the connection
    #[serde(rename = "type")]
    pub r#type: MediaType,
    /// Description of source media. Could be empty.
    #[serde(rename = "sourceDescription")]
    pub source_description: String,
    /// Description of sink media. Could be empty.
    #[serde(rename = "sinkDescription")]
    pub sink_description: String,
}
