// AUTO-GENERATED from elements.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// .
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CertificateKeyType {
    #[serde(rename = "RSA")]
    RSA,
    #[serde(rename = "ECDSA")]
    ECDSA,
}
