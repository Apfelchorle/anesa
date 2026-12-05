//! Remote-access host lifecycle.
//!
//! Owns the HTTPS listener and the mDNS/NAT advertiser for one `remoteAccess`
//! mode. The app keeps a [`RemoteHostState`] managed in Tauri state and calls
//! [`RemoteHostState::apply`] at startup and whenever the setting changes.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use super::advertise::{Advertiser, PORT};
use super::api::TorrentRemoteApi;
use super::auth::HostKey;
use super::channel::ChannelRegistry;
use super::server::{serve_tls, RemoteState};
use super::tls::CertificateAuthority;
use crate::torrent::TorrentBackend;

/// Options for one host instance.
#[derive(Clone, Debug)]
pub struct RemoteHostOptions {
    pub address: SocketAddr,
    pub advertise: bool,
    pub remote_mapping: bool,
}

impl Default for RemoteHostOptions {
    fn default() -> Self {
        Self {
            address: SocketAddr::from(([0, 0, 0, 0], PORT)),
            advertise: true,
            remote_mapping: false,
        }
    }
}

pub struct RemoteHost {
    server: tauri::async_runtime::JoinHandle<()>,
    advertiser: Option<Advertiser>,
}

impl RemoteHost {
    /// Start the HTTPS listener and, optionally, mDNS/NAT advertisement.
    pub async fn start(
        backend: Arc<dyn TorrentBackend>,
        data_dir: PathBuf,
        options: RemoteHostOptions,
    ) -> Result<Self, String> {
        let host_key = HostKey::load_or_create(&data_dir.join("remote-key"))?;
        let ca = CertificateAuthority::load_or_create(
            &data_dir.join("ca.pem"),
            &data_dir.join("ca-key.pem"),
        )?;
        let config = ca.server_config(&[]).await?;

        let stream_port = backend.stream_port();
        let state = RemoteState {
            host_key: Arc::new(host_key.value().to_string()),
            channels: ChannelRegistry::default(),
            api: Arc::new(TorrentRemoteApi::new(backend)),
            stream_port: (stream_port > 0).then_some(stream_port),
            http: reqwest::Client::new(),
            limiter: super::ratelimit::RateLimiter::for_remote_access(),
            callbacks: super::dispatch::CallbackRegistry::default(),
        };

        let address = options.address;
        let server = tauri::async_runtime::spawn(async move {
            if let Err(error) = serve_tls(address, state, config).await {
                log::error!("Remote access server failed: {error}");
            }
        });

        let advertiser = if options.advertise {
            match Advertiser::start(address.port(), options.remote_mapping) {
                Ok(advertiser) => Some(advertiser),
                Err(error) => {
                    log::warn!("Remote access discovery failed: {error}");
                    None
                }
            }
        } else {
            None
        };

        Ok(Self { server, advertiser })
    }
}

impl Drop for RemoteHost {
    fn drop(&mut self) {
        self.server.abort();
        if let Some(advertiser) = self.advertiser.take() {
            advertiser.shutdown();
        }
    }
}

#[derive(Default)]
pub struct RemoteHostState {
    inner: tokio::sync::Mutex<RemoteHostSlot>,
}

#[derive(Default)]
struct RemoteHostSlot {
    mode: String,
    host: Option<RemoteHost>,
}

impl RemoteHostState {
    /// Apply a `remoteAccess` mode (`off`, `local`, `localAndRemote`).
    ///
    /// Returns whether the host was restarted. A no-op when the mode did not
    /// change.
    pub async fn apply(
        &self,
        backend: Arc<dyn TorrentBackend>,
        data_dir: PathBuf,
        mode: &str,
        options: RemoteHostOptions,
    ) -> Result<bool, String> {
        let mode = match mode {
            "off" | "local" | "localAndRemote" => mode,
            other => return Err(format!("Unknown remote access mode: {other}")),
        };

        let mut slot = self.inner.lock().await;
        if slot.mode == mode && slot.host.is_some() == (mode != "off") {
            return Ok(false);
        }

        if let Some(host) = slot.host.take() {
            drop(host);
        }
        slot.mode = mode.to_string();

        if mode == "off" {
            return Ok(true);
        }

        let host = RemoteHost::start(backend, data_dir, options).await?;
        slot.host = Some(host);
        Ok(true)
    }

    pub async fn is_running(&self) -> bool {
        self.inner.lock().await.host.is_some()
    }

    pub async fn mode(&self) -> String {
        self.inner.lock().await.mode.clone()
    }

    pub async fn shutdown(&self) {
        let mut slot = self.inner.lock().await;
        if let Some(host) = slot.host.take() {
            drop(host);
        }
        slot.mode.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::torrent::StubTorrentBackend;

    fn temp_dir(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("anesa-remote-host-{}-{name}", std::process::id()))
    }

    fn options() -> RemoteHostOptions {
        RemoteHostOptions {
            address: SocketAddr::from(([127, 0, 0, 1], 0)),
            advertise: false,
            remote_mapping: false,
        }
    }

    #[tokio::test]
    async fn starts_restarts_and_stops_the_host() {
        let dir = temp_dir("lifecycle");
        let state = RemoteHostState::default();
        let backend = Arc::new(StubTorrentBackend) as Arc<dyn TorrentBackend>;

        assert!(!state.is_running().await);
        assert!(state
            .apply(backend.clone(), dir.clone(), "off", options())
            .await
            .unwrap());
        assert!(!state.is_running().await);

        assert!(state
            .apply(backend.clone(), dir.clone(), "local", options())
            .await
            .unwrap());
        assert!(state.is_running().await);
        assert_eq!(state.mode().await, "local");

        // Same mode: no restart.
        assert!(!state
            .apply(backend.clone(), dir.clone(), "local", options())
            .await
            .unwrap());

        // Mode change: restart.
        assert!(state
            .apply(backend.clone(), dir.clone(), "localAndRemote", options())
            .await
            .unwrap());
        assert_eq!(state.mode().await, "localAndRemote");

        assert!(state
            .apply(backend, dir.clone(), "off", options())
            .await
            .unwrap());
        assert!(!state.is_running().await);

        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn rejects_unknown_modes() {
        let state = RemoteHostState::default();
        let backend = Arc::new(StubTorrentBackend) as Arc<dyn TorrentBackend>;
        let error = state
            .apply(backend, temp_dir("unknown"), "sometimes", options())
            .await
            .unwrap_err();
        assert!(error.contains("Unknown remote access mode"));
    }
}
