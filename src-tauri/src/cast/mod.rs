//! Casting device discovery and playback.
//!
//! Mirrors Hayase's casting stack: Chromecast mDNS + DIAL discovery with
//! CASTV2 `F433D22E` UrlCast playback, and DLNA MediaRenderer discovery with
//! SOAP AVTransport playback.

pub mod castv2;
pub mod chromecast;
pub mod dlna;
pub mod session;
pub mod ssdp;

pub use castv2::{CastConnection, CastMessage, Payload};
pub use chromecast::{CastDevice, Discovery};
pub use session::{
    cast_host, parse_display_target, Application, CastSession, CastTarget, MediaStatus, Sessions,
};
