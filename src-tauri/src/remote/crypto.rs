//! abslink channel crypto.
//!
//! Mirrors `torrent-client/host/util.ts` and `interface/src/lib/modules/remote.ts`:
//! HKDF-SHA256 over the host key (ASCII hex) with the session id as salt and
//! `hayase.local` as info, then AES-256-GCM with a 12-byte IV prefixed to the
//! ciphertext. Event messages are base64 of that buffer.

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use hkdf::Hkdf;
use sha2::Sha256;

/// mDNS hostname and HKDF info string used by the Hayase remote protocol.
pub const HOSTNAME: &str = "hayase.local";
/// Length of the shared pairing key in bytes.
pub const HOST_KEY_BYTES: usize = 32;
/// AES-GCM nonce length.
pub const IV_LEN: usize = 12;

/// Generate a new pairing key, hex encoded like the Electron host.
pub fn generate_host_key() -> String {
    let bytes: [u8; HOST_KEY_BYTES] = rand::random();
    hex_encode(&bytes)
}

/// Derive the per-session AES key.
///
/// `host_key` is the hex string itself (not the decoded bytes), matching the
/// JavaScript `text2arr(key)` call in `remote.ts`.
pub fn derive_channel_key(host_key: &str, session: &str) -> Result<[u8; 32], String> {
    let hk = Hkdf::<Sha256>::new(Some(session.as_bytes()), host_key.as_bytes());
    let mut key = [0u8; 32];
    hk.expand(HOSTNAME.as_bytes(), &mut key)
        .map_err(|error| format!("Failed to derive channel key: {error}"))?;
    Ok(key)
}

/// Encrypt a plaintext message, returning `iv || ciphertext`.
pub fn encrypt(key: &[u8; 32], plaintext: &[u8]) -> Result<Vec<u8>, String> {
    let cipher = Aes256Gcm::new_from_slice(key)
        .map_err(|error| format!("Failed to create cipher: {error}"))?;
    let iv: [u8; IV_LEN] = rand::random();
    let ciphertext = cipher
        .encrypt(Nonce::from_slice(&iv), plaintext)
        .map_err(|error| format!("Failed to encrypt message: {error}"))?;

    let mut out = Vec::with_capacity(IV_LEN + ciphertext.len());
    out.extend_from_slice(&iv);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

/// Decrypt `iv || ciphertext`.
pub fn decrypt(key: &[u8; 32], message: &[u8]) -> Result<Vec<u8>, String> {
    if message.len() <= IV_LEN {
        return Err("Encrypted message is too short".into());
    }
    let (iv, ciphertext) = message.split_at(IV_LEN);
    let cipher = Aes256Gcm::new_from_slice(key)
        .map_err(|error| format!("Failed to create cipher: {error}"))?;
    cipher
        .decrypt(Nonce::from_slice(iv), ciphertext)
        .map_err(|_| "Failed to decrypt message".to_string())
}

pub fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}

pub fn hex_decode(value: &str) -> Result<Vec<u8>, String> {
    if !value.len().is_multiple_of(2) {
        return Err("Hex string has an odd length".into());
    }
    value
        .as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| {
            let high = (pair[0] as char)
                .to_digit(16)
                .ok_or_else(|| "Invalid hex digit".to_string())?;
            let low = (pair[1] as char)
                .to_digit(16)
                .ok_or_else(|| "Invalid hex digit".to_string())?;
            Ok((high * 16 + low) as u8)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Generated with Node's WebCrypto using the same HKDF/AES-GCM parameters.
    const HOST_KEY: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";
    const SESSION: &str = "123e4567-e89b-12d3-a456-426614174000";
    const PLAINTEXT: &str = r#"{"id":"1","type":"APPLY","path":["echo"],"argumentList":[{"type":"RAW","value":{"hello":"world"}}]}"#;
    const KEY_HEX: &str = "2ae1d9e4d09216407ee88879beea5c3e123b1667878fd7b527158f43d417e10a";
    const IV_HEX: &str = "0102030405060708090a0b0c";
    const CIPHERTEXT_HEX: &str = "28bcb80bca20f5ef479464a016ae103df6d8e1be219e177928877089ff55f2037f161bc1bb67e590e93a4e020755cf19333b4e97bca672e9b220eac646a0ac81251e0182c8ced5b8359c0b144a058b4c2a128c1cd95783b1a6e7fe6d03c87a5b64a897f8308392d4d6212eefbaf725e31f67ad";

    #[test]
    fn derives_the_same_key_as_the_javascript_client() {
        let key = derive_channel_key(HOST_KEY, SESSION).unwrap();
        assert_eq!(hex_encode(&key), KEY_HEX);
    }

    #[test]
    fn decrypts_a_javascript_ciphertext() {
        let key = derive_channel_key(HOST_KEY, SESSION).unwrap();
        let mut message = hex_decode(IV_HEX).unwrap();
        message.extend(hex_decode(CIPHERTEXT_HEX).unwrap());

        let plaintext = decrypt(&key, &message).unwrap();
        assert_eq!(String::from_utf8(plaintext).unwrap(), PLAINTEXT);
    }

    #[test]
    fn round_trips_random_ciphertext() {
        let key = derive_channel_key(HOST_KEY, SESSION).unwrap();
        let message = encrypt(&key, PLAINTEXT.as_bytes()).unwrap();
        let plaintext = decrypt(&key, &message).unwrap();
        assert_eq!(String::from_utf8(plaintext).unwrap(), PLAINTEXT);
    }

    #[test]
    fn rejects_truncated_or_tampered_messages() {
        let key = derive_channel_key(HOST_KEY, SESSION).unwrap();
        assert!(decrypt(&key, &[1, 2, 3]).is_err());

        let mut message = encrypt(&key, b"hello").unwrap();
        let last = message.len() - 1;
        message[last] ^= 0xff;
        assert!(decrypt(&key, &message).is_err());
    }

    #[test]
    fn host_key_is_32_bytes_of_hex() {
        let key = generate_host_key();
        assert_eq!(key.len(), HOST_KEY_BYTES * 2);
        assert_eq!(hex_decode(&key).unwrap().len(), HOST_KEY_BYTES);
    }
}
