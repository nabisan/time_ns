## Unreleased

- `BinIo` for `Time` and `Span` behind feature `bin_prot`, encoded as the raw
  i64.

## Release v0.2.0

- `Time` displays as RFC 3339.
- `FixedClock::advance_to`; panics if the target is earlier than now.

## Release v0.1.0

- Initial release: `Time`, `Span`, `Counter` and `Clock` as i64 nanoseconds,
  on top of time_now.
