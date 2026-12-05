//! Per-session abslink channels.
//!
//! A channel is created when a client opens `GET /events/{session}` and is keyed
//! by the session UUID. Messages posted to `POST /message/{session}` are
//! decrypted with the channel key, dispatched, and the response is broadcast to
//! every attached event stream.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use base64::Engine;
use tokio::sync::broadcast;

use super::crypto::{decrypt, derive_channel_key, encrypt};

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
        let mut map = self.lock();
        if let Some(channel) = map.get(session) {
            return Ok(Arc::clone(channel));
        }
        let channel = Arc::new(Channel::new(host_key, session)?);
        map.insert(session.to_string(), Arc::clone(&channel));
        Ok(channel)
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
