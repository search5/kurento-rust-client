# kurento-client-rust

Rust client library for [Kurento Media Server](https://kurento.openvidu.io/) 7.x.

## Usage

```toml
[dependencies]
kurento-client = { path = "." }
tokio = { version = "1", features = ["full"] }
```

```rust
use kurento_client::client::KurentoClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = KurentoClient::connect("ws://localhost:8888/kurento").await?;
    let pipeline_id = client.create("MediaPipeline", serde_json::Map::new()).await?;
    client.release(&pipeline_id).await?;
    client.close().await;
    Ok(())
}
```

## Code Generation

```bash
pip install saxonche
python tools/generate.py          # all modules
python tools/generate.py core     # core only
```

## Documentation

```bash
cargo doc --no-deps --open
```

## Examples

```bash
cargo run --example basic
cargo run --example loopback
cargo run --example recording
```
