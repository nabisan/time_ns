# `Time` as RFC 3339 text

- STATUS: OPEN
- PRIORITY: 90
- TAGS: release

The log stack stamps every line, `2026-12-05T08:16:56.359123456Z`.
Format in UTC with all nine digits. No time zones, no libc.

Edge cases: `Time::MIN`, `Time::MAX`, negative times before 1970,
leap years, 2000 and 2100.
