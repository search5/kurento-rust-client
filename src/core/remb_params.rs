// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

/// Defines values for parameters of congestion control
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RembParams {
    /// Size of the RTP packets history to smooth fraction-lost.
    /// Units: num of packets
    #[serde(rename = "packetsRecvIntervalTop")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub packets_recv_interval_top: Option<i32>,
    /// Factor used to increase exponentially the next REMB when it is below the threshold.
    /// REMB[i+1] = REMB[i] * (1 + exponentialFactor)
    #[serde(rename = "exponentialFactor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exponential_factor: Option<f32>,
    /// Set the min of the factor used to increase linearly the next REMB when it is over the threshold.
    /// Units: bps (bits per second).
    /// REMB[i+1] = REMB[i] + MIN (linealFactorMin, linealFactor)
    #[serde(rename = "linealFactorMin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lineal_factor_min: Option<i32>,
    /// Determine the value of the next linearFactor based on the threshold and the current REMB. Taking into account that the frequency of updating is 500ms, the default value makes that the last REMB is reached in 60secs.
    /// linealFactor = (REMB - TH) / linealFactorGrade
    #[serde(rename = "linealFactorGrade")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lineal_factor_grade: Option<f32>,
    /// Determine how much is decreased the current REMB when too losses are detected.
    /// REMB[i+1] = REMB[i] * decrementFactor
    #[serde(rename = "decrementFactor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decrement_factor: Option<f32>,
    /// Determine the next threshold (TH) when too losses are detected.
    /// TH[i+1] = REMB[i] * thresholdFactor
    #[serde(rename = "thresholdFactor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threshold_factor: Option<f32>,
    /// Max fraction-lost to no determine too losses. This value is the denominator of the fraction N/256, so the default value is about 4% of losses (12/256)
    #[serde(rename = "upLosses")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub up_losses: Option<i32>,
    /// Initial local REMB bandwidth estimation that gets propagated when a new endpoint is connected.
    ///
    ///   The REMB congestion control algorithm works by gradually increasing the output
    ///   video bitrate, until the available bandwidth is fully used or the maximum send
    ///   bitrate has been reached. This is a slow, progressive change, which starts at
    ///   300 kbps by default. You can change the default starting point of REMB
    ///   estimations, by setting this parameter.
    ///
    ///   **WARNING**: If you set this parameter to a high value that is
    ///   *higher than the network capacity*, then all endpoints will start already
    ///   in a congested state, providing very bad video quality until the congestion
    ///   control algorithm is able to recover from the situation. Network congestion is
    ///   very unpredictable, so be careful when changing this parameter; for most use
    ///   cases it is safer to just start with a low initial value and allow the REMB
    ///   algorithm to raise until the optimum bitrate is reached.
    ///
    /// - Unit: bps (bits per second).
    /// - Default: 300000 (300 kbps).
    #[serde(rename = "rembOnConnect")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remb_on_connect: Option<i32>,
}
