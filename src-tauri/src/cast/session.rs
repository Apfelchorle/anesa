//! High-level CASTV2 session: connect, launch a receiver, load media.
//!
//! Mirrors the subset of `torrent-client/chromecast/lib/senders/` needed to
//! start playback on a Chromecast. Request ids correlate JSON responses;
//! heartbeat `PING` messages are answered automatically while waiting.

use std::time::Duration;

use serde::Deserialize;
use serde_json::{json, Value};

use super::castv2::{namespace, CastConnection, CastMessage, Payload};

/// Default Media Receiver.
pub const DEFAULT_MEDIA_RECEIVER: &str = "CC1AD845";
const RESPONSE_TIMEOUT: Duration = Duration::from_secs(15);
const SENDER_ID: &str = "sender-0";
const RECEIVER_ID: &str = "receiver-0";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Application {
    pub app_id: String,
    pub session_id: String,
    pub transport_id: String,
    #[serde(default)]
    pub display_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaStatus {
    #[serde(default)]
    pub media_session_id: Option<i64>,
    #[serde(default)]
    pub player_state: Option<String>,
}

pub struct CastSession {
    connection: CastConnection,
    request_id: i64,
    transport_id: String,
    session_id: String,
    application: Application,
}

impl CastSession {
    /// Connect and launch the default media receiver.
    pub async fn start(host: &str, port: u16) -> Result<Self, String> {
        Self::start_app(host, port, DEFAULT_MEDIA_RECEIVER).await
    }

    /// Connect and launch `app_id`.
    pub async fn start_app(host: &str, port: u16, app_id: &str) -> Result<Self, String> {
        let connection = CastConnection::connect(host, port).await?;
        let mut session = Self {
            connection,
            request_id: 0,
            transport_id: String::new(),
            session_id: String::new(),
            application: Application {
                app_id: app_id.to_string(),
                session_id: String::new(),
                transport_id: String::new(),
                display_name: String::new(),
            },
        };

        session.connect_channel(RECEIVER_ID).await?;
        let application = session.launch(app_id).await?;
        session.connect_channel(&application.transport_id).await?;

        Ok(Self {
            connection: session.connection,
            request_id: session.request_id,
            transport_id: application.transport_id.clone(),
            session_id: application.session_id.clone(),
            application,
        })
    }

    pub fn application(&self) -> &Application {
        &self.application
    }

    pub fn transport_id(&self) -> &str {
        &self.transport_id
    }

    pub fn session_id(&self) -> &str {
        &self.session_id
    }

    async fn connect_channel(&mut self, destination: &str) -> Result<(), String> {
        let message = CastMessage::text(
            SENDER_ID,
            destination,
            namespace::CONNECTION,
            json!({ "type": "CONNECT", "origin": {} }).to_string(),
        );
        self.connection.send(&message).await
    }

    fn next_request_id(&mut self) -> i64 {
        self.request_id += 1;
        self.request_id
    }

    async fn launch(&mut self, app_id: &str) -> Result<Application, String> {
        let request_id = self.next_request_id();
        self.send_json(
            RECEIVER_ID,
            namespace::RECEIVER,
            &json!({ "type": "LAUNCH", "appId": app_id, "requestId": request_id }),
        )
        .await?;

        let response = self.wait_for(request_id).await?;
        if response.get("type").and_then(Value::as_str) != Some("RECEIVER_STATUS") {
            return Err(format!(
                "Unexpected launch response: {}",
                response
                    .get("type")
                    .and_then(Value::as_str)
                    .unwrap_or("unknown")
            ));
        }

        let application = response
            .pointer("/status/applications/0")
            .ok_or("Receiver did not return an application")?;
        serde_json::from_value(application.clone())
            .map_err(|error| format!("Invalid receiver application: {error}"))
    }

    /// Load a media URL on the launched receiver.
    pub async fn load(&mut self, url: &str, content_type: &str) -> Result<MediaStatus, String> {
        let request_id = self.next_request_id();
        self.send_json(
            &self.transport_id.clone(),
            namespace::MEDIA,
            &json!({
                "type": "LOAD",
                "requestId": request_id,
                "media": {
                    "contentId": url,
                    "contentType": content_type,
                    "streamType": "BUFFERED"
                }
            }),
        )
        .await?;

        let response = self.wait_for(request_id).await?;
        if response.get("type").and_then(Value::as_str) != Some("MEDIA_STATUS") {
            return Err(format!(
                "Unexpected load response: {}",
                response
                    .get("type")
                    .and_then(Value::as_str)
                    .unwrap_or("unknown")
            ));
        }

        let status = response
            .pointer("/status/0")
            .ok_or("Receiver did not return a media status")?;
        serde_json::from_value(status.clone())
            .map_err(|error| format!("Invalid media status: {error}"))
    }

    async fn send_json(
        &mut self,
        destination: &str,
        namespace: &str,
        payload: &Value,
    ) -> Result<(), String> {
        let message = CastMessage::text(SENDER_ID, destination, namespace, payload.to_string());
        self.connection.send(&message).await
    }

    /// Read messages until a response with `request_id` arrives, answering
    /// heartbeats and recording receiver status along the way.
    async fn wait_for(&mut self, request_id: i64) -> Result<Value, String> {
        let deadline = tokio::time::Instant::now() + RESPONSE_TIMEOUT;
        loop {
            let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
            if remaining.is_zero() {
                return Err("Timed out waiting for the cast device".into());
            }

            let message = tokio::time::timeout(remaining, self.connection.recv())
                .await
                .map_err(|_| "Timed out waiting for the cast device".to_string())??;

            let Payload::Text(text) = message.payload else {
                continue;
            };
            let Ok(value) = serde_json::from_str::<Value>(&text) else {
                continue;
            };

            match value.get("type").and_then(Value::as_str) {
                Some("PING") => {
                    let pong = CastMessage::text(
                        SENDER_ID,
                        message.destination_id,
                        namespace::HEARTBEAT,
                        json!({ "type": "PONG" }).to_string(),
                    );
                    self.connection.send(&pong).await?;
                }
                _ if value.get("requestId").and_then(Value::as_i64) == Some(request_id) => {
                    return Ok(value);
                }
                _ => {}
            }
        }
    }

    /// Send a close message and terminate the channel.
    pub async fn close(mut self) -> Result<(), String> {
        let message = CastMessage::text(
            SENDER_ID,
            &self.transport_id,
            namespace::CONNECTION,
            json!({ "type": "CLOSE" }).to_string(),
        );
        self.connection.send(&message).await?;
        let receiver = CastMessage::text(
            SENDER_ID,
            RECEIVER_ID,
            namespace::RECEIVER,
            json!({ "type": "STOP" }).to_string(),
        );
        self.connection.send(&receiver).await
    }
}

/// Parse a receiver status payload into its applications.
pub fn applications_from_status(value: &Value) -> Vec<Application> {
    value
        .pointer("/status/applications")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| serde_json::from_value(item.clone()).ok())
                .collect()
        })
        .unwrap_or_default()
}

/// Cast sessions keyed by device host.
#[derive(Default)]
pub struct Sessions {
    inner: tokio::sync::Mutex<std::collections::HashMap<String, CastSession>>,
}

impl Sessions {
    /// Start a session if needed and load `url`.
    pub async fn play(&self, host: &str, url: &str, content_type: &str) -> Result<(), String> {
        self.play_on(host, super::castv2::DEFAULT_PORT, url, content_type)
            .await
    }

    /// Like [`play`](Self::play) with an explicit CASTV2 port.
    pub async fn play_on(
        &self,
        host: &str,
        port: u16,
        url: &str,
        content_type: &str,
    ) -> Result<(), String> {
        let mut sessions = self.inner.lock().await;
        if !sessions.contains_key(host) {
            let session = CastSession::start(host, port).await?;
            sessions.insert(host.to_string(), session);
        }
        let session = sessions
            .get_mut(host)
            .ok_or_else(|| "Cast session disappeared".to_string())?;
        session.load(url, content_type).await?;
        Ok(())
    }

    /// Close and forget the session for `host`.
    pub async fn close(&self, host: &str) {
        let session = self.inner.lock().await.remove(host);
        if let Some(session) = session {
            if let Err(error) = session.close().await {
                log::debug!("Failed to close cast session: {error}");
            }
        }
    }

    pub async fn is_active(&self, host: &str) -> bool {
        self.inner.lock().await.contains_key(host)
    }
}

/// Normalize a `cast://<host>` display host to a network host.
pub fn cast_host(raw: &str) -> Result<String, String> {
    let raw = raw.trim();
    let raw = raw.strip_prefix("cast://").unwrap_or(raw);
    let candidate = raw.split('/').next().unwrap_or_default();
    let candidate = candidate
        .strip_prefix('[')
        .and_then(|value| value.strip_suffix(']'))
        .unwrap_or(candidate);
    if candidate.is_empty() {
        return Err("Invalid cast host".into());
    }
    let valid = candidate.parse::<std::net::IpAddr>().is_ok()
        || candidate
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'));
    if !valid {
        return Err("Invalid cast host".into());
    }
    Ok(candidate.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_receiver_status() {
        let value = json!({
            "type": "RECEIVER_STATUS",
            "requestId": 2,
            "status": {
                "applications": [{
                    "appId": "CC1AD845",
                    "sessionId": "session-1",
                    "transportId": "transport-1",
                    "displayName": "Default Media Receiver"
                }]
            }
        });
        let applications = applications_from_status(&value);
        assert_eq!(applications.len(), 1);
        assert_eq!(applications[0].transport_id, "transport-1");
        assert_eq!(applications[0].session_id, "session-1");
    }

    #[test]
    fn parses_media_status() {
        let status: MediaStatus =
            serde_json::from_value(json!({ "mediaSessionId": 7, "playerState": "PLAYING" }))
                .unwrap();
        assert_eq!(status.media_session_id, Some(7));
        assert_eq!(status.player_state.as_deref(), Some("PLAYING"));
    }

    async fn read_message(
        tls: &mut tokio_rustls::server::TlsStream<tokio::net::TcpStream>,
    ) -> CastMessage {
        use tokio::io::AsyncReadExt;
        let mut header = [0u8; 4];
        tls.read_exact(&mut header).await.unwrap();
        let mut body = vec![0u8; u32::from_be_bytes(header) as usize];
        tls.read_exact(&mut body).await.unwrap();
        CastMessage::decode(&body).unwrap()
    }

    async fn write_message(
        tls: &mut tokio_rustls::server::TlsStream<tokio::net::TcpStream>,
        message: CastMessage,
    ) {
        use tokio::io::AsyncWriteExt;
        let body = message.encode();
        tls.write_all(&(body.len() as u32).to_be_bytes())
            .await
            .unwrap();
        tls.write_all(&body).await.unwrap();
        tls.flush().await.unwrap();
    }

    /// Minimal cast device: answers CONNECT, LAUNCH, and LOAD.
    async fn mock_device() -> u16 {
        let cert = rcgen::generate_simple_self_signed(vec!["localhost".to_string()]).unwrap();
        let cert_der = cert.cert.der().clone();
        let key = rustls::pki_types::PrivatePkcs8KeyDer::from(cert.signing_key.serialize_der());
        let config = rustls::ServerConfig::builder()
            .with_no_client_auth()
            .with_single_cert(vec![cert_der], key.into())
            .unwrap();

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move {
            let (tcp, _) = listener.accept().await.unwrap();
            let acceptor = tokio_rustls::TlsAcceptor::from(std::sync::Arc::new(config));
            let mut tls = acceptor.accept(tcp).await.unwrap();

            loop {
                let message = read_message(&mut tls).await;
                let Payload::Text(text) = &message.payload else {
                    continue;
                };
                let value: Value = serde_json::from_str(text).unwrap();
                let request_id = value.get("requestId").cloned();
                let kind = value
                    .get("type")
                    .and_then(Value::as_str)
                    .unwrap_or_default();

                let response = match (message.namespace.as_str(), kind) {
                    (namespace::RECEIVER, "LAUNCH") => json!({
                        "type": "RECEIVER_STATUS",
                        "requestId": request_id,
                        "status": {
                            "applications": [{
                                "appId": "CC1AD845",
                                "sessionId": "session-1",
                                "transportId": "transport-1",
                                "displayName": "Default Media Receiver"
                            }]
                        }
                    }),
                    (namespace::MEDIA, "LOAD") => json!({
                        "type": "MEDIA_STATUS",
                        "requestId": request_id,
                        "status": [{ "mediaSessionId": 7, "playerState": "PLAYING" }]
                    }),
                    _ => continue,
                };

                write_message(
                    &mut tls,
                    CastMessage::text(
                        "receiver-0",
                        "sender-0",
                        message.namespace,
                        response.to_string(),
                    ),
                )
                .await;
            }
        });
        port
    }

    #[tokio::test]
    async fn launches_and_loads_media_on_a_mock_device() {
        let port = mock_device().await;
        let mut session = CastSession::start("127.0.0.1", port).await.unwrap();
        assert_eq!(session.transport_id(), "transport-1");
        assert_eq!(session.session_id(), "session-1");

        let status = session
            .load(
                "http://127.0.0.1:1234/stream/token/hash/0/ep.mkv",
                "video/x-matroska",
            )
            .await
            .unwrap();
        assert_eq!(status.media_session_id, Some(7));
        assert_eq!(status.player_state.as_deref(), Some("PLAYING"));
    }

    #[test]
    fn normalizes_cast_hosts() {
        assert_eq!(cast_host("cast://192.168.1.20").unwrap(), "192.168.1.20");
        assert_eq!(cast_host("cast://[::1]").unwrap(), "::1");
        assert_eq!(cast_host("tv.local").unwrap(), "tv.local");
        assert!(cast_host("").is_err());
        assert!(cast_host("bad host").is_err());
    }

    #[tokio::test]
    async fn plays_and_closes_a_session_on_a_mock_device() {
        let port = mock_device().await;
        let host = "127.0.0.1";
        let sessions = Sessions::default();

        sessions
            .play_on(
                host,
                port,
                "http://127.0.0.1:1234/stream/t/h/0/ep.mkv",
                "video/x-matroska",
            )
            .await
            .unwrap();
        assert!(sessions.is_active(host).await);

        sessions.close(host).await;
        assert!(!sessions.is_active(host).await);
    }
}
