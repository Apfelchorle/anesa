//! HTTPS protocol spike server for remote access.
//!
//! Usage:
//!   HAYASE_DATA=/tmp/anesa-remote HAYASE_PORT=49734 cargo run --example remote_spike
//!
//! The Node harness in `tests/remote-spike.mjs` speaks the same abslink subset
//! as `interface/src/lib/modules/remote.ts`. Trust the printed CA with
//! `NODE_EXTRA_CA_CERTS=<ca.pem>`.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{json, Value};

use hayase_tauri_lib::remote::{
    serve_tls, Advertiser, CertificateAuthority, ChannelRegistry, HostKey, RemoteApi, RemoteArg,
    RemoteState,
};

struct DemoApi;

#[async_trait]
impl RemoteApi for DemoApi {
    async fn call(&self, path: &[String], args: Vec<RemoteArg>) -> Result<Value, String> {
        match path {
            [method] if method == "echo" => Ok(args
                .into_iter()
                .next()
                .map(RemoteArg::into_value)
                .transpose()?
                .unwrap_or(Value::Null)),
            [method] if method == "library" => Ok(json!([])),
            [method] if method == "activeTorrents" => Ok(json!([])),
            _ => Err(format!("Unknown method: {}", path.join("."))),
        }
    }
}

#[tokio::main]
async fn main() {
    let data = std::env::var("HAYASE_DATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir().join("anesa-remote-spike"));
    let host_key = HostKey::load_or_create(&data.join("remote-key")).expect("pairing key");
    let ca_path = data.join("ca.pem");
    let ca = CertificateAuthority::load_or_create(&ca_path, &data.join("ca-key.pem"))
        .expect("certificate authority");
    let port: u16 = std::env::var("HAYASE_PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(49734);
    let config = ca.server_config(&[]).await.expect("TLS config");

    let advertiser = if std::env::var("HAYASE_ADVERTISE").is_ok_and(|value| value == "1") {
        Some(Advertiser::start(port, true).expect("advertiser"))
    } else {
        None
    };

    println!("host key: {}", host_key.value());
    println!("ca: {}", ca_path.display());
    println!("listening on https://127.0.0.1:{port}");

    let state = RemoteState {
        host_key: Arc::new(host_key.value().to_string()),
        channels: ChannelRegistry::default(),
        api: Arc::new(DemoApi),
        stream_port: None,
        http: reqwest::Client::new(),
        limiter: hayase_tauri_lib::remote::RateLimiter::for_remote_access(),
        callbacks: hayase_tauri_lib::remote::CallbackRegistry::default(),
    };

    if let Err(error) = serve_tls(SocketAddr::from(([127, 0, 0, 1], port)), state, config).await {
        eprintln!("{error}");
        if let Some(advertiser) = advertiser {
            advertiser.shutdown();
        }
        std::process::exit(1);
    }
}
