use crate::{Error, clock, cron};
use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize};

/// How far ahead [`Pace::open_at`] looks for an open time.
const LOOKAHEAD: f64 = 8.0 * 86_400.0;
/// The rest after a limit when `limit_rest_minutes` is not given.
pub const DEFAULT_LIMIT_REST_MINUTES: f64 = 60.0;

/// When the calls of a rate-limited caller may go. All fields are optional; an empty pace is always open.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pace {
    /// Hours of calls in each cycle; with `rest_hours`, the calls go for this long, then rest, again and again.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub work_hours: f64,
    /// Hours without calls after each work period.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rest_hours: f64,
    /// When a work period starts (seconds since the Unix epoch); the cycle runs forwards and backwards from it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<i64>,
    /// The hours when calls may go, as a cron expression read hour by hour, the minute not used (`* 1-6 * * *`: 01:00
    /// to 06:59; `* 9-17 * * 1-5`: weekdays 09:00 to 17:59). Weekday 0 or 7 is Sunday.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window: Option<String>,
    /// Minutes without calls after the provider said its limit was reached ([`DEFAULT_LIMIT_REST_MINUTES`] when not
    /// given). The caller keeps when that was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit_rest_minutes: Option<f64>,
    /// The longest rest when limits come one after another ([`DEFAULT_LIMIT_REST_MAX_MINUTES`] when not given); see
    /// [`Pace::limit_rest_after`].
    ///
    /// [`DEFAULT_LIMIT_REST_MAX_MINUTES`]: crate::DEFAULT_LIMIT_REST_MAX_MINUTES
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit_rest_max_minutes: Option<f64>,
    /// At most so many calls from midnight to midnight. Only for [`Pace::next_at`]: the caller keeps what it has
    /// [`Used`](crate::Used).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calls_per_day: Option<u32>,
    /// The IANA time zone of `window` and of the day, e.g. `Europe/Berlin`. None: the system's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
}

#[allow(clippy::trivially_copy_pass_by_ref)] // serde's skip_serializing_if passes a reference
fn is_zero(x: &f64) -> bool {
    *x == 0.0
}

impl Pace {
    /// Whether the fields are well formed and fit together.
    pub fn check(&self) -> Result<(), Error> {
        let ok = |x: f64| x.is_finite() && x >= 0.0;
        if !ok(self.work_hours) || !ok(self.rest_hours) {
            return Err(Error::new("work_hours and rest_hours are hours, 0 or more"));
        }
        if (self.work_hours > 0.0) != (self.rest_hours > 0.0) {
            return Err(Error::new("give work_hours and rest_hours together"));
        }
        if self.cycle().is_some() && self.from.is_none() {
            return Err(Error::new(
                "work_hours and rest_hours need from (when a work period starts)",
            ));
        }
        if let Some(w) = self.window.as_deref().filter(|w| !cron::valid(w)) {
            return Err(Error::new(format!(
                "window {w:?}: 5 fields: min hour day month weekday"
            )));
        }
        if self.limit_rest_minutes.is_some_and(|m| !(m.is_finite() && m > 0.0)) {
            return Err(Error::new("limit_rest_minutes is more than 0"));
        }
        if self
            .limit_rest_max_minutes
            .is_some_and(|m| !(m.is_finite() && m * 60.0 >= self.limit_rest()))
        {
            return Err(Error::new("limit_rest_max_minutes is at least limit_rest_minutes"));
        }
        if self.calls_per_day == Some(0) {
            return Err(Error::new("calls_per_day is 1 or more"));
        }
        clock::zone(self.timezone.as_deref()).map(|_| ())
    }

    /// The work period and the whole cycle, in seconds, when there is a cycle.
    fn cycle(&self) -> Option<(f64, f64)> {
        (self.work_hours > 0.0 && self.rest_hours > 0.0)
            .then_some((self.work_hours * 3600.0, (self.work_hours + self.rest_hours) * 3600.0))
    }

    /// The rest after a limit, in seconds.
    pub fn limit_rest(&self) -> f64 {
        self.limit_rest_minutes.unwrap_or(DEFAULT_LIMIT_REST_MINUTES) * 60.0
    }

    /// Whether a call may start at t, as far as the time says. Never for a pace `check` refuses.
    pub fn open(&self, t: f64) -> bool {
        self.check().is_ok() && clock::zone(self.timezone.as_deref()).is_ok_and(|tz| self.open_in(&tz, t))
    }

    fn open_in(&self, tz: &TimeZone, t: f64) -> bool {
        let in_cycle = match (self.cycle(), self.from) {
            (Some((work, whole)), Some(from)) => (t - from as f64).rem_euclid(whole) < work,
            _ => true,
        };
        in_cycle
            && self
                .window
                .as_deref()
                .is_none_or(|w| cron::matches(w, clock::hour(t, tz)) == Some(true))
    }

    /// The first time from `now` on when a call may start: `now` itself while open. None when nothing opens in the
    /// next 8 days (a window that never matches), or for a pace `check` refuses.
    pub fn open_at(&self, now: f64) -> Option<f64> {
        self.check().ok()?;
        let tz = clock::zone(self.timezone.as_deref()).ok()?;
        if self.open_in(&tz, now) {
            return Some(now);
        }
        // it only opens at the start of an hour (the window) or of a work period (the cycle)
        let end = now + LOOKAHEAD;
        let mut hour = clock::next_hour(now, &tz);
        let cycle = self.cycle().zip(self.from).map(|((_, whole), from)| {
            let k = ((now - from as f64) / whole).floor() + 1.0;
            (from as f64 + k * whole, whole)
        });
        let (mut work, whole) = cycle.unwrap_or((f64::INFINITY, 0.0));
        while hour.min(work) <= end {
            let t = hour.min(work);
            if self.open_in(&tz, t) {
                return Some(t);
            }
            if hour <= t {
                hour = clock::next_hour(t, &tz);
            }
            if work <= t {
                work += whole;
            }
        }
        None
    }
}

/// Whether a failed call's message says the provider's limit was reached: any of the patterns appears in it, case
/// ignored. The patterns are the caller's (each provider words it its own way).
pub fn limited(message: &str, patterns: &[String]) -> bool {
    let m = message.to_lowercase();
    patterns.iter().any(|p| !p.is_empty() && m.contains(&p.to_lowercase()))
}
