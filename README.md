# ThreadSync Rust SDK

Official Rust SDK for the [ThreadSync](https://www.threadsync.io) enterprise data integration API.

![Rust](https://img.shields.io/badge/Rust-stable-orange?logo=rust&logoColor=white)
![License: MIT](https://img.shields.io/badge/License-MIT-green)
![Version](https://img.shields.io/badge/version-0.1.0-blue)

## Installation

> **Preview**: SDKs are in preview and installed from GitHub. Crates.io packages will be available at GA.

```bash
cargo add threadsync --git https://github.com/threadsync-infrastructure/threadsync-rust
```

Or add to your `Cargo.toml`:

```toml
[dependencies]
threadsync = { git = "https://github.com/threadsync-infrastructure/threadsync-rust" }
tokio = { version = "1", features = ["full"] }
```

## Quick Start

```rust
use threadsync::{Client, SyncConfig, Endpoint};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize the client
    let ts = Client::new(&env::var("THREADSYNC_API_TOKEN")?);

    // Connect to Salesforce
    let sf = ts.connections().create("salesforce").await?;

    // Connect to your data warehouse
    let dest = ts.connections().create("snowflake").await?;

    // Create a real-time sync
    let sync = ts.sync().create(SyncConfig {
        source: Endpoint { connection: sf.id.clone(), object: "Contact".into() },
        destination: Endpoint { connection: dest.id.clone(), table: "contacts".into() },
        schedule: "realtime".into(),
    }).await?;

    println!("Sync created: {}", sync.id);
    Ok(())
}
```

## Configuration

```rust
let ts = Client::builder()
    .bearer_token("sk_test_...")
    .base_url("https://api.threadsync.io")  // Default
    .timeout(Duration::from_secs(30))
    .build()?;
```

## Error Handling

```rust
match ts.connections().get("conn_nonexistent").await {
    Ok(conn) => println!("Found: {}", conn.id),
    Err(e) => {
        eprintln!("Code: {}", e.code());          // NOT_FOUND
        eprintln!("Message: {}", e.message());     // Connection not found
        eprintln!("Request ID: {}", e.request_id()); // req_...
    }
}
```

## Documentation

- [API Reference](https://www.threadsync.io/api-docs)
- [Developer Portal](https://www.threadsync.io/developers)

## License

MIT - see [LICENSE](LICENSE) for details.
