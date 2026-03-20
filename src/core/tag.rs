// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Pair key-value with info about a MediaObject
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tag {
    /// Tag key
    pub key: String,
    /// Tag Value
    pub value: String,
}
