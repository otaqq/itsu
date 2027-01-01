//! Clock hours in a time zone.

use crate::Error;
use jiff::{Timestamp, ToSpan, ZonedDateTime, civil::DateTime, tz::TimeZone};

/// The named zone, or the system's.
pub(crate) fn zone(name: Option<&str>) -> Result<TimeZone, Error> {
    match name {
        None => Ok(TimeZone::system()),
        Some(n) => TimeZone::get(n).map_err(|_| Error::new(format!("timezone {n:?}: not an IANA time zone name"))),
    }
}

pub(crate) fn at(t: f64, tz: &TimeZone) -> ZonedDateTime {
    Timestamp::from_second(t.floor() as i64)
        .unwrap_or_default()
        .to_zoned_datetime(tz.clone())
}

/// The date and hour the clock shows at t.
pub(crate) fn hour(t: f64, tz: &TimeZone) -> DateTime {
    let d = at(t, tz).datetime();
    d.date().at(d.hour(), 0, 0, 0)
}

/// When the clock hour of t began.
pub(crate) fn hour_start(t: f64, tz: &TimeZone) -> f64 {
    let z = at(t, tz);
    let start = z.with().minute(0).second(0).subsec_nanosecond(0).build();
    start.map_or(t, |s| s.timestamp().as_second() as f64).min(t)
}

/// When the clock hour after t's begins.
pub(crate) fn next_hour(t: f64, tz: &TimeZone) -> f64 {
    let start = hour_start(t, tz);
    // the clock may change by half an hour: then one hour later is still in, or already past, the next one
    [1800.0, 3600.0, 5400.0, 7200.0]
        .into_iter()
        .map(|d| hour_start(start + d, tz))
        .find(|n| *n > start && *n > t)
        .unwrap_or(start + 3600.0)
}

/// The clock hours that begin with t's: its own, and before it those the clock skipped to get there (02:00 on the day
/// summer time starts), so what is planned for a skipped hour happens right after it.
pub(crate) fn hours(t: f64, tz: &TimeZone) -> Vec<DateTime> {
    let now = hour(t, tz);
    let mut out = Vec::with_capacity(1);
    let mut h = hour(hour_start(t, tz) - 1.0, tz);
    // the clock went back: nothing skipped
    while let Ok(n) = h.checked_add(1.hour()) {
        if n >= now {
            break;
        }
        out.push(n);
        h = n;
    }
    out.push(now);
    out
}

/// When the day after t's begins, which is not at 00:00 where the clock skips that.
pub(crate) fn next_day(t: f64, tz: &TimeZone) -> Option<f64> {
    let start = at(t, tz).tomorrow().and_then(|d| d.start_of_day());
    start.ok().map(|d| d.timestamp().as_second() as f64)
}
