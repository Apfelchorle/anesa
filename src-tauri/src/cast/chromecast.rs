//! Chromecast discovery over mDNS.
//!
//! Mirrors `torrent-client/chromecast/index.ts`: browse
//! `_googlecast._tcp.local.`, read the friendly name from the TXT record
//! (`fn`, fallback `n`), and expose `cast://<address>` hosts.

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};

use mdns_sd::{ResolvedService, ServiceDaemon, ServiceEvent};
use serde::Serialize;

pub const SERVICE_TYPE: &str = "_googlecast._tcp.local.";

/// A discovered cast target, matching the UI's `{ friendlyName, host }`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CastDevice {
    pub friendly_name: String,
    pub host: String,
}

fn build_device(
    friendly_name: Option<&str>,
    address: Option<IpAddr>,
    fallback_name: &str,
) -> Option<CastDevice> {
    let address = address?;
    Some(CastDevice {
        friendly_name: friendly_name.unwrap_or(fallback_name).to_string(),
        host: format!("cast://{address}"),
    })
}

/// Build a device from a resolved mDNS service.
pub fn device_from_resolved(info: &ResolvedService) -> Option<CastDevice> {
    let friendly_name = info
        .get_property_val_str("fn")
        .or_else(|| info.get_property_val_str("n"));
    let address = info
        .get_addresses()
        .iter()
        .find(|address| address.is_ipv4())
        .or_else(|| info.get_addresses().iter().next())
        .map(mdns_sd::ScopedIp::to_ip_addr);
    let fallback_name = info
        .fullname
        .strip_suffix(SERVICE_TYPE)
        .map(|name| name.trim_end_matches('.'))
        .filter(|name| !name.is_empty())
        .unwrap_or("Cast");
    build_device(friendly_name, address, fallback_name)
}

/// Shared discovery state used by the Tauri command.
#[derive(Default, Clone)]
pub struct Discovery {
    devices: Arc<Mutex<HashMap<String, CastDevice>>>,
    started: Arc<std::sync::atomic::AtomicBool>,
}

impl Discovery {
    pub fn devices(&self) -> Vec<CastDevice> {
        let mut devices: Vec<_> = self
            .devices
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .values()
            .cloned()
            .collect();
        devices.sort_by(|a, b| a.friendly_name.cmp(&b.friendly_name));
        devices
    }

    /// Start the mDNS browse loop once. `on_update` receives the full list.
    pub fn start(&self, on_update: impl Fn(Vec<CastDevice>) + Send + 'static) {
        use std::sync::atomic::Ordering;
        if self.started.swap(true, Ordering::SeqCst) {
            return;
        }

        let devices = Arc::clone(&self.devices);
        tauri::async_runtime::spawn(async move {
            let daemon = match ServiceDaemon::new() {
                Ok(daemon) => daemon,
                Err(error) => {
                    log::warn!("Cast discovery failed to start mDNS: {error}");
                    return;
                }
            };
            let receiver = match daemon.browse(SERVICE_TYPE) {
                Ok(receiver) => receiver,
                Err(error) => {
                    log::warn!("Cast discovery browse failed: {error}");
                    return;
                }
            };

            while let Ok(event) = receiver.recv_async().await {
                let changed = match event {
                    ServiceEvent::ServiceResolved(info) => {
                        let Some(device) = device_from_resolved(&info) else {
                            continue;
                        };
                        devices
                            .lock()
                            .unwrap_or_else(|error| error.into_inner())
                            .insert(info.get_fullname().to_string(), device);
                        true
                    }
                    ServiceEvent::ServiceRemoved(_, fullname) => devices
                        .lock()
                        .unwrap_or_else(|error| error.into_inner())
                        .remove(&fullname)
                        .is_some(),
                    _ => false,
                };

                if changed {
                    let mut list: Vec<_> = devices
                        .lock()
                        .unwrap_or_else(|error| error.into_inner())
                        .values()
                        .cloned()
                        .collect();
                    list.sort_by(|a, b| a.friendly_name.cmp(&b.friendly_name));
                    on_update(list);
                }
            }

            let _ = daemon.shutdown();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_friendly_name_and_host() {
        let device = build_device(
            Some("Living Room TV"),
            Some("192.168.1.20".parse().unwrap()),
            "x",
        )
        .unwrap();
        assert_eq!(device.friendly_name, "Living Room TV");
        assert_eq!(device.host, "cast://192.168.1.20");
    }

    #[test]
    fn falls_back_to_the_instance_name() {
        let device = build_device(None, Some("192.168.1.22".parse().unwrap()), "Living Room");
        let device = device.unwrap();
        assert_eq!(device.friendly_name, "Living Room");
        assert_eq!(device.host, "cast://192.168.1.22");
    }

    #[test]
    fn requires_an_address() {
        assert!(build_device(Some("TV"), None, "x").is_none());
    }
}
