//! Kurento Media Server WebSocket + JSON-RPC 2.0 client.
//!
//! # Example
//!
//! ```rust,no_run
//! use kurento_client::client::KurentoClient;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let client = KurentoClient::connect("ws://localhost:8888/kurento").await?;
//!     client.ping().await?;
//!     client.close().await;
//!     Ok(())
//! }
//! ```

use crate::error::{KurentoError, KurentoResult};
use crate::event::{EventCallback, EventDispatcher};

use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use tokio::net::TcpStream;
use tokio::sync::{oneshot, Mutex};
use tokio::task::JoinHandle;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

/// Ping interval in seconds (matches Kurento default of 240 s / 4 minutes).
const PING_INTERVAL_SECS: u64 = 240;

/// Ping interval in milliseconds, sent as the `interval` param in the ping RPC.
const PING_INTERVAL_MS: u64 = PING_INTERVAL_SECS * 1000;

/// Default timeout for a single JSON-RPC request, in seconds.
const REQUEST_TIMEOUT_SECS: u64 = 10;

// ---------------------------------------------------------------------------
// Subscription key: (object_id, event_type) -> subscription_id
// ---------------------------------------------------------------------------
type SubscriptionKey = (String, String);

/// Shared mutable state protected by a tokio Mutex.
struct SharedState {
    /// WebSocket sink half.
    sink: futures_util::stream::SplitSink<
        WebSocketStream<MaybeTlsStream<TcpStream>>,
        Message,
    >,
    /// Pending RPC requests awaiting a response, keyed by request `id`.
    pending: HashMap<u64, oneshot::Sender<Result<Value, KurentoError>>>,
    /// Session ID obtained from the first `create` response.
    session_id: Option<String>,
    /// Event dispatcher.
    dispatcher: EventDispatcher,
    /// Mapping from (object_id, event_type) to subscription_id.
    subscription_keys: HashMap<SubscriptionKey, String>,
    /// Reverse mapping: subscription_id -> (object_id, event_type).
    subscription_reverse: HashMap<String, SubscriptionKey>,
}

/// Inner data shared across clones via `Arc`.
struct Inner {
    /// Server URL (for reconnection).
    url: String,
    /// Auto-incrementing JSON-RPC request ID.
    next_id: AtomicU64,
    /// Whether the client has been shut down.
    closed: AtomicBool,
    /// Shared mutable state.
    state: Mutex<SharedState>,
    /// Handle for the recv loop task.
    recv_handle: Mutex<Option<JoinHandle<()>>>,
    /// Handle for the ping loop task.
    ping_handle: Mutex<Option<JoinHandle<()>>>,
}

/// Kurento Media Server client.
///
/// Uses WebSocket + JSON-RPC 2.0 to communicate with KMS.
/// Internally reference-counted (`Arc`), so cloning is cheap and all clones
/// share the same underlying connection.
#[derive(Clone)]
pub struct KurentoClient {
    inner: Arc<Inner>,
}

impl KurentoClient {
    // -----------------------------------------------------------------------
    // Construction
    // -----------------------------------------------------------------------

    /// Connect to a Kurento Media Server at the given WebSocket URL.
    ///
    /// The URL should look like `ws://hostname:8888/kurento`.
    pub async fn connect(url: &str) -> KurentoResult<Self> {
        let (ws_stream, _response) = tokio_tungstenite::connect_async(url)
            .await
            .map_err(|e| KurentoError::Connection(e.to_string()))?;

        let (sink, stream) = ws_stream.split();

        let inner = Arc::new(Inner {
            url: url.to_string(),
            next_id: AtomicU64::new(1),
            closed: AtomicBool::new(false),
            state: Mutex::new(SharedState {
                sink,
                pending: HashMap::new(),
                session_id: None,
                dispatcher: EventDispatcher::new(),
                subscription_keys: HashMap::new(),
                subscription_reverse: HashMap::new(),
            }),
            recv_handle: Mutex::new(None),
            ping_handle: Mutex::new(None),
        });

        // Spawn the recv loop.
        let recv_inner = Arc::clone(&inner);
        let recv_handle = tokio::spawn(Self::recv_loop(recv_inner, stream));
        *inner.recv_handle.lock().await = Some(recv_handle);

        // Spawn the ping loop.
        let client = KurentoClient {
            inner: Arc::clone(&inner),
        };
        let ping_client = client.clone();
        let ping_handle = tokio::spawn(async move {
            ping_client.ping_loop().await;
        });
        *inner.ping_handle.lock().await = Some(ping_handle);

        Ok(client)
    }

    // -----------------------------------------------------------------------
    // Public API — JSON-RPC methods
    // -----------------------------------------------------------------------

    /// Sends a `ping` to the server and waits for `pong`.
    pub async fn ping(&self) -> KurentoResult<()> {
        self.ensure_open()?;
        let id = self.next_id();
        let session_id = self.session_id().await;

        let mut params = serde_json::Map::new();
        params.insert("interval".to_string(), json!(PING_INTERVAL_MS));
        if let Some(sid) = &session_id {
            params.insert("sessionId".to_string(), json!(sid));
        }

        let request = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "ping",
            "params": params,
        });

        self.send_and_wait(id, &request).await?;
        Ok(())
    }

    /// Creates a media object on the server.
    ///
    /// Returns the `object_id` (string) of the newly created object.
    ///
    /// - `type_name` — Kurento class name, e.g. `"MediaPipeline"`,
    ///   `"WebRtcEndpoint"`.
    /// - `params` — Constructor parameters (may be empty).
    pub async fn create(
        &self,
        type_name: &str,
        params: serde_json::Map<String, Value>,
    ) -> KurentoResult<String> {
        self.ensure_open()?;
        let id = self.next_id();
        let session_id = self.session_id().await;

        let mut rpc_params = serde_json::Map::new();
        rpc_params.insert("type".to_string(), json!(type_name));
        rpc_params.insert(
            "constructorParams".to_string(),
            Value::Object(params),
        );
        rpc_params.insert("properties".to_string(), json!({}));
        if let Some(sid) = &session_id {
            rpc_params.insert("sessionId".to_string(), json!(sid));
        }

        let request = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "create",
            "params": rpc_params,
        });

        let result = self.send_and_wait(id, &request).await?;

        // Extract the object ID.
        let object_id = result
            .get("value")
            .and_then(|v| v.as_str())
            .ok_or_else(|| {
                KurentoError::Connection(
                    "create response missing 'value' field".to_string(),
                )
            })?
            .to_string();

        // Capture sessionId from the first create response.
        if let Some(sid) = result.get("sessionId").and_then(|v| v.as_str()) {
            let mut state = self.inner.state.lock().await;
            if state.session_id.is_none() {
                state.session_id = Some(sid.to_string());
            }
        }

        Ok(object_id)
    }

    /// Invokes a method on a remote media object.
    ///
    /// Returns the `result` value from the JSON-RPC response (may be
    /// `Value::Null` for void operations).
    pub async fn invoke(
        &self,
        object_id: &str,
        operation: &str,
        params: serde_json::Map<String, Value>,
    ) -> KurentoResult<Value> {
        self.ensure_open()?;
        let id = self.next_id();
        let session_id = self.session_id().await;

        let mut rpc_params = serde_json::Map::new();
        rpc_params.insert("object".to_string(), json!(object_id));
        rpc_params.insert("operation".to_string(), json!(operation));
        if !params.is_empty() {
            rpc_params.insert(
                "operationParams".to_string(),
                Value::Object(params),
            );
        }
        if let Some(sid) = session_id {
            rpc_params.insert("sessionId".to_string(), json!(sid));
        }

        let request = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "invoke",
            "params": rpc_params,
        });

        let result = self.send_and_wait(id, &request).await?;

        // The server returns { "value": <actual_return> } for invoke.
        Ok(result.get("value").cloned().unwrap_or(Value::Null))
    }

    /// Releases a remote media object, freeing its server-side resources.
    pub async fn release(&self, object_id: &str) -> KurentoResult<()> {
        self.ensure_open()?;
        let id = self.next_id();
        let session_id = self.session_id().await;

        let mut rpc_params = serde_json::Map::new();
        rpc_params.insert("object".to_string(), json!(object_id));
        if let Some(sid) = session_id {
            rpc_params.insert("sessionId".to_string(), json!(sid));
        }

        let request = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "release",
            "params": rpc_params,
        });

        self.send_and_wait(id, &request).await?;
        Ok(())
    }

    /// Subscribes to an event type on a remote media object.
    ///
    /// The `callback` is invoked (on the recv-loop task) whenever the server
    /// pushes a matching `onEvent` notification.
    ///
    /// Returns the subscription ID, which can be passed to
    /// [`unsubscribe`](Self::unsubscribe).
    pub async fn subscribe(
        &self,
        object_id: &str,
        event_type: &str,
        callback: impl Fn(Value) + Send + Sync + 'static,
    ) -> KurentoResult<String> {
        self.ensure_open()?;
        let id = self.next_id();
        let session_id = self.session_id().await;

        let mut rpc_params = serde_json::Map::new();
        rpc_params.insert("type".to_string(), json!(event_type));
        rpc_params.insert("object".to_string(), json!(object_id));
        if let Some(sid) = session_id {
            rpc_params.insert("sessionId".to_string(), json!(sid));
        }

        let request = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "subscribe",
            "params": rpc_params,
        });

        let result = self.send_and_wait(id, &request).await?;

        let subscription_id = result
            .get("value")
            .and_then(|v| v.as_str())
            .ok_or_else(|| {
                KurentoError::Connection(
                    "subscribe response missing 'value' field".to_string(),
                )
            })?
            .to_string();

        // Update sessionId if present.
        if let Some(sid) = result.get("sessionId").and_then(|v| v.as_str()) {
            let mut state = self.inner.state.lock().await;
            if state.session_id.is_none() {
                state.session_id = Some(sid.to_string());
            }
        }

        // Register the callback.
        {
            let mut state = self.inner.state.lock().await;
            let cb: EventCallback = Arc::new(callback);
            state
                .dispatcher
                .register(subscription_id.clone(), cb);
            let key = (object_id.to_string(), event_type.to_string());
            state
                .subscription_reverse
                .insert(subscription_id.clone(), key.clone());
            state
                .subscription_keys
                .insert(key, subscription_id.clone());
        }

        Ok(subscription_id)
    }

    /// Unsubscribes from a previously subscribed event.
    pub async fn unsubscribe(
        &self,
        object_id: &str,
        subscription_id: &str,
    ) -> KurentoResult<()> {
        self.ensure_open()?;
        let id = self.next_id();
        let session_id = self.session_id().await;

        let mut rpc_params = serde_json::Map::new();
        rpc_params.insert(
            "subscription".to_string(),
            json!(subscription_id),
        );
        rpc_params.insert("object".to_string(), json!(object_id));
        if let Some(sid) = session_id {
            rpc_params.insert("sessionId".to_string(), json!(sid));
        }

        let request = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "unsubscribe",
            "params": rpc_params,
        });

        self.send_and_wait(id, &request).await?;

        // Remove the handler.
        {
            let mut state = self.inner.state.lock().await;
            state.dispatcher.unregister(subscription_id);
            if let Some(key) = state.subscription_reverse.remove(subscription_id)
            {
                state.subscription_keys.remove(&key);
            }
        }

        Ok(())
    }

    /// Attempt to reconnect to the server using an existing session ID.
    ///
    /// On success the session is restored; on failure the session ID is
    /// cleared and a fresh session can be started by calling `create`.
    pub async fn reconnect(&self) -> KurentoResult<()> {
        let session_id = self.session_id().await;

        // First attempt: try with existing session.
        let id = self.next_id();
        let mut rpc_params = serde_json::Map::new();
        if let Some(ref sid) = session_id {
            rpc_params.insert("sessionId".to_string(), json!(sid));
        }

        let request = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "connect",
            "params": rpc_params,
        });

        match self.send_and_wait(id, &request).await {
            Ok(result) => {
                // Update session_id from response.
                if let Some(sid) =
                    result.get("sessionId").and_then(|v| v.as_str())
                {
                    let mut state = self.inner.state.lock().await;
                    state.session_id = Some(sid.to_string());
                }
                Ok(())
            }
            Err(_) if session_id.is_some() => {
                // Retry without session (different KMS instance).
                let id2 = self.next_id();
                let request2 = json!({
                    "jsonrpc": "2.0",
                    "id": id2,
                    "method": "connect",
                });

                let result = self.send_and_wait(id2, &request2).await.map_err(
                    |e| KurentoError::Reconnect(e.to_string()),
                )?;

                let mut state = self.inner.state.lock().await;
                state.session_id = result
                    .get("sessionId")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());
                Ok(())
            }
            Err(e) => Err(KurentoError::Reconnect(e.to_string())),
        }
    }

    /// Describe an existing remote object.
    pub async fn describe(&self, object_id: &str) -> KurentoResult<Value> {
        self.ensure_open()?;
        let id = self.next_id();
        let session_id = self.session_id().await;

        let mut rpc_params = serde_json::Map::new();
        rpc_params.insert("object".to_string(), json!(object_id));
        if let Some(sid) = session_id {
            rpc_params.insert("sessionId".to_string(), json!(sid));
        }

        let request = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "describe",
            "params": rpc_params,
        });

        self.send_and_wait(id, &request).await
    }

    /// Gracefully shut down the client.
    ///
    /// Cancels background tasks (recv loop, ping loop) and closes the
    /// WebSocket connection.  After calling this method every subsequent
    /// RPC call will return [`KurentoError::Closed`].
    pub async fn close(&self) {
        self.inner.closed.store(true, Ordering::SeqCst);

        // Abort background tasks.
        if let Some(h) = self.inner.ping_handle.lock().await.take() {
            h.abort();
        }
        if let Some(h) = self.inner.recv_handle.lock().await.take() {
            h.abort();
        }

        // Close the WebSocket.
        let mut state = self.inner.state.lock().await;
        let _ = state.sink.close().await;

        // Fail all pending requests.
        for (_id, tx) in state.pending.drain() {
            let _ = tx.send(Err(KurentoError::Closed));
        }
    }

    // -----------------------------------------------------------------------
    // Internal helpers
    // -----------------------------------------------------------------------

    /// Get the next request ID (atomic, lock-free).
    fn next_id(&self) -> u64 {
        self.inner.next_id.fetch_add(1, Ordering::Relaxed)
    }

    /// Get the current session ID (if any).
    async fn session_id(&self) -> Option<String> {
        self.inner.state.lock().await.session_id.clone()
    }

    /// Return `Err(Closed)` if the client has been shut down.
    fn ensure_open(&self) -> KurentoResult<()> {
        if self.inner.closed.load(Ordering::SeqCst) {
            Err(KurentoError::Closed)
        } else {
            Ok(())
        }
    }

    /// Send a JSON-RPC request and wait for the matching response.
    async fn send_and_wait(
        &self,
        id: u64,
        request: &Value,
    ) -> KurentoResult<Value> {
        let (tx, rx) = oneshot::channel();

        {
            let mut state = self.inner.state.lock().await;
            state.pending.insert(id, tx);

            let text = serde_json::to_string(request)?;
            state
                .sink
                .send(Message::Text(text))
                .await
                .map_err(|e| KurentoError::Connection(e.to_string()))?;
        }

        // Wait with timeout.
        match tokio::time::timeout(
            std::time::Duration::from_secs(REQUEST_TIMEOUT_SECS),
            rx,
        )
        .await
        {
            Ok(Ok(result)) => result,
            Ok(Err(_)) => {
                // oneshot channel dropped — recv loop died.
                Err(KurentoError::Closed)
            }
            Err(_) => {
                // Timeout — remove the pending entry.
                let mut state = self.inner.state.lock().await;
                state.pending.remove(&id);
                Err(KurentoError::Timeout)
            }
        }
    }

    // -----------------------------------------------------------------------
    // Background tasks
    // -----------------------------------------------------------------------

    /// Receive loop: reads messages from the WebSocket and dispatches them.
    async fn recv_loop(
        inner: Arc<Inner>,
        mut stream: futures_util::stream::SplitStream<
            WebSocketStream<MaybeTlsStream<TcpStream>>,
        >,
    ) {
        while let Some(msg_result) = stream.next().await {
            if inner.closed.load(Ordering::SeqCst) {
                break;
            }

            let msg = match msg_result {
                Ok(m) => m,
                Err(_) => {
                    // WebSocket error — fail all pending.
                    let mut state = inner.state.lock().await;
                    for (_id, tx) in state.pending.drain() {
                        let _ = tx.send(Err(KurentoError::Connection(
                            "WebSocket stream error".to_string(),
                        )));
                    }
                    break;
                }
            };

            let text = match msg {
                Message::Text(t) => t,
                Message::Close(_) => {
                    let mut state = inner.state.lock().await;
                    for (_id, tx) in state.pending.drain() {
                        let _ = tx.send(Err(KurentoError::Closed));
                    }
                    break;
                }
                // Ignore ping/pong/binary frames.
                _ => continue,
            };

            let parsed: Value = match serde_json::from_str(&text) {
                Ok(v) => v,
                Err(_) => continue,
            };

            // Is this an onEvent notification (no `id` field)?
            if parsed.get("id").is_none() {
                if let Some(method) =
                    parsed.get("method").and_then(|v| v.as_str())
                {
                    if method == "onEvent" {
                        if let Some(params) = parsed.get("params") {
                            Self::handle_event(&inner, params).await;
                        }
                    }
                }
                continue;
            }

            // This is a JSON-RPC response.
            let resp_id = match parsed.get("id").and_then(|v| v.as_u64()) {
                Some(id) => id,
                None => continue,
            };

            let mut state = inner.state.lock().await;
            if let Some(tx) = state.pending.remove(&resp_id) {
                if let Some(error) = parsed.get("error") {
                    let code = error
                        .get("code")
                        .and_then(|v| v.as_i64())
                        .unwrap_or(0) as i32;
                    let message = error
                        .get("message")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let error_type = error
                        .get("data")
                        .and_then(|d| d.get("type"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let _ = tx.send(Err(KurentoError::from_rpc(
                        code, message, error_type,
                    )));
                } else if let Some(result) = parsed.get("result") {
                    let _ = tx.send(Ok(result.clone()));
                } else {
                    // Valid response with neither error nor result — treat as null result.
                    let _ = tx.send(Ok(Value::Null));
                }
            }
        }
    }

    /// Resolve an onEvent notification to a subscription ID and dispatch.
    async fn handle_event(inner: &Arc<Inner>, params: &Value) {
        let value = match params.get("value") {
            Some(v) => v,
            None => return,
        };

        let object_id = value
            .get("object")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let event_type = value
            .get("type")
            .and_then(|v| v.as_str())
            .unwrap_or("");

        let state = inner.state.lock().await;

        // Try to resolve via (object_id, event_type) -> subscription_id.
        let key = (object_id.to_string(), event_type.to_string());
        if let Some(sub_id) = state.subscription_keys.get(&key) {
            let data = value.get("data").cloned().unwrap_or_else(|| value.clone());
            state.dispatcher.dispatch_by_subscription(sub_id, data);
        } else {
            // Fallback: let the dispatcher try its own resolution.
            state.dispatcher.dispatch(params);
        }
    }

    /// Periodic ping loop to keep the connection alive.
    async fn ping_loop(&self) {
        let interval = std::time::Duration::from_secs(PING_INTERVAL_SECS);
        loop {
            tokio::time::sleep(interval).await;
            if self.inner.closed.load(Ordering::SeqCst) {
                break;
            }
            // Best-effort ping; ignore errors.
            let _ = self.ping().await;
        }
    }
}
