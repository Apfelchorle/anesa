//! Protocol spike server for remote access.
//!
//! Usage:
//!   HAYASE_KEY=<hex> HAYASE_PORT=49734 cargo run --example remote_spike
//!
//! The Node harness in `tests/remote-spike.mjs` speaks the same abslink subset
//! as `interface/src/lib/modules/remote.ts`.

use std::net::SocketAddr;
use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{json, Value};

use hayase_tauri_lib::remote::{generate_host_key, serve, ChannelRegistry, RemoteApi, RemoteState};

struct DemoApi;

#[async_trait]
impl RemoteApi for DemoApi {
    async fn call(&self, path: &[String], args: Vec<Value>) -> Result<Value, String> {
        match path {
            [method] if method == "echo" => Ok(args.into_iter().next().unwrap_or(Value::Null)),
            [method] if method == "library" => Ok(json!([])),
            [method] if method == "activeTorrents" => Ok(json!([])),
            _ => Err(format!("Unknown method: {}", path.join("."))),
        }
    }
}

#[tokio::main]
async fn main() {
    let host_key = std::env::var("HAYASE_KEY").unwrap_or_else(|_| generate_host_key());
    let port: u16 = std::env::var("HAYASE_PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(49734);

    println!("host key: {host_key}");
    println!("listening on http://127.0.0.1:{port}");

    let state = RemoteState {
        host_key: Arc::new(host_key),
        channels: ChannelRegistry::default(),
        api: Arc::new(DemoApi),
    };

    if let Err(error) = serve(SocketAddr::from(([127, 0, 0, 1], port)), state).await {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
