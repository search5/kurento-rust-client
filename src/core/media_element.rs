// AUTO-GENERATED from core.kmd.json — do not edit manually
#[allow(unused_imports)]
use serde_json::Value;

use crate::client::KurentoClient;
use crate::error::KurentoResult;
#[allow(unused_imports)]
use super::*;

/// The basic building block of the media server, that can be interconnected inside a pipeline.
///
///   A **MediaElement** is a module that encapsulates a specific media
///   capability, and that is able to exchange media with other MediaElements
///   through an internal element called **pad**.
///
///   A pad can be defined as an input or output interface. Input pads are called
///   sinks, and it's where the media elements receive media from other media
///   elements. Output interfaces are called sources, and it's the pad used by the
///   media element to feed media to other media elements. There can be only one
///   sink pad per media element. On the other hand, the number of source pads is
///   unconstrained. This means that a certain media element can receive media only
///   from one element at a time, while it can send media to many others. Pads are
///   created on demand, when the connect method is invoked. When two media elements
///   are connected, one media pad is created for each type of media connected. For
///   example, if you connect AUDIO and VIDEO between two media elements, each one
///   will need to create two new pads: one for AUDIO and one for VIDEO.
///
///   When media elements are connected, it can be the case that the encoding
///   required in both input and output pads is not the same, and thus it needs to
///   be transcoded. This is something that is handled transparently by the
///   MediaElement internals, but such transcoding has a toll in the form of a
///   higher CPU load, so connecting MediaElements that need media encoded in
///   different formats is something to consider as a high load operation. The event
///   `MediaTranscodingStateChanged` allows to inform the client application of
///   whether media transcoding is being enabled or not inside any MediaElement
///   object.
pub struct MediaElement {
    client: KurentoClient,
    object_id: String,
}

impl MediaElement {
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

    /// Target video bitrate for media transcoding.
    ///
    ///   The bitrate of a video has a direct impact on its perceived image quality.
    ///   Higher bitrate means higher quality, but also a larger amount of bytes to
    ///   transmit or store. Use this parameter to set the desired average bitrate in
    ///   videos that are transcoded by the media server.
    ///
    ///   This parameter is most useful for **RecorderEndpoint** and
    ///   **RtpEndpoint**: when media is being transcoded (either for streaming
    ///   or storing on disk), the resulting quality is directly controlled with this
    ///   value.
    ///
    ///   For **WebRtcEndpoint**, this value should be left as default, as remote
    ///   WebRTC receivers will already send feedback to inform the media server about
    ///   what is the optimal bitrate to send.
    ///
    ///   Setting a value will only work if done before the media starts to flow.
    ///
    /// - Unit: bps (bits per second).
    /// - Default: 300000 (300 kbps).
    pub async fn get_encoder_bitrate(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getEncoderBitrate", serde_json::Map::new()).await
    }

    pub async fn set_encoder_bitrate(&self, value: Value) -> KurentoResult<()> {
        let mut params = serde_json::Map::new();
        params.insert("encoderBitrate".into(), value);
        self.client.invoke(&self.object_id, "setEncoderBitrate", params).await?;
        Ok(())
    }

    /// Minimum video bitrate for media transcoding.
    ///
    ///   This parameter can be used to fine tune the automatic bitrate selection that
    ///   normally takes place within elements that are able to dynamically change the
    ///   encoding bitrate according to the conditions of the streaming, such as
    ///   **WebRtcEndpoint**.
    ///
    ///   This should be left as default in most cases, given that remote WebRTC
    ///   receivers already send feedback to inform the media server about what is the
    ///   optimal bitrate to send. Otherwise, this parameter could be used for example
    ///   to force a higher bitrate than what is being requested by receivers.
    ///
    ///   Setting a value will only work if done before the media starts to flow.
    ///
    /// - Unit: bps (bits per second).
    /// - Default: 0.
    pub async fn get_min_encoder_bitrate(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getMinEncoderBitrate", serde_json::Map::new()).await
    }

    pub async fn set_min_encoder_bitrate(&self, value: Value) -> KurentoResult<()> {
        let mut params = serde_json::Map::new();
        params.insert("minEncoderBitrate".into(), value);
        self.client.invoke(&self.object_id, "setMinEncoderBitrate", params).await?;
        Ok(())
    }

    /// Maximum video bitrate for media transcoding.
    ///
    ///   This parameter can be used to fine tune the automatic bitrate selection that
    ///   normally takes place within elements that are able to dynamically change the
    ///   encoding bitrate according to the conditions of the streaming, such as
    ///   **WebRtcEndpoint**.
    ///
    ///   This should be left as default in most cases, given that remote WebRTC
    ///   receivers already send feedback to inform the media server about what is the
    ///   optimal bitrate to send. Otherwise, this parameter could be used for example
    ///   to limit the total bitrate that is handled by the server, by setting a low
    ///   maximum output for all endpoints.
    ///
    ///   This should be left as default in most cases, given that remote WebRTC
    ///   receivers already send feedback to inform the media server about what is the
    ///   optimal bitrate to send. Otherwise, this parameter could be used for example
    ///   to limit the total bitrate that is handled by the server, by setting a low
    ///   maximum output for all endpoints.
    ///
    ///   Setting a value will only work if done before the media starts to flow.
    ///
    /// - Unit: bps (bits per second).
    /// - Default: 0.
    /// - 0 = unlimited. Encoding performed with bitrate as requested by receivers.
    pub async fn get_max_encoder_bitrate(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getMaxEncoderBitrate", serde_json::Map::new()).await
    }

    pub async fn set_max_encoder_bitrate(&self, value: Value) -> KurentoResult<()> {
        let mut params = serde_json::Map::new();
        params.insert("maxEncoderBitrate".into(), value);
        self.client.invoke(&self.object_id, "setMaxEncoderBitrate", params).await?;
        Ok(())
    }

    /// Gets information about the sink pads of this media element.
    ///
    ///   Since sink pads are the interface through which a media element gets it's
    ///   media, whatever is connected to an element's sink pad is formally a source of
    ///   media. Media can be filtered by type, or by the description given to the pad
    ///   though which both elements are connected.
    pub async fn get_source_connections(
        &self,
        media_type: Option<MediaType>,
        description: Option<String>,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        if let Some(ref v) = media_type {
            params.insert("mediaType".into(), serde_json::to_value(v).unwrap());
        }
        if let Some(v) = description {
            params.insert("description".into(), serde_json::Value::String(v.to_string()));
        }
        self.client.invoke(&self.object_id, "getSourceConnections", params).await
    }

    /// Gets information about the source pads of this media element.
    ///
    ///   Since source pads connect to other media element's sinks, this is formally the
    ///   sink of media from the element's perspective. Media can be filtered by type,
    ///   or by the description given to the pad though which both elements are
    ///   connected.
    pub async fn get_sink_connections(
        &self,
        media_type: Option<MediaType>,
        description: Option<String>,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        if let Some(ref v) = media_type {
            params.insert("mediaType".into(), serde_json::to_value(v).unwrap());
        }
        if let Some(v) = description {
            params.insert("description".into(), serde_json::Value::String(v.to_string()));
        }
        self.client.invoke(&self.object_id, "getSinkConnections", params).await
    }

    /// Connects two elements, with the media flowing from left to right.
    ///
    ///   The element that invokes the connect will be the source of media, creating one
    ///   sink pad for each type of media connected. The element given as parameter to
    ///   the method will be the sink, and it will create one sink pad per media type
    ///   connected.
    ///
    ///   If otherwise not specified, all types of media are connected by default
    ///   (AUDIO, VIDEO and DATA). It is recommended to connect the specific types of
    ///   media if not all of them will be used. For this purpose, the connect method
    ///   can be invoked more than once on the same two elements, but with different
    ///   media types.
    ///
    ///   The connection is unidirectional. If a bidirectional connection is desired,
    ///   the position of the media elements must be inverted. For instance,
    ///   webrtc1.connect(webrtc2) is connecting webrtc1 as source of webrtc2. In order
    ///   to create a WebRTC one-2one conversation, the user would need to specify the
    ///   connection on the other direction with webrtc2.connect(webrtc1).
    ///
    ///   Even though one media element can have one sink pad per type of media, only
    ///   one media element can be connected to another at a given time. If a media
    ///   element is connected to another, the former will become the source of the sink
    ///   media element, regardless whether there was another element connected or not.
    pub async fn connect(
        &self,
        sink: &str,
        media_type: Option<MediaType>,
        source_media_description: Option<String>,
        sink_media_description: Option<String>,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        params.insert("sink".into(), serde_json::Value::String(sink.to_string()));
        if let Some(ref v) = media_type {
            params.insert("mediaType".into(), serde_json::to_value(v).unwrap());
        }
        if let Some(v) = source_media_description {
            params.insert("sourceMediaDescription".into(), serde_json::Value::String(v.to_string()));
        }
        if let Some(v) = sink_media_description {
            params.insert("sinkMediaDescription".into(), serde_json::Value::String(v.to_string()));
        }
        self.client.invoke(&self.object_id, "connect", params).await
    }

    /// Disconnects two media elements. This will release the source pads of the source media element, and the sink pads of the sink media element.
    pub async fn disconnect(
        &self,
        sink: &str,
        media_type: Option<MediaType>,
        source_media_description: Option<String>,
        sink_media_description: Option<String>,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        params.insert("sink".into(), serde_json::Value::String(sink.to_string()));
        if let Some(ref v) = media_type {
            params.insert("mediaType".into(), serde_json::to_value(v).unwrap());
        }
        if let Some(v) = source_media_description {
            params.insert("sourceMediaDescription".into(), serde_json::Value::String(v.to_string()));
        }
        if let Some(v) = sink_media_description {
            params.insert("sinkMediaDescription".into(), serde_json::Value::String(v.to_string()));
        }
        self.client.invoke(&self.object_id, "disconnect", params).await
    }

    /// Set the type of data for the audio stream.
    ///
    ///   MediaElements that do not support configuration of audio capabilities will
    ///   throw a MEDIA_OBJECT_ILLEGAL_PARAM_ERROR exception.
    ///
    ///   NOTE: This method is not implemented yet by the Media Server to do anything
    ///   useful.
    pub async fn set_audio_format(
        &self,
        caps: AudioCaps,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        params.insert("caps".into(), serde_json::to_value(caps).unwrap());
        self.client.invoke(&self.object_id, "setAudioFormat", params).await
    }

    /// Set the type of data for the video stream.
    ///
    ///   MediaElements that do not support configuration of video capabilities will
    ///   throw a MEDIA_OBJECT_ILLEGAL_PARAM_ERROR exception
    ///
    ///   NOTE: This method is not implemented yet by the Media Server to do anything
    ///   useful.
    pub async fn set_video_format(
        &self,
        caps: VideoCaps,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        params.insert("caps".into(), serde_json::to_value(caps).unwrap());
        self.client.invoke(&self.object_id, "setVideoFormat", params).await
    }

    /// If GST_DEBUG_DUMP_DOT_DIR  environment variable is defined dumps in that directoy a file with the GStreamer dot of the Media Element.
    ///
    ///
    /// The element can be queried for certain type of data:
    ///
    /// - SHOW_ALL: default value
    /// - SHOW_CAPS_DETAILS
    /// - SHOW_FULL_PARAMS
    /// - SHOW_MEDIA_TYPE
    /// - SHOW_NON_DEFAULT_PARAMS
    /// - SHOW_STATES
    /// - SHOW_VERBOSE
    pub async fn dump_gstreamer_dot(
        &self,
        details: Option<GstreamerDotDetails>,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        if let Some(ref v) = details {
            params.insert("details".into(), serde_json::to_value(v).unwrap());
        }
        self.client.invoke(&self.object_id, "dumpGstreamerDot", params).await
    }

    /// Return a .dot file describing the topology of the media element.
    ///
    /// The element can be queried for certain type of data:
    ///
    /// - SHOW_ALL: default value
    /// - SHOW_CAPS_DETAILS
    /// - SHOW_FULL_PARAMS
    /// - SHOW_MEDIA_TYPE
    /// - SHOW_NON_DEFAULT_PARAMS
    /// - SHOW_STATES
    /// - SHOW_VERBOSE
    pub async fn get_gstreamer_dot(
        &self,
        details: Option<GstreamerDotDetails>,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        if let Some(ref v) = details {
            params.insert("details".into(), serde_json::to_value(v).unwrap());
        }
        self.client.invoke(&self.object_id, "getGstreamerDot", params).await
    }

    /// Gets the statistics related to an endpoint. If no media type is specified, it returns statistics for all available types.
    pub async fn get_stats(
        &self,
        media_type: Option<MediaType>,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        if let Some(ref v) = media_type {
            params.insert("mediaType".into(), serde_json::to_value(v).unwrap());
        }
        self.client.invoke(&self.object_id, "getStats", params).await
    }

    /// This method indicates whether the media element is receiving media of a certain type. The media sink pad can be identified individually, if needed. It is only supported for AUDIO and VIDEO types, raising a MEDIA_OBJECT_ILLEGAL_PARAM_ERROR otherwise. If the pad indicated does not exist, if will return false.
    pub async fn is_media_flowing_in(
        &self,
        media_type: MediaType,
        sink_media_description: Option<String>,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        params.insert("mediaType".into(), serde_json::to_value(media_type).unwrap());
        if let Some(v) = sink_media_description {
            params.insert("sinkMediaDescription".into(), serde_json::Value::String(v.to_string()));
        }
        self.client.invoke(&self.object_id, "isMediaFlowingIn", params).await
    }

    /// This method indicates whether the media element is emitting media of a certain type. The media source pad can be identified individually, if needed. It is only supported for AUDIO and VIDEO types, raising a MEDIA_OBJECT_ILLEGAL_PARAM_ERROR otherwise. If the pad indicated does not exist, if will return false.
    pub async fn is_media_flowing_out(
        &self,
        media_type: MediaType,
        source_media_description: Option<String>,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        params.insert("mediaType".into(), serde_json::to_value(media_type).unwrap());
        if let Some(v) = source_media_description {
            params.insert("sourceMediaDescription".into(), serde_json::Value::String(v.to_string()));
        }
        self.client.invoke(&self.object_id, "isMediaFlowingOut", params).await
    }

    /// Indicates whether this media element is actively transcoding between input and output pads. This operation is only supported for AUDIO and VIDEO media types, raising a MEDIA_OBJECT_ILLEGAL_PARAM_ERROR otherwise.
    ///           The internal GStreamer processing bin can be indicated, if needed; if the bin doesn't exist, the return value will be FALSE.
    pub async fn is_media_transcoding(
        &self,
        media_type: MediaType,
        bin_name: Option<String>,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        params.insert("mediaType".into(), serde_json::to_value(media_type).unwrap());
        if let Some(v) = bin_name {
            params.insert("binName".into(), serde_json::Value::String(v.to_string()));
        }
        self.client.invoke(&self.object_id, "isMediaTranscoding", params).await
    }

    /// Subscribe to [`ElementConnected`] events.
    pub async fn on_element_connected(
        &self,
        callback: impl Fn(Value) + Send + Sync + 'static,
    ) -> KurentoResult<String> {
        self.client.subscribe(&self.object_id, "ElementConnected", callback).await
    }

    /// Subscribe to [`ElementDisconnected`] events.
    pub async fn on_element_disconnected(
        &self,
        callback: impl Fn(Value) + Send + Sync + 'static,
    ) -> KurentoResult<String> {
        self.client.subscribe(&self.object_id, "ElementDisconnected", callback).await
    }

    /// Subscribe to [`MediaFlowOutStateChanged`] events.
    pub async fn on_media_flow_out_state_changed(
        &self,
        callback: impl Fn(Value) + Send + Sync + 'static,
    ) -> KurentoResult<String> {
        self.client.subscribe(&self.object_id, "MediaFlowOutStateChanged", callback).await
    }

    /// Subscribe to [`MediaFlowInStateChanged`] events.
    pub async fn on_media_flow_in_state_changed(
        &self,
        callback: impl Fn(Value) + Send + Sync + 'static,
    ) -> KurentoResult<String> {
        self.client.subscribe(&self.object_id, "MediaFlowInStateChanged", callback).await
    }

    /// Subscribe to [`MediaTranscodingStateChanged`] events.
    pub async fn on_media_transcoding_state_changed(
        &self,
        callback: impl Fn(Value) + Send + Sync + 'static,
    ) -> KurentoResult<String> {
        self.client.subscribe(&self.object_id, "MediaTranscodingStateChanged", callback).await
    }

    /// Unsubscribe from a previously subscribed event.
    pub async fn unsubscribe(&self, subscription_id: &str) -> KurentoResult<()> {
        self.client.unsubscribe(&self.object_id, subscription_id).await
    }
}
