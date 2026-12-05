# Ban `SystemTime::now` in programs using `time_ns`

- STATUS: OPEN
- PRIORITY: 90

```toml
disallowed-methods = [
  { path = "std::time::SystemTime::now", reason = "use a time_ns::Clock" },
  { path = "std::time::Instant::now", reason = "use time_ns::Counter" },
]
```
