// AUTO-GENERATED from core.kmd.json — do not edit manually
#[allow(unused_imports)]
use serde_json::Value;

use crate::client::KurentoClient;
use crate::error::KurentoResult;
#[allow(unused_imports)]
use super::*;

/// Interface implemented by Endpoints that require an SDP Offer/Answer negotiation in order to configure a media session.
///
/// Functionality provided by this API:
///
/// - Generate SDP offers.
/// - Process SDP offers.
/// - Configure SDP related params.
pub struct SdpEndpoint {
    client: KurentoClient,
    object_id: String,
}

impl SdpEndpoint {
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

    /// Maximum inbound bitrate requested by this endpoint. Signaled to compatible
    /// WebRTC and RTP senders as part of Kurento's REMB bandwidth estimations, and also
    /// as an SDP bitrate attribute (`b=AS:{value}`, see
    /// RFC 8866 Section 5.8. Bandwidth Information) in *sendrecv* and *recvonly* SDP Offers.
    ///
    /// - Unit: kbps (kilobits per second).
    /// - Default: 0 (unlimited).
    pub async fn get_max_audio_recv_bandwidth(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getMaxAudioRecvBandwidth", serde_json::Map::new()).await
    }

    pub async fn set_max_audio_recv_bandwidth(&self, value: Value) -> KurentoResult<()> {
        let mut params = serde_json::Map::new();
        params.insert("maxAudioRecvBandwidth".into(), value);
        self.client.invoke(&self.object_id, "setMaxAudioRecvBandwidth", params).await?;
        Ok(())
    }

    /// Maximum inbound bitrate requested by this endpoint. Signaled to compatible
    /// WebRTC and RTP senders as part of Kurento's REMB bandwidth estimations, and also
    /// as an SDP bitrate attribute (`b=AS:{value}`, see
    /// RFC 8866 Section 5.8. Bandwidth Information) in *sendrecv* and *recvonly* SDP Offers.
    ///
    /// - Unit: kbps (kilobits per second).
    /// - Default: 0 (unlimited).
    pub async fn get_max_video_recv_bandwidth(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getMaxVideoRecvBandwidth", serde_json::Map::new()).await
    }

    pub async fn set_max_video_recv_bandwidth(&self, value: Value) -> KurentoResult<()> {
        let mut params = serde_json::Map::new();
        params.insert("maxVideoRecvBandwidth".into(), value);
        self.client.invoke(&self.object_id, "setMaxVideoRecvBandwidth", params).await?;
        Ok(())
    }

    /// Generates an SDP offer with media capabilities of the Endpoint.
    /// Throws:
    ///
    /// - SDP_END_POINT_ALREADY_NEGOTIATED If the endpoint is already negotiated.
    /// - SDP_END_POINT_GENERATE_OFFER_ERROR if the generated offer is empty. This is most likely due to an internal error.
    pub async fn generate_offer(
        &self,
        options: Option<OfferOptions>,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        if let Some(ref v) = options {
            params.insert("options".into(), serde_json::to_value(v).unwrap());
        }
        self.client.invoke(&self.object_id, "generateOffer", params).await
    }

    /// Processes SDP offer of the remote peer, and generates an SDP answer based on the endpoint's capabilities.
    ///
    ///   If no matching capabilities are found, the SDP will contain no codecs.
    ///
    /// Throws:
    ///
    /// - SDP_PARSE_ERROR If the offer is empty or has errors.
    /// - SDP_END_POINT_ALREADY_NEGOTIATED If the endpoint is already negotiated.
    /// - SDP_END_POINT_PROCESS_OFFER_ERROR if the generated offer is empty. This is most likely due to an internal error.
    pub async fn process_offer(
        &self,
        offer: &str,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        params.insert("offer".into(), serde_json::Value::String(offer.to_string()));
        self.client.invoke(&self.object_id, "processOffer", params).await
    }

    /// Generates an SDP offer with media capabilities of the Endpoint.
    /// Throws:
    ///
    /// - SDP_PARSE_ERROR If the offer is empty or has errors.
    /// - SDP_END_POINT_ALREADY_NEGOTIATED If the endpoint is already negotiated.
    /// - SDP_END_POINT_PROCESS_ANSWER_ERROR if the result of processing the answer is an empty string. This is most likely due to an internal error.
    /// - SDP_END_POINT_NOT_OFFER_GENERATED If the method is invoked before the generateOffer method.
    pub async fn process_answer(
        &self,
        answer: &str,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        params.insert("answer".into(), serde_json::Value::String(answer.to_string()));
        self.client.invoke(&self.object_id, "processAnswer", params).await
    }

    /// Returns the local SDP.
    ///
    /// - No offer has been generated: returns null.
    /// - Offer has been generated: returns the SDP offer.
    /// - Offer has been generated and answer processed: returns the agreed SDP.
    pub async fn get_local_session_descriptor(
        &self,
    ) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getLocalSessionDescriptor", serde_json::Map::new()).await
    }

    /// This method returns the remote SDP.
    /// If the negotiation process is not complete, it will return NULL.
    pub async fn get_remote_session_descriptor(
        &self,
    ) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getRemoteSessionDescriptor", serde_json::Map::new()).await
    }
}
