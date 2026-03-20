// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RaiseBaseEvent {
    /// Object that raised the event
    pub source: String,
    /// The timestamp associated with this event: Milliseconds elapsed since the UNIX Epoch (Jan 1, 1970, UTC).
    #[serde(rename = "timestampMillis")]
    pub timestamp_millis: String,
    pub tags: Vec<Tag>,
}
