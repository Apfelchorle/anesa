//! Pairing key and peer classification for remote access.

use std::net::IpAddr;
use std::path::Path;

use super::crypto::{generate_host_key, hex_decode};

/// Length of the hex-encoded pairing key.
const HOST_KEY_HEX_LEN: usize = 64;

/// Persistent pairing key shared with a client out of band.
#[derive(Clone, Debug)]
pub struct HostKey {
    value: String,
}

impl HostKey {
    /// Load the key from `path`, creating it with restrictive permissions if missing.
    pub fn load_or_create(path: &Path) -> Result<Self, String> {
        match std::fs::read_to_string(path) {
            Ok(contents) => {
                let value = contents.trim().to_string();
                if value.len() != HOST_KEY_HEX_LEN || hex_decode(&value).is_err() {
                    return Err(format!("Invalid pairing key in {}", path.display()));
                }
                Ok(Self { value })
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let value = generate_host_key();
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent).map_err(|error| {
                        format!("Failed to create {}: {error}", parent.display())
                    })?;
                }
                std::fs::write(path, &value)
                    .map_err(|error| format!("Failed to write {}: {error}", path.display()))?;
                restrict_permissions(path)?;
                Ok(Self { value })
            }
            Err(error) => Err(format!("Failed to read {}: {error}", path.display())),
        }
    }

    pub fn value(&self) -> &str {
        &self.value
    }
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

/// Whether a peer address is on the local/private network.
///
/// Only local peers receive the pairing key from the discovery endpoint.
pub fn is_local_peer(ip: IpAddr) -> bool {
    !crate::net::is_public_ip(ip)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir()
            .join(format!("anesa-remote-auth-{}-{name}", std::process::id()))
            .join("remote-key")
    }

    #[test]
    fn persists_and_reloads_the_pairing_key() {
        let path = temp_path("persist");
        let first = HostKey::load_or_create(&path).unwrap();
        let second = HostKey::load_or_create(&path).unwrap();
        assert_eq!(first.value(), second.value());
        assert_eq!(first.value().len(), HOST_KEY_HEX_LEN);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn rejects_a_corrupt_pairing_key() {
        let path = temp_path("corrupt");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "not-a-key").unwrap();
        assert!(HostKey::load_or_create(&path).is_err());
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn classifies_local_and_public_peers() {
        assert!(is_local_peer("127.0.0.1".parse().unwrap()));
        assert!(is_local_peer("192.168.1.10".parse().unwrap()));
        assert!(is_local_peer("::1".parse().unwrap()));
        assert!(!is_local_peer("8.8.8.8".parse().unwrap()));
    }
}
