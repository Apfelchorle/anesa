//! HTTP spike server for the abslink channel protocol.
//!
//! This is the plain-HTTP protocol spike: it proves key derivation, framing,
//! event delivery, and request/response round-trips. TLS, pairing, mDNS, and NAT
//! traversal land in the follow-up Phase 6 PRs; do not expose this listener on a
//! non-loopback interface yet.

use std::convert::Infallible;
use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures::Stream;
use serde_json::{json, Value};
use tokio::sync::broadcast::error::RecvError;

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

pub fn router<A: RemoteApi + 'static>(state: RemoteState<A>) -> Router {
    Router::new()
        .route("/", get(discovery::<A>))
        .route("/events/{id}", get(events::<A>))
        .route("/message/{id}", post(message::<A>))
        .with_state(state)
}

async fn discovery<A: RemoteApi + 'static>(State(state): State<RemoteState<A>>) -> Json<Value> {
    // The Electron host only returns the key to private addresses. The spike
    // listener is loopback-only, so it always answers with the key.
    Json(json!({ "name": "Anesa", "external": Value::Null, "key": state.host_key.as_str() }))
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

/// Serve the spike router on `address`.
pub async fn serve<A: RemoteApi + 'static>(
    address: std::net::SocketAddr,
    state: RemoteState<A>,
) -> Result<(), String> {
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .map_err(|error| format!("Failed to bind remote server: {error}"))?;
    axum::serve(listener, router(state))
        .await
        .map_err(|error| format!("Remote server failed: {error}"))
}
