//! The examples every implementation passes (`conformance/` at the top of the repository).

use itsu::{Pace, Used, When, limited};
use serde_json::Value;

fn read(name: &str) -> Value {
    let path = format!("{}/../../conformance/{name}.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn time(v: &Value) -> Option<f64> {
    let t: jiff::Timestamp = v.as_str()?.parse().unwrap();
    Some(t.as_second() as f64)
}

fn list<'a>(v: &'a Value, key: &str) -> &'a Vec<Value> {
    v[key].as_array().unwrap()
}

#[test]
fn when() {
    let v = read("when");
    for c in list(&v, "cases") {
        let name = c["name"].as_str().unwrap();
        let w: When = serde_json::from_value(c["when"].clone()).unwrap();
        w.check().unwrap();
        let (last, now) = (time(&c["last"]), time(&c["now"]).unwrap());
        assert_eq!(w.due(last, now), c["due"].as_bool().unwrap(), "{name}: due");
        assert_eq!(w.next(last, now), time(&c["next"]), "{name}: next");
    }
    for bad in list(&v, "refused") {
        let ok = serde_json::from_value::<When>(bad.clone()).is_ok_and(|w| w.check().is_ok());
        assert!(!ok, "{bad} is not refused");
    }
}

#[test]
fn pace() {
    let v = read("pace");
    for c in list(&v, "cases") {
        let name = c["name"].as_str().unwrap();
        let p: Pace = serde_json::from_value(c["pace"].clone()).unwrap();
        p.check().unwrap();
        let (now, at) = (time(&c["now"]).unwrap(), time(&c["open_at"]));
        assert_eq!(p.open_at(now), at, "{name}");
        assert_eq!(p.open(now), at == Some(now), "{name}: open");
    }
    for bad in list(&v, "refused") {
        let ok = serde_json::from_value::<Pace>(bad.clone()).is_ok_and(|p| p.check().is_ok());
        assert!(!ok, "{bad} is not refused");
    }
    for c in list(&v, "limited") {
        let patterns: Vec<String> = serde_json::from_value(c["patterns"].clone()).unwrap();
        assert_eq!(limited(c["message"].as_str().unwrap(), &patterns), c["limited"], "{c}");
    }
    for c in list(&v, "used") {
        let name = c["name"].as_str().unwrap();
        let p: Pace = serde_json::from_value(c["pace"].clone()).unwrap();
        p.check().unwrap();
        let mut used = Used::default();
        for e in list(c, "events") {
            if let Some(t) = time(&e["call"]) {
                used.call(&p, t);
            } else if let Some(t) = time(&e["limit"]) {
                used.limit(&p, t, e["wait"].as_f64());
            } else {
                used.work(time(&e["work"]).unwrap());
            }
            // the caller keeps it between two calls
            used = serde_json::from_str(&serde_json::to_string(&used).unwrap()).unwrap();
        }
        let now = time(&c["now"]).unwrap();
        assert_eq!(
            used.calls_on(&p, now),
            c["calls"].as_u64().unwrap() as u32,
            "{name}: calls"
        );
        assert_eq!(p.next_at(&used, now), time(&c["next_at"]), "{name}: next_at");
    }
}

/// `next` is the first due time: looking every minute, as a caller does, finds the same one. Two weeks around each
/// change of the clock, in zones that change by an hour and by half an hour.
#[test]
fn next_is_the_first_time_it_is_due() {
    let whens = [
        r#"{"cron": "0 2 * * *"}"#,
        r#"{"cron": "0 */5 * * *"}"#,
        r#"{"cron": "0 1-3 * * 0"}"#,
        r#"{"every": "1d", "at": 2}"#,
        r#"{"every": "7h"}"#,
    ];
    for (zone, day) in [
        ("Europe/Berlin", "2026-03-27T00:07:00Z"),
        ("Europe/Berlin", "2026-10-23T00:07:00Z"),
        ("Australia/Lord_Howe", "2026-10-02T00:07:00Z"),
        ("Australia/Lord_Howe", "2026-04-03T00:07:00Z"),
        ("Asia/Kolkata", "2026-12-14T00:07:00Z"),
    ] {
        for text in whens {
            let mut w: When = serde_json::from_str(text).unwrap();
            w.timezone = Some(zone.into());
            let mut now = time(&Value::from(day)).unwrap();
            let end = now + 9.0 * 86_400.0;
            let mut last = None;
            while now < end {
                let next = w.next(last, now).unwrap();
                while !w.due(last, now) {
                    now += 60.0;
                }
                assert!(
                    (now - next).abs() < 60.0,
                    "{zone} {text}: due at {now}, next said {next}"
                );
                last = Some(now);
                now += 60.0;
            }
        }
    }
}
