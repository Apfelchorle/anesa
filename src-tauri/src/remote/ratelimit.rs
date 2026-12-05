//! Per-peer token bucket for the remote HTTP endpoints.
//!
//! The remote host is reachable from the LAN, so every request-consuming route
//! is bounded. The bucket map is pruned so a hostile peer cannot grow it
//! without limit.

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const MAX_PEERS: usize = 4096;
const IDLE_TIMEOUT: Duration = Duration::from_secs(10 * 60);

struct Bucket {
    tokens: f64,
    last: Instant,
}

#[derive(Clone)]
pub struct RateLimiter {
    inner: Arc<Mutex<HashMap<IpAddr, Bucket>>>,
    capacity: f64,
    refill_per_sec: f64,
}

impl RateLimiter {
    pub fn new(capacity: u32, refill_per_sec: f64) -> Self {
        Self {
            inner: Arc::new(Mutex::new(HashMap::new())),
            capacity: capacity as f64,
            refill_per_sec: refill_per_sec.max(0.0),
        }
    }

    /// Default for remote channels and stream proxying: a burst of 240 and
    /// 20 requests/second sustained, enough for range-based playback.
    pub fn for_remote_access() -> Self {
        Self::new(240, 20.0)
    }

    /// Consume one token for `peer`. Returns `false` when the bucket is empty.
    pub fn check(&self, peer: IpAddr) -> bool {
        let now = Instant::now();
        let mut map = self.inner.lock().unwrap_or_else(|error| error.into_inner());

        if map.len() >= MAX_PEERS && !map.contains_key(&peer) {
            map.retain(|_, bucket| now.duration_since(bucket.last) < IDLE_TIMEOUT);
            if map.len() >= MAX_PEERS {
                return false;
            }
        }

        let bucket = map.entry(peer).or_insert(Bucket {
            tokens: self.capacity,
            last: now,
        });
        let elapsed = now.duration_since(bucket.last).as_secs_f64();
        bucket.tokens = (bucket.tokens + elapsed * self.refill_per_sec).min(self.capacity);
        bucket.last = now;

        if bucket.tokens >= 1.0 {
            bucket.tokens -= 1.0;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peer(last: u8) -> IpAddr {
        IpAddr::from([192, 168, 1, last])
    }

    #[test]
    fn allows_a_burst_then_denies() {
        let limiter = RateLimiter::new(2, 0.0);
        assert!(limiter.check(peer(1)));
        assert!(limiter.check(peer(1)));
        assert!(!limiter.check(peer(1)));
        // Other peers have their own bucket.
        assert!(limiter.check(peer(2)));
    }

    #[test]
    fn refills_over_time() {
        let limiter = RateLimiter::new(1, 1000.0);
        assert!(limiter.check(peer(1)));
        assert!(!limiter.check(peer(1)));
        std::thread::sleep(Duration::from_millis(20));
        assert!(limiter.check(peer(1)));
    }

    #[test]
    fn caps_the_peer_map() {
        let limiter = RateLimiter::new(1, 0.0);
        for index in 0..MAX_PEERS {
            let address = IpAddr::from([10, 0, (index / 256) as u8, (index % 256) as u8]);
            assert!(limiter.check(address));
        }
        // A new peer is refused while the map is full of active buckets.
        assert!(!limiter.check(IpAddr::from([10, 1, 0, 0])));
    }
}
