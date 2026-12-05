use std::collections::HashSet;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use time_ns::{Clock, Counter, FixedClock, Span, StrictClock, Time, WallClock};

fn system_ns() -> i64 {
    i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
    )
    .unwrap()
}

fn read(clock: &dyn Clock) -> Time {
    clock.now()
}

#[test]
fn wall_clock_lies_between_two_system_reads() {
    let lo = system_ns();
    let now = WallClock.now().unix_ns();
    let hi = system_ns();
    assert!(lo <= now && now <= hi);
}

#[test]
fn fixed_clock_moves_only_when_told() {
    let clock = FixedClock::new(Time::from_unix_ns(100));
    assert_eq!(read(&clock), Time::from_unix_ns(100));
    assert_eq!(read(&clock), Time::from_unix_ns(100));
    clock.advance(Span::nanoseconds(5));
    assert_eq!(read(&clock), Time::from_unix_ns(105));
    clock.set(Time::from_unix_ns(7));
    assert_eq!(read(&clock), Time::from_unix_ns(7));
    clock.advance(Span::nanoseconds(-8));
    assert_eq!(read(&clock), Time::from_unix_ns(-1));
}

#[test]
#[should_panic(expected = "FixedClock advanced outside")]
fn fixed_clock_cannot_advance_past_max() {
    let clock = FixedClock::new(Time::MAX);
    clock.advance(Span::nanoseconds(1));
}

#[test]
fn fixed_clock_advances_to_a_later_or_equal_time() {
    let clock = FixedClock::new(Time::from_unix_ns(10));
    clock.advance_to(Time::from_unix_ns(10));
    assert_eq!(clock.now(), Time::from_unix_ns(10));
    clock.advance_to(Time::from_unix_ns(25));
    assert_eq!(clock.now(), Time::from_unix_ns(25));
}

#[test]
#[should_panic(
    expected = "FixedClock moved back from 1970-01-01T00:00:00.000000025Z to 1970-01-01T00:00:00.000000024Z"
)]
fn fixed_clock_refuses_to_advance_back() {
    let clock = FixedClock::new(Time::from_unix_ns(25));
    clock.advance_to(Time::from_unix_ns(24));
}

#[test]
fn a_shared_fixed_clock_is_seen_by_every_holder() {
    let clock = Arc::new(FixedClock::new(Time::EPOCH));
    let holder = Arc::clone(&clock);
    clock.set(Time::from_unix_ns(42));
    assert_eq!(holder.now(), Time::from_unix_ns(42));
    let reader = thread::spawn(move || holder.now());
    assert_eq!(reader.join().unwrap(), Time::from_unix_ns(42));
}

#[test]
fn strict_clock_moves_on_when_time_stands_still() {
    let clock = StrictClock::new(FixedClock::new(Time::from_unix_ns(10)));
    assert_eq!(clock.now(), Time::from_unix_ns(10));
    assert_eq!(clock.now(), Time::from_unix_ns(11));
    assert_eq!(clock.now(), Time::from_unix_ns(12));
}

#[test]
fn strict_clock_never_follows_a_clock_that_steps_back() {
    let inner = Arc::new(FixedClock::new(Time::from_unix_ns(1_000)));
    let clock = StrictClock::new(Arc::clone(&inner));
    assert_eq!(clock.now(), Time::from_unix_ns(1_000));
    inner.set(Time::from_unix_ns(500));
    assert_eq!(clock.now(), Time::from_unix_ns(1_001));
    inner.set(Time::from_unix_ns(2_000));
    assert_eq!(clock.now(), Time::from_unix_ns(2_000));
}

#[test]
fn strict_clock_hands_out_unique_increasing_values_across_threads() {
    const THREADS: usize = 4;
    const CALLS: usize = 25_000;
    let clock = Arc::new(StrictClock::new(FixedClock::new(Time::EPOCH)));
    let workers: Vec<_> = (0..THREADS)
        .map(|_| {
            let clock = Arc::clone(&clock);
            thread::spawn(move || (0..CALLS).map(|_| clock.now()).collect::<Vec<_>>())
        })
        .collect();
    let mut seen = HashSet::new();
    for w in workers {
        let values = w.join().unwrap();
        assert!(values.windows(2).all(|p| p[0] < p[1]));
        seen.extend(values);
    }
    assert_eq!(seen.len(), THREADS * CALLS);
}

#[test]
fn strict_wall_clock_is_strictly_increasing() {
    let clock = StrictClock::new(WallClock);
    let mut last = clock.now();
    for _ in 0..100_000 {
        let next = clock.now();
        assert!(next > last);
        last = next;
    }
}

#[test]
fn counter_measures_a_sleep() {
    let start = Counter::now();
    thread::sleep(Duration::from_millis(10));
    let elapsed = start.elapsed();
    assert!(elapsed >= Span::milliseconds(10));
    assert_eq!(start - start, Span::ZERO);
}
