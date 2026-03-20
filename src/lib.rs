//! # kurento-client
//!
//! Rust client library for [Kurento Media Server](https://kurento.openvidu.io/) 7.x.
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! use kurento_client::core::MediaPipeline;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     // Connect to KMS
//!     let client = kurento_client::client::KurentoClient::connect("ws://localhost:8888/kurento").await?;
//!
//!     // Create a pipeline
//!     let pipeline = MediaPipeline::create(&client).await?;
//!
//!     // Release
//!     pipeline.release().await?;
//!     Ok(())
//! }
//! ```
//!
//! ## Modules
//!
//! - [`core`] — Base classes, enums, and complex types
//! - [`elements`] — Media elements (WebRtcEndpoint, PlayerEndpoint, etc.)
//! - [`filters`] — Media filters (GStreamerFilter, ZBarFilter, etc.)
//! - [`client`] — WebSocket + JSON-RPC client
//! - [`error`] — Error types
//!
//! ## Examples
//!
//! Run examples with `cargo run --example <name>`:
//!
//! | Example | Description |
//! |---------|-------------|
//! | `basic` | Connect, create pipeline and endpoint |
//! | `loopback` | WebRTC loopback (connect to self) |
//! | `one_to_one` | 1:1 video call (two endpoints) |
//! | `recording` | Record WebRTC stream to file |
//! | `player` | Play media file to WebRTC |
//! | `filter` | Apply GStreamer video filter |
//! | `events` | ICE, connection, media flow events |

pub mod core;
pub mod elements;
pub mod filters;
pub mod client;
pub mod error;
pub mod event;
