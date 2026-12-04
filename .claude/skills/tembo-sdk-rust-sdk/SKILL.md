---
name: tembo-sdk-rust-sdk
description: "Rust SDK for Tembo SDK API. Use when writing Rust code that calls Tembo SDK API with the tembo-rs package: installing it, constructing and authenticating the client, and calling API operations."
---

# Tembo SDK Rust SDK

Generated Rust client for Tembo SDK API, published as `tembo-rs`. Use the generated client instead of hand-writing HTTP requests.

## Install

Add this to your `Cargo.toml`:

```toml
[dependencies]
tembo-rs = "0.17.1" # x-release-please-version
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

Or install via cargo:

```sh
cargo add tembo-rs
cargo add tokio --features rt-multi-thread,macros
```

## Client setup and authentication

```rust
use tembo_rs::Tembo;

let client = Tembo::builder().api_key("…").build()?;

// Or, reading credentials from the environment:
let client = Tembo::from_env()?;
```

Set each credential with the builder setter of the same name, or call `from_env()` to read it from its environment variable. A variable that is not set is skipped rather than reported:

- `api_key` (env: `TEMBO_API_KEY`) — Sets the bearer token sent in the `Authorization` header.

## Calling operations

```rust
use tembo_rs::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Tembo::from_env()?;

    let response = client.api_keys().list().send().await?;

    println!("{:?}", response);

    Ok(())
}
```

Method names, parameter shapes, and response types are generated from the API description — do not guess them. Look up the exact call signature in [api.md](../../../api.md) before writing a call.

## WebSockets

WebSocket endpoints open a persistent connection you can send messages to and receive messages from.

```rust
let _connection = client.live().connect("example").open().await?;
```

## Error handling

Fallible operations return `Result<_, Error>`. `Error::Api` carries the response `status`, `headers`, `request_id` and decoded `body`, and `api.kind()` classifies the status as an `ApiErrorKind` (non-exhaustive, so a match needs a `_` arm). Every other variant is a transport or decoding failure:

```rust
use tembo_rs::{ApiErrorKind, Error};

fn report<T>(result: Result<T, Error>) {
    match result {
        Ok(value) => { /* … */ }
        Err(Error::Api(api)) => match api.kind() {
            ApiErrorKind::NotFound => eprintln!("not found"),
            ApiErrorKind::RateLimit => eprintln!("rate limited; retry later"),
            ApiErrorKind::InternalServer => eprintln!("server error {}", api.status),
            _ => eprintln!("status {}: {:?}", api.status, api.body),
        },
        Err(other) => eprintln!("request failed: {other}"),
    }
}
```

## Requirements

- Rust 1.85 or later.
- An async runtime: the client is asynchronous, and the examples run on tokio.

## Reference files

- [README.md](../../../README.md) — full feature tour: authentication, error handling, raw responses, bringing your own HTTP client, testing with MockTransport, tracing, Cargo features, minimum supported Rust version.
- [api.md](../../../api.md) — complete catalogue of every operation with request and response types.
