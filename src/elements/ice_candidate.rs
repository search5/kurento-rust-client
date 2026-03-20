// AUTO-GENERATED from elements.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// IceCandidate representation based on `RTCIceCandidate` interface.
/// @see [ice candidate interface](https://www.w3.org/TR/2018/CR-webrtc-20180927/#rtcicecandidate-interface)
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IceCandidate {
    /// The candidate-attribute as defined in section 15.1 of ICE (rfc5245).
    pub candidate: String,
    /// If present, this contains the identifier of the 'media stream identification'.
    #[serde(rename = "sdpMid")]
    pub sdp_mid: String,
    /// The index (starting at zero) of the m-line in the SDP this candidate is associated with.
    #[serde(rename = "sdpMLineIndex")]
    pub sdp_m_line_index: i32,
}
