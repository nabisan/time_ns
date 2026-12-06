## Release v0.3.0

- `BinIo` and `BinShape` for `Time` and `Span` behind feature `bin_prot`, on
  bin_prot v0.3.0. Encoded as the raw i64 with shape `int63`: bytes and digest
  equal `Time_ns.t` and `Time_ns.Span.t` within the 63-bit range.

## Release v0.2.0

- `Time` displays as RFC 3339.
- `FixedClock::advance_to`; panics if the target is earlier than now.

## Release v0.1.0

- Initial release: `Time`, `Span`, `Counter` and `Clock` as i64 nanoseconds,
  on top of time_now.
