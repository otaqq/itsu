# When: is a schedule due

A schedule is an object:

| Field | Type | Meaning |
|---|---|---|
| `cron` | text | `min hour day month weekday`, read hour by hour (below) |
| `every` | text | A number and `m`, `h` or `d`: again when this long has passed since the last run |
| `at` | 0 to 23 | With `every`: only in this hour of the day |
| `timezone` | text | IANA name of the zone the hours are in; without it, the system's |

`cron` or `every` is given, not both; `at` goes with `every` only. Anything else, unknown fields included, is refused with a message.

Times are seconds since the Unix epoch. `last` is when the last run **started** (none: never ran): a run that starts at 05:15 and ends at 06:06 must not take the 06:00 run.

## Cron

- Five fields. Each is `*`, `5`, `1-5`, `1,3,5`, `*/2` or `1-10/3`, within minute 0-59, hour 0-23, day 1-31, month 1-12, weekday 0-7 (0 and 7 are Sunday).
- With both day and weekday other than `*`, either may match, as in cron.
- **Hour by hour**: the minute has to be well formed but is not used. The schedule is due during the whole of a matching clock hour, unless the last run started in that same clock hour or later. A program that looks once a minute, or was busy at the full hour, does not miss it.

## Every

Due when `now - last >= interval - slack`, or when it never ran. The slack is 10 minutes, at most a sixth of the interval: a daily run that started at 04:00:40 is due again at 04:00:05, and does not start a little later each day.

With `at`, it also has to be that clock hour.

## When the clock changes

- **Skipped hours** (summer time starts, 02:00 becomes 03:00): the first hour after them stands for them too, so a run planned for 02:00 starts at 03:00.
- **Repeated hours** (02:00 to 02:59 comes twice): the same clock hour, so a cron runs once.
- A change by half an hour is handled the same way.

## Next

The first time from `now` on when the schedule is due, given `last`; `now` itself when it is due already. None when nothing comes within 400 days.
