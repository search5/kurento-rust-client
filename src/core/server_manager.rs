// AUTO-GENERATED from core.kmd.json — do not edit manually
#[allow(unused_imports)]
use serde_json::Value;

use crate::client::KurentoClient;
use crate::error::KurentoResult;
#[allow(unused_imports)]
use super::*;

/// This is a standalone object for managing the MediaServer
pub struct ServerManager {
    client: KurentoClient,
    object_id: String,
}

impl ServerManager {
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

    /// Server information, version, modules, factories, etc
    pub async fn get_info(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getInfo", serde_json::Map::new()).await
    }

    /// All the pipelines available in the server
    pub async fn get_pipelines(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getPipelines", serde_json::Map::new()).await
    }

    /// All active sessions in the server
    pub async fn get_sessions(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getSessions", serde_json::Map::new()).await
    }

    /// Metadata stored in the server
    pub async fn get_metadata(&self) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getMetadata", serde_json::Map::new()).await
    }

    /// Returns the kmd associated to a module
    pub async fn get_kmd(
        &self,
        module_name: &str,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        params.insert("moduleName".into(), serde_json::Value::String(module_name.to_string()));
        self.client.invoke(&self.object_id, "getKmd", params).await
    }

    /// Number of CPU cores that the media server can use.
    ///
    ///   Linux processes can be configured to use only a subset of the cores that are
    ///   available in the system, via the process affinity settings
    ///   (**sched_setaffinity(2)**). With this method it is possible to
    ///   know the number of cores that the media server can use in the machine where it
    ///   is running.
    ///
    ///   For example, it's possible to limit the core affinity inside a Docker
    ///   container by running with a command such as
    ///   *docker run --cpuset-cpus='0,1'*.
    ///
    ///   Note that the return value represents the number of
    ///   *logical* processing units available, i.e. CPU cores including
    ///   Hyper-Threading.
    pub async fn get_cpu_count(
        &self,
    ) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getCpuCount", serde_json::Map::new()).await
    }

    /// Average CPU usage of the server.
    ///
    ///   This method measures the average CPU usage of the media server during the
    ///   requested interval. Normally you will want to choose an interval between 1000
    ///   and 10000 ms.
    ///
    ///   The returned value represents the global system CPU usage of the media server,
    ///   as an average across all processing units (CPU cores).
    pub async fn get_used_cpu(
        &self,
        interval: i32,
    ) -> KurentoResult<Value> {
        let mut params = serde_json::Map::new();
        params.insert("interval".into(), serde_json::to_value(interval).unwrap());
        self.client.invoke(&self.object_id, "getUsedCpu", params).await
    }

    /// Returns the amount of memory that the server is using, in KiB
    pub async fn get_used_memory(
        &self,
    ) -> KurentoResult<Value> {
        self.client.invoke(&self.object_id, "getUsedMemory", serde_json::Map::new()).await
    }

    /// Subscribe to [`ObjectCreated`] events.
    pub async fn on_object_created(
        &self,
        callback: impl Fn(Value) + Send + Sync + 'static,
    ) -> KurentoResult<String> {
        self.client.subscribe(&self.object_id, "ObjectCreated", callback).await
    }

    /// Subscribe to [`ObjectDestroyed`] events.
    pub async fn on_object_destroyed(
        &self,
        callback: impl Fn(Value) + Send + Sync + 'static,
    ) -> KurentoResult<String> {
        self.client.subscribe(&self.object_id, "ObjectDestroyed", callback).await
    }

    /// Unsubscribe from a previously subscribed event.
    pub async fn unsubscribe(&self, subscription_id: &str) -> KurentoResult<()> {
        self.client.unsubscribe(&self.object_id, subscription_id).await
    }
}
