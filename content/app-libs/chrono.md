---
title: chrono
section: app-libs
order: 30
roadmap: [Language Basics]
summary: Dates, times, time zones, formatting, parsing and arithmetic. Version 0.4.
---

chrono is the most used date and time library. `DateTime<Utc>` is an instant in time, `DateTime<FixedOffset>` keeps the offset it was parsed with, and the `Naive` types (`NaiveDate`, `NaiveDateTime`) have no time zone at all. Store and compare instants in UTC, and convert to a local zone only to display them. For named time zones such as `Asia/Damascus`, add `chrono-tz`.

## Cheat sheet

| You want to | Write |
|---|---|
| Now | `Utc::now()`, `Local::now()` |
| A fixed instant | `Utc.with_ymd_and_hms(2026, 3, 14, 9, 30, 0).unwrap()` |
| A date only | `NaiveDate::from_ymd_opt(2026, 3, 14).unwrap()` |
| Format | `dt.format("%Y-%m-%d %H:%M")`, `dt.to_rfc3339()` |
| Parse with an offset | `DateTime::parse_from_rfc3339(s)?` |
| Parse a custom format | `NaiveDate::parse_from_str(s, "%d/%m/%Y")?`, `NaiveDateTime::parse_from_str(..)` |
| Add or subtract | `dt + Duration::days(30)`, `dt - Duration::hours(2)` |
| Difference | `(b - a).num_minutes()` |
| Parts | `dt.year()`, `dt.month()`, `dt.weekday()`, `dt.hour()` (traits `Datelike`, `Timelike`) |
| Unix timestamps | `dt.timestamp()`, `DateTime::from_timestamp(secs, 0)` |
| Change zone | `dt.with_timezone(&Utc)`, `dt.with_timezone(&chrono_tz::Asia::Damascus)` |
| serde | feature `serde`; `#[serde(with = "chrono::serde::ts_seconds")]` for numbers |
| sqlx, tokio-postgres | their `chrono` features map `TIMESTAMPTZ` to `DateTime<Utc>` |

## Creating, formatting, parsing and arithmetic

The example uses a fixed instant so its output does not change; `Utc::now()` would.

{{example chrono_basics}}

## Coming from Ruby or JavaScript

- `DateTime<Utc>` is like a Ruby `Time` in UTC or a JavaScript `Date`, but the time zone is part of the type, so you cannot mix a naive and a zoned value by accident.
- Month numbers start at 1, unlike JavaScript's `getMonth()`.

## Common errors

**"called `Option::unwrap()` on a `None` value" from `with_ymd_and_hms` or `from_ymd_opt`.** The date does not exist (February 30) or is ambiguous in a local zone during a daylight saving change. Handle the `Option` or `LocalResult`.

**"input contains invalid characters" or "premature end of input" when parsing.** The format string does not match the input exactly. Print both and compare piece by piece.

## Under the hood

A `DateTime<Tz>` is a UTC `NaiveDateTime` plus the zone's offset, and comparisons use the UTC part, so two values in different zones compare correctly. `NaiveDateTime` stores a date and nanoseconds since midnight. Leap seconds are represented but rarely matter.

## Links

- [chrono on docs.rs](https://docs.rs/chrono/0.4.45/chrono/) and [format specifiers](https://docs.rs/chrono/0.4.45/chrono/format/strftime/index.html)
