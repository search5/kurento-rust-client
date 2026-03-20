# kurento-rust-client

Rust client library for [Kurento Media Server](https://kurento.openvidu.io/) 7.x.

Auto-generated from `.kmd.json` specs using XSLT 3.0 + Markdown preprocessing.

## Usage

Add to `Cargo.toml`:

```toml
[dependencies]
kurento-client = { git = "https://github.com/search5/kurento-rust-client" }
tokio = { version = "1", features = ["full"] }
```

## Quick Start

```rust
use kurento_client::client::KurentoClient;
use serde_json::json;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = KurentoClient::connect("ws://localhost:8888/kurento").await?;

    let pipeline_id = client.create("MediaPipeline", serde_json::Map::new()).await?;
    println!("Pipeline: {pipeline_id}");

    client.release(&pipeline_id).await?;
    client.close().await;
    Ok(())
}
```

## Code Generation

```bash
pip install saxonche
python tools/generate.py              # all modules
python tools/generate.py core         # core only
python tools/generate.py --lang=ko    # Korean docs
```

## Documentation

```bash
cargo doc --no-deps --open
```

## Examples

```bash
cargo run --example basic
cargo run --example loopback
cargo run --example one_to_one
cargo run --example recording
cargo run --example player
cargo run --example filter
cargo run --example events
```

## License

BSD 3-Clause License. See [LICENSE](LICENSE).
