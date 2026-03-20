//! Kurento error types.

use thiserror::Error;

/// Result type alias for Kurento operations.
pub type KurentoResult<T> = Result<T, KurentoError>;

/// Errors that can occur during Kurento operations.
#[derive(Debug, Error)]
pub enum KurentoError {
    /// WebSocket connection error.
    #[error("Connection error: {0}")]
    Connection(String),

    /// JSON-RPC error returned by the server.
    #[error("[{code}] {error_type}: {message}")]
    Rpc {
        /// Error code.
        code: i32,
        /// Error message.
        message: String,
        /// Error type identifier.
        error_type: String,
    },

    /// Request timed out.
    #[error("Request timed out")]
    Timeout,

    /// JSON serialization/deserialization error.
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    /// Reconnection failed.
    #[error("Reconnect failed: {0}")]
    Reconnect(String),

    /// The client has been closed.
    #[error("Client closed")]
    Closed,

    /// A specific server-side object was not found (error code 40101).
    #[error("Object not found: {0}")]
    ObjectNotFound(String),

    /// WebSocket protocol error.
    #[error("WebSocket error: {0}")]
    WebSocket(String),
}

impl KurentoError {
    /// Construct an appropriate error variant from a JSON-RPC error response.
    ///
    /// Maps well-known server error codes to specific variants:
    /// - `40101` — [`KurentoError::ObjectNotFound`]
    /// - everything else — [`KurentoError::Rpc`]
    pub fn from_rpc(code: i32, message: String, error_type: String) -> Self {
        match code {
            40101 => KurentoError::ObjectNotFound(message),
            _ => KurentoError::Rpc {
                code,
                message,
                error_type,
            },
        }
    }
}

impl From<tokio_tungstenite::tungstenite::Error> for KurentoError {
    fn from(err: tokio_tungstenite::tungstenite::Error) -> Self {
        KurentoError::WebSocket(err.to_string())
    }
}
