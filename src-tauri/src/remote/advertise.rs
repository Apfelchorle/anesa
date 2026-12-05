//! Port forwarding and discovery for remote access.
//!
//! TCP only: the abslink channel uses HTTPS (EventSource + POST), not UDP.

use std::time::Duration;

use crate::net::nat::{map_ports_with, MappingOptions, NatStatus, DEFAULT_LEASE};

use super::mdns::MdnsAdvertiser;

/// One-hour mapping refreshed every 30 minutes while remote access is on.
pub const REFRESH_INTERVAL: Duration = Duration::from_secs(30 * 60);

/// Fixed port so a browser can find the host: `https://hayase.local:49734`.
pub const PORT: u16 = 49734;

/// Map the remote-access port over NAT-PMP/UPnP.
pub async fn map_port(port: u16) -> NatStatus {
    map_ports_with(port, DEFAULT_LEASE, MappingOptions::REMOTE_ACCESS).await
}

/// Everything kept alive while remote access is enabled.
pub struct Advertiser {
    mdns: Option<MdnsAdvertiser>,
    port: u16,
    refresh: Option<tauri::async_runtime::JoinHandle<()>>,
}

impl Advertiser {
    /// Start mDNS and, when `remote` is set, a NAT keepalive loop.
    pub fn start(port: u16, remote: bool) -> Result<Self, String> {
        let mdns = MdnsAdvertiser::start(port)?;

        let refresh = remote.then(|| {
            tauri::async_runtime::spawn(async move {
                loop {
                    let status = map_port(port).await;
                    if !status.enabled() {
                        log::debug!("Remote access: no NAT-PMP/UPnP mapping available for {port}");
                    }
                    tokio::time::sleep(REFRESH_INTERVAL).await;
                }
            })
        });

        Ok(Self {
            mdns: Some(mdns),
            port,
            refresh,
        })
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn shutdown(mut self) {
        if let Some(task) = self.refresh.take() {
            task.abort();
        }
        if let Some(mdns) = self.mdns.take() {
            mdns.shutdown();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remote_access_uses_the_fixed_port() {
        assert_eq!(PORT, 49734);
    }

    #[tokio::test]
    async fn mapping_is_a_noop_for_port_zero() {
        let status = map_port(0).await;
        assert!(!status.enabled());
    }
}
