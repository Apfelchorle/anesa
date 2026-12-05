//! Remote access protocol (Phase 6).
//!
//! The desktop app is the host: a browser client connects over the abslink
//! channel protocol (EventSource + POST, HKDF/AES-GCM) and proxies the torrent
//! API. See `documentation/BACKEND_PARITY_PLAN.md` Phase 6.
//!
//! Current state: protocol spike (crypto, channels, dispatcher, plain-HTTP
//! server). TLS/pairing, mDNS, and NAT traversal are follow-ups.

pub mod channel;
pub mod crypto;
pub mod dispatch;
pub mod server;

pub use channel::{Channel, ChannelRegistry};
pub use crypto::{decrypt, derive_channel_key, encrypt, generate_host_key, hex_decode, hex_encode};
pub use dispatch::{dispatch, RemoteApi};
pub use server::{router, serve, RemoteState};
