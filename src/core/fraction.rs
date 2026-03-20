// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Type that represents a fraction of an integer numerator over an integer denominator
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fraction {
    /// the numerator of the fraction
    pub numerator: i32,
    /// the denominator of the fraction
    pub denominator: i32,
}
