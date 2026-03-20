// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// A dictionary that represents the stats gathered.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stats {
    /// A unique id that is associated with the object that was inspected to produce this Stats object.
    pub id: String,
    /// The type of this object.
    #[serde(rename = "type")]
    pub r#type: StatsType,
    /// The timestamp associated with this event: Milliseconds elapsed since the UNIX Epoch (Jan 1, 1970, UTC).
    #[serde(rename = "timestampMillis")]
    pub timestamp_millis: i64,
}
