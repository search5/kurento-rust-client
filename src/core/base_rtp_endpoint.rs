// AUTO-GENERATED from core.kmd.json — do not edit manually
#[allow(unused_imports)]
use serde_json::Value;

use crate::client::KurentoClient;
use crate::error::KurentoResult;
#[allow(unused_imports)]
use super::*;

/// Base class for the implementation of RTP-based communication endpoints.
///
///   All endpoints that rely on the RTP protocol, like the
///   **RtpEndpoint** or the **WebRtcEndpoint**, inherit
///   from this class. This endpoint provides information about the Connection state
///   and the Media state, which can be consulted at any time through the
///   `getMediaState` and the `getConnectionState` methods. It
///   is also possible subscribe to events fired when these properties change:
///
/// - ****ConnectionStateChanged****: This event is raised when the connection between two peers changes. It can have two values:
///
///   - CONNECTED
///   - DISCONNECTED
///
/// - ****MediaStateChanged****: This event provides information about the state of the underlying RTP session. Possible values are:
///
///   - CONNECTED: There is an RTCP packet flow between peers.
///   - DISCONNECTED: Either no RTCP packets have been received yet, or the remote peer has ended the RTP session with a `BYE` message, or at least 5 seconds have elapsed since the last RTCP packet was received.
///
///
///
///
///
///
///       The standard definition of RTP (RFC 3550) describes a session as active whenever there is a maintained flow of
///       RTCP control packets, regardless of whether there is actual media flowing
///       through RTP data packets or not. The reasoning behind this is that, at any
///       given moment, a participant of an RTP session might temporarily stop
///       sending RTP data packets, but this wouldn't necessarily mean that the RTP
///       session as a whole is finished; it maybe just means that the participant
///       has some temporary issues but it will soon resume sending data. For this
///       reason, that an RTP session has really finished is something that is
///       considered only by the prolonged absence of RTCP control packets between
///       participants.
///
///
///
///
///       Since RTCP packets do not flow at a constant rate (for instance,
///       minimizing a browser window with a WebRTC's
///       `RTCPeerConnection` object might affect the sending interval),
///       it is not possible to immediately detect their absence and assume that the
///       RTP session has finished. Instead, there is a guard period of
///       approximately **5 seconds** of missing RTCP packets before
///       considering that the underlying RTP session is effectively finished, thus
///       triggering a `MediaStateChangedEvent = DISCONNECTED` event.
///
///
///
///
///       In other words, there is always a period during which there might be no
///       media flowing, but this event hasn't been fired yet. Nevertheless, this is
///       the most reliable and useful way of knowing what is the long-term, steady
///       state of RTP media exchange.
///
///
///
///
///       The **ConnectionStateChanged** comes in contrast with more
///       instantaneous events such as MediaElement's
///       **MediaFlowInStateChanged** and
///       **MediaFlowOutStateChanged**, which are triggered almost
///       immediately after the RTP data packets stop flowing between RTP session
///       participants. This makes the *MediaFlow* events a good way to know
///       if participants are suffering from short-term intermittent connectivity
///       issues, but they are not enough to know if the connectivity issues are
///       just spurious network hiccups or are part of a more long-term
///       disconnection problem.
///
///
///
///
/// ## Bitrate management
///
///   **Bandwidth control** for the video component of the media session is done
///   here.
///   **Note that the default *MaxVideoSendBandwidth* is a VERY conservative value, and leads to a low maximum video quality. Most applications will probably want to increase this to higher values such as 2000 kbps (2 Mbps).**
///
/// - **Recv bandwidth**: Used to request a remote sender that its media bitrate is within the requested range.
///
///   - **MinVideoRecvBandwidth**: Minimum inbound bitrate requested by this endpoint. Signaled to compatible WebRTC and RTP senders, as part of the REMB bandwidth estimation protocol.
///
///     - Unit: kbps (kilobits per second).
///     - Default: 0.
///     - Note: The actual minimum value is 30 kbps, even if a lower value is set.
///
///   - **MaxAudioRecvBandwidth** and **MaxVideoRecvBandwidth**: Maximum inbound bitrate requested by this endpoint. Signaled to compatible WebRTC and RTP senders as part of Kurento's REMB bandwidth estimations, and also as an SDP bitrate attribute (`b=AS:{value}`, see RFC 8866 Section 5.8. Bandwidth Information) in *sendrecv* and *recvonly* SDP Offers.
///
///     - Unit: kbps (kilobits per second).
///     - Default: 0 (unlimited).
///
/// - **Send bandwidth**: Used to control bitrate of the outbound media stream sent to remote peers. It is important to keep in mind that outbound bitrate ultimately depends on network and remote peer capabilities.
///
///   - **MinVideoSendBandwidth**: Minimum outbound bitrate sent by this endpoint.
///
///     - Unit: kbps (kilobits per second).
///     - Default: 100.
///     - 0 = unlimited: the video bitrate will drop as needed, even to the lowest possible quality, which could make the video completely blurry and pixelated, but would adapt better to losses caused by network congestion.
///
///   - **MaxVideoSendBandwidth**: Maximum outbound bitrate sent by this endpoint. Remote peers themselves might also announce a maximum bitrate as part of their REMB bandwidth estimations, and also as an SDP bitrate attribute (`b=AS:{value}`, see RFC 8866 Section 5.8. Bandwidth Information) in *sendrecv* and *recvonly* SDP Offers or Answers. Kurento will always give priority to bitrate limitations specified by remote peers, over internal configurations.
///
///     - Unit: kbps (kilobits per second).
///     - Default: 500.
///     - 0 = unlimited: the video bitrate will grow until all the available network bandwidth is used by the stream. Note that this might have a bad effect if more than one stream is running (as all of them would try to raise the video bitrate indefinitely, until the network gets saturated).
///
///   - **RembParams.rembOnConnect**: Initial local REMB bandwidth estimation that gets used when a new endpoint is connected. Only useful for connections that are compatible with the REMB bandwidth estimation protocol (such as most WebRTC peers).
///
///
///
///
///
///
///
///
///
///
///   **All bandwidth control parameters must be set before the SDP negotiation takes place, and can't be modified afterwards.**
///
///   Take into consideration that setting a too high upper limit for the output
///   bandwidth can be a reason for the network connection to be congested quickly.
pub struct BaseRtpEndpoint {
    client: KurentoClient,
    object_id: String,
}

impl BaseRtpEndpoint {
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

    /// Minimum inbound bitrate requested by this endpoint. Signaled to compatible
    /// WebRTC and RTP senders, as part of the REMB bandwidth estimation protocol.
    ///
    ///   This is used to set a minimum value of local REMB during bandwidth estimation.
    ///   The REMB estimation will then be sent to remote peers, causing them to send
    ///   at least the indicated video bitrate. It follows that this parameter will only
    ///   have effect for remote peers that support the REMB bandwidth estimation
    ///   protocol (such as e.g. most web browsers compatible with WebRTC).
    ///
    /// - Unit: kbps (kilobits per second).
    /// - Default: 0.
    /// - Note: The actual minimum value is 30 kbps, even if a lower value is set.
    pub async fn get_min_video_recv_bandwidth(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getMinVideoRecvBandwidth", serde_json::Map::new()).await
    }

    pub async fn set_min_video_recv_bandwidth(&self, value: Value) -> KurentoResult<()> {
        let mut params = serde_json::Map::new();
        params.insert("minVideoRecvBandwidth".into(), value);
        self.client.invoke(&self.object_id, "setMinVideoRecvBandwidth", params).await?;
        Ok(())
    }

    /// Minimum outbound bitrate sent by this endpoint.
    ///
    ///   With this parameter you can control the minimum video quality that will be
    ///   sent when reacting to bad network conditions. Setting this parameter to a low
    ///   value permits the video quality to drop when the network conditions get worse.
    ///
    ///   Note that if you set this parameter too high (trying to avoid bad video
    ///   quality altogether), you would be limiting the adaptation ability of the
    ///   congestion control algorithm, and your stream might be unable to ever recover
    ///   from adverse network conditions.
    ///
    /// - Unit: kbps (kilobits per second).
    /// - Default: 100.
    /// - 0 = unlimited: the video bitrate will drop as needed, even to the lowest possible quality, which could make the video completely blurry and pixelated, but would adapt better to losses caused by network congestion.
    pub async fn get_min_video_send_bandwidth(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getMinVideoSendBandwidth", serde_json::Map::new()).await
    }

    pub async fn set_min_video_send_bandwidth(&self, value: Value) -> KurentoResult<()> {
        let mut params = serde_json::Map::new();
        params.insert("minVideoSendBandwidth".into(), value);
        self.client.invoke(&self.object_id, "setMinVideoSendBandwidth", params).await?;
        Ok(())
    }

    /// Maximum outbound bitrate sent by this endpoint. Remote peers themselves might
    /// also announce a maximum bitrate as part of their REMB bandwidth estimations, and
    /// also as an SDP bitrate attribute (`b=AS:{value}`, see
    /// RFC 8866 Section 5.8. Bandwidth Information) in *sendrecv* and *recvonly* SDP Offers or Answers. Kurento will
    /// always give priority to bitrate limitations specified by remote peers, over
    /// internal configurations.
    ///
    ///   With this parameter you can control the maximum video quality that will be
    ///   sent when reacting to good network conditions. Setting this parameter to a
    ///   high value permits the video quality to raise when the network conditions get
    ///   better.
    ///
    ///   **Note that the default *MaxVideoSendBandwidth* is a VERY conservative value, and leads to a low maximum video quality. Most applications will probably want to increase this to higher values such as 2000 kbps (2 Mbps).**
    ///
    ///   The REMB congestion control algorithm works by gradually increasing the output
    ///   video bitrate, until the available bandwidth is fully used or the maximum send
    ///   bitrate has been reached. This is a slow, progressive change, which starts at
    ///   300 kbps by default. You can change the default starting point of REMB
    ///   estimations, by setting `RembParams.rembOnConnect`.
    ///
    /// - Unit: kbps (kilobits per second).
    /// - Default: 500.
    /// - 0 = unlimited: the video bitrate will grow until all the available network bandwidth is used by the stream. Note that this might have a bad effect if more than one stream is running (as all of them would try to raise the video bitrate indefinitely, until the network gets saturated).
    pub async fn get_max_video_send_bandwidth(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getMaxVideoSendBandwidth", serde_json::Map::new()).await
    }

    pub async fn set_max_video_send_bandwidth(&self, value: Value) -> KurentoResult<()> {
        let mut params = serde_json::Map::new();
        params.insert("maxVideoSendBandwidth".into(), value);
        self.client.invoke(&self.object_id, "setMaxVideoSendBandwidth", params).await?;
        Ok(())
    }

    /// Media flow state.
    ///
    /// - CONNECTED: There is an RTCP flow.
    /// - DISCONNECTED: No RTCP packets have been received for at least 5 sec.
    pub async fn get_media_state(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getMediaState", serde_json::Map::new()).await
    }

    /// Connection state.
    ///
    /// - CONNECTED
    /// - DISCONNECTED
    pub async fn get_connection_state(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getConnectionState", serde_json::Map::new()).await
    }

    /// Maximum Transmission Unit (MTU) used for RTP.
    ///
    ///   This setting affects the maximum size that will be used by RTP payloads. You
    ///   can change it from the default, if you think that a different value would be
    ///   beneficial for the typical network settings of your application.
    ///
    ///   The default value is 1200 Bytes. This is the same as in **libwebrtc** (from
    ///   webrtc.org), as used by
    ///   Firefox
    ///   or
    ///   Chrome
    ///   . You can read more about this value in
    ///   Why RTP max packet size is 1200 in WebRTC?
    ///   .
    ///
    ///   **WARNING**: Change this value ONLY if you really know what you are doing
    ///   and you have strong reasons to do so. Do NOT change this parameter just
    ///   because it *seems* to work better for some reduced scope tests. The
    ///   default value is a consensus chosen by people who have deep knowledge about
    ///   network optimization.
    ///
    /// - Unit: Bytes.
    /// - Default: 1200.
    pub async fn get_mtu(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getMtu", serde_json::Map::new()).await
    }

    pub async fn set_mtu(&self, value: Value) -> KurentoResult<()> {
        let mut params = serde_json::Map::new();
        params.insert("mtu".into(), value);
        self.client.invoke(&self.object_id, "setMtu", params).await?;
        Ok(())
    }

    /// Advanced parameters to configure the congestion control algorithm.
    pub async fn get_remb_params(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getRembParams", serde_json::Map::new()).await
    }

    pub async fn set_remb_params(&self, value: Value) -> KurentoResult<()> {
        let mut params = serde_json::Map::new();
        params.insert("rembParams".into(), value);
        self.client.invoke(&self.object_id, "setRembParams", params).await?;
        Ok(())
    }

    /// Force sending a new keyframe request to the upstream elements in the Kurento
    /// Pipeline, towards the associated producer. Only valid for video consumers.
    pub async fn request_keyframe(
        &self,
    ) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "requestKeyframe", serde_json::Map::new()).await
    }

    /// Subscribe to [`MediaStateChanged`] events.
    pub async fn on_media_state_changed(
        &self,
        callback: impl Fn(Value) + Send + Sync + 'static,
    ) -> KurentoResult<String> {
        self.client.subscribe(&self.object_id, "MediaStateChanged", callback).await
    }

    /// Subscribe to [`ConnectionStateChanged`] events.
    pub async fn on_connection_state_changed(
        &self,
        callback: impl Fn(Value) + Send + Sync + 'static,
    ) -> KurentoResult<String> {
        self.client.subscribe(&self.object_id, "ConnectionStateChanged", callback).await
    }

    /// Unsubscribe from a previously subscribed event.
    pub async fn unsubscribe(&self, subscription_id: &str) -> KurentoResult<()> {
        self.client.unsubscribe(&self.object_id, subscription_id).await
    }
}
