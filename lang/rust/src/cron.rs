//! Cron expressions read hour by hour: "min hour day month weekday", the minute checked but not used.

use jiff::civil::DateTime;

fn number(s: &str, low: i64, high: i64) -> Option<i64> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok().filter(|v| (low..=high).contains(v))
}

/// One field: `*`, `5`, `1-5`, `1,3,5`, `*/2`, `1-10/3`. None when it is not well formed.
fn field(text: &str, value: i64, low: i64, high: i64) -> Option<bool> {
    let mut hit = false;
    for part in text.split(',') {
        let (range, step) = match part.split_once('/') {
            Some((r, s)) => (r, number(s, 1, i64::MAX)?),
            None => (part, 1),
        };
        let (a, b) = if range == "*" {
            (low, high)
        } else if let Some((a, b)) = range.split_once('-') {
            (number(a, low, high)?, number(b, low, high)?)
        } else {
            let v = number(range, low, high)?;
            (v, v)
        };
        if a > b {
            return None;
        }
        hit |= a <= value && value <= b && (value - a) % step == 0;
    }
    Some(hit)
}

/// Whether the hour matches; None when the expression is not well formed. Weekday 0 or 7 is Sunday; with both day and
/// weekday restricted, either may match (as cron does).
pub(crate) fn matches(expr: &str, h: DateTime) -> Option<bool> {
    let f: Vec<&str> = expr.split_whitespace().collect();
    let [minute, hour, day, month, weekday] = f[..] else {
        return None;
    };
    field(minute, 0, 0, 59)?;
    let wd = i64::from(h.weekday().to_sunday_zero_offset());
    let hour = field(hour, h.hour().into(), 0, 23)?;
    let days = field(day, h.day().into(), 1, 31)?;
    let month = field(month, h.month().into(), 1, 12)?;
    let weekdays = field(weekday, wd, 0, 7)? || (wd == 0 && field(weekday, 7, 0, 7)?);
    let day_ok = if day != "*" && weekday != "*" {
        days || weekdays
    } else {
        days && weekdays
    };
    Some(hour && month && day_ok)
}

pub(crate) fn valid(expr: &str) -> bool {
    matches(expr, DateTime::constant(2000, 1, 1, 0, 0, 0, 0)).is_some()
}
