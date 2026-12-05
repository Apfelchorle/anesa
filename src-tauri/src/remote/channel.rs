//! Per-session abslink channels.
//!
//! A channel is created when a client opens `GET /events/{session}` and is keyed
//! by the session UUID. Messages posted to `POST /message/{session}` are
//! decrypted with the channel key, dispatched, and the response is broadcast to
//! every attached event stream. A channel is dropped once its last event
//! stream disconnects.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use base64::Engine;
use tokio::sync::broadcast;

use super::crypto::{decrypt, derive_channel_key, encrypt};

/// `crypto.randomUUID()` shape used by the UI client.
pub fn is_valid_session(id: &str) -> bool {
    if id.len() != 36 {
        return false;
    }
    id.bytes().enumerate().all(|(index, byte)| match index {
        8 | 13 | 18 | 23 => byte == b'-',
        _ => byte.is_ascii_hexdigit(),
    })
}

pub struct Channel {
    key: [u8; 32],
    sender: broadcast::Sender<String>,
}

impl Channel {
    pub fn new(host_key: &str, session: &str) -> Result<Self, String> {
        let key = derive_channel_key(host_key, session)?;
        let (sender, _) = broadcast::channel(256);
        Ok(Self { key, sender })
    }

    pub fn subscribe(&self) -> broadcast::Receiver<String> {
        self.sender.subscribe()
    }

    pub fn receiver_count(&self) -> usize {
        self.sender.receiver_count()
    }

    pub fn decrypt(&self, message: &[u8]) -> Result<Vec<u8>, String> {
        decrypt(&self.key, message)
    }

    /// Encrypt and broadcast a JSON message as an SSE data payload.
    pub fn post(&self, message: &serde_json::Value) -> Result<(), String> {
        let plaintext = serde_json::to_vec(message)
            .map_err(|error| format!("Failed to encode message: {error}"))?;
        let payload = encrypt(&self.key, &plaintext)?;
        let encoded = base64::engine::general_purpose::STANDARD.encode(payload);
        let _ = self.sender.send(encoded);
        Ok(())
    }
}

/// Channels keyed by session id, shared between the event and message routes.
#[derive(Clone, Default)]
pub struct ChannelRegistry {
    inner: Arc<Mutex<HashMap<String, Arc<Channel>>>>,
}

impl ChannelRegistry {
    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, Arc<Channel>>> {
        self.inner.lock().unwrap_or_else(|error| error.into_inner())
    }

    pub fn get_or_create(&self, host_key: &str, session: &str) -> Result<Arc<Channel>, String> {
        if !is_valid_session(session) {
            return Err("Invalid session id".into());
        }
        let mut map = self.lock();
        if let Some(channel) = map.get(session) {
            return Ok(Arc::clone(channel));
        }
        let channel = Arc::new(Channel::new(host_key, session)?);
        map.insert(session.to_string(), Arc::clone(&channel));
        Ok(channel)
    }

    /// Open an event subscription. The channel is removed when the last
    /// subscriber (event stream) disconnects.
    pub fn subscribe(&self, host_key: &str, session: &str) -> Result<ChannelSubscription, String> {
        let channel = self.get_or_create(host_key, session)?;
        Ok(ChannelSubscription {
            registry: self.clone(),
            session: session.to_string(),
            channel,
        })
    }

    pub fn get(&self, session: &str) -> Option<Arc<Channel>> {
        self.lock().get(session).cloned()
    }

    pub fn remove(&self, session: &str) {
        self.lock().remove(session);
    }

    pub fn len(&self) -> usize {
        self.lock().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Keeps a channel alive while an event stream is attached.
pub struct ChannelSubscription {
    registry: ChannelRegistry,
    session: String,
    channel: Arc<Channel>,
}

impl ChannelSubscription {
    pub fn subscribe(&self) -> broadcast::Receiver<String> {
        self.channel.subscribe()
    }

    pub fn channel(&self) -> &Channel {
        &self.channel
    }
}

impl Drop for ChannelSubscription {
    fn drop(&mut self) {
        if self.channel.receiver_count() == 0 {
            self.registry.remove(&self.session);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOST_KEY: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";
    const SESSION: &str = "123e4567-e89b-12d3-a456-426614174000";

    #[test]
    fn validates_session_ids() {
        assert!(is_valid_session(SESSION));
        assert!(!is_valid_session(""));
        assert!(!is_valid_session("not-a-uuid"));
        assert!(!is_valid_session("123e4567e89b12d3a456426614174000abcd"));
        assert!(!is_valid_session("123e4567-e89b-12d3-a456-42661417400z"));
    }

    #[test]
    fn removes_the_channel_after_the_last_subscriber() {
        let registry = ChannelRegistry::default();
        let subscription = registry.subscribe(HOST_KEY, SESSION).unwrap();
        let receiver = subscription.subscribe();
        assert!(registry.get(SESSION).is_some());

        drop(receiver);
        drop(subscription);
        assert!(registry.get(SESSION).is_none());
    }

    #[test]
    fn keeps_the_channel_while_another_subscriber_exists() {
        let registry = ChannelRegistry::default();
        let first = registry.subscribe(HOST_KEY, SESSION).unwrap();
        let first_receiver = first.subscribe();
        let second = registry.subscribe(HOST_KEY, SESSION).unwrap();
        let second_receiver = second.subscribe();

        drop(first_receiver);
        drop(first);
        assert!(registry.get(SESSION).is_some());

        drop(second_receiver);
        drop(second);
        assert!(registry.get(SESSION).is_none());
    }

    #[test]
    fn rejects_invalid_sessions() {
        let registry = ChannelRegistry::default();
        assert!(registry.subscribe(HOST_KEY, "nope").is_err());
        assert!(registry.is_empty());
    }
}
