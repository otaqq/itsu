use crate::{Pace, clock};
use serde::{Deserialize, Serialize};

/// What a caller has done so far, as far as its [`Pace`] asks: the calls of the day, and the limits it met. The caller
/// keeps it, as JSON or otherwise, and tells it about each call; the default is for one that has done nothing yet.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Used {
    /// Calls on the day of `last`.
    #[serde(default)]
    pub calls: u32,
    /// When the last call started (seconds since the Unix epoch).
    #[serde(default)]
    pub last: Option<f64>,
    /// How often in a row the limit was reached.
    #[serde(default)]
    pub limits: u32,
    /// No calls before this, since the limit was reached.
    #[serde(default)]
    pub rest_until: Option<f64>,
}

impl Used {
    /// A call starts now. Calls that go in spite of the pace count as well.
    pub fn call(&mut self, pace: &Pace, now: f64) {
        self.calls = self.calls_on(pace, now).saturating_add(1);
        self.last = Some(now);
    }

    /// The service said its limit was reached. `wait` is for how many seconds it asked to be left alone, if it said so;
    /// else the rest is that of the pace, twice as long each time in a row. A rest that goes on already is not made
    /// shorter, and what comes in during one (from a call that had started before) does not count as another time.
    pub fn limit(&mut self, pace: &Pace, now: f64, wait: Option<f64>) {
        if self.rest_until.is_none_or(|until| until <= now) {
            self.limits = self.limits.saturating_add(1);
        }
        let wait = wait.filter(|wait| wait.is_finite() && *wait > 0.0);
        let until = now + wait.unwrap_or_else(|| pace.limit_rest_after(self.limits));
        self.rest_until = Some(self.rest_until.map_or(until, |had| had.max(until)));
    }

    /// A call was answered as it should be: the next limit is the first again. A rest that goes on is kept.
    pub fn work(&mut self, now: f64) {
        if self.rest_until.is_none_or(|until| until <= now) {
            self.limits = 0;
            self.rest_until = None;
        }
    }

    /// The calls on the day of `now`, in the pace's time zone.
    pub fn calls_on(&self, pace: &Pace, now: f64) -> u32 {
        let Ok(tz) = clock::zone(pace.timezone.as_deref()) else {
            return self.calls;
        };
        match self.last {
            Some(last) if clock::hour(last, &tz).date() == clock::hour(now, &tz).date() => self.calls,
            _ => 0,
        }
    }
}

impl Pace {
    /// The rest after the limit was reached so many times in a row, in seconds: twice as long each time, up to
    /// `limit_rest_max_minutes`.
    pub fn limit_rest_after(&self, times: u32) -> f64 {
        let first = self.limit_rest();
        let most = self.limit_rest_max_minutes.unwrap_or(DEFAULT_LIMIT_REST_MAX_MINUTES) * 60.0;
        // 2^64 minutes is past any maximum
        let doubled = first * 2_f64.powi(times.saturating_sub(1).min(64) as i32);
        doubled.min(most.max(first))
    }

    /// The first time from `now` on when a call may start, after what the caller has `used`: as [`Pace::open_at`], and
    /// neither in a rest after a limit nor on a day that has had its `calls_per_day`.
    pub fn next_at(&self, used: &Used, now: f64) -> Option<f64> {
        self.check().ok()?;
        let tz = clock::zone(self.timezone.as_deref()).ok()?;
        let mut from = used.rest_until.map_or(now, |until| until.max(now));
        if self.calls_per_day.is_some_and(|most| used.calls_on(self, from) >= most) {
            from = clock::next_day(from, &tz)?;
        }
        self.open_at(from)
    }
}

/// The longest rest after limits when `limit_rest_max_minutes` is not given: a day.
pub const DEFAULT_LIMIT_REST_MAX_MINUTES: f64 = 24.0 * 60.0;
