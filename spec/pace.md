# Pace: may a call go now

A pace is an object; every field is optional, and an empty one is always open.

| Field | Type | Meaning |
|---|---|---|
| `work_hours`, `rest_hours` | number | Calls for so many hours, then none for so many, again and again. Given together, with `from` |
| `from` | whole number | When a work period starts, in seconds since the Unix epoch. The cycle runs forwards and backwards from it |
| `window` | text | The hours when calls may go, as a [cron expression](when.md#cron): `* 1-6 * * *` is 01:00 to 06:59 |
| `limit_rest_minutes` | number above 0 | How long to rest after the service said its limit was reached; 60 when not given |
| `limit_rest_max_minutes` | number, at least `limit_rest_minutes` | The longest rest when limits come one after another; 1440 (a day) when not given |
| `calls_per_day` | whole number, 1 or more | At most so many calls from midnight to midnight |
| `timezone` | text | IANA name of the zone `window` and the day are in; without it, the system's |

A call may go when the cycle is in a work period **and** the hour is in the window. The cycle counts elapsed time and is not moved by changes of the clock.

`open_at(now)` is the first time from `now` on when a call may go: `now` itself while open, none when nothing opens within 8 days.

## What was used

The calls of the day and the limits that were reached are the caller's to keep, as an object: it knows which callers share the account. An empty one has done nothing yet.

| Field | Type | Meaning |
|---|---|---|
| `calls` | whole number | Calls on the day of `last` |
| `last` | number | When the last call started |
| `limits` | whole number | How often in a row the limit was reached |
| `rest_until` | number | No calls before this |

It changes by three things, each at a time `now`:

- **`call`**: a call starts. `calls` goes up by one, or starts at one when `last` was on another day. A call that goes in spite of the pace counts as well.
- **`limit`**: the service said its limit was reached. The rest is as long as the service asked for, if it did; else `limit_rest_minutes`, and twice as long each further time in a row, up to `limit_rest_max_minutes`. During a rest it does not count as another time, and the rest does not become shorter.
- **`work`**: a call was answered as it should be. The next limit is the first again. During a rest it changes nothing.

`next_at(used, now)` is the first time from `now` on when a call may go: not before `rest_until`, not on a day that has had its `calls_per_day`, and then as `open_at` says. `open_at` itself knows nothing of what was used.

## Noticing a limit

`limited(message, patterns)` helps to notice it: whether any of the patterns appears in the message, case ignored. An empty pattern never does. The patterns are the caller's, since each service words it its own way.
