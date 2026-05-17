# mini-redis-cli

A simple Redis-like key-value store built in Rust, using [mini-redis](https://github.com/tokio-rs/mini-redis) and [Tokio](https://tokio.rs/).

The project consists of two binaries:
- **server** — listens for connections and stores key-value pairs in memory
- **client** — connects to the server and lets you set/get values interactively

## Requirements

- [Rust](https://www.rust-lang.org/tools/install) (stable)

## Running

Start the server first:

```bash
cargo run --bin server
```

Then in a separate terminal, start the client:

```bash
cargo run --bin client
```

The client will prompt you to set or get values:

```
Select action:
1. set value
2. get value
3. quit
```

## How it works

- The server listens on `127.0.0.1:6380` and handles each connection in a separate Tokio task
- Shared state is stored in a `HashMap` protected by `Arc<Mutex<_>>`
- The client connects to the server and communicates using the Redis protocol via mini-redis

## Dependencies

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
mini-redis = "0.4"
bytes = "1"
```