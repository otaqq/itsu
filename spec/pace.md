# Pace: may a call go now

A pace is an object; every field is optional, and an empty one is always open.

| Field | Type | Meaning |
|---|---|---|
| `work_hours`, `rest_hours` | number | Calls for so many hours, then none for so many, again and again. Given together, with `from` |
| `from` | whole number | When a work period starts, in seconds since the Unix epoch. The cycle runs forwards and backwards from it |
| `window` | text | The hours when calls may go, as a [cron expression](when.md#cron): `* 1-6 * * *` is 01:00 to 06:59 |
| `limit_rest_minutes` | number above 0 | How long to rest after the service said its limit was reached; 60 when not given |
| `timezone` | text | IANA name of the zone `window` is in; without it, the system's |

A call may go when the cycle is in a work period **and** the hour is in the window. The cycle counts elapsed time and is not moved by changes of the clock.

`open_at(now)` is the first time from `now` on when a call may go: `now` itself while open, none when nothing opens within 8 days.

The rest after a limit is the caller's to keep: it knows when the limit was reached, and which callers share the account. `limited(message, patterns)` helps to notice it: whether any of the patterns appears in the message, case ignored. An empty pattern never does. The patterns are the caller's, since each service words it its own way.
