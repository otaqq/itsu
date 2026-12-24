use crate::{Error, clock, cron};
use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize};

/// `every` is due this much before its interval has passed (at most a sixth of the interval), so a daily run that
/// started at 04:00:40 is due again at 04:00:05 the next day.
const SLACK: f64 = 600.0;
/// How far ahead the next run is looked for.
const LOOKAHEAD: f64 = 400.0 * 86_400.0;

/// When a schedule runs: `cron`, or `every` with an optional `at`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct When {
    /// "min hour day month weekday", read hour by hour: once in each hour that matches, the minute not used
    /// (`0 4 * * 1-5`: weekdays, from 04:00 on). Weekday 0 or 7 is Sunday.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cron: Option<String>,
    /// `30m`, `6h`, `1d`: again when this long has passed since the last run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub every: Option<String>,
    /// With `every`: only in this hour of the day, 0 to 23.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<u32>,
    /// The IANA time zone of the hours, e.g. `Europe/Berlin`. None: the system's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
}

/// `30m`, `6h`, `1d` in seconds.
fn interval(s: &str) -> Option<f64> {
    let s = s.trim();
    let unit = match s.chars().last()? {
        'm' => 60.0,
        'h' => 3600.0,
        'd' => 86_400.0,
        _ => return None,
    };
    let n: f64 = s[..s.len() - 1].parse().ok()?;
    (n.is_finite() && n > 0.0).then_some(n * unit)
}

fn slack(interval: f64) -> f64 {
    SLACK.min(interval / 6.0)
}

impl When {
    /// Whether the fields are well formed and fit together.
    pub fn check(&self) -> Result<(), Error> {
        match (&self.cron, &self.every) {
            (Some(_), Some(_)) => return Err(Error::new("give cron or every, not both")),
            (None, None) => return Err(Error::new("a schedule needs cron or every")),
            (Some(c), None) if !cron::valid(c) => {
                return Err(Error::new(format!("cron {c:?}: 5 fields: min hour day month weekday")));
            }
            (Some(_), None) if self.at.is_some() => return Err(Error::new("at goes with every, not with cron")),
            (None, Some(e)) if interval(e).is_none() => {
                return Err(Error::new(format!("every {e:?}: a number and m, h or d")));
            }
            _ => {}
        }
        if self.at.is_some_and(|h| h > 23) {
            return Err(Error::new("at: an hour of the day, 0 to 23"));
        }
        clock::zone(self.timezone.as_deref()).map(|_| ())
    }

    /// Whether it is due at `now`, given when its last run started (None: never ran). One that `check` refuses never
    /// is.
    pub fn due(&self, last: Option<f64>, now: f64) -> bool {
        self.check().is_ok() && clock::zone(self.timezone.as_deref()).is_ok_and(|tz| self.due_in(&tz, last, now))
    }

    fn due_in(&self, tz: &TimeZone, last: Option<f64>, now: f64) -> bool {
        if let Some(c) = &self.cron {
            // once in each clock hour: not again when the clock goes back and shows the same hour twice
            let ran = last.is_some_and(|l| l >= now || clock::hour(l, tz) >= clock::hour(now, tz));
            return !ran && clock::hours(now, tz).iter().any(|h| cron::matches(c, *h) == Some(true));
        }
        let Some(iv) = self.every.as_deref().and_then(interval) else {
            return false;
        };
        last.is_none_or(|l| now - l >= iv - slack(iv)) && self.at_hour(tz, now)
    }

    fn at_hour(&self, tz: &TimeZone, t: f64) -> bool {
        self.at
            .is_none_or(|a| clock::hours(t, tz).iter().any(|h| i64::from(h.hour()) == i64::from(a)))
    }

    /// When it is due next, from `now` on: `now` itself when it is due already. None when nothing comes in the next
    /// 400 days (a cron that never matches), or for a schedule `check` refuses.
    pub fn next(&self, last: Option<f64>, now: f64) -> Option<f64> {
        self.check().ok()?;
        let tz = clock::zone(self.timezone.as_deref()).ok()?;
        if self.due_in(&tz, last, now) {
            return Some(now);
        }
        // an interval opens in the middle of an hour, everything else at the start of one
        let mut t = now;
        if let (Some(iv), Some(l)) = (self.every.as_deref().and_then(interval), last) {
            t = t.max(l + iv - slack(iv));
            if self.at_hour(&tz, t) {
                return Some(t);
            }
        }
        let end = t + LOOKAHEAD;
        while t < end {
            t = clock::next_hour(t, &tz);
            if self.due_in(&tz, last, t) {
                return Some(t);
            }
        }
        None
    }
}
