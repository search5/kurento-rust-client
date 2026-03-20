// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// A dictionary that represents the stats gathered in the endpoint element.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EndpointStats {
    /// The average end to end latency for each media stream measured in nano seconds
    #[serde(rename = "E2ELatency")]
    pub e2_e_latency: Vec<MediaLatencyStat>,
}
