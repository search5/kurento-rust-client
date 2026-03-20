// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// The type of the object.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum StatsType {
    #[serde(rename = "inboundrtp")]
    inboundrtp,
    #[serde(rename = "outboundrtp")]
    outboundrtp,
    #[serde(rename = "session")]
    session,
    #[serde(rename = "datachannel")]
    datachannel,
    #[serde(rename = "track")]
    track,
    #[serde(rename = "transport")]
    transport,
    #[serde(rename = "candidatepair")]
    candidatepair,
    #[serde(rename = "localcandidate")]
    localcandidate,
    #[serde(rename = "remotecandidate")]
    remotecandidate,
    #[serde(rename = "element")]
    element,
    #[serde(rename = "endpoint")]
    endpoint,
}
