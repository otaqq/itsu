# Conformance

Examples every implementation passes. The expected values are written by hand from the [spec](../spec), not taken from an implementation.

| File | What |
|---|---|
| `when.json` | `cases`: with `when` and `last`, at `now`: `due`, and `next` (null: none). `refused`: objects that are not a valid schedule |
| `pace.json` | `cases`: with `pace`, at `now`: `open_at` (null: none; open when it equals `now`). `refused`: objects that are not a valid pace. `limited`: messages and patterns |

Times are RFC 3339 with an offset. Cases without a `timezone` do not depend on it.
