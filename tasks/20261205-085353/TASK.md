# plexus reads time through `time_ns`

- STATUS: OPEN
- PRIORITY: 80
- TAGS: adoption

First real user. plexus has 8 `SystemTime` and 5 `Instant::now` calls.
Each goes through a `Clock` or `Counter`. Whatever does not fit is a
gap in `time_ns`; open a task for it here.
