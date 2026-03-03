# thunderstore-api

Rust client library for ThunderStore REST workflows used by desktop tooling.

## Features

- Execute ThunderStore requests by relative path.
- Execute ThunderStore requests by absolute HTTPS URL.
- Return status code, bytes, content type, and inferred filename.
- Inspect ZIP bytes and return archive metadata (no extraction).

## Install

Add as a path or git dependency:

```toml
[dependencies]
thunderstore-api = { path = "../thunderstore-api" }
```

## Public API

- `request(method, path, query, body)`
- `request_url(method, absolute_url, query, body)`
- `inspect_zip_bytes(bytes)`

## Usage Examples

### Request package metadata by path

```rust
use thunderstore_api::request;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let response = request(
        "GET",
        "/api/v1/package/",
        Some(&[("page".to_string(), "1".to_string())]),
        None,
    )
    .await?;

    println!("status={}", response.status);
    println!("content_type={:?}", response.content_type);
    Ok(())
}
```

### Request absolute URL and inspect ZIP metadata

```rust
use thunderstore_api::{inspect_zip_bytes, request_url};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let response = request_url(
        "GET",
        "https://gcdn.thunderstore.io/live/repository/packages/example.zip",
        None,
        None,
    )
    .await?;

    let zip = inspect_zip_bytes(&response.body);
    println!("valid_zip={} entries={}", zip.valid_zip, zip.entry_count);
    Ok(())
}
```

## Development

```bash
cargo check
cargo test
```

## Security Notes

- `request_url` enforces HTTPS.
- Treat URL and query/body input as untrusted.
- ZIP inspection is metadata-only and does not write files.
