// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Statistics related to the media stream.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RTCMediaStreamTrackStats {
    /// Represents the track.id property.
    #[serde(rename = "trackIdentifier")]
    pub track_identifier: String,
    /// true indicates that this is a remote source. false in other case.
    #[serde(rename = "remoteSource")]
    pub remote_source: bool,
    /// Synchronized sources.
    #[serde(rename = "ssrcIds")]
    pub ssrc_ids: Vec<String>,
    /// Only makes sense for video media streams and represents the width of the video frame for this SSRC.
    #[serde(rename = "frameWidth")]
    pub frame_width: i64,
    /// Only makes sense for video media streams and represents the height of the video frame for this SSRC.
    #[serde(rename = "frameHeight")]
    pub frame_height: i64,
    /// Only valid for video. It represents the nominal FPS value.
    #[serde(rename = "framesPerSecond")]
    pub frames_per_second: f64,
    /// Only valid for video. It represents the total number of frames sent for this SSRC.
    #[serde(rename = "framesSent")]
    pub frames_sent: i64,
    /// Only valid for video and when remoteSource is set to true. It represents the total number of frames received for this SSRC.
    #[serde(rename = "framesReceived")]
    pub frames_received: i64,
    /// Only valid for video. It represents the total number of frames correctly decoded for this SSRC.
    #[serde(rename = "framesDecoded")]
    pub frames_decoded: i64,
    /// Only valid for video. The total number of frames dropped pre-decoding or dropped because the frame missed its display deadline.
    #[serde(rename = "framesDropped")]
    pub frames_dropped: i64,
    /// Only valid for video. The total number of corrupted frames that have been detected.
    #[serde(rename = "framesCorrupted")]
    pub frames_corrupted: i64,
    /// Only valid for audio, and the value is between 0..1 (linear), where 1.0 represents 0 dBov.
    #[serde(rename = "audioLevel")]
    pub audio_level: f64,
    /// Only present on audio tracks sourced from a microphone where echo cancellation is applied. Calculated in decibels.
    #[serde(rename = "echoReturnLoss")]
    pub echo_return_loss: f64,
    /// Only present on audio tracks sourced from a microphone where echo cancellation is applied.
    #[serde(rename = "echoReturnLossEnhancement")]
    pub echo_return_loss_enhancement: f64,
}
