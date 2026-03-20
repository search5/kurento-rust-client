// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Event raised when the endpoint has finished its operation and the connection has
/// been tore down.
///
/// This event contains no data, and will be raised in these scenarios:
///
/// - An *HttpEndpoint* has finished serving on its URL, or the URL expired.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaSessionTerminatedEvent {
}
