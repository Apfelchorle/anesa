//! HTTPS server for the abslink channel protocol.
//!
//! The plain-HTTP listener is kept for local tests; the TLS listener is the
//! product path. Pairing, mDNS, and NAT traversal are follow-ups.

use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::Arc;

use axum::body::{Body, Bytes};
use axum::extract::{ConnectInfo, DefaultBodyLimit, Path, Request, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use axum_server::tls_rustls::RustlsConfig;
use futures::Stream;
use serde_json::{json, Value};
use tokio::sync::broadcast::error::RecvError;
use tower_http::cors::{AllowOrigin, Any, CorsLayer};

use super::auth::is_local_peer;
use super::channel::{is_valid_session, ChannelRegistry};
use super::dispatch::{dispatch, CallbackRegistry, RemoteApi};
use super::ratelimit::RateLimiter;

/// Largest encrypted message body accepted from a client.
const MAX_BODY_BYTES: usize = 16 * 1024 * 1024;

pub struct RemoteState<A: RemoteApi + 'static> {
    pub host_key: Arc<String>,
    pub channels: ChannelRegistry,
    pub api: Arc<A>,
    /// Local stream-server port used to proxy media and attachments.
    pub stream_port: Option<u16>,
    pub http: reqwest::Client,
    pub limiter: RateLimiter,
    pub callbacks: CallbackRegistry,
}

impl<A: RemoteApi> Clone for RemoteState<A> {
    fn clone(&self) -> Self {
        Self {
            host_key: Arc::clone(&self.host_key),
            channels: self.channels.clone(),
            api: Arc::clone(&self.api),
            stream_port: self.stream_port,
            http: self.http.clone(),
            limiter: self.limiter.clone(),
            callbacks: self.callbacks.clone(),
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
        .route(
            "/webtorrent/{id}/{*rest}",
            get(proxy_stream::<A>).head(proxy_stream::<A>),
        )
        .route(
            "/attachments/{id}/{*rest}",
            get(proxy_stream::<A>).head(proxy_stream::<A>),
        )
        .layer(cors())
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .with_state(state)
}

/// Shown when a browser navigates to the host instead of fetching discovery.
const ACCEPT_PAGE: &str = r#"<!doctype html>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Anesa Remote</title>
<body style="font-family: system-ui, sans-serif; max-width: 34rem; margin: 4rem auto; padding: 0 1.5rem; line-height: 1.5">
  <h1>Anesa Remote</h1>
  <p>This device is hosting Anesa remote access.</p>
  <p>Open Anesa and go to <strong>Settings → Remote Access</strong> to connect a device.
     A browser on the same network can connect once it trusts this host's certificate.</p>
</body>"#;

async fn discovery<A: RemoteApi + 'static>(
    State(state): State<RemoteState<A>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Response {
    // A browser navigation asks for HTML; the UI fetches JSON from JS.
    let wants_html = headers
        .get(header::ACCEPT)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.contains("text/html"));
    if wants_html {
        return Html(ACCEPT_PAGE).into_response();
    }

    // Only a local page receives the secret that derives the channel keys.
    let key = is_local_peer(peer.ip()).then_some(state.host_key.as_str());
    Json(json!({ "name": "Anesa", "external": Value::Null, "key": key })).into_response()
}

async fn events<A: RemoteApi + 'static>(
    State(state): State<RemoteState<A>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    Path(id): Path<String>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, StatusCode> {
    if !state.limiter.check(peer.ip()) {
        return Err(StatusCode::TOO_MANY_REQUESTS);
    }
    let subscription = state
        .channels
        .subscribe(&state.host_key, &id)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    let receiver = subscription.subscribe();

    // Tuple order matters: the receiver drops before the subscription, so the
    // subscription sees zero receivers and removes the channel.
    let stream = futures::stream::unfold(
        (receiver, subscription),
        |(mut receiver, subscription)| async move {
            loop {
                match receiver.recv().await {
                    Ok(payload) => {
                        return Some((Ok(Event::default().data(payload)), (receiver, subscription)))
                    }
                    Err(RecvError::Lagged(_)) => continue,
                    Err(RecvError::Closed) => return None,
                }
            }
        },
    );

    Ok(Sse::new(stream).keep_alive(KeepAlive::default()))
}

async fn message<A: RemoteApi + 'static>(
    State(state): State<RemoteState<A>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    Path(id): Path<String>,
    body: Bytes,
) -> StatusCode {
    if !state.limiter.check(peer.ip()) {
        return StatusCode::TOO_MANY_REQUESTS;
    }
    if !is_valid_session(&id) {
        return StatusCode::BAD_REQUEST;
    }
    let Some(channel) = state.channels.get(&id) else {
        return StatusCode::NOT_FOUND;
    };
    let Ok(plaintext) = channel.decrypt(&body) else {
        return StatusCode::BAD_REQUEST;
    };
    let Ok(message) = serde_json::from_slice::<Value>(&plaintext) else {
        return StatusCode::BAD_REQUEST;
    };

    // Responses to host-initiated callback calls are not new requests.
    if state.callbacks.resolve(&message) {
        return StatusCode::NO_CONTENT;
    }

    let response = dispatch(&*state.api, message, &channel, &state.callbacks).await;
    if channel.post(&response).is_err() {
        return StatusCode::INTERNAL_SERVER_ERROR;
    }
    StatusCode::NO_CONTENT
}

/// Proxy `/webtorrent/{session}/...` and `/attachments/{session}/...` to the
/// local stream server. The session id must have an open channel.
async fn proxy_stream<A: RemoteApi + 'static>(
    State(state): State<RemoteState<A>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    Path((id, rest)): Path<(String, String)>,
    request: Request,
) -> Response {
    if !state.limiter.check(peer.ip()) {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }
    if !is_valid_session(&id) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    if state.channels.get(&id).is_none() {
        return StatusCode::NOT_FOUND.into_response();
    }
    let Some(port) = state.stream_port else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };

    let mut upstream = format!("http://127.0.0.1:{port}/{rest}");
    if let Some(query) = request.uri().query() {
        upstream.push('?');
        upstream.push_str(query);
    }

    let method = if request.method() == Method::HEAD {
        reqwest::Method::HEAD
    } else {
        reqwest::Method::GET
    };
    let mut builder = state.http.request(method, &upstream);
    for name in [
        header::RANGE,
        header::IF_RANGE,
        header::IF_NONE_MATCH,
        header::IF_MODIFIED_SINCE,
        header::ACCEPT,
    ] {
        if let Some(value) = request.headers().get(&name) {
            builder = builder.header(name, value.as_bytes());
        }
    }

    let response = match builder.send().await {
        Ok(response) => response,
        Err(error) => {
            log::debug!("Remote stream proxy failed: {error}");
            return StatusCode::BAD_GATEWAY.into_response();
        }
    };

    let status = response.status();
    let headers = response.headers().clone();
    let mut out = Response::new(Body::from_stream(response.bytes_stream()));
    *out.status_mut() = status;

    for name in [
        header::CONTENT_TYPE,
        header::CONTENT_LENGTH,
        header::CONTENT_RANGE,
        header::ACCEPT_RANGES,
        header::CACHE_CONTROL,
        header::ETAG,
        header::LAST_MODIFIED,
        header::CONTENT_DISPOSITION,
    ] {
        if let Some(value) = headers.get(&name) {
            out.headers_mut().insert(name, value.clone());
        }
    }

    out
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::remote::dispatch::RemoteArg;
    use async_trait::async_trait;

    struct NullApi;

    #[async_trait]
    impl RemoteApi for NullApi {
        async fn call(&self, _path: &[String], _args: Vec<RemoteArg>) -> Result<Value, String> {
            Ok(Value::Null)
        }
    }

    fn state(stream_port: Option<u16>) -> RemoteState<NullApi> {
        RemoteState {
            host_key: Arc::new("ab".repeat(32)),
            channels: ChannelRegistry::default(),
            api: Arc::new(NullApi),
            stream_port,
            http: reqwest::Client::new(),
            limiter: RateLimiter::for_remote_access(),
            callbacks: CallbackRegistry::default(),
        }
    }

    async fn spawn(app: Router) -> SocketAddr {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(
                listener,
                app.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .await
            .unwrap();
        });
        address
    }

    #[tokio::test]
    async fn proxies_stream_requests_for_an_open_channel() {
        let upstream = Router::new().route(
            "/stream/{token}/{hash}/{file_id}/{filename}",
            get(|headers: axum::http::HeaderMap| async move {
                let range = headers
                    .get(header::RANGE)
                    .and_then(|value| value.to_str().ok())
                    .unwrap_or("none")
                    .to_string();
                (
                    [
                        (header::CONTENT_TYPE, "video/x-matroska"),
                        (header::ACCEPT_RANGES, "bytes"),
                    ],
                    format!("range={range}"),
                )
            }),
        );
        let upstream = spawn(upstream).await;

        let state = state(Some(upstream.port()));
        let session = "123e4567-e89b-12d3-a456-426614174000";
        state
            .channels
            .get_or_create(&state.host_key, session)
            .unwrap();
        let remote = spawn(router(state)).await;

        let response = reqwest::Client::new()
            .get(format!(
                "http://{remote}/webtorrent/{session}/stream/token/abc/0/episode.mkv"
            ))
            .header(header::RANGE, "bytes=0-99")
            .send()
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()[header::CONTENT_TYPE], "video/x-matroska");
        assert_eq!(response.text().await.unwrap(), "range=bytes=0-99");
    }

    #[tokio::test]
    async fn rejects_proxy_requests_without_a_channel() {
        let state = state(Some(1));
        let remote = spawn(router(state)).await;

        let response = reqwest::Client::new()
            .get(format!(
                "http://{remote}/webtorrent/{}/stream/token/abc/0/episode.mkv",
                "123e4567-e89b-12d3-a456-426614174000"
            ))
            .send()
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn rejects_proxy_requests_without_a_stream_server() {
        let state = state(None);
        let session = "123e4567-e89b-12d3-a456-426614174000";
        state
            .channels
            .get_or_create(&state.host_key, session)
            .unwrap();
        let remote = spawn(router(state)).await;

        let response = reqwest::Client::new()
            .get(format!(
                "http://{remote}/webtorrent/{session}/stream/token/abc/0/episode.mkv"
            ))
            .send()
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn rejects_invalid_sessions_and_rate_limits_requests() {
        let mut state = state(Some(1));
        state.limiter = RateLimiter::new(2, 0.0);
        let remote = spawn(router(state)).await;
        let client = reqwest::Client::new();

        let invalid = client
            .get(format!(
                "http://{remote}/webtorrent/nope/stream/token/abc/0/ep.mkv"
            ))
            .send()
            .await
            .unwrap();
        assert_eq!(invalid.status(), StatusCode::BAD_REQUEST);

        let allowed = client
            .get(format!(
                "http://{remote}/webtorrent/{}/stream/token/abc/0/ep.mkv",
                "123e4567-e89b-12d3-a456-426614174000"
            ))
            .send()
            .await
            .unwrap();
        assert_eq!(allowed.status(), StatusCode::NOT_FOUND);

        let limited = client
            .get(format!(
                "http://{remote}/webtorrent/{}/stream/token/abc/0/ep.mkv",
                "123e4567-e89b-12d3-a456-426614174000"
            ))
            .send()
            .await
            .unwrap();
        assert_eq!(limited.status(), StatusCode::TOO_MANY_REQUESTS);
    }

    #[tokio::test]
    async fn discovery_serves_json_to_scripts_and_html_to_browsers() {
        let remote = spawn(router(state(None))).await;
        let client = reqwest::Client::new();

        let json = client
            .get(format!("http://{remote}/"))
            .send()
            .await
            .unwrap();
        assert_eq!(json.status(), StatusCode::OK);
        let body: Value = json.json().await.unwrap();
        assert_eq!(body["name"], "Anesa");
        assert!(body["key"].is_string());

        let html = client
            .get(format!("http://{remote}/"))
            .header(header::ACCEPT, "text/html,application/xhtml+xml")
            .send()
            .await
            .unwrap();
        assert_eq!(html.status(), StatusCode::OK);
        assert!(html
            .headers()
            .get(header::CONTENT_TYPE)
            .unwrap()
            .to_str()
            .unwrap()
            .starts_with("text/html"));
        assert!(html.text().await.unwrap().contains("Anesa Remote"));
    }
}
