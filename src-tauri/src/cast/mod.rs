//! Casting device discovery (Phase 7).
//!
//! Chromecast devices are announced over mDNS (`_googlecast._tcp.local.`);
//! DLNA renderers over SSDP. Discovery is the first slice; connecting and
//! loading media follow.

pub mod castv2;
pub mod chromecast;
pub mod session;

pub use castv2::{CastConnection, CastMessage, Payload};
pub use chromecast::{CastDevice, Discovery};
pub use session::{cast_host, Application, CastSession, MediaStatus, Sessions};
