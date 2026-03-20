// AUTO-GENERATED from elements.kmd.json — do not edit manually
#[allow(unused_imports)]
use serde_json::Value;

use crate::client::KurentoClient;
use crate::error::KurentoResult;
#[allow(unused_imports)]
use super::*;

/// Endpoint that provides bidirectional content delivery capabilities through the
/// RTP or SRTP protocols.
///
///   An **RtpEndpoint** contains paired sink and source **MediaPad**
///   for audio and video. This endpoint inherits from **BaseRtpEndpoint**.
///
///   In order to establish RTP/SRTP communications, peers first engage in an SDP
///   Offer/Answer negotiation process, where one of the peers (the offerer) sends
///   an SDP Offer, while the other peer (the answerer) responds with an SDP Answer.
///   This endpoint can work in both roles.
///
/// - **As offerer**: The negotiation process is initiated by the media server.
///
///   - Kurento generates the SDP Offer through the `generateOffer()` method. This offer must then be sent to the remote peer (the answerer) through the signaling channel.
///   - The remote peer process the SDP Offer, and generates an SDP Answer. This answer is then sent back to the media server.
///   - Upon receiving the SDP Answer, this endpoint must process it with the `processAnswer()` method.
///
/// - **As answerer**: The negotiation process is initiated by the remote peer.
///
///   - The remote peer, acting as offerer, generates an SDP Offer and sends it to this endpoint.
///   - This endpoint processes the SDP Offer with the `processOffer()` method. The result of this method will be a string, containing an SDP Answer.
///   - The SDP Answer must then be sent back to the offerer, so it can be processed by it.
///
///
///
///
///
///
///
///   In case of unidirectional connections (i.e. only one peer is going to send
///   media), the process is simpler, as only the sender needs to process an SDP
///   Offer. On top of the information about media codecs and types, the SDP must
///   contain the IP of the remote peer, and the port where it will be listening.
///   This way, the SDP can be mangled without needing to go through the exchange
///   process, as the receiving peer does not need to process any answer.
///
/// ## Bitrate management
///
///   Check the documentation of **BaseRtpEndpoint** for detailed information
///   about bitrate management.
pub struct RtpEndpoint {
    client: KurentoClient,
    object_id: String,
}

impl RtpEndpoint {
    /// Creates a new wrapper around an existing server object.
    pub fn new(client: KurentoClient, object_id: String) -> Self {
        Self { client, object_id }
    }

    /// Returns the server-side object ID.
    pub fn id(&self) -> &str {
        &self.object_id
    }

    /// Releases this object on the server.
    pub async fn release(&self) -> KurentoResult<()> {
        self.client.release(&self.object_id).await
    }

    /// Builder for the **RtpEndpoint**
    pub async fn create(
        client: &KurentoClient,
        media_pipeline: &str,
        crypto: Option<SDES>,
        use_ipv6: Option<bool>,
    ) -> KurentoResult<Self> {
        let mut params = serde_json::Map::new();
        params.insert("mediaPipeline".into(), serde_json::Value::String(media_pipeline.to_string()));
        if let Some(ref v) = crypto {
            params.insert("crypto".into(), serde_json::to_value(v).unwrap());
        }
        if let Some(ref v) = use_ipv6 {
            params.insert("useIpv6".into(), serde_json::to_value(v).unwrap());
        }
        let object_id = client.create("RtpEndpoint", params).await?;
        Ok(Self::new(client.clone(), object_id))
    }

    /// Subscribe to [`OnKeySoftLimit`] events.
    pub async fn on_on_key_soft_limit(
        &self,
        callback: impl Fn(Value) + Send + Sync + 'static,
    ) -> KurentoResult<String> {
        self.client.subscribe(&self.object_id, "OnKeySoftLimit", callback).await
    }

    /// Unsubscribe from a previously subscribed event.
    pub async fn unsubscribe(&self, subscription_id: &str) -> KurentoResult<()> {
        self.client.unsubscribe(&self.object_id, subscription_id).await
    }
}
