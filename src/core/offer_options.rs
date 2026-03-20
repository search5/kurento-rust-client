// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Used to customize the offer created by `SdpEndpoint.generateOffer`.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OfferOptions {
    /// Whether or not to offer to the remote peer the opportunity to send audio.
    #[serde(rename = "offerToReceiveAudio")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offer_to_receive_audio: Option<bool>,
    /// Whether or not to offer to the remote peer the opportunity to send video.
    #[serde(rename = "offerToReceiveVideo")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offer_to_receive_video: Option<bool>,
}
