//! Cast device discovery.
//!
//! Mirrors Hayase's `torrent-client/chromecast` and `torrent-client/dlna`
//! discovery paths:
//! - Chromecast mDNS (`_googlecast._tcp.local.`), deduped by the id suffix
//!   after the last `-` in the instance name.
//! - DIAL over SSDP (`urn:dial-multiscreen-org:device:dial:1`), fetching the
//!   device description and using its UDN/URLBase.
//! - DLNA MediaRenderer over SSDP (`urn:schemas-upnp-org:device:MediaRenderer:1`),
//!   fetching and parsing the device description for AVTransport.

use std::collections::{HashMap, HashSet};
use std::net::IpAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use mdns_sd::{ResolvedService, ScopedIp, ServiceDaemon, ServiceEvent};
use serde::Serialize;
use url::Url;
use xmltree::{Element, XMLNode};

use super::dlna::{self, DlnaDevice};
use super::ssdp;

pub const SERVICE_TYPE: &str = "_googlecast._tcp.local.";
pub const DIAL_DEVICE_TYPE: &str = "urn:dial-multiscreen-org:device:dial:1";
pub const DLNA_DEVICE_TYPE: &str = dlna::MEDIA_RENDERER_DEVICE_TYPE;

/// A discovered cast target, matching the UI's `{ friendlyName, host }`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CastDevice {
    pub friendly_name: String,
    pub host: String,
}

/// Internal discovery result for one Chromecast/DIAL endpoint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChromecastEntry {
    /// Deduplication id (`casts` key in the upstream client).
    pub id: String,
    /// Raw network host (the upstream `players` key).
    pub network_host: String,
    /// Display entry shown in the UI.
    pub device: CastDevice,
}

/// DIAL device description fields needed by discovery.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialDevice {
    pub id: String,
    pub friendly_name: String,
    pub host: String,
}

/// Address selection: IPv4 first, then deterministic IPv6, matching
/// Hayase's A/AAAA lookup with an IPv4 preference.
fn resolved_address(info: &ResolvedService) -> Option<IpAddr> {
    info.get_addresses()
        .iter()
        .map(ScopedIp::to_ip_addr)
        .min_by_key(|address| (u8::from(!address.is_ipv4()), address.to_string()))
}

/// Id suffix after the last `-` of the mDNS instance name.
fn chromecast_id(fullname: &str) -> String {
    let instance = mdns_sd::instance_name_unescaped(fullname);
    let instance = instance.trim();
    if instance.is_empty() {
        return String::new();
    }
    instance
        .rsplit_once('-')
        .map(|(_, suffix)| suffix)
        .filter(|suffix| !suffix.is_empty())
        .unwrap_or(instance)
        .to_string()
}

fn entry_from_parts(
    fullname: &str,
    friendly_name: Option<&str>,
    address: Option<IpAddr>,
    hostname: &str,
) -> Option<ChromecastEntry> {
    let id = chromecast_id(fullname);
    if id.is_empty() {
        return None;
    }
    let friendly_name = friendly_name
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| id.clone());
    let network_host = match address {
        Some(address) => address.to_string(),
        None => hostname.trim_end_matches('.').to_string(),
    };
    if network_host.is_empty() {
        return None;
    }
    Some(ChromecastEntry {
        id,
        network_host: network_host.clone(),
        device: CastDevice {
            friendly_name: format!("Cast - {friendly_name}"),
            host: format!("cast://{network_host}"),
        },
    })
}

/// Build a discovery entry from a resolved mDNS service.
pub fn entry_from_resolved(info: &ResolvedService) -> Option<ChromecastEntry> {
    let friendly_name = info
        .get_property_val_str("fn")
        .filter(|value| !value.is_empty())
        .or_else(|| {
            info.get_property_val_str("n")
                .filter(|value| !value.is_empty())
        });
    entry_from_parts(
        info.get_fullname(),
        friendly_name,
        resolved_address(info),
        info.get_hostname(),
    )
}

/// Build a device from a resolved mDNS service.
pub fn device_from_resolved(info: &ResolvedService) -> Option<CastDevice> {
    entry_from_resolved(info).map(|entry| entry.device)
}

fn child_element<'a>(parent: &'a Element, name: &str) -> Option<&'a Element> {
    parent
        .children
        .iter()
        .filter_map(XMLNode::as_element)
        .find(|element| element.name == name)
}

fn child_text(parent: &Element, name: &str) -> Option<String> {
    child_element(parent, name)
        .and_then(Element::get_text)
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

/// Parse a DIAL device description XML document.
pub fn parse_dial_description(xml: &str) -> Option<DialDevice> {
    let root = Element::parse(xml.as_bytes()).ok()?;
    let device = child_element(&root, "device")?;
    let friendly_name = child_text(device, "friendlyName")
        .or_else(|| child_text(device, "friendlyname"))
        .or_else(|| child_text(device, "modelName"))?;
    let udn = child_text(device, "UDN")?;
    let id = udn.replace("uuid:", "").replace('-', "");
    if id.is_empty() {
        return None;
    }
    let url_base = child_text(&root, "URLBase")?;
    let host = Url::parse(&url_base)
        .ok()?
        .host_str()
        .filter(|host| !host.is_empty())?
        .to_string();
    Some(DialDevice {
        id,
        friendly_name,
        host,
    })
}

type UpdateCallback = Arc<dyn Fn(Vec<CastDevice>) + Send + Sync>;

#[derive(Default)]
struct DiscoveryState {
    chromecast_displays: HashMap<String, CastDevice>,
    chromecast_order: Vec<String>,
    chromecast_hosts: HashSet<String>,
    dlna_devices: HashMap<String, DlnaDevice>,
    dlna_device_to_host: HashMap<String, String>,
    dlna_displays: HashMap<String, CastDevice>,
    dlna_order: Vec<String>,
    seen_dlna_ids: HashSet<String>,
}

/// Shared discovery state used by the Tauri command and cast sessions.
#[derive(Clone)]
pub struct Discovery {
    state: Arc<Mutex<DiscoveryState>>,
    started: Arc<AtomicBool>,
    on_update: Arc<Mutex<Option<UpdateCallback>>>,
}

impl Default for Discovery {
    fn default() -> Self {
        Self {
            state: Arc::new(Mutex::new(DiscoveryState::default())),
            started: Arc::new(AtomicBool::new(false)),
            on_update: Arc::new(Mutex::new(None)),
        }
    }
}

impl Discovery {
    fn state(&self) -> std::sync::MutexGuard<'_, DiscoveryState> {
        self.state.lock().unwrap_or_else(|error| error.into_inner())
    }

    pub fn devices(&self) -> Vec<CastDevice> {
        let state = self.state();
        let mut devices = Vec::new();
        for id in &state.chromecast_order {
            if let Some(device) = state.chromecast_displays.get(id) {
                devices.push(device.clone());
            }
        }
        for host in &state.dlna_order {
            if let Some(device) = state.dlna_displays.get(host) {
                devices.push(device.clone());
            }
        }
        devices
    }

    fn notify(&self) {
        let callback = self
            .on_update
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .clone();
        if let Some(callback) = callback {
            callback(self.devices());
        }
    }

    /// Whether a raw host is a discovered Chromecast/DIAL player.
    pub fn knows_chromecast(&self, host: &str) -> bool {
        self.state().chromecast_hosts.contains(host)
    }

    /// Look up a discovered DLNA renderer by raw host.
    pub fn dlna_device(&self, host: &str) -> Option<DlnaDevice> {
        self.state().dlna_devices.get(host).cloned()
    }

    fn add_chromecast(&self, id: String, network_host: String, device: CastDevice) -> bool {
        let changed = {
            let mut state = self.state();
            let host_changed = state.chromecast_hosts.insert(network_host);
            if state.chromecast_displays.contains_key(&id) {
                host_changed
            } else {
                state.chromecast_order.push(id.clone());
                state.chromecast_displays.insert(id, device);
                true
            }
        };
        if changed {
            self.notify();
        }
        changed
    }

    fn add_dial(&self, device: DialDevice) -> bool {
        let display = CastDevice {
            friendly_name: format!("Cast - {}", device.friendly_name),
            host: format!("cast://{}", device.host),
        };
        self.add_chromecast(device.id, device.host, display)
    }

    fn add_dlna(&self, desc: DlnaDevice) -> bool {
        let changed = {
            let mut state = self.state();
            if !state.seen_dlna_ids.insert(desc.device_id.clone()) {
                return false;
            }
            let host = state
                .dlna_device_to_host
                .get(&desc.device_id)
                .cloned()
                .unwrap_or_else(|| desc.host.clone());
            state
                .dlna_device_to_host
                .insert(desc.device_id.clone(), host.clone());

            let mut resolved = desc.clone();
            resolved.host = host.clone();
            state.dlna_devices.insert(host.clone(), resolved);

            if host != desc.host {
                state.dlna_devices.remove(&desc.host);
                state.dlna_displays.remove(&desc.host);
                state.dlna_order.retain(|item| item != &desc.host);
            }

            if !state.dlna_displays.contains_key(&host) {
                state.dlna_order.push(host.clone());
            }
            state.dlna_displays.insert(
                host.clone(),
                CastDevice {
                    friendly_name: format!("DLNA - {}", desc.friendly_name),
                    host: format!("dlna://{host}"),
                },
            );
            true
        };
        if changed {
            self.notify();
        }
        changed
    }

    /// Register a Chromecast host directly (used by tests and deterministic
    /// session setup).
    pub fn register_chromecast_host(&self, host: &str) {
        self.state()
            .chromecast_hosts
            .insert(host.trim().to_string());
    }

    /// Register a DLNA renderer directly (used by tests).
    pub fn register_dlna_device(&self, device: DlnaDevice) {
        self.add_dlna(device);
    }

    /// Start discovery loops once. `on_update` receives the full list.
    pub fn start(&self, on_update: impl Fn(Vec<CastDevice>) + Send + Sync + 'static) {
        *self
            .on_update
            .lock()
            .unwrap_or_else(|error| error.into_inner()) = Some(Arc::new(on_update));
        if self.started.swap(true, Ordering::SeqCst) {
            return;
        }

        self.start_mdns();
        self.start_dial();
        self.start_dlna();
    }

    fn start_mdns(&self) {
        let discovery = self.clone();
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
                if let ServiceEvent::ServiceResolved(info) = event {
                    if let Some(entry) = entry_from_resolved(&info) {
                        discovery.add_chromecast(entry.id, entry.network_host, entry.device);
                    }
                }
            }

            let _ = daemon.shutdown();
        });
    }

    fn start_dial(&self) {
        let discovery = self.clone();
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        let on_location: Arc<dyn Fn(String) + Send + Sync> = Arc::new(move |location| {
            let discovery = discovery.clone();
            let client = client.clone();
            tauri::async_runtime::spawn(async move {
                let response = match client.get(&location).send().await {
                    Ok(response) => response,
                    Err(error) => {
                        log::debug!("DIAL description fetch failed: {error}");
                        return;
                    }
                };
                if !response.status().is_success() {
                    return;
                }
                let xml = match response.text().await {
                    Ok(xml) => xml,
                    Err(error) => {
                        log::debug!("DIAL description read failed: {error}");
                        return;
                    }
                };
                if let Some(device) = parse_dial_description(&xml) {
                    discovery.add_dial(device);
                }
            });
        });
        ssdp::spawn_search(DIAL_DEVICE_TYPE, on_location);
    }

    fn start_dlna(&self) {
        let discovery = self.clone();
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        let on_location: Arc<dyn Fn(String) + Send + Sync> = Arc::new(move |location| {
            let discovery = discovery.clone();
            let client = client.clone();
            tauri::async_runtime::spawn(async move {
                if let Some(device) = dlna::fetch_device(&client, &location).await {
                    discovery.add_dlna(device);
                }
            });
        });
        ssdp::spawn_search(DLNA_DEVICE_TYPE, on_location);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resolved_address_str(address: &str) -> Option<IpAddr> {
        Some(address.parse().unwrap())
    }

    #[test]
    fn reads_friendly_name_and_uses_the_id_suffix() {
        let entry = entry_from_parts(
            "Chromecast-LivingRoom-ABC123._googlecast._tcp.local.",
            Some("Living Room TV"),
            resolved_address_str("192.168.1.20"),
            "chromecast.local.",
        )
        .unwrap();
        assert_eq!(entry.id, "ABC123");
        assert_eq!(entry.network_host, "192.168.1.20");
        assert_eq!(entry.device.friendly_name, "Cast - Living Room TV");
        assert_eq!(entry.device.host, "cast://192.168.1.20");
    }

    #[test]
    fn falls_back_to_n_and_then_the_id() {
        let entry = entry_from_parts(
            "Speaker-1._googlecast._tcp.local.",
            Some("Speaker"),
            resolved_address_str("192.168.1.22"),
            "speaker.local.",
        )
        .unwrap();
        assert_eq!(entry.id, "1");
        assert_eq!(entry.device.friendly_name, "Cast - Speaker");
        assert_eq!(entry.device.host, "cast://192.168.1.22");

        let entry = entry_from_parts(
            "Bedroom-TV._googlecast._tcp.local.",
            None,
            resolved_address_str("192.168.1.23"),
            "bedroom.local.",
        )
        .unwrap();
        assert_eq!(entry.id, "TV");
        assert_eq!(entry.device.friendly_name, "Cast - TV");

        let entry = entry_from_parts(
            "Bedroom-TV._googlecast._tcp.local.",
            None,
            None,
            "bedroom.local.",
        )
        .unwrap();
        assert_eq!(entry.device.host, "cast://bedroom.local");
    }

    #[test]
    fn parses_dial_device_descriptions() {
        let xml = r#"<?xml version="1.0"?>
<root xmlns="urn:dial-multiscreen-org:schemas:dial">
  <device>
    <deviceType>urn:dial-multiscreen-org:device:dial:1</deviceType>
    <friendlyName>Living Room TV</friendlyName>
    <modelName>Chromecast</modelName>
    <UDN>uuid:1234-ABCD-5678</UDN>
  </device>
  <URLBase>http://192.168.1.30:8008/</URLBase>
</root>"#;
        let device = parse_dial_description(xml).unwrap();
        assert_eq!(device.id, "1234ABCD5678");
        assert_eq!(device.friendly_name, "Living Room TV");
        assert_eq!(device.host, "192.168.1.30");

        let fallback = r#"<root><device><friendlyname>Office</friendlyname><UDN>uuid:abc-def</UDN></device><URLBase>http://192.168.1.31:8008</URLBase></root>"#;
        let device = parse_dial_description(fallback).unwrap();
        assert_eq!(device.id, "abcdef");
        assert_eq!(device.friendly_name, "Office");
        assert!(parse_dial_description("<root></root>").is_none());
    }

    #[test]
    fn dedupes_chromecast_displays_by_id_and_merges_dlna() {
        let discovery = Discovery::default();
        let first = CastDevice {
            friendly_name: "Cast - First".into(),
            host: "cast://192.168.1.20".into(),
        };
        discovery.add_chromecast("abc".into(), "192.168.1.20".into(), first.clone());
        discovery.add_chromecast(
            "abc".into(),
            "192.168.1.20".into(),
            CastDevice {
                friendly_name: "Cast - Updated".into(),
                host: "cast://192.168.1.20".into(),
            },
        );
        discovery.add_chromecast(
            "def".into(),
            "192.168.1.21".into(),
            CastDevice {
                friendly_name: "Cast - Second".into(),
                host: "cast://192.168.1.21".into(),
            },
        );
        discovery.register_dlna_device(DlnaDevice {
            friendly_name: "TV".into(),
            host: "192.168.1.40".into(),
            control_url: "http://192.168.1.40/ctl".into(),
            service_type: "urn:schemas-upnp-org:service:AVTransport:1".into(),
            device_id: "dlna-id".into(),
        });
        assert_eq!(
            discovery.devices(),
            vec![
                first,
                CastDevice {
                    friendly_name: "Cast - Second".into(),
                    host: "cast://192.168.1.21".into(),
                },
                CastDevice {
                    friendly_name: "DLNA - TV".into(),
                    host: "dlna://192.168.1.40".into(),
                },
            ]
        );
        assert!(discovery.knows_chromecast("192.168.1.20"));
        assert_eq!(
            discovery.dlna_device("192.168.1.40").unwrap().control_url,
            "http://192.168.1.40/ctl"
        );
    }
}
