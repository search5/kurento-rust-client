// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Indicates if the server is a real media server or a proxy
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ServerType {
    #[serde(rename = "KMS")]
    KMS,
    #[serde(rename = "KCS")]
    KCS,
}
