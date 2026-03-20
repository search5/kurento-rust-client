// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RTCCertificateStats {
    /// Only use the fingerprint value as defined in Section 5 of [RFC4572].
    pub fingerprint: String,
    /// For instance, 'sha-256'.
    #[serde(rename = "fingerprintAlgorithm")]
    pub fingerprint_algorithm: String,
    /// For example, DER-encoded, base-64 representation of a certificate.
    #[serde(rename = "base64Certificate")]
    pub base64_certificate: String,
    #[serde(rename = "issuerCertificateId")]
    pub issuer_certificate_id: String,
}
