//! Remote access protocol (Phase 6).
//!
//! The desktop app is the host: a browser client connects over the abslink
//! channel protocol (EventSource + POST, HKDF/AES-GCM) and proxies the torrent
//! API. See `documentation/BACKEND_PARITY_PLAN.md` Phase 6.
//!
//! Current state: protocol core, HTTPS with a per-install CA, and mDNS/NAT
//! advertisement. Pairing UX, rate limits, and the torrent API wiring follow.

pub mod advertise;
pub mod api;
pub mod auth;
pub mod channel;
pub mod crypto;
pub mod dispatch;
pub mod host;
pub mod mdns;
pub mod ratelimit;
pub mod server;
pub mod tls;

pub use advertise::{map_port, Advertiser, PORT};
pub use api::TorrentRemoteApi;
pub use auth::{is_local_peer, HostKey};
pub use channel::{Channel, ChannelRegistry};
pub use crypto::{decrypt, derive_channel_key, encrypt, generate_host_key, hex_decode, hex_encode};
pub use dispatch::{dispatch, CallbackRegistry, ProxyCallback, RemoteApi, RemoteArg};
pub use host::{RemoteHost, RemoteHostOptions, RemoteHostState};
pub use mdns::MdnsAdvertiser;
pub use ratelimit::RateLimiter;
pub use server::{router, serve, serve_tls, RemoteState};
pub use tls::{local_ip, CertificateAuthority};
