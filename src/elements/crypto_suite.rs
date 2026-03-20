// AUTO-GENERATED from elements.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Describes the encryption and authentication algorithms
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CryptoSuite {
    #[serde(rename = "AES_128_CM_HMAC_SHA1_32")]
    AES_128_CM_HMAC_SHA1_32,
    #[serde(rename = "AES_128_CM_HMAC_SHA1_80")]
    AES_128_CM_HMAC_SHA1_80,
    #[serde(rename = "AES_256_CM_HMAC_SHA1_32")]
    AES_256_CM_HMAC_SHA1_32,
    #[serde(rename = "AES_256_CM_HMAC_SHA1_80")]
    AES_256_CM_HMAC_SHA1_80,
}
