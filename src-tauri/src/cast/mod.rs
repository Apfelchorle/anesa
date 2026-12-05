//! Casting device discovery (Phase 7).
//!
//! Chromecast devices are announced over mDNS (`_googlecast._tcp.local.`);
//! DLNA renderers over SSDP. Discovery is the first slice; connecting and
//! loading media follow.

pub mod chromecast;

pub use chromecast::{CastDevice, Discovery};
