// AUTO-GENERATED from elements.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Possible DSCP values
///
///
///       WebRTC recommended values are taken from RFC 8837 https://datatracker.ietf.org/doc/html/rfc8837#section-5 , These are the values from AUDIO_VERYLOW to DATA_HIGH. First element in the
///       name indicates kind of traffic that it should apply to, the second indicates relative priority. For video, a third field would indicate if the traffic is intended for high throughput or not.
///       As indicated on RFC 8837 section 5 diagram:
///
///           +=======================+==========+=====+============+============+
///           |       Flow Type       | Very Low | Low |   Medium   |    High    |
///           +=======================+==========+=====+============+============+
///           |         Audio         |  LE (1)  |  DF |  EF (46)   |  EF (46)   |
///           |                       |          | (0) |            |            |
///           +-----------------------+----------+-----+------------+------------+
///           +-----------------------+----------+-----+------------+------------+
///           |   Interactive Video   |  LE (1)  |  DF | AF42, AF43 | AF41, AF42 |
///           | with or without Audio |          | (0) |  (36, 38)  |  (34, 36)  |
///           +-----------------------+----------+-----+------------+------------+
///           +-----------------------+----------+-----+------------+------------+
///           | Non-Interactive Video |  LE (1)  |  DF | AF32, AF33 | AF31, AF32 |
///           | with or without Audio |          | (0) |  (28, 30)  |  (26, 28)  |
///           +-----------------------+----------+-----+------------+------------+
///           +-----------------------+----------+-----+------------+------------+
///           |          Data         |  LE (1)  |  DF |    AF11    |    AF21    |
///           |                       |          | (0) |            |            |
///           +-----------------------+----------+-----+------------+------------+
///
///       As indicated also in RFC, non interactive video is not considered
///
///
///       Apart from the WebRTC recommended values, we also include all possible values are referenced in http://www.iana.org/assignments/dscp-registry/dscp-registry.xml of course some of
///       those values are synonyms for the WebRTC recommended ones, they are included mainly for completeness
///
///
///       And as a last point, we include a shorthand for Chrome supported markings for low  (CS0), very low (CS1), medium (CS7) and high (CS7) priorities in priority property for RTCRtpSender parameters. See https://developer.mozilla.org/en-US/docs/Web/API/RTCRtpSender/setParameters
///
///
///       This only covers outgoing network packets from KMS, to complete the solution, DSCP must be also requested on client, unfortunately for traffic on the other direction, this must be requested to the
///       browser or client. On browser, the client application needs to use the following API https://www.w3.org/TR/webrtc-priority/
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DSCPValue {
    #[serde(rename = "NO_DSCP")]
    NO_DSCP,
    #[serde(rename = "NO_VALUE")]
    NO_VALUE,
    #[serde(rename = "AUDIO_VERYLOW")]
    AUDIO_VERYLOW,
    #[serde(rename = "AUDIO_LOW")]
    AUDIO_LOW,
    #[serde(rename = "AUDIO_MEDIUM")]
    AUDIO_MEDIUM,
    #[serde(rename = "AUDIO_HIGH")]
    AUDIO_HIGH,
    #[serde(rename = "VIDEO_VERYLOW")]
    VIDEO_VERYLOW,
    #[serde(rename = "VIDEO_LOW")]
    VIDEO_LOW,
    #[serde(rename = "VIDEO_MEDIUM")]
    VIDEO_MEDIUM,
    #[serde(rename = "VIDEO_MEDIUM_THROUGHPUT")]
    VIDEO_MEDIUM_THROUGHPUT,
    #[serde(rename = "VIDEO_HIGH")]
    VIDEO_HIGH,
    #[serde(rename = "VIDEO_HIGH_THROUGHPUT")]
    VIDEO_HIGH_THROUGHPUT,
    #[serde(rename = "DATA_VERYLOW")]
    DATA_VERYLOW,
    #[serde(rename = "DATA_LOW")]
    DATA_LOW,
    #[serde(rename = "DATA_MEDIUM")]
    DATA_MEDIUM,
    #[serde(rename = "DATA_HIGH")]
    DATA_HIGH,
    #[serde(rename = "CHROME_HIGH")]
    CHROME_HIGH,
    #[serde(rename = "CHROME_MEDIUM")]
    CHROME_MEDIUM,
    #[serde(rename = "CHROME_LOW")]
    CHROME_LOW,
    #[serde(rename = "CHROME_VERYLOW")]
    CHROME_VERYLOW,
    #[serde(rename = "CS0")]
    CS0,
    #[serde(rename = "CS1")]
    CS1,
    #[serde(rename = "CS2")]
    CS2,
    #[serde(rename = "CS3")]
    CS3,
    #[serde(rename = "CS4")]
    CS4,
    #[serde(rename = "CS5")]
    CS5,
    #[serde(rename = "CS6")]
    CS6,
    #[serde(rename = "CS7")]
    CS7,
    #[serde(rename = "AF11")]
    AF11,
    #[serde(rename = "AF12")]
    AF12,
    #[serde(rename = "AF13")]
    AF13,
    #[serde(rename = "AF21")]
    AF21,
    #[serde(rename = "AF22")]
    AF22,
    #[serde(rename = "AF23")]
    AF23,
    #[serde(rename = "AF31")]
    AF31,
    #[serde(rename = "AF32")]
    AF32,
    #[serde(rename = "AF33")]
    AF33,
    #[serde(rename = "AF41")]
    AF41,
    #[serde(rename = "AF42")]
    AF42,
    #[serde(rename = "AF43")]
    AF43,
    #[serde(rename = "EF")]
    EF,
    #[serde(rename = "VOICEADMIT")]
    VOICEADMIT,
    #[serde(rename = "LE")]
    LE,
}
