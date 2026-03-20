// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Indicates the new state of the endpoint
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UriEndpointStateChangedEvent {
    /// the new state
    pub state: UriEndpointState,
}
