// AUTO-GENERATED from core.kmd.json — do not edit manually
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use super::*;

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RTCIceCandidateAttributes {
    /// It is the IP address of the candidate, allowing for IPv4 addresses, IPv6 addresses, and fully qualified domain names (FQDNs).
    #[serde(rename = "ipAddress")]
    pub ip_address: String,
    /// It is the port number of the candidate.
    #[serde(rename = "portNumber")]
    pub port_number: i64,
    /// Valid values for transport is one of udp and tcp. Based on the 'transport' defined in [RFC5245] section 15.1.
    pub transport: String,
    /// The enumeration RTCStatsIceCandidateType is based on the cand-type defined in [RFC5245] section 15.1.
    #[serde(rename = "candidateType")]
    pub candidate_type: RTCStatsIceCandidateType,
    /// Represents the priority of the candidate
    pub priority: i64,
    /// The URL of the TURN or STUN server indicated in the RTCIceServers that translated this IP address.
    #[serde(rename = "addressSourceUrl")]
    pub address_source_url: String,
}
