//! High-level CASTV2 session: connect, join/launch the UrlCast receiver,
//! load media, forward tracks/subtitles/attachments, and manage DLNA playback.
//!
//! Mirrors `torrent-client/chromecast` and `torrent-client/dlna`: a
//! request-response actor with heartbeat keepalive, receiver `GET_STATUS` and
//! `F433D22E` UrlCast join/launch, URL-channel JSON messages, and DLNA SOAP
//! playback. The Tauri `cast_play` promise stays pending until the renderer
//! closes or `cast_close` stops it, matching the upstream `await close`.

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, Mutex as StdMutex};
use std::time::Duration;

use serde::Deserialize;
use serde_json::{json, Value};
use tokio::sync::{broadcast, mpsc, oneshot, watch, Mutex};
use tokio::task::JoinHandle;

use super::castv2::{namespace, CastConnection, CastMessage, Payload};
use super::chromecast::{CastDevice, Discovery};
use super::dlna::{self, DlnaDevice};
use crate::torrent::{SubtitleCue, SubtitleSubscription, TorrentBackend};

/// URL-Cast custom receiver app id used by Hayase.
pub const URL_CAST_APP_ID: &str = "F433D22E";
/// Legacy default media receiver id, kept for reference/diagnostics.
pub const DEFAULT_MEDIA_RECEIVER: &str = "CC1AD845";

const RESPONSE_TIMEOUT: Duration = Duration::from_secs(15);
const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(5);
const HEARTBEAT_TIMEOUT: Duration = Duration::from_secs(15);
const CLOSE_STOP_TIMEOUT: Duration = Duration::from_secs(5);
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

/// Display host scheme routing, matching upstream `playDisplay`/`closeDisplay`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CastTarget {
    Chromecast(String),
    Dlna(String),
}

fn normalize_network_host(raw: &str) -> Result<String, String> {
    let candidate = raw.trim().split('/').next().unwrap_or_default();
    let candidate = candidate
        .strip_prefix('[')
        .and_then(|value| value.strip_suffix(']'))
        .unwrap_or(candidate);
    if candidate.is_empty() {
        return Err("Invalid cast host".into());
    }
    let valid = candidate.parse::<IpAddr>().is_ok()
        || candidate
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'));
    if !valid {
        return Err("Invalid cast host".into());
    }
    Ok(candidate.to_string())
}

/// Route a full display host (`cast://...` or `dlna://...`). Unknown schemes
/// resolve to `None`, matching upstream `playDisplay`/`closeDisplay` returning
/// `undefined` for unrecognised hosts.
pub fn parse_display_target(raw: &str) -> Result<Option<CastTarget>, String> {
    let raw = raw.trim();
    if let Some(host) = raw.strip_prefix("cast://") {
        return Ok(Some(CastTarget::Chromecast(normalize_network_host(host)?)));
    }
    if let Some(host) = raw.strip_prefix("dlna://") {
        return Ok(Some(CastTarget::Dlna(normalize_network_host(host)?)));
    }
    Ok(None)
}

/// Normalize a `cast://<host>` display host to a network host.
pub fn cast_host(raw: &str) -> Result<String, String> {
    let raw = raw.trim();
    let raw = raw.strip_prefix("cast://").unwrap_or(raw);
    normalize_network_host(raw)
}

struct Outgoing {
    message: CastMessage,
    ack: oneshot::Sender<Result<(), String>>,
}

struct ClientShared {
    pending: StdMutex<HashMap<(String, i64), oneshot::Sender<Value>>>,
    closed_tx: watch::Sender<bool>,
    events_tx: broadcast::Sender<CastMessage>,
}

impl ClientShared {
    fn is_closed(&self) -> bool {
        *self.closed_tx.borrow()
    }

    fn mark_closed(&self) {
        let pending: Vec<_> = self
            .pending
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .drain()
            .map(|(_, sender)| sender)
            .collect();
        drop(pending);
        let _ = self.closed_tx.send(true);
    }
}

async fn wait_closed(rx: &mut watch::Receiver<bool>) {
    if *rx.borrow() {
        return;
    }
    loop {
        if rx.changed().await.is_err() {
            return;
        }
        if *rx.borrow() {
            return;
        }
    }
}

async fn send_through(writer: &mpsc::Sender<Outgoing>, message: CastMessage) -> Result<(), String> {
    let (ack_tx, ack_rx) = oneshot::channel();
    writer
        .send(Outgoing {
            message,
            ack: ack_tx,
        })
        .await
        .map_err(|_| "Cast connection closed".to_string())?;
    match ack_rx.await {
        Ok(result) => result,
        Err(_) => Err("Cast connection closed".into()),
    }
}

async fn handle_incoming(
    message: CastMessage,
    writer: &mpsc::Sender<Outgoing>,
    shared: &Arc<ClientShared>,
) -> bool {
    let Payload::Text(text) = &message.payload else {
        return true;
    };
    let Ok(value) = serde_json::from_str::<Value>(text) else {
        return true;
    };
    let kind = value.get("type").and_then(Value::as_str);

    if message.namespace == namespace::HEARTBEAT && kind == Some("PING") {
        let pong = CastMessage::text(
            message.destination_id.clone(),
            message.source_id.clone(),
            namespace::HEARTBEAT,
            json!({ "type": "PONG" }).to_string(),
        );
        let _ = send_through(writer, pong).await;
        return true;
    }

    if message.namespace == namespace::CONNECTION && kind == Some("CLOSE") {
        shared.mark_closed();
        return false;
    }

    let _ = shared.events_tx.send(message.clone());

    if let Some(request_id) = value.get("requestId").and_then(Value::as_i64) {
        let key = (message.namespace.clone(), request_id);
        let sender = shared
            .pending
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .remove(&key);
        if let Some(sender) = sender {
            let mut response = value;
            if let Some(object) = response.as_object_mut() {
                object.remove("requestId");
            }
            let _ = sender.send(response);
        }
    }
    true
}

async fn heartbeat_loop(shared: Arc<ClientShared>, writer: mpsc::Sender<Outgoing>) {
    let mut closed_rx = shared.closed_tx.subscribe();
    let mut events = shared.events_tx.subscribe();

    loop {
        if *closed_rx.borrow() {
            break;
        }
        let ping = CastMessage::text(
            SENDER_ID,
            RECEIVER_ID,
            namespace::HEARTBEAT,
            json!({ "type": "PING" }).to_string(),
        );
        if send_through(&writer, ping).await.is_err() {
            break;
        }

        let timeout = tokio::time::sleep(HEARTBEAT_TIMEOUT);
        tokio::pin!(timeout);
        let mut pong = false;
        loop {
            if *closed_rx.borrow() {
                return;
            }
            tokio::select! {
                _ = &mut timeout => break,
                _ = wait_closed(&mut closed_rx) => return,
                event = events.recv() => match event {
                    Ok(message) if message.namespace == namespace::HEARTBEAT => {
                        if let Payload::Text(text) = &message.payload {
                            if let Ok(value) = serde_json::from_str::<Value>(text) {
                                if value.get("type").and_then(Value::as_str) == Some("PONG") {
                                    pong = true;
                                    break;
                                }
                            }
                        }
                    }
                    Ok(_) => {}
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => return,
                }
            }
        }

        if !pong {
            if *closed_rx.borrow() {
                return;
            }
            shared.mark_closed();
            break;
        }

        if *closed_rx.borrow() {
            return;
        }
        tokio::select! {
            _ = wait_closed(&mut closed_rx) => return,
            _ = tokio::time::sleep(HEARTBEAT_INTERVAL) => {}
        }
    }

    shared.mark_closed();
}

struct CastClientInner {
    shared: Arc<ClientShared>,
    writer: mpsc::Sender<Outgoing>,
    heartbeat_started: AtomicBool,
}

impl Drop for CastClientInner {
    fn drop(&mut self) {
        self.shared.mark_closed();
    }
}

#[derive(Clone)]
struct CastClient {
    inner: Arc<CastClientInner>,
}

impl CastClient {
    async fn connect(host: &str, port: u16) -> Result<Self, String> {
        let connection = CastConnection::connect(host, port).await?;
        let (mut reader, mut writer) = connection.into_split();
        let (writer_tx, mut writer_rx) = mpsc::channel::<Outgoing>(256);
        let (closed_tx, _) = watch::channel(false);
        let (events_tx, _) = broadcast::channel(256);
        let shared = Arc::new(ClientShared {
            pending: StdMutex::new(HashMap::new()),
            closed_tx,
            events_tx,
        });

        {
            let shared = Arc::clone(&shared);
            tokio::spawn(async move {
                let mut closed_rx = shared.closed_tx.subscribe();
                loop {
                    if *closed_rx.borrow() {
                        break;
                    }
                    let outgoing = tokio::select! {
                        changed = closed_rx.changed() => {
                            let _ = changed;
                            if *closed_rx.borrow() { break; }
                            continue;
                        }
                        item = writer_rx.recv() => match item {
                            Some(item) => item,
                            None => break,
                        },
                    };
                    let result = writer.send(&outgoing.message).await;
                    let failed = result.is_err();
                    let _ = outgoing.ack.send(result);
                    if failed {
                        break;
                    }
                }
                shared.mark_closed();
            });
        }

        {
            let shared = Arc::clone(&shared);
            let writer_tx = writer_tx.clone();
            tokio::spawn(async move {
                let mut closed_rx = shared.closed_tx.subscribe();
                loop {
                    if *closed_rx.borrow() {
                        break;
                    }
                    let message = tokio::select! {
                        changed = closed_rx.changed() => {
                            let _ = changed;
                            if *closed_rx.borrow() { break; }
                            continue;
                        }
                        result = reader.recv() => match result {
                            Ok(message) => message,
                            Err(error) => {
                                log::debug!("Cast connection read ended: {error}");
                                break;
                            }
                        },
                    };
                    if !handle_incoming(message, &writer_tx, &shared).await {
                        break;
                    }
                }
                shared.mark_closed();
            });
        }

        Ok(Self {
            inner: Arc::new(CastClientInner {
                shared,
                writer: writer_tx,
                heartbeat_started: AtomicBool::new(false),
            }),
        })
    }

    fn start_heartbeat(&self) {
        if self.inner.heartbeat_started.swap(true, Ordering::SeqCst) {
            return;
        }
        let shared = Arc::clone(&self.inner.shared);
        let writer = self.inner.writer.clone();
        tokio::spawn(async move {
            heartbeat_loop(shared, writer).await;
        });
    }

    async fn send_text(
        &self,
        source_id: &str,
        destination_id: &str,
        namespace: &str,
        payload: &Value,
    ) -> Result<(), String> {
        if self.inner.shared.is_closed() {
            return Err("Cast connection closed".into());
        }
        send_through(
            &self.inner.writer,
            CastMessage::text(source_id, destination_id, namespace, payload.to_string()),
        )
        .await
    }

    async fn request(
        &self,
        source_id: &str,
        destination_id: &str,
        namespace: &str,
        request_id: i64,
        payload: Value,
    ) -> Result<Value, String> {
        let mut object = match payload {
            Value::Object(object) => object,
            _ => return Err("Invalid cast request".into()),
        };
        object.insert("requestId".into(), Value::from(request_id));
        if self.inner.shared.is_closed() {
            return Err("Cast connection closed".into());
        }

        let key = (namespace.to_string(), request_id);
        let (sender, receiver) = oneshot::channel();
        self.inner
            .shared
            .pending
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .insert(key.clone(), sender);

        let message = CastMessage::text(
            source_id,
            destination_id,
            namespace,
            Value::Object(object).to_string(),
        );
        if let Err(error) = send_through(&self.inner.writer, message).await {
            self.inner
                .shared
                .pending
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .remove(&key);
            return Err(error);
        }

        let mut closed_rx = self.inner.shared.closed_tx.subscribe();
        if *closed_rx.borrow() {
            self.inner
                .shared
                .pending
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .remove(&key);
            return Err("Cast connection closed".into());
        }

        tokio::select! {
            biased;
            response = receiver => match response {
                Ok(value) => {
                    if value.get("type").and_then(Value::as_str) == Some("INVALID_REQUEST") {
                        Err(format!(
                            "Invalid request: {}",
                            value.get("reason").and_then(Value::as_str).unwrap_or("")
                        ))
                    } else {
                        Ok(value)
                    }
                }
                Err(_) => Err("Cast connection closed".into()),
            },
            _ = wait_closed(&mut closed_rx) => Err("Cast connection closed".into()),
            _ = tokio::time::sleep(RESPONSE_TIMEOUT) => {
                self.inner
                    .shared
                    .pending
                    .lock()
                    .unwrap_or_else(|error| error.into_inner())
                    .remove(&key);
                Err("Timed out waiting for the cast device".into())
            }
        }
    }

    async fn closed(&self) {
        let mut closed_rx = self.inner.shared.closed_tx.subscribe();
        wait_closed(&mut closed_rx).await;
    }

    fn is_closed(&self) -> bool {
        self.inner.shared.is_closed()
    }

    fn shutdown(&self) {
        self.inner.shared.mark_closed();
    }
}

fn next_request_id(counter: &AtomicI64) -> i64 {
    counter.fetch_add(1, Ordering::SeqCst) + 1
}

/// A connected UrlCast session.
pub struct CastSession {
    client: CastClient,
    application: Application,
    sender_id: String,
    receiver_counter: AtomicI64,
    media_counter: AtomicI64,
    subtitle_task: Mutex<Option<JoinHandle<()>>>,
}

impl CastSession {
    /// Connect, join an existing UrlCast session or launch it, and open the
    /// application sender channel.
    pub async fn start(host: &str, port: u16) -> Result<Self, String> {
        let client = CastClient::connect(host, port).await?;

        client
            .send_text(
                SENDER_ID,
                RECEIVER_ID,
                namespace::CONNECTION,
                &json!({ "type": "CONNECT" }),
            )
            .await?;
        client.start_heartbeat();

        let receiver_counter = AtomicI64::new(0);
        let media_counter = AtomicI64::new(0);

        let status_id = next_request_id(&receiver_counter);
        let status = client
            .request(
                SENDER_ID,
                RECEIVER_ID,
                namespace::RECEIVER,
                status_id,
                json!({ "type": "GET_STATUS" }),
            )
            .await?;
        let applications = applications_from_status(&status);

        let application = if applications
            .first()
            .map(|application| application.app_id.as_str())
            == Some(URL_CAST_APP_ID)
        {
            applications[0].clone()
        } else {
            let launch_id = next_request_id(&receiver_counter);
            let response = client
                .request(
                    SENDER_ID,
                    RECEIVER_ID,
                    namespace::RECEIVER,
                    launch_id,
                    json!({ "type": "LAUNCH", "appId": URL_CAST_APP_ID }),
                )
                .await?;
            if response.get("type").and_then(Value::as_str) == Some("LAUNCH_ERROR") {
                return Err(format!(
                    "Launch failed. Reason: {}",
                    response.get("reason").and_then(Value::as_str).unwrap_or("")
                ));
            }
            applications_from_status(&response)
                .into_iter()
                .find(|application| application.app_id == URL_CAST_APP_ID)
                .ok_or_else(|| "Receiver did not return an application".to_string())?
        };

        let sender_id = format!("client-{}", rand::random::<u32>() % 1_000_000);
        let session = Self {
            client,
            application,
            sender_id,
            receiver_counter,
            media_counter,
            subtitle_task: Mutex::new(None),
        };
        session
            .client
            .send_text(
                &session.sender_id,
                &session.application.transport_id,
                namespace::CONNECTION,
                &json!({ "type": "CONNECT" }),
            )
            .await?;
        Ok(session)
    }

    pub fn application(&self) -> &Application {
        &self.application
    }

    pub fn transport_id(&self) -> &str {
        &self.application.transport_id
    }

    pub fn session_id(&self) -> &str {
        &self.application.session_id
    }

    /// Load a media object on the UrlCast receiver. Defaults mirror the
    /// upstream MediaController (`autoplay`, `currentTime`, `activeTrackIds`,
    /// `repeatMode`).
    pub async fn load(&self, media: Value) -> Result<MediaStatus, String> {
        if !media.is_object() {
            return Err("Invalid cast media".into());
        }
        let request_id = next_request_id(&self.media_counter);
        let payload = json!({
            "type": "LOAD",
            "autoplay": true,
            "currentTime": 0,
            "activeTrackIds": [],
            "repeatMode": "REPEAT_OFF",
            "media": media,
        });
        let response = self
            .client
            .request(
                &self.sender_id,
                &self.application.transport_id,
                namespace::MEDIA,
                request_id,
                payload,
            )
            .await?;
        match response.get("type").and_then(Value::as_str) {
            Some("LOAD_FAILED") => return Err("Load failed".into()),
            Some("LOAD_CANCELLED") => return Err("Load cancelled".into()),
            _ => {}
        }
        let status = response
            .pointer("/status/0")
            .ok_or_else(|| "Receiver did not return a media status".to_string())?;
        serde_json::from_value(status.clone())
            .map_err(|error| format!("Invalid media status: {error}"))
    }

    /// Send a JSON message on the UrlCast custom channel.
    pub async fn send_url(&self, payload: &Value) -> Result<(), String> {
        self.client
            .send_text(
                &self.sender_id,
                &self.application.transport_id,
                namespace::URL_CAST,
                payload,
            )
            .await
    }

    async fn stop_receiver(&self) -> Result<(), String> {
        let request_id = next_request_id(&self.receiver_counter);
        let response = self
            .client
            .request(
                SENDER_ID,
                RECEIVER_ID,
                namespace::RECEIVER,
                request_id,
                json!({
                    "type": "STOP",
                    "sessionId": self.application.session_id,
                }),
            )
            .await?;
        let _ = response;
        Ok(())
    }

    /// Stop the receiver session, send platform CLOSE, and tear down the TLS
    /// connection.
    pub async fn close(&self) -> Result<(), String> {
        if let Some(task) = self.subtitle_task.lock().await.take() {
            task.abort();
        }
        let stop = tokio::time::timeout(CLOSE_STOP_TIMEOUT, self.stop_receiver()).await;
        match stop {
            Ok(Ok(())) => {}
            Ok(Err(error)) => log::debug!("Failed to stop cast receiver session: {error}"),
            Err(_) => log::debug!("Timed out stopping cast receiver session"),
        }
        let close = tokio::time::timeout(
            Duration::from_secs(2),
            self.client.send_text(
                SENDER_ID,
                RECEIVER_ID,
                namespace::CONNECTION,
                &json!({ "type": "CLOSE" }),
            ),
        )
        .await;
        if let Ok(Err(error)) = close {
            log::debug!("Failed to send cast CLOSE: {error}");
        }
        self.client.shutdown();
        Ok(())
    }

    async fn replace_subtitle_task(&self, task: JoinHandle<()>) {
        if let Some(previous) = self.subtitle_task.lock().await.replace(task) {
            previous.abort();
        }
    }

    pub async fn closed(&self) {
        self.client.closed().await;
    }

    pub fn is_closed(&self) -> bool {
        self.client.is_closed()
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

async fn send_subtitle(session: &Arc<CastSession>, cue: SubtitleCue) -> Result<(), String> {
    session
        .send_url(&json!({
            "type": "subtitle",
            "subtitle": {
                "text": cue.text,
                "time": cue.time,
                "duration": cue.duration,
            },
            "trackNumber": cue.track_number,
        }))
        .await
}

/// Cast sessions keyed by raw network host.
pub struct Sessions {
    discovery: Discovery,
    port: u16,
    chromecast: Mutex<HashMap<String, Arc<CastSession>>>,
}

impl Default for Sessions {
    fn default() -> Self {
        Self::new(Discovery::default())
    }
}

impl Sessions {
    pub fn new(discovery: Discovery) -> Self {
        Self {
            discovery,
            port: super::castv2::DEFAULT_PORT,
            chromecast: Mutex::new(HashMap::new()),
        }
    }

    fn with_port(discovery: Discovery, port: u16) -> Self {
        Self {
            discovery,
            port,
            chromecast: Mutex::new(HashMap::new()),
        }
    }

    pub fn discovery(&self) -> &Discovery {
        &self.discovery
    }

    async fn session_for(&self, host: &str) -> Result<Arc<CastSession>, String> {
        let existing = self.chromecast.lock().await.get(host).cloned();
        if let Some(session) = existing {
            if !session.is_closed() {
                return Ok(session);
            }
        }

        let created = Arc::new(CastSession::start(host, self.port).await?);
        let mut sessions = self.chromecast.lock().await;
        if let Some(existing) = sessions.get(host).cloned() {
            if !existing.is_closed() {
                return Ok(existing);
            }
        }
        sessions.insert(host.to_string(), Arc::clone(&created));
        Ok(created)
    }

    async fn remove_session(&self, host: &str, session: &Arc<CastSession>) -> bool {
        let mut sessions = self.chromecast.lock().await;
        let matches = sessions
            .get(host)
            .map(|current| Arc::ptr_eq(current, session))
            .unwrap_or(false);
        if matches {
            sessions.remove(host);
        }
        matches
    }

    async fn play_chromecast(
        &self,
        host: &str,
        backend: Arc<dyn TorrentBackend>,
        hash: &str,
        id: usize,
        media: Value,
    ) -> Result<(), String> {
        let session = self.session_for(host).await?;
        let result = async {
            session.load(media).await?;

            let tracks = backend.tracks(hash, id).await?;
            session
                .send_url(&json!({ "type": "tracks", "tracks": tracks }))
                .await?;

            let subscription: SubtitleSubscription = backend.subtitle_stream(hash, id).await?;
            let SubtitleSubscription { cues, mut receiver } = subscription;
            for cue in cues {
                send_subtitle(&session, cue).await?;
            }
            let session_clone = Arc::clone(&session);
            let task = tokio::spawn(async move {
                let closed = session_clone.closed();
                tokio::pin!(closed);
                loop {
                    tokio::select! {
                        _ = &mut closed => break,
                        cue = receiver.recv() => match cue {
                            Ok(cue) => {
                                if send_subtitle(&session_clone, cue).await.is_err() {
                                    break;
                                }
                            }
                            Err(broadcast::error::RecvError::Lagged(_)) => continue,
                            Err(broadcast::error::RecvError::Closed) => break,
                        }
                    }
                }
            });
            session.replace_subtitle_task(task).await;

            let attachments = backend.attachments(hash, id).await?;
            session
                .send_url(&json!({ "type": "attachments", "attachments": attachments }))
                .await?;

            session.closed().await;
            Ok(())
        }
        .await;

        let removed = self.remove_session(host, &session).await;
        if result.is_err() && removed {
            let _ = session.close().await;
        }
        result
    }

    async fn play_dlna(device: &DlnaDevice, media: &Value) -> Result<(), String> {
        dlna::play(device, media).await
    }

    /// Play media on a display host (`cast://...` or `dlna://...`). Unknown
    /// schemes resolve without doing anything; unknown hosts throw
    /// `No such player`, matching the upstream native bridge.
    pub async fn play(
        &self,
        display_host: &str,
        backend: Arc<dyn TorrentBackend>,
        hash: &str,
        id: usize,
        media: Value,
    ) -> Result<(), String> {
        match parse_display_target(display_host)? {
            None => Ok(()),
            Some(CastTarget::Chromecast(host)) => {
                if !self.discovery.knows_chromecast(&host) {
                    return Err("No such player".into());
                }
                self.play_chromecast(&host, backend, hash, id, media).await
            }
            Some(CastTarget::Dlna(host)) => {
                let device = self
                    .discovery
                    .dlna_device(&host)
                    .ok_or_else(|| "No such player".to_string())?;
                Self::play_dlna(&device, &media).await
            }
        }
    }

    /// Stop/close a display host. Unknown schemes resolve; unknown hosts throw
    /// `No such player`.
    pub async fn close(&self, display_host: &str) -> Result<(), String> {
        match parse_display_target(display_host)? {
            None => Ok(()),
            Some(CastTarget::Chromecast(host)) => {
                if !self.discovery.knows_chromecast(&host) {
                    return Err("No such player".into());
                }
                let session = self.chromecast.lock().await.remove(&host);
                if let Some(session) = session {
                    if let Err(error) = session.close().await {
                        log::debug!("Failed to close cast session: {error}");
                    }
                }
                Ok(())
            }
            Some(CastTarget::Dlna(host)) => {
                let device = self
                    .discovery
                    .dlna_device(&host)
                    .ok_or_else(|| "No such player".to_string())?;
                if let Err(error) = dlna::stop(&device).await {
                    log::debug!("DLNA stop error: {error}");
                }
                Ok(())
            }
        }
    }

    pub async fn is_active(&self, host: &str) -> bool {
        let host = host.strip_prefix("cast://").unwrap_or(host);
        self.chromecast.lock().await.contains_key(host)
    }
}

/// Display entries available for UI/debugging (also used by tests).
pub fn device_snapshot(discovery: &Discovery) -> Vec<CastDevice> {
    discovery.devices()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::torrent::{Attachment, SubtitleTrack};
    use async_trait::async_trait;
    use serde_json::json;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn parses_receiver_status() {
        let value = json!({
            "type": "RECEIVER_STATUS",
            "requestId": 2,
            "status": {
                "applications": [{
                    "appId": "F433D22E",
                    "sessionId": "session-1",
                    "transportId": "transport-1",
                    "displayName": "UrlCast"
                }]
            }
        });
        let applications = applications_from_status(&value);
        assert_eq!(applications.len(), 1);
        assert_eq!(applications[0].app_id, URL_CAST_APP_ID);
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

    #[test]
    fn normalizes_cast_hosts_and_display_targets() {
        assert_eq!(cast_host("cast://192.168.1.20").unwrap(), "192.168.1.20");
        assert_eq!(cast_host("cast://[::1]").unwrap(), "::1");
        assert_eq!(cast_host("tv.local").unwrap(), "tv.local");
        assert!(cast_host("").is_err());
        assert!(cast_host("bad host").is_err());

        assert_eq!(
            parse_display_target("cast://192.168.1.20").unwrap(),
            Some(CastTarget::Chromecast("192.168.1.20".into()))
        );
        assert_eq!(
            parse_display_target("dlna://192.168.1.40").unwrap(),
            Some(CastTarget::Dlna("192.168.1.40".into()))
        );
        assert_eq!(parse_display_target("PresentationRequest").unwrap(), None);
        assert_eq!(parse_display_target("youtube://abc").unwrap(), None);
    }

    struct MockBackend {
        subtitle_sent: Arc<AtomicUsize>,
        _sender: broadcast::Sender<SubtitleCue>,
    }

    #[async_trait]
    impl TorrentBackend for MockBackend {
        async fn add_torrent(
            &self,
            _source: crate::torrent::TorrentSource,
            _media_id: i64,
            _episode: i64,
            _background: bool,
            _folder_name: Option<String>,
        ) -> Result<Vec<crate::torrent::TorrentFile>, String> {
            Ok(vec![])
        }
        async fn active_torrents(&self) -> Result<Vec<crate::torrent::TorrentInfo>, String> {
            Ok(vec![])
        }
        async fn torrent_info(&self, _hash: &str) -> Result<crate::torrent::TorrentInfo, String> {
            Err("unused".into())
        }
        async fn file_info(&self, _hash: &str) -> Result<Vec<crate::torrent::FileInfo>, String> {
            Ok(vec![])
        }
        async fn peer_info(&self, _hash: &str) -> Result<Vec<crate::torrent::PeerInfo>, String> {
            Ok(vec![])
        }
        async fn trackers(
            &self,
            _hash: &str,
        ) -> Result<std::collections::BTreeMap<String, crate::torrent::TrackerStats>, String>
        {
            Ok(Default::default())
        }
        async fn protocol_status(
            &self,
            _hash: &str,
        ) -> Result<crate::torrent::ProtocolStatus, String> {
            Err("unused".into())
        }
        async fn security_report(
            &self,
            _remote_mode: &str,
            _remote_running: bool,
        ) -> Result<crate::torrent::TorrentSecurityReport, String> {
            Err("unused".into())
        }
        async fn library(&self) -> Result<Vec<crate::torrent::LibraryEntry>, String> {
            Ok(vec![])
        }
        async fn cached_torrents(&self) -> Result<Vec<String>, String> {
            Ok(vec![])
        }
        async fn rescan_torrents(&self, _hashes: &[String]) -> Result<(), String> {
            Ok(())
        }
        async fn delete_torrents(&self, _hashes: &[String]) -> Result<(), String> {
            Ok(())
        }
        async fn remove_background_torrents(&self, _hashes: &[String]) -> Result<(), String> {
            Ok(())
        }
        async fn check_available_space(&self, _path: Option<&str>) -> Result<u64, String> {
            Ok(0)
        }
        async fn check_incoming_connections(&self, _port: u16) -> Result<bool, String> {
            Ok(false)
        }
        async fn create_nzb(&self, _hash: &str, _url: &str) -> Result<(), String> {
            Ok(())
        }
        async fn create_http_webseed(
            &self,
            _hash: &str,
            _url: &str,
            _authorization: Option<&str>,
            _file_index: Option<usize>,
            _rate_limit: Option<u64>,
        ) -> Result<(), String> {
            Ok(())
        }
        fn stream_port(&self) -> u16 {
            1234
        }
        async fn update_settings(
            &self,
            _settings: &crate::torrent::ClientSettings,
        ) -> Result<(), String> {
            Ok(())
        }
        async fn set_download_dir(&self, _path: &str) -> Result<(), String> {
            Ok(())
        }
        async fn attachments(&self, _hash: &str, _id: usize) -> Result<Vec<Attachment>, String> {
            Ok(vec![Attachment {
                filename: "cover.jpg".into(),
                mimetype: "image/jpeg".into(),
                id: 0,
                url: "http://127.0.0.1:1234/attachment/t/h/0/0/cover.jpg".into(),
                lan: "http://192.168.1.20:1234/attachment/t/h/0/0/cover.jpg".into(),
            }])
        }
        async fn tracks(&self, _hash: &str, _id: usize) -> Result<Vec<SubtitleTrack>, String> {
            Ok(vec![SubtitleTrack {
                number: 2,
                language: "eng".into(),
                track_type: "subrip".into(),
                compressed: false,
                default: true,
                forced: false,
                name: Some("English".into()),
                header: None,
            }])
        }
        async fn chapters(
            &self,
            _hash: &str,
            _id: usize,
        ) -> Result<Vec<crate::torrent::Chapter>, String> {
            Ok(vec![])
        }
        async fn subtitle_stream(
            &self,
            _hash: &str,
            _id: usize,
        ) -> Result<SubtitleSubscription, String> {
            let (tx, rx) = broadcast::channel(8);
            let cues = vec![SubtitleCue {
                track_number: 2,
                text: "Cached".into(),
                time: 0.0,
                duration: 1000.0,
            }];
            let _ = self.subtitle_sent.fetch_add(1, Ordering::SeqCst);
            let _ = self._sender;
            let _ = tx.send(SubtitleCue {
                track_number: 2,
                text: "Live".into(),
                time: 2000.0,
                duration: 1000.0,
            });
            Ok(SubtitleSubscription { cues, receiver: rx })
        }
        async fn update_peer_counts(
            &self,
            _hashes: &[String],
        ) -> Result<Vec<crate::torrent::PeerCountScrape>, String> {
            Ok(vec![])
        }
    }

    async fn read_message(
        tls: &mut tokio_rustls::server::TlsStream<tokio::net::TcpStream>,
    ) -> Option<CastMessage> {
        use tokio::io::AsyncReadExt;
        let mut header = [0u8; 4];
        match tls.read_exact(&mut header).await {
            Ok(_) => {}
            Err(_) => return None,
        }
        let mut body = vec![0u8; u32::from_be_bytes(header) as usize];
        tls.read_exact(&mut body).await.ok()?;
        CastMessage::decode(&body).ok()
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

    #[derive(Debug, Clone)]
    struct MockDeviceLog {
        url_messages: Vec<Value>,
        load_media: Option<Value>,
        stop_session: Option<String>,
        closed: bool,
    }

    impl Default for MockDeviceLog {
        fn default() -> Self {
            Self {
                url_messages: vec![],
                load_media: None,
                stop_session: None,
                closed: false,
            }
        }
    }

    /// Mock UrlCast device: answers GET_STATUS, LAUNCH, LOAD, STOP, heartbeat,
    /// and records UrlCast messages.
    async fn mock_device(existing_app: bool, log: Arc<StdMutex<MockDeviceLog>>) -> u16 {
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
            let acceptor = tokio_rustls::TlsAcceptor::from(Arc::new(config));
            let mut tls = acceptor.accept(tcp).await.unwrap();

            let mut app_known = existing_app;
            let transport = "transport-1";
            let app_json = json!({
                "appId": URL_CAST_APP_ID,
                "sessionId": "session-1",
                "transportId": transport,
                "displayName": "UrlCast"
            });

            while let Some(message) = read_message(&mut tls).await {
                let Payload::Text(text) = &message.payload else {
                    continue;
                };
                let value: Value = serde_json::from_str(text).unwrap_or(Value::Null);
                let request_id = value.get("requestId").cloned();
                let kind = value
                    .get("type")
                    .and_then(Value::as_str)
                    .unwrap_or_default();

                match (message.namespace.as_str(), kind) {
                    (namespace::HEARTBEAT, "PING") => {
                        write_message(
                            &mut tls,
                            CastMessage::text(
                                message.destination_id,
                                message.source_id,
                                namespace::HEARTBEAT,
                                json!({ "type": "PONG" }).to_string(),
                            ),
                        )
                        .await;
                    }
                    (namespace::RECEIVER, "GET_STATUS") => {
                        let applications = if app_known {
                            vec![app_json.clone()]
                        } else {
                            vec![]
                        };
                        let response = json!({
                            "type": "RECEIVER_STATUS",
                            "requestId": request_id,
                            "status": { "applications": applications }
                        });
                        write_message(
                            &mut tls,
                            CastMessage::text(
                                message.destination_id,
                                message.source_id,
                                message.namespace,
                                response.to_string(),
                            ),
                        )
                        .await;
                    }
                    (namespace::RECEIVER, "LAUNCH") => {
                        app_known = true;
                        let response = json!({
                            "type": "RECEIVER_STATUS",
                            "requestId": request_id,
                            "status": { "applications": [app_json.clone()] }
                        });
                        write_message(
                            &mut tls,
                            CastMessage::text(
                                message.destination_id,
                                message.source_id,
                                message.namespace,
                                response.to_string(),
                            ),
                        )
                        .await;
                    }
                    (namespace::MEDIA, "LOAD") => {
                        log.lock().unwrap().load_media = value.get("media").cloned();
                        let response = json!({
                            "type": "MEDIA_STATUS",
                            "requestId": request_id,
                            "status": [{ "mediaSessionId": 7, "playerState": "PLAYING" }]
                        });
                        write_message(
                            &mut tls,
                            CastMessage::text(
                                message.destination_id,
                                message.source_id,
                                message.namespace,
                                response.to_string(),
                            ),
                        )
                        .await;
                    }
                    (namespace::RECEIVER, "STOP") => {
                        log.lock().unwrap().stop_session = value
                            .get("sessionId")
                            .and_then(Value::as_str)
                            .map(str::to_string);
                        let response = json!({
                            "type": "RECEIVER_STATUS",
                            "requestId": request_id,
                            "status": { "applications": [] }
                        });
                        write_message(
                            &mut tls,
                            CastMessage::text(
                                message.destination_id,
                                message.source_id,
                                message.namespace,
                                response.to_string(),
                            ),
                        )
                        .await;
                    }
                    (namespace::URL_CAST, _) => {
                        log.lock().unwrap().url_messages.push(value);
                    }
                    (namespace::CONNECTION, "CLOSE") => {
                        log.lock().unwrap().closed = true;
                        break;
                    }
                    _ => {}
                }
            }
        });
        port
    }

    #[tokio::test]
    async fn launches_and_loads_media_on_a_mock_device() {
        let log = Arc::new(StdMutex::new(MockDeviceLog::default()));
        let port = mock_device(false, Arc::clone(&log)).await;
        let session = CastSession::start("127.0.0.1", port).await.unwrap();
        assert_eq!(session.transport_id(), "transport-1");
        assert_eq!(session.session_id(), "session-1");

        let status = session
            .load(json!({
                "contentId": "http://127.0.0.1:1234/stream/t/h/0/ep.mkv",
                "contentType": "video/x-matroska",
                "customData": { "hash": "h", "id": 0 }
            }))
            .await
            .unwrap();
        assert_eq!(status.media_session_id, Some(7));
        assert_eq!(status.player_state.as_deref(), Some("PLAYING"));
        let load_media = log.lock().unwrap().load_media.clone().unwrap();
        assert_eq!(
            load_media["contentId"],
            "http://127.0.0.1:1234/stream/t/h/0/ep.mkv"
        );
        assert_eq!(load_media["customData"]["id"], 0);
        session.close().await.unwrap();
        assert_eq!(
            log.lock().unwrap().stop_session.as_deref(),
            Some("session-1")
        );
        for _ in 0..100 {
            if log.lock().unwrap().closed {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert!(log.lock().unwrap().closed);
    }

    #[tokio::test]
    async fn joins_an_existing_url_cast_session() {
        let log = Arc::new(StdMutex::new(MockDeviceLog::default()));
        let port = mock_device(true, Arc::clone(&log)).await;
        let session = CastSession::start("127.0.0.1", port).await.unwrap();
        assert_eq!(session.transport_id(), "transport-1");
        assert!(session.application().app_id == URL_CAST_APP_ID);
        session.close().await.unwrap();
    }

    #[tokio::test]
    async fn full_play_forwards_media_tracks_subtitles_attachments_and_waits_for_close() {
        let log = Arc::new(StdMutex::new(MockDeviceLog::default()));
        let port = mock_device(false, Arc::clone(&log)).await;

        let discovery = Discovery::default();
        discovery.register_chromecast_host("127.0.0.1");
        let sessions = Arc::new(Sessions::with_port(discovery, port));
        let (sender, _receiver) = broadcast::channel(4);
        let backend = Arc::new(MockBackend {
            subtitle_sent: Arc::new(AtomicUsize::new(0)),
            _sender: sender,
        });
        let play = tokio::spawn({
            let sessions = Arc::clone(&sessions);
            let backend = Arc::clone(&backend) as Arc<dyn TorrentBackend>;
            async move {
                sessions
                    .play(
                        "cast://127.0.0.1",
                        backend,
                        "0123456789abcdef0123456789abcdef01234567",
                        0,
                        json!({
                            "contentId": "http://192.168.1.20:1234/stream/t/h/0/ep.mkv",
                            "contentType": "video/x-matroska",
                            "metadata": { "title": "Episode 1" }
                        }),
                    )
                    .await
            }
        });

        for _ in 0..100 {
            if log.lock().unwrap().url_messages.len() >= 3 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        {
            let state = log.lock().unwrap();
            assert!(state.load_media.is_some());
            let kinds: Vec<_> = state
                .url_messages
                .iter()
                .filter_map(|value| value.get("type").and_then(Value::as_str))
                .collect();
            assert!(kinds.contains(&"tracks"));
            assert!(kinds.contains(&"attachments"));
            assert!(kinds.contains(&"subtitle"));
            let tracks = state
                .url_messages
                .iter()
                .find(|value| value["type"] == "tracks")
                .unwrap();
            assert_eq!(tracks["tracks"][0]["number"], 2);
            assert_eq!(tracks["tracks"][0]["type"], "subrip");
            let attachments = state
                .url_messages
                .iter()
                .find(|value| value["type"] == "attachments")
                .unwrap();
            assert_eq!(
                attachments["attachments"][0]["lan"],
                "http://192.168.1.20:1234/attachment/t/h/0/0/cover.jpg"
            );
            let subtitles: Vec<_> = state
                .url_messages
                .iter()
                .filter(|value| value["type"] == "subtitle")
                .collect();
            assert!(subtitles
                .iter()
                .any(|value| value["subtitle"]["text"] == "Cached"));
            assert!(subtitles
                .iter()
                .any(|value| value["subtitle"]["text"] == "Live"));
            assert_eq!(subtitles[0]["trackNumber"], 2);
        }
        assert!(!play.is_finished());
        sessions.close("cast://127.0.0.1").await.unwrap();
        play.await.unwrap().unwrap();
        assert_eq!(
            log.lock().unwrap().stop_session.as_deref(),
            Some("session-1")
        );
        for _ in 0..100 {
            if log.lock().unwrap().closed {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert!(log.lock().unwrap().closed);
        assert!(!sessions.is_active("127.0.0.1").await);
    }

    #[tokio::test]
    async fn unknown_schemes_resolve_and_unknown_hosts_throw_no_such_player() {
        let sessions = Sessions::default();
        let backend: Arc<dyn TorrentBackend> = Arc::new(MockBackend {
            subtitle_sent: Arc::new(AtomicUsize::new(0)),
            _sender: broadcast::channel(4).0,
        });
        let media = json!({ "contentId": "http://x" });
        assert!(sessions
            .play(
                "PresentationRequest",
                Arc::clone(&backend),
                "h",
                0,
                media.clone()
            )
            .await
            .is_ok());
        assert!(sessions.close("unknown://host").await.is_ok());

        let error = sessions
            .play(
                "cast://192.168.1.99",
                Arc::clone(&backend),
                "h",
                0,
                media.clone(),
            )
            .await
            .unwrap_err();
        assert_eq!(error, "No such player");
        let error = sessions.close("cast://192.168.1.99").await.unwrap_err();
        assert_eq!(error, "No such player");
        let error = sessions
            .play("dlna://192.168.1.99", backend, "h", 0, media)
            .await
            .unwrap_err();
        assert_eq!(error, "No such player");
        assert_eq!(device_snapshot(&Discovery::default()), vec![]);
    }
}
