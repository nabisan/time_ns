# Timers in `Clock`

- STATUS: CLOSED
- PRIORITY: 0
- TAGS: wontfix

`Clock` answers what time it is, nothing else. Timers and alerts at a
simulated time belong to the event loop above it. Nautilus put timers
in its `Clock` trait and every implementation carries them.
