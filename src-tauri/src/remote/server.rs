//! HTTPS server for the abslink channel protocol.
//!
//! The plain-HTTP listener is kept for local tests; the TLS listener is the
//! product path. Pairing, mDNS, and NAT traversal are follow-ups.

use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::{ConnectInfo, Path, State};
use axum::http::{HeaderValue, Method, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::routing::{get, post};
use axum::{Json, Router};
use axum_server::tls_rustls::RustlsConfig;
use futures::Stream;
use serde_json::{json, Value};
use tokio::sync::broadcast::error::RecvError;
use tower_http::cors::{AllowOrigin, Any, CorsLayer};

use super::auth::is_local_peer;
use super::channel::ChannelRegistry;
use super::dispatch::{dispatch, RemoteApi};

pub struct RemoteState<A: RemoteApi + 'static> {
    pub host_key: Arc<String>,
    pub channels: ChannelRegistry,
    pub api: Arc<A>,
}

impl<A: RemoteApi> Clone for RemoteState<A> {
    fn clone(&self) -> Self {
        Self {
            host_key: Arc::clone(&self.host_key),
            channels: self.channels.clone(),
            api: Arc::clone(&self.api),
        }
    }
}

fn cors() -> CorsLayer {
    // Browser UI origins: Vite dev, the upstream web app, and Tauri webviews.
    CorsLayer::new()
        .allow_origin(AllowOrigin::list([
            HeaderValue::from_static("http://localhost:7344"),
            HeaderValue::from_static("https://hayase.app"),
            HeaderValue::from_static("tauri://localhost"),
            HeaderValue::from_static("http://tauri.localhost"),
            HeaderValue::from_static("https://tauri.localhost"),
        ]))
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers(Any)
}

pub fn router<A: RemoteApi + 'static>(state: RemoteState<A>) -> Router {
    Router::new()
        .route("/", get(discovery::<A>))
        .route("/events/{id}", get(events::<A>))
        .route("/message/{id}", post(message::<A>))
        .layer(cors())
        .with_state(state)
}

async fn discovery<A: RemoteApi + 'static>(
    State(state): State<RemoteState<A>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
) -> Json<Value> {
    // Only a local page receives the secret that derives the channel keys.
    let key = is_local_peer(peer.ip()).then_some(state.host_key.as_str());
    Json(json!({ "name": "Anesa", "external": Value::Null, "key": key }))
}

async fn events<A: RemoteApi + 'static>(
    State(state): State<RemoteState<A>>,
    Path(id): Path<String>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, StatusCode> {
    let channel = state
        .channels
        .get_or_create(&state.host_key, &id)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    let receiver = channel.subscribe();

    let stream = futures::stream::unfold(receiver, |mut receiver| async move {
        loop {
            match receiver.recv().await {
                Ok(payload) => return Some((Ok(Event::default().data(payload)), receiver)),
                Err(RecvError::Lagged(_)) => continue,
                Err(RecvError::Closed) => return None,
            }
        }
    });

    Ok(Sse::new(stream).keep_alive(KeepAlive::default()))
}

async fn message<A: RemoteApi + 'static>(
    State(state): State<RemoteState<A>>,
    Path(id): Path<String>,
    body: Bytes,
) -> StatusCode {
    let Some(channel) = state.channels.get(&id) else {
        return StatusCode::NOT_FOUND;
    };
    let Ok(plaintext) = channel.decrypt(&body) else {
        return StatusCode::BAD_REQUEST;
    };
    let Ok(message) = serde_json::from_slice::<Value>(&plaintext) else {
        return StatusCode::BAD_REQUEST;
    };

    let response = dispatch(&*state.api, message).await;
    if channel.post(&response).is_err() {
        return StatusCode::INTERNAL_SERVER_ERROR;
    }
    StatusCode::NO_CONTENT
}

/// Serve the router over plain HTTP (local tests only).
pub async fn serve<A: RemoteApi + 'static>(
    address: SocketAddr,
    state: RemoteState<A>,
) -> Result<(), String> {
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .map_err(|error| format!("Failed to bind remote server: {error}"))?;
    axum::serve(
        listener,
        router(state).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .map_err(|error| format!("Remote server failed: {error}"))
}

/// Serve the router over HTTPS with the provided rustls config.
pub async fn serve_tls<A: RemoteApi + 'static>(
    address: SocketAddr,
    state: RemoteState<A>,
    config: RustlsConfig,
) -> Result<(), String> {
    axum_server::bind_rustls(address, config)
        .serve(router(state).into_make_service_with_connect_info::<SocketAddr>())
        .await
        .map_err(|error| format!("Remote TLS server failed: {error}"))
}
