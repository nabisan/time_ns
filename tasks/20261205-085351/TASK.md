# `FixedClock::advance_to` refuses to go back

- STATUS: OPEN
- PRIORITY: 100
- TAGS: release

A replay sets the clock from each event's timestamp. `set` accepts an
earlier time, so out-of-order data moves time back without a sound.

`advance_to(t)` panics when `t` is earlier than the current time.
Equal is allowed: events share timestamps. `set` stays for tests.

Tests: forward, equal, backwards panics, from many threads.
