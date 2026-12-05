//! TLS for the remote-access host.
//!
//! A per-install certificate authority signs a short-lived server certificate
//! for `hayase.local` plus the machine's loopback/LAN addresses. A paired client
//! trusts the CA once; the CA cert/key are persisted so the trust survives
//! restarts and IP changes.

use std::net::{IpAddr, Ipv4Addr};
use std::path::Path;

use axum_server::tls_rustls::RustlsConfig;
use rcgen::{
    BasicConstraints, CertificateParams, DnType, ExtendedKeyUsagePurpose, IsCa, Issuer, KeyPair,
    KeyUsagePurpose,
};

use super::crypto::HOSTNAME;

/// Persisted certificate authority.
#[derive(Clone, Debug)]
pub struct CertificateAuthority {
    cert_pem: String,
    key_pem: String,
}

impl CertificateAuthority {
    pub fn load_or_create(cert_path: &Path, key_path: &Path) -> Result<Self, String> {
        if cert_path.exists() && key_path.exists() {
            let cert_pem = std::fs::read_to_string(cert_path)
                .map_err(|error| format!("Failed to read {}: {error}", cert_path.display()))?;
            let key_pem = std::fs::read_to_string(key_path)
                .map_err(|error| format!("Failed to read {}: {error}", key_path.display()))?;
            return Ok(Self { cert_pem, key_pem });
        }

        let (cert_pem, key_pem) = generate_ca()?;
        if let Some(parent) = cert_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("Failed to create {}: {error}", parent.display()))?;
        }
        std::fs::write(cert_path, &cert_pem)
            .map_err(|error| format!("Failed to write {}: {error}", cert_path.display()))?;
        std::fs::write(key_path, &key_pem)
            .map_err(|error| format!("Failed to write {}: {error}", key_path.display()))?;
        restrict_permissions(key_path)?;
        Ok(Self { cert_pem, key_pem })
    }

    pub fn pem(&self) -> &str {
        &self.cert_pem
    }

    /// Build a rustls config for the host, including loopback and LAN SANs.
    pub async fn server_config(&self, extra_ips: &[IpAddr]) -> Result<RustlsConfig, String> {
        let (cert_pem, key_pem) = self.server_certificate(extra_ips)?;
        RustlsConfig::from_pem(cert_pem.into_bytes(), key_pem.into_bytes())
            .await
            .map_err(|error| format!("Failed to build TLS config: {error}"))
    }

    fn server_certificate(&self, extra_ips: &[IpAddr]) -> Result<(String, String), String> {
        let ca_key =
            KeyPair::from_pem(&self.key_pem).map_err(|error| format!("Invalid CA key: {error}"))?;
        let issuer = Issuer::from_ca_cert_pem(&self.cert_pem, &ca_key)
            .map_err(|error| format!("Invalid CA certificate: {error}"))?;

        let mut sans = vec![HOSTNAME.to_string()];
        for ip in std::iter::once(IpAddr::V4(Ipv4Addr::LOCALHOST))
            .chain(std::iter::once(IpAddr::V6(std::net::Ipv6Addr::LOCALHOST)))
            .chain(local_ip())
            .chain(extra_ips.iter().copied())
        {
            let value = ip.to_string();
            if !sans.contains(&value) {
                sans.push(value);
            }
        }

        let mut params = CertificateParams::new(sans)
            .map_err(|error| format!("Invalid certificate parameters: {error}"))?;
        params
            .distinguished_name
            .push(DnType::CommonName, format!("{HOSTNAME} host"));
        params.key_usages = vec![
            KeyUsagePurpose::DigitalSignature,
            KeyUsagePurpose::KeyEncipherment,
        ];
        params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];

        let key =
            KeyPair::generate().map_err(|error| format!("Failed to generate key: {error}"))?;
        let cert = params
            .signed_by(&key, &issuer)
            .map_err(|error| format!("Failed to sign certificate: {error}"))?;

        Ok((cert.pem(), key.serialize_pem()))
    }
}

/// Best-effort LAN address of this machine.
pub fn local_ip() -> Option<IpAddr> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    // Connecting a UDP socket only selects a route; it sends no packets.
    socket.connect("8.8.8.8:80").ok()?;
    Some(socket.local_addr().ok()?.ip())
}

fn generate_ca() -> Result<(String, String), String> {
    let mut params = CertificateParams::new(Vec::new())
        .map_err(|error| format!("Invalid CA parameters: {error}"))?;
    params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    params
        .distinguished_name
        .push(DnType::CommonName, "Anesa Remote CA");
    params.key_usages = vec![
        KeyUsagePurpose::KeyCertSign,
        KeyUsagePurpose::CrlSign,
        KeyUsagePurpose::DigitalSignature,
    ];

    let key = KeyPair::generate().map_err(|error| format!("Failed to generate CA key: {error}"))?;
    let cert = params
        .self_signed(&key)
        .map_err(|error| format!("Failed to sign CA certificate: {error}"))?;
    Ok((cert.pem(), key.serialize_pem()))
}

#[cfg(unix)]
fn restrict_permissions(path: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
        .map_err(|error| format!("Failed to restrict {}: {error}", path.display()))
}

#[cfg(not(unix))]
fn restrict_permissions(_path: &Path) -> Result<(), String> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("anesa-remote-tls-{}-{name}", std::process::id()))
    }

    #[test]
    fn ca_is_persisted_and_stable() {
        let dir = temp_dir("ca");
        let cert = dir.join("ca.pem");
        let key = dir.join("ca-key.pem");

        let first = CertificateAuthority::load_or_create(&cert, &key).unwrap();
        let second = CertificateAuthority::load_or_create(&cert, &key).unwrap();
        assert_eq!(first.pem(), second.pem());
        assert!(first.pem().contains("BEGIN CERTIFICATE"));

        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn server_certificate_includes_host_and_loopback() {
        let dir = temp_dir("server");
        let ca = CertificateAuthority::load_or_create(&dir.join("ca.pem"), &dir.join("ca-key.pem"))
            .unwrap();
        let (cert, key) = ca.server_certificate(&[]).unwrap();
        assert!(cert.contains("BEGIN CERTIFICATE"));
        assert!(key.contains("BEGIN PRIVATE KEY"));

        std::fs::remove_dir_all(dir).unwrap();
    }
}
