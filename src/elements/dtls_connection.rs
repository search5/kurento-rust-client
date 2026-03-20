// AUTO-GENERATED from elements.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// The DTLS connection state for a certain stream and component.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DtlsConnection {
    /// The ID of the stream
    #[serde(rename = "streamId")]
    pub stream_id: String,
    /// The ID of the component
    #[serde(rename = "componentId")]
    pub component_id: String,
    /// The ID of the underlying DTLS connection
    #[serde(rename = "connectionId")]
    pub connection_id: String,
    /// The state of the component
    pub state: DtlsConnectionState,
}
