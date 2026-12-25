use std::{
    collections::HashMap,
    net::IpAddr,
    sync::Mutex,
    time::{Duration, Instant},
};

/// Fixed-window, in-memory rate limiter for auth endpoints (brute-force guard).
pub struct LoginLimiter {
    max: u32,
    window: Duration,
    hits: Mutex<HashMap<IpAddr, (u32, Instant)>>,
}

impl LoginLimiter {
    pub fn new(max: u32, window: Duration) -> Self {
        Self {
            max: max.max(1),
            window,
            hits: Mutex::new(HashMap::new()),
        }
    }

    /// Records one attempt and returns `true` if the caller is still within the limit.
    pub fn check(&self, ip: IpAddr) -> bool {
        let mut hits = self.hits.lock().unwrap_or_else(|e| e.into_inner());
        let now = Instant::now();
        if hits.len() > 10_000 {
            hits.retain(|_, (_, start)| now.duration_since(*start) < self.window);
        }
        let entry = hits.entry(ip).or_insert((0, now));
        if now.duration_since(entry.1) >= self.window {
            *entry = (0, now);
        }
        entry.0 += 1;
        entry.0 <= self.max
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    #[test]
    fn allows_up_to_max_then_blocks() {
        let l = LoginLimiter::new(3, Duration::from_secs(60));
        let ip = IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1));
        assert!(l.check(ip));
        assert!(l.check(ip));
        assert!(l.check(ip));
        assert!(!l.check(ip));
    }

    #[test]
    fn limits_are_per_ip() {
        let l = LoginLimiter::new(1, Duration::from_secs(60));
        let a = IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1));
        let b = IpAddr::V4(Ipv4Addr::new(10, 0, 0, 2));
        assert!(l.check(a));
        assert!(!l.check(a));
        assert!(l.check(b));
    }

    #[test]
    fn window_resets() {
        let l = LoginLimiter::new(1, Duration::from_millis(0));
        let ip = IpAddr::V4(Ipv4Addr::new(10, 0, 0, 3));
        assert!(l.check(ip));
        assert!(l.check(ip));
    }

    #[test]
    fn zero_max_is_clamped_to_one() {
        let l = LoginLimiter::new(0, Duration::from_secs(60));
        let ip = IpAddr::V4(Ipv4Addr::new(10, 0, 0, 4));
        assert!(l.check(ip));
        assert!(!l.check(ip));
    }
}
