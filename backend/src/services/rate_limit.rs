//! In-memory sliding-window rate limiter for anonymous free audits
//! (2 per IP per hour by default) — protects Fireworks API credits.

use std::{
    collections::{HashMap, VecDeque},
    net::IpAddr,
    sync::Mutex,
    time::{Duration, Instant},
};

pub struct SlidingWindowLimiter {
    window: Duration,
    max: u32,
    hits: Mutex<HashMap<IpAddr, VecDeque<Instant>>>,
}

impl SlidingWindowLimiter {
    pub fn new(window: Duration, max: u32) -> Self {
        Self {
            window,
            max,
            hits: Mutex::new(HashMap::new()),
        }
    }

    /// Records a hit and returns whether the caller is still within budget.
    /// Locks are held only for microseconds over a plain VecDeque, so a
    /// std `Mutex` is appropriate here.
    pub fn allow(&self, key: IpAddr) -> bool {
        let now = Instant::now();
        let mut hits = self.hits.lock().expect("rate limiter lock poisoned");
        let window = self.window;
        let entry = hits.entry(key).or_default();
        let cutoff = now.checked_sub(window);
        match cutoff {
            Some(cutoff) => entry.retain(|instant| *instant > cutoff),
            None => entry.clear(),
        }
        if entry.len() >= self.max as usize {
            return false;
        }
        entry.push_back(now);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    #[test]
    fn allows_up_to_max_then_blocks() {
        let limiter = SlidingWindowLimiter::new(Duration::from_secs(3600), 2);
        let ip = IpAddr::V4(Ipv4Addr::new(203, 0, 113, 10));
        assert!(limiter.allow(ip));
        assert!(limiter.allow(ip));
        assert!(!limiter.allow(ip));
    }

    #[test]
    fn tracks_ips_independently() {
        let limiter = SlidingWindowLimiter::new(Duration::from_secs(3600), 1);
        let first = IpAddr::V4(Ipv4Addr::new(203, 0, 113, 10));
        let second = IpAddr::V4(Ipv4Addr::new(203, 0, 113, 11));
        assert!(limiter.allow(first));
        assert!(limiter.allow(second));
        assert!(!limiter.allow(first));
        assert!(!limiter.allow(second));
    }
}
