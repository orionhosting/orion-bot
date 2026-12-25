//! A fixed window rate limiter.

use std::time::{Duration, Instant};

/// Outcome of [`RateLimiter::check`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Permit {
    /// The event is within the limit.
    Allowed,
    /// The first event over the limit in this window.
    FirstRejected,
    /// Any further event over the limit in this window.
    Rejected,
}

/// Allows `max` events per window, the window starting at the first event.
#[derive(Debug)]
pub struct RateLimiter {
    max: u32,
    window: Duration,
    window_start: Option<Instant>,
    count: u32,
}

impl RateLimiter {
    pub fn new(max: u32, window: Duration) -> Self {
        Self {
            max,
            window,
            window_start: None,
            count: 0,
        }
    }

    /// Records an event happening at `now`.
    pub fn check(&mut self, now: Instant) -> Permit {
        if self
            .window_start
            .is_none_or(|start| now.duration_since(start) >= self.window)
        {
            self.window_start = Some(now);
            self.count = 0;
        }

        self.count = self.count.saturating_add(1);

        if self.count <= self.max {
            Permit::Allowed
        } else if self.count == self.max.saturating_add(1) {
            Permit::FirstRejected
        } else {
            Permit::Rejected
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: Duration = Duration::from_secs(60);

    #[test]
    fn rejects_over_the_limit() {
        let mut limiter = RateLimiter::new(3, WINDOW);
        let start = Instant::now();

        for _ in 0..3 {
            assert_eq!(limiter.check(start), Permit::Allowed);
        }
        assert_eq!(limiter.check(start), Permit::FirstRejected);
        assert_eq!(limiter.check(start), Permit::Rejected);
    }

    #[test]
    fn resets_after_the_window() {
        let mut limiter = RateLimiter::new(1, WINDOW);
        let start = Instant::now();

        assert_eq!(limiter.check(start), Permit::Allowed);
        assert_eq!(
            limiter.check(start + WINDOW - Duration::from_millis(1)),
            Permit::FirstRejected
        );
        assert_eq!(limiter.check(start + WINDOW), Permit::Allowed);
    }
}
