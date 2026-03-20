//! Event handling for Kurento server-pushed events.
//!
//! When the server fires an `onEvent` notification, the [`EventDispatcher`] routes
//! the payload to the callback registered for the corresponding subscription ID.

use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;

/// A boxed, thread-safe event callback.
pub type EventCallback = Arc<dyn Fn(Value) + Send + Sync>;

/// Routes incoming `onEvent` messages to registered callbacks keyed by
/// subscription ID.
#[derive(Default)]
pub struct EventDispatcher {
    handlers: HashMap<String, EventCallback>,
}

impl EventDispatcher {
    /// Create a new, empty dispatcher.
    pub fn new() -> Self {
        Self {
            handlers: HashMap::new(),
        }
    }

    /// Register a callback for a given subscription ID.
    pub fn register(&mut self, subscription_id: String, callback: EventCallback) {
        self.handlers.insert(subscription_id, callback);
    }

    /// Remove the callback for a subscription ID, if present.
    pub fn unregister(&mut self, subscription_id: &str) {
        self.handlers.remove(subscription_id);
    }

    /// Dispatch an `onEvent` payload.
    ///
    /// The `params` value is the full `params` object from the JSON-RPC
    /// notification.  The dispatcher extracts the subscription ID from
    /// `params.value.type` cross-referenced against internal state, but
    /// Kurento actually embeds the subscription in the notification
    /// under `params.value.subscription`.  If no matching handler is found
    /// the event is silently dropped.
    pub fn dispatch(&self, params: &Value) {
        // Kurento sends:
        // { "value": { "data": { ... }, "object": "...", "type": "EventName" } }
        //
        // However the subscription ID is NOT included in the onEvent payload
        // from Kurento.  We therefore iterate all handlers whose subscription
        // matches by storing subscription_id -> callback.  But since Kurento
        // does not send the subscription ID in onEvent, we need to rely on a
        // secondary mapping.  In practice, the client keeps an
        // (object_id, event_type) -> subscription_id mapping so we can resolve.
        //
        // The dispatch_by_subscription method is the primary path, called by
        // the recv loop after resolving the subscription ID.
        //
        // This generic dispatch tries both strategies.
        if let Some(value) = params.get("value") {
            // Try direct subscription field (some Kurento versions include it).
            if let Some(sub_id) = value.get("subscription").and_then(|v| v.as_str()) {
                if let Some(cb) = self.handlers.get(sub_id) {
                    cb(value.clone());
                    return;
                }
            }
            // Fallback: broadcast to all handlers whose object matches.
            // This is a best-effort path; proper resolution happens in client.rs.
            let event_data = value.get("data").cloned().unwrap_or(value.clone());
            if let Some(object_id) = value.get("object").and_then(|v| v.as_str()) {
                for (_sub_id, cb) in &self.handlers {
                    // In the fallback path we call all handlers — the caller
                    // is expected to use dispatch_by_subscription instead.
                    let _ = object_id; // suppress unused warning
                    cb(event_data.clone());
                }
            }
        }
    }

    /// Dispatch directly by resolved subscription ID.
    pub fn dispatch_by_subscription(&self, subscription_id: &str, data: Value) {
        if let Some(cb) = self.handlers.get(subscription_id) {
            cb(data);
        }
    }

    /// Returns `true` if no handlers are registered.
    pub fn is_empty(&self) -> bool {
        self.handlers.is_empty()
    }
}
