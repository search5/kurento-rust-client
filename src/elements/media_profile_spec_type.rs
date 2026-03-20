// AUTO-GENERATED from elements.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Media profile, used by the RecorderEndpoint builder to specify the codecs and media container that should be used for the recordings.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MediaProfileSpecType {
    #[serde(rename = "WEBM")]
    WEBM,
    #[serde(rename = "MKV")]
    MKV,
    #[serde(rename = "MP4")]
    MP4,
    #[serde(rename = "WEBM_VIDEO_ONLY")]
    WEBM_VIDEO_ONLY,
    #[serde(rename = "WEBM_AUDIO_ONLY")]
    WEBM_AUDIO_ONLY,
    #[serde(rename = "MKV_VIDEO_ONLY")]
    MKV_VIDEO_ONLY,
    #[serde(rename = "MKV_AUDIO_ONLY")]
    MKV_AUDIO_ONLY,
    #[serde(rename = "MP4_VIDEO_ONLY")]
    MP4_VIDEO_ONLY,
    #[serde(rename = "MP4_AUDIO_ONLY")]
    MP4_AUDIO_ONLY,
    #[serde(rename = "JPEG_VIDEO_ONLY")]
    JPEG_VIDEO_ONLY,
    #[serde(rename = "KURENTO_SPLIT_RECORDER")]
    KURENTO_SPLIT_RECORDER,
    #[serde(rename = "FLV")]
    FLV,
}
