//! Engine-state torrent security posture inspection.
//!
//! This inspects the running torrent engine and network setup: DHT, LSD, PeX,
//! DoH, public IP, listening port, inbound reachability, NAT mappings and
//! remote access. It does not inspect torrent file lists or downloaded content,
//! and it never acts as a malware scanner.

use std::net::IpAddr;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::net::nat::NatStatus;
use crate::net::probe::ProbeOutcome;

/// Short timeout used by the scan for the inbound reachability probe.
pub const SECURITY_PROBE_TIMEOUT: Duration = Duration::from_secs(4);
/// Short timeout for each public-IP lookup request.
pub const PUBLIC_IP_TIMEOUT: Duration = Duration::from_secs(4);
/// How long a successful public-IP lookup is cached in memory.
pub const PUBLIC_IP_TTL: Duration = Duration::from_secs(10 * 60);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SecurityStatus {
    Pass,
    Warn,
    Fail,
    Info,
    Unknown,
}

impl SecurityStatus {
    fn severity(self) -> u8 {
        match self {
            Self::Pass => 0,
            Self::Info => 1,
            Self::Unknown => 2,
            Self::Warn => 3,
            Self::Fail => 4,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SecurityFinding {
    pub id: String,
    pub title: String,
    pub status: SecurityStatus,
    pub value: String,
    pub explanation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TorrentSecurityReport {
    pub scanned_at: i64,
    pub overall: SecurityStatus,
    pub summary: String,
    pub findings: Vec<SecurityFinding>,
}

/// Facts observed from the running engine and network checks.
#[derive(Debug, Clone)]
pub struct SecurityScanInput {
    pub active_torrents: usize,
    pub dht_enabled: bool,
    pub lsd_enabled: bool,
    pub pex_enabled: bool,
    pub listen_port: Option<u16>,
    pub configured_port: u16,
    pub configured_dht_disabled: bool,
    pub configured_pex_disabled: bool,
    pub doh_enabled: bool,
    pub nat: NatStatus,
    pub public_ip: Result<IpAddr, String>,
    pub probe: Result<ProbeOutcome, String>,
    pub remote_mode: String,
    pub remote_running: bool,
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn finding(
    id: &str,
    title: &str,
    status: SecurityStatus,
    value: impl Into<String>,
    explanation: impl Into<String>,
) -> SecurityFinding {
    SecurityFinding {
        id: id.to_string(),
        title: title.to_string(),
        status,
        value: value.into(),
        explanation: explanation.into(),
    }
}

fn summarize(findings: &[SecurityFinding]) -> (SecurityStatus, String) {
    let mut fail = 0;
    let mut warn = 0;
    let mut unknown = 0;
    let mut pass = 0;

    for finding in findings {
        match finding.status {
            SecurityStatus::Fail => fail += 1,
            SecurityStatus::Warn => warn += 1,
            SecurityStatus::Unknown => unknown += 1,
            SecurityStatus::Pass => pass += 1,
            SecurityStatus::Info => {}
        }
    }

    let overall = findings
        .iter()
        .map(|finding| finding.status)
        .max_by_key(|status| status.severity())
        .unwrap_or(SecurityStatus::Unknown);

    let summary = if fail > 0 {
        format!(
            "{fail} failed check(s) and {warn} warning(s) need review. Torrent networking can expose your IP and open ports."
        )
    } else if warn > 0 {
        format!(
            "{warn} warning(s) need review. Torrent networking can still expose your IP and open ports."
        )
    } else if unknown > 0 {
        format!("{unknown} check(s) could not be verified. Review the findings below.")
    } else if pass > 0 {
        "No warnings were raised, but torrent traffic can still reveal your IP to peers."
            .to_string()
    } else {
        "No checks completed. Review the findings below.".to_string()
    };

    (overall, summary)
}

/// Build a report from an engine/network scan snapshot.
pub fn build_report(input: SecurityScanInput) -> TorrentSecurityReport {
    let mut findings = Vec::with_capacity(9);

    findings.push(if input.dht_enabled {
        if input.configured_dht_disabled {
            finding(
                "dht",
                "DHT",
                SecurityStatus::Fail,
                "Setting ignored",
                "Disable DHT is enabled in Settings, but the running torrent session still has DHT active. Restart the app to apply the change.",
            )
        } else {
            finding(
                "dht",
                "DHT",
                SecurityStatus::Warn,
                "Enabled",
                "DHT is enabled and exposes your IP to the public DHT network while discovering peers. Disable DHT in Settings for private-tracker-only use.",
            )
        }
    } else {
        finding(
            "dht",
            "DHT",
            SecurityStatus::Pass,
            "Disabled",
            "The torrent engine is not connected to the public DHT network.",
        )
    });

    findings.push(if input.pex_enabled {
        if input.configured_pex_disabled {
            finding(
                "pex",
                "Peer Exchange (PeX)",
                SecurityStatus::Fail,
                "Still enabled",
                "Disable PeX is enabled in Settings, but librqbit always enables peer exchange for public torrents and provides no switch to turn it off.",
            )
        } else {
            finding(
                "pex",
                "Peer Exchange (PeX)",
                SecurityStatus::Warn,
                "Always on",
                "librqbit enables peer exchange for public torrents when the torrent starts, sharing peer addresses and your IP with other peers.",
            )
        }
    } else {
        finding(
            "pex",
            "Peer Exchange (PeX)",
            SecurityStatus::Pass,
            "Disabled",
            "Peer exchange is not active in the torrent session.",
        )
    });

    findings.push(if input.lsd_enabled {
        finding(
            "lsd",
            "Local Service Discovery (LSD)",
            SecurityStatus::Warn,
            "Always on",
            "librqbit runs local service discovery for every session and offers no toggle; it advertises torrents on your local network.",
        )
    } else {
        finding(
            "lsd",
            "Local Service Discovery (LSD)",
            SecurityStatus::Pass,
            "Disabled",
            "Local service discovery is not active in the torrent session.",
        )
    });

    findings.push(if input.doh_enabled {
        finding(
            "doh",
            "DNS over HTTPS (DoH)",
            SecurityStatus::Warn,
            "App HTTP only",
            "DoH is active for the app's Rust HTTP clients, but librqbit resolves tracker and peer hostnames with system DNS and does not use DoH.",
        )
    } else {
        finding(
            "doh",
            "DNS over HTTPS (DoH)",
            SecurityStatus::Warn,
            "Off",
            "DoH is disabled; the app and the torrent engine both use system DNS, which your network or ISP can observe.",
        )
    });

    findings.push(match &input.public_ip {
        Ok(ip) => finding(
            "public_ip",
            "Public IP",
            SecurityStatus::Info,
            ip.to_string(),
            "Your public IP is visible to torrent peers through trackers, DHT, or peer exchange.",
        ),
        Err(error) => finding(
            "public_ip",
            "Public IP",
            SecurityStatus::Unknown,
            "Unavailable",
            format!("The public IP lookup failed or timed out: {error}"),
        ),
    });

    findings.push(match input.listen_port {
        Some(port) if port != 0 => finding(
            "port",
            "Torrent listening port",
            SecurityStatus::Info,
            port.to_string(),
            format!(
                "The engine is listening for torrent connections on port {port}; {} torrent(s) active. Configured setting: {}.",
                input.active_torrents,
                if input.configured_port == 0 {
                    "automatic".to_string()
                } else {
                    input.configured_port.to_string()
                }
            ),
        ),
        _ => finding(
            "port",
            "Torrent listening port",
            SecurityStatus::Unknown,
            "Unavailable",
            "The torrent engine did not report a listening address.",
        ),
    });

    findings.push(match &input.probe {
        Ok(outcome) if outcome.port != 0 => {
            if outcome.reachable {
                finding(
                    "incoming",
                    "Incoming reachability",
                    SecurityStatus::Warn,
                    format!("Reachable · UDP {}", outcome.port),
                    "An inbound DHT request reached the probe port, so peers on the internet can initiate connections to this device.",
                )
            } else {
                finding(
                    "incoming",
                    "Incoming reachability",
                    SecurityStatus::Unknown,
                    "No response",
                    format!(
                        "No inbound DHT response arrived within {}s on UDP port {}. The port may be closed, blocked, or not forwarded.",
                        SECURITY_PROBE_TIMEOUT.as_secs(),
                        outcome.port
                    ),
                )
            }
        }
        Ok(_) => finding(
            "incoming",
            "Incoming reachability",
            SecurityStatus::Unknown,
            "Probe failed",
            "The inbound reachability probe could not bind a test port.",
        ),
        Err(error) => finding(
            "incoming",
            "Incoming reachability",
            SecurityStatus::Unknown,
            "Probe failed",
            format!("The inbound reachability probe failed: {error}"),
        ),
    });

    findings.push(if input.nat.enabled() {
        let mut protocols = Vec::new();
        if input.nat.natpmp_tcp || input.nat.natpmp_udp {
            protocols.push("NAT-PMP");
        }
        if input.nat.upnp_tcp || input.nat.upnp_udp {
            protocols.push("UPnP");
        }
        finding(
            "nat",
            "Automatic port mapping",
            SecurityStatus::Warn,
            format!("Active · {}", protocols.join(" + ")),
            format!(
                "Router port mapping is active via {} on port {}. Inbound traffic may be forwarded to this device.",
                protocols.join(" + "),
                input.nat.external_port
            ),
        )
    } else {
        finding(
            "nat",
            "Automatic port mapping",
            SecurityStatus::Pass,
            "None",
            "No NAT-PMP or UPnP port mapping is active for the torrent engine.",
        )
    });

    let remote = match (input.remote_mode.as_str(), input.remote_running) {
        ("off", false) => finding(
            "remote_access",
            "Remote access",
            SecurityStatus::Pass,
            "Off",
            "The remote access server is not running.",
        ),
        ("off", true) => finding(
            "remote_access",
            "Remote access",
            SecurityStatus::Unknown,
            "Stopping",
            "Remote access is set to off, but the server is still running.",
        ),
        ("local", true) => finding(
            "remote_access",
            "Remote access",
            SecurityStatus::Warn,
            "This network",
            "The remote control HTTPS server is running and reachable by other devices on your local network.",
        ),
        ("localAndRemote", true) => finding(
            "remote_access",
            "Remote access",
            SecurityStatus::Warn,
            "Any network",
            "Remote access is advertised beyond your local network and could be reachable from the internet.",
        ),
        (mode, false) => finding(
            "remote_access",
            "Remote access",
            SecurityStatus::Unknown,
            "Not running",
            format!("Remote access is configured for {mode}, but the server is not running."),
        ),
        (mode, true) => finding(
            "remote_access",
            "Remote access",
            SecurityStatus::Unknown,
            mode,
            format!("Remote access is running in an unrecognized mode: {mode}."),
        ),
    };
    findings.push(remote);

    let (overall, summary) = summarize(&findings);
    TorrentSecurityReport {
        scanned_at: now_ms(),
        overall,
        summary,
        findings,
    }
}

/// Fallback report used when the torrent engine is not available.
pub fn unavailable_report() -> TorrentSecurityReport {
    let findings = vec![finding(
        "engine",
        "Torrent engine",
        SecurityStatus::Unknown,
        "Unavailable",
        "The torrent engine is not running, so its security posture could not be inspected.",
    )];
    let (overall, summary) = summarize(&findings);
    TorrentSecurityReport {
        scanned_at: now_ms(),
        overall,
        summary,
        findings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_input() -> SecurityScanInput {
        SecurityScanInput {
            active_torrents: 1,
            dht_enabled: true,
            lsd_enabled: true,
            pex_enabled: true,
            listen_port: Some(6881),
            configured_port: 6881,
            configured_dht_disabled: false,
            configured_pex_disabled: false,
            doh_enabled: false,
            nat: NatStatus::default(),
            public_ip: Ok("203.0.113.10".parse().unwrap()),
            probe: Ok(ProbeOutcome {
                reachable: false,
                port: 6881,
            }),
            remote_mode: "off".into(),
            remote_running: false,
        }
    }

    #[test]
    fn flags_pex_and_dht_setting_mismatches() {
        let input = SecurityScanInput {
            configured_dht_disabled: true,
            configured_pex_disabled: true,
            ..base_input()
        };
        let report = build_report(input);
        let dht = report.findings.iter().find(|f| f.id == "dht").unwrap();
        let pex = report.findings.iter().find(|f| f.id == "pex").unwrap();
        assert_eq!(dht.status, SecurityStatus::Fail);
        assert_eq!(pex.status, SecurityStatus::Fail);
        assert_eq!(report.overall, SecurityStatus::Fail);
        assert!(!report.summary.to_lowercase().contains("safe"));
    }

    #[test]
    fn doh_finding_states_engine_does_not_use_it() {
        let report = build_report(SecurityScanInput {
            doh_enabled: true,
            ..base_input()
        });
        let doh = report.findings.iter().find(|f| f.id == "doh").unwrap();
        assert_eq!(doh.value, "App HTTP only");
        assert!(doh.explanation.contains("librqbit"));
        assert!(doh.explanation.contains("does not use DoH"));
        assert_eq!(doh.status, SecurityStatus::Warn);
    }

    #[test]
    fn failed_network_checks_become_unknown() {
        let report = build_report(SecurityScanInput {
            public_ip: Err("timed out".into()),
            probe: Err("bind failed".into()),
            ..base_input()
        });
        let public_ip = report
            .findings
            .iter()
            .find(|f| f.id == "public_ip")
            .unwrap();
        let incoming = report.findings.iter().find(|f| f.id == "incoming").unwrap();
        assert_eq!(public_ip.status, SecurityStatus::Unknown);
        assert_eq!(incoming.status, SecurityStatus::Unknown);
        assert_eq!(report.overall, SecurityStatus::Warn);
        assert!(!report.summary.to_lowercase().contains("safe"));
    }

    #[test]
    fn remote_access_reports_actual_mode_and_running_state() {
        let report = build_report(SecurityScanInput {
            remote_mode: "localAndRemote".into(),
            remote_running: true,
            ..base_input()
        });
        let remote = report
            .findings
            .iter()
            .find(|f| f.id == "remote_access")
            .unwrap();
        assert_eq!(remote.status, SecurityStatus::Warn);
        assert_eq!(remote.value, "Any network");
    }

    #[test]
    fn unavailable_report_is_unknown() {
        let report = unavailable_report();
        assert_eq!(report.overall, SecurityStatus::Unknown);
        assert_eq!(report.findings.len(), 1);
        assert!(!report.summary.to_lowercase().contains("safe"));
    }
}
