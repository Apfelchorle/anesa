//! mDNS advertisement for `hayase.local`.
//!
//! The browser client connects to `https://hayase.local:49734`; mDNS resolves
//! the hostname to this machine's LAN address. Registering a service with the
//! daemon publishes the A/AAAA records for the host name.

use mdns_sd::{ServiceDaemon, ServiceInfo};

use super::crypto::HOSTNAME;

/// Service type used only to register the host records; clients resolve the
/// hostname directly and never browse this type.
pub const SERVICE_TYPE: &str = "_hayase-remote._tcp.local.";

pub struct MdnsAdvertiser {
    daemon: ServiceDaemon,
    fullname: String,
}

impl MdnsAdvertiser {
    /// Advertise `hayase.local` on the local network for the given port.
    pub fn start(port: u16) -> Result<Self, String> {
        let daemon =
            ServiceDaemon::new().map_err(|error| format!("Failed to start mDNS: {error}"))?;
        let hostname = format!("{HOSTNAME}.");
        let instance = std::env::var("COMPUTERNAME")
            .or_else(|_| std::env::var("HOSTNAME"))
            .unwrap_or_else(|_| "Anesa".to_string());

        // Empty addresses with `enable_addr_auto` makes the daemon publish the
        // machine's current interface addresses and follow network changes.
        let info = ServiceInfo::new(
            SERVICE_TYPE,
            &instance,
            &hostname,
            (),
            port,
            &[("path", "/")][..],
        )
        .map_err(|error| format!("Failed to build mDNS service info: {error}"))?
        .enable_addr_auto();
        let fullname = info.get_fullname().to_string();

        daemon
            .register(info)
            .map_err(|error| format!("Failed to register mDNS service: {error}"))?;

        Ok(Self { daemon, fullname })
    }

    pub fn fullname(&self) -> &str {
        &self.fullname
    }

    /// Unregister the service and stop the daemon.
    pub fn shutdown(self) {
        let _ = self.daemon.unregister(&self.fullname);
        let _ = self.daemon.shutdown();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mdns_sd::HostnameResolutionEvent;

    #[tokio::test]
    #[ignore = "live mDNS multicast"]
    async fn resolves_the_advertised_hostname() {
        let advertiser = MdnsAdvertiser::start(49734).unwrap();
        let resolver = ServiceDaemon::new().unwrap();
        let receiver = resolver
            .resolve_hostname(&format!("{HOSTNAME}."), Some(3000))
            .unwrap();

        let found = tokio::time::timeout(Duration::from_secs(5), async {
            while let Ok(event) = receiver.recv_async().await {
                if let HostnameResolutionEvent::AddressesFound(_, addresses) = event {
                    if !addresses.is_empty() {
                        return true;
                    }
                }
            }
            false
        })
        .await
        .unwrap_or(false);

        let _ = resolver.stop_resolve_hostname(&format!("{HOSTNAME}."));
        let _ = resolver.shutdown();
        advertiser.shutdown();
        assert!(found, "hayase.local did not resolve");
    }

    use std::time::Duration;
}
