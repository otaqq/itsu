# itsu

**When to run.** `itsu` (いつ, [itsɯ], Japanese for *when*) tells a program whether a scheduled job is due, when it is due next, and whether a rate-limited caller may go now. It does not run anything.

- **The time math only.** No clock, no threads, no storage: pass the time in, keep when the job last ran wherever you keep things, and start the work yourself. That makes it easy to put into a program that already has a loop, a database and its own idea of a job.
- **Forgiving schedules.** Cron expressions are read hour by hour: once in each matching hour, however often and however late in the hour you look. Intervals have a little slack, so a daily job does not drift later every day.
- **The clock's changes are handled.** An hour skipped when summer time starts runs right after it; an hour shown twice runs once.
- **Work and rest.** A pace says when calls to a limited service may go: 3 hours of calls then 5 without, only at night, at most so many a day, and a rest after "usage limit reached" that grows when it comes again.
- **One spec, many languages.** The rules are in [spec/](https://github.com/otaqq/itsu/blob/main/spec), checked by the shared examples in [conformance/](https://github.com/otaqq/itsu/blob/main/conformance). Rust comes first.

> **Status:** v0.1, Rust. Python and JavaScript are planned as bindings to the Rust code; see [docs/roadmap.md](https://github.com/otaqq/itsu/blob/main/docs/roadmap.md).

## Layout

| Path | What | Package |
|---|---|---|
| [spec](https://github.com/otaqq/itsu/blob/main/spec) | What every implementation does | — |
| [conformance](https://github.com/otaqq/itsu/blob/main/conformance) | Examples every implementation passes | — |
| [lang/rust](https://github.com/otaqq/itsu/blob/main/lang/rust) | Rust | `itsu` (from git for now) |

## Rust

```toml
[dependencies]
itsu = { git = "https://github.com/otaqq/itsu" }
```

```rust
use itsu::{Pace, When};

let nightly: When = serde_json::from_str(r#"{"cron": "0 4 * * 1-5", "timezone": "Europe/Berlin"}"#)?;
nightly.check()?;                      // says what is wrong with it, in words
if nightly.due(last_started, now) {    // Option<f64>, f64: seconds since the Unix epoch
    // record `now` as the start, and run it
}
let next = nightly.next(last_started, now);

let pace: Pace = serde_json::from_str(r#"{"window": "* 1-6 * * *"}"#)?;
let wait_until = pace.open_at(now);    // now itself while open

let pace: Pace = serde_json::from_str(r#"{"calls_per_day": 500, "timezone": "Europe/Berlin"}"#)?;
let wait_until = pace.next_at(&used, now);    // used: itsu::Used, which you keep
used.call(&pace, now);                        // and used.limit(…) when the service says it is too much
```

`features = ["bundled-tz"]` puts the time zone data into the binary, for systems without `/usr/share/zoneinfo`.

## When not to use it

- To have commands started for you: cron, systemd timers, or a job runner.
- For schedules to the minute or second, or `L` and `#` in cron expressions: a cron parser such as [croner](https://crates.io/crates/croner).
- To limit requests per second: a rate limiter such as [governor](https://crates.io/crates/governor).

## License

MIT
