# Programs using `time_ns` ban `SystemTime::now`

- STATUS: OPEN
- PRIORITY: 70
- TAGS: adoption

One stray read of the real clock and a replay stops being
deterministic. In the program's `clippy.toml`:

```toml
disallowed-methods = [
  { path = "std::time::SystemTime::now", reason = "use a time_ns::Clock" },
  { path = "std::time::Instant::now", reason = "use time_ns::Counter" },
]
```

Belongs in each program, not in this crate.
