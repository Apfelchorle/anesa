//! Minimal SSDP discovery client.
//!
//! Mirrors `torrent-client/chromecast/lib/ssdp.ts`: send an `M-SEARCH` over UDP
//! multicast from every non-loopback interface, parse `HTTP`/`NOTIFY`
//! responses, and filter by the requested search target.

use std::collections::{HashMap, HashSet};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use tokio::net::UdpSocket;

pub const MULTICAST_ADDRESS: &str = "239.255.255.250";
pub const MULTICAST_PORT: u16 = 1900;
pub const SEARCH_INTERVAL: Duration = Duration::from_secs(60);

/// Build the `M-SEARCH` datagram sent for a search target.
pub fn search_message(device: &str) -> String {
    format!(
        "M-SEARCH * HTTP/1.1\r\nHOST: {MULTICAST_ADDRESS}:{MULTICAST_PORT}\r\nMAN: \"ssdp:discover\"\r\nMX: 1\r\nST: {device}\r\n\r\n"
    )
}

/// Parse an SSDP response/notification into lower-cased headers.
///
/// Returns `None` for packets that do not start with an HTTP/NOTIFY line or
/// that are missing the `ST` header, matching the upstream client.
pub fn parse_mime_headers(raw: &str) -> Option<HashMap<String, String>> {
    let normalized = raw.replace("\r\n", "\n").replace('\r', "\n");
    let mut lines = normalized.split('\n');
    let first = lines.next()?.trim_start();
    if !(first.starts_with("HTTP") || first.starts_with("NOTIFY")) {
        return None;
    }

    let mut headers = HashMap::new();
    for line in lines {
        let line = line.trim_end();
        if line.is_empty() {
            continue;
        }
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let key = key.trim().to_ascii_lowercase();
        if key.is_empty() {
            continue;
        }
        headers.insert(key, value.trim().to_string());
    }

    if headers.contains_key("st") {
        Some(headers)
    } else {
        None
    }
}

/// Extract the `LOCATION` URL when a response matches `device`.
pub fn device_location(raw: &str, device: &str) -> Option<String> {
    let headers = parse_mime_headers(raw)?;
    if headers.get("st").map(String::as_str) != Some(device) {
        return None;
    }
    let location = headers.get("location")?.trim();
    (!location.is_empty()).then(|| location.to_string())
}

fn local_ipv4_addresses() -> Vec<Ipv4Addr> {
    let mut seen = HashSet::new();
    let mut addresses = Vec::new();
    if let Ok(interfaces) = if_addrs::get_if_addrs() {
        for interface in interfaces {
            if let if_addrs::IfAddr::V4(addr) = interface.addr {
                if !addr.ip.is_loopback() && !addr.ip.is_unspecified() && seen.insert(addr.ip) {
                    addresses.push(addr.ip);
                }
            }
        }
    }
    if addresses.is_empty() {
        addresses.push(Ipv4Addr::UNSPECIFIED);
    }
    addresses
}

/// Start persistent SSDP searches for `device`.
///
/// `on_location` is called for every response that matches the search target
/// and has a `LOCATION` header. The search is repeated every minute.
pub fn spawn_search(device: &str, on_location: Arc<dyn Fn(String) + Send + Sync>) {
    for address in local_ipv4_addresses() {
        let device = device.to_string();
        let on_location = Arc::clone(&on_location);
        tauri::async_runtime::spawn(async move {
            let bind_addr = SocketAddr::new(IpAddr::V4(address), 0);
            let std_socket = match std::net::UdpSocket::bind(bind_addr) {
                Ok(socket) => socket,
                Err(error) => {
                    log::debug!("SSDP socket bind failed on {address}: {error}");
                    return;
                }
            };
            if let Err(error) = std_socket.set_nonblocking(true) {
                log::debug!("SSDP nonblocking failed on {address}: {error}");
                return;
            }
            let socket = match UdpSocket::from_std(std_socket) {
                Ok(socket) => socket,
                Err(error) => {
                    log::debug!("SSDP async socket failed on {address}: {error}");
                    return;
                }
            };
            let Ok(multicast) = MULTICAST_ADDRESS.parse::<Ipv4Addr>() else {
                return;
            };
            let target = SocketAddr::new(IpAddr::V4(multicast), MULTICAST_PORT);
            let query = search_message(&device);
            let mut interval = tokio::time::interval(SEARCH_INTERVAL);
            interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            let mut buffer = vec![0u8; 64 * 1024];

            loop {
                tokio::select! {
                    _ = interval.tick() => {
                        if let Err(error) = socket.send_to(query.as_bytes(), target).await {
                            log::debug!("SSDP search send failed on {address}: {error}");
                        }
                    }
                    received = socket.recv_from(&mut buffer) => {
                        match received {
                            Ok((len, _peer)) => {
                                if let Ok(raw) = std::str::from_utf8(&buffer[..len]) {
                                    if let Some(location) = device_location(raw, &device) {
                                        on_location(location);
                                    }
                                }
                            }
                            Err(error) => {
                                log::debug!("SSDP receive failed on {address}: {error}");
                                tokio::time::sleep(Duration::from_millis(100)).await;
                            }
                        }
                    }
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_the_m_search_datagram() {
        let message = search_message("urn:dial-multiscreen-org:device:dial:1");
        assert!(message.starts_with("M-SEARCH * HTTP/1.1\r\n"));
        assert!(message.contains("HOST: 239.255.255.250:1900\r\n"));
        assert!(message.contains("MAN: \"ssdp:discover\"\r\n"));
        assert!(message.contains("MX: 1\r\n"));
        assert!(message.contains("ST: urn:dial-multiscreen-org:device:dial:1\r\n\r\n"));
    }

    #[test]
    fn parses_ssdp_responses_and_matches_target() {
        let response = "HTTP/1.1 200 OK\r\nCACHE-CONTROL: max-age=1800\r\nLOCATION: http://192.168.1.20:8008/ssdp/device-desc.xml\r\nST: urn:dial-multiscreen-org:device:dial:1\r\nUSN: uuid:abc\r\n\r\n";
        let headers = parse_mime_headers(response).unwrap();
        assert_eq!(
            headers.get("location").map(String::as_str),
            Some("http://192.168.1.20:8008/ssdp/device-desc.xml")
        );
        assert_eq!(
            device_location(response, "urn:dial-multiscreen-org:device:dial:1").as_deref(),
            Some("http://192.168.1.20:8008/ssdp/device-desc.xml")
        );
        assert!(device_location(response, "urn:other").is_none());
        assert_eq!(
            device_location(
                "HTTP/1.1 200 OK\nlocation: http://192.168.1.30:1234/desc.xml\nst: urn:dial-multiscreen-org:device:dial:1\n\n",
                "urn:dial-multiscreen-org:device:dial:1"
            )
            .as_deref(),
            Some("http://192.168.1.30:1234/desc.xml")
        );
    }

    #[test]
    fn rejects_non_ssdp_packets() {
        assert!(parse_mime_headers("not ssdp").is_none());
        assert!(parse_mime_headers("HTTP/1.1 200 OK\r\nlocation: http://x\r\n\r\n").is_none());
    }
}
