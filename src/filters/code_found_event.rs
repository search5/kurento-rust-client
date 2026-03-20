// AUTO-GENERATED from filters.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Event raised by a **ZBarFilter** when a code is found in the data being streamed.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeFoundEvent {
    /// type of QR code found
    #[serde(rename = "codeType")]
    pub code_type: String,
    /// value contained in the QR code
    pub value: String,
}
