#![cfg(feature = "bin_prot")]

use bin_prot::{BinIo, ReadError, digest, from_slice, to_vec};
use time_ns::{Span, Time};

#[derive(BinIo, Debug, PartialEq)]
struct Tick {
    at: Time,
    latency: Span,
}

#[test]
fn encodes_as_the_raw_i64() {
    for ns in [
        0,
        1,
        -1,
        127,
        128,
        -129,
        1_764_900_000_000_000_000,
        i64::MIN,
        i64::MAX,
    ] {
        let t = Time::from_unix_ns(ns);
        let s = Span::nanoseconds(ns);
        assert_eq!(to_vec(&t), to_vec(&ns));
        assert_eq!(to_vec(&s), to_vec(&ns));
        assert_eq!(from_slice::<Time>(&to_vec(&t)), Ok(t));
        assert_eq!(from_slice::<Span>(&to_vec(&s)), Ok(s));
    }
}

#[test]
fn composes_in_derived_types() {
    let tick = Tick {
        at: Time::from_unix_ns(1_764_900_000_000_000_000),
        latency: Span::microseconds(-3),
    };
    let bytes = to_vec(&tick);
    assert_eq!(bytes.len(), 9 + 3);
    assert_eq!(from_slice::<Tick>(&bytes), Ok(tick));
    assert_eq!(from_slice::<Time>(&bytes[..4]), Err(ReadError::Short));
}

#[test]
fn digests_like_time_ns() {
    let int63 = "2b528f4b22f08e28876ffe0239315ac2";
    assert_eq!(digest::<Time>().to_string(), int63);
    assert_eq!(digest::<Span>().to_string(), int63);
}
