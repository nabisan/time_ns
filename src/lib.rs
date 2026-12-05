//! ```compile_fail
//! let t = time_ns::Time::EPOCH;
//! let _ = t + t;
//! ```

#![forbid(unsafe_code)]

use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct Time(i64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct Span(i64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Counter(i64);

impl Time {
    pub const EPOCH: Time = Time(0);
    pub const MIN: Time = Time(i64::MIN);
    pub const MAX: Time = Time(i64::MAX);

    pub const fn from_unix_ns(ns: i64) -> Time {
        Time(ns)
    }

    pub fn from_unix_ns_u64(ns: u64) -> Option<Time> {
        i64::try_from(ns).ok().map(Time)
    }

    pub const fn unix_ns(self) -> i64 {
        self.0
    }

    pub const fn checked_add(self, s: Span) -> Option<Time> {
        match self.0.checked_add(s.0) {
            Some(ns) => Some(Time(ns)),
            None => None,
        }
    }

    pub const fn checked_sub(self, s: Span) -> Option<Time> {
        match self.0.checked_sub(s.0) {
            Some(ns) => Some(Time(ns)),
            None => None,
        }
    }

    pub const fn checked_since(self, earlier: Time) -> Option<Span> {
        match self.0.checked_sub(earlier.0) {
            Some(ns) => Some(Span(ns)),
            None => None,
        }
    }
}

impl Span {
    pub const ZERO: Span = Span(0);
    pub const MIN: Span = Span(i64::MIN);
    pub const MAX: Span = Span(i64::MAX);

    pub const fn nanoseconds(n: i64) -> Span {
        Span(n)
    }

    pub const fn microseconds(n: i64) -> Span {
        scaled(n, 1_000)
    }

    pub const fn milliseconds(n: i64) -> Span {
        scaled(n, 1_000_000)
    }

    pub const fn seconds(n: i64) -> Span {
        scaled(n, 1_000_000_000)
    }

    pub const fn minutes(n: i64) -> Span {
        scaled(n, 60 * 1_000_000_000)
    }

    pub const fn hours(n: i64) -> Span {
        scaled(n, 3_600 * 1_000_000_000)
    }

    pub const fn days(n: i64) -> Span {
        scaled(n, 86_400 * 1_000_000_000)
    }

    pub const fn ns(self) -> i64 {
        self.0
    }

    pub const fn checked_add(self, s: Span) -> Option<Span> {
        match self.0.checked_add(s.0) {
            Some(ns) => Some(Span(ns)),
            None => None,
        }
    }

    pub const fn checked_sub(self, s: Span) -> Option<Span> {
        match self.0.checked_sub(s.0) {
            Some(ns) => Some(Span(ns)),
            None => None,
        }
    }

    pub const fn checked_mul(self, k: i64) -> Option<Span> {
        match self.0.checked_mul(k) {
            Some(ns) => Some(Span(ns)),
            None => None,
        }
    }

    pub const fn checked_div(self, k: i64) -> Option<Span> {
        match self.0.checked_div(k) {
            Some(ns) => Some(Span(ns)),
            None => None,
        }
    }

    pub const fn checked_neg(self) -> Option<Span> {
        match self.0.checked_neg() {
            Some(ns) => Some(Span(ns)),
            None => None,
        }
    }
}

const fn scaled(n: i64, unit: i64) -> Span {
    match n.checked_mul(unit) {
        Some(ns) => Span(ns),
        None => panic!("span is outside the i64 nanosecond range"),
    }
}

impl Counter {
    pub fn now() -> Counter {
        Counter(time_now::nanosecond_counter_for_timing())
    }

    pub fn elapsed(self) -> Span {
        Counter::now() - self
    }
}

impl Sub for Time {
    type Output = Span;
    fn sub(self, rhs: Time) -> Span {
        self.checked_since(rhs).expect("Time - Time overflowed")
    }
}

impl Add<Span> for Time {
    type Output = Time;
    fn add(self, rhs: Span) -> Time {
        self.checked_add(rhs).expect("Time + Span overflowed")
    }
}

impl Sub<Span> for Time {
    type Output = Time;
    fn sub(self, rhs: Span) -> Time {
        self.checked_sub(rhs).expect("Time - Span overflowed")
    }
}

impl AddAssign<Span> for Time {
    fn add_assign(&mut self, rhs: Span) {
        *self = *self + rhs;
    }
}

impl SubAssign<Span> for Time {
    fn sub_assign(&mut self, rhs: Span) {
        *self = *self - rhs;
    }
}

impl Add for Span {
    type Output = Span;
    fn add(self, rhs: Span) -> Span {
        self.checked_add(rhs).expect("Span + Span overflowed")
    }
}

impl Sub for Span {
    type Output = Span;
    fn sub(self, rhs: Span) -> Span {
        self.checked_sub(rhs).expect("Span - Span overflowed")
    }
}

impl AddAssign for Span {
    fn add_assign(&mut self, rhs: Span) {
        *self = *self + rhs;
    }
}

impl SubAssign for Span {
    fn sub_assign(&mut self, rhs: Span) {
        *self = *self - rhs;
    }
}

impl Neg for Span {
    type Output = Span;
    fn neg(self) -> Span {
        self.checked_neg().expect("-Span::MIN overflowed")
    }
}

impl Mul<i64> for Span {
    type Output = Span;
    fn mul(self, k: i64) -> Span {
        self.checked_mul(k).expect("Span * i64 overflowed")
    }
}

impl Div<i64> for Span {
    type Output = Span;
    fn div(self, k: i64) -> Span {
        self.checked_div(k)
            .expect("Span / i64 by zero or overflowed")
    }
}

impl Sub for Counter {
    type Output = Span;
    fn sub(self, rhs: Counter) -> Span {
        Span(self.0 - rhs.0)
    }
}

pub trait Clock: Send + Sync {
    fn now(&self) -> Time;
}

impl<C: Clock + ?Sized> Clock for &C {
    fn now(&self) -> Time {
        (**self).now()
    }
}

impl<C: Clock + ?Sized> Clock for Arc<C> {
    fn now(&self) -> Time {
        (**self).now()
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct WallClock;

impl Clock for WallClock {
    fn now(&self) -> Time {
        Time(time_now::nanoseconds_since_unix_epoch())
    }
}

#[derive(Debug)]
pub struct FixedClock(AtomicI64);

impl FixedClock {
    pub const fn new(t: Time) -> FixedClock {
        FixedClock(AtomicI64::new(t.0))
    }

    pub fn set(&self, t: Time) {
        self.0.store(t.0, Ordering::Release);
    }

    pub fn advance(&self, s: Span) {
        self.0
            .try_update(Ordering::AcqRel, Ordering::Acquire, |ns| {
                ns.checked_add(s.0)
            })
            .expect("FixedClock advanced outside the i64 range");
    }
}

impl Clock for FixedClock {
    fn now(&self) -> Time {
        Time(self.0.load(Ordering::Acquire))
    }
}

#[derive(Debug)]
pub struct StrictClock<C> {
    inner: C,
    last: AtomicI64,
}

impl<C: Clock> StrictClock<C> {
    pub const fn new(inner: C) -> StrictClock<C> {
        StrictClock {
            inner,
            last: AtomicI64::new(i64::MIN),
        }
    }
}

impl<C: Clock> Clock for StrictClock<C> {
    fn now(&self) -> Time {
        let now = self.inner.now().0;
        let mut last = self.last.load(Ordering::Acquire);
        loop {
            let next = now.max(last.checked_add(1).expect("StrictClock passed Time::MAX"));
            match self
                .last
                .compare_exchange_weak(last, next, Ordering::AcqRel, Ordering::Acquire)
            {
                Ok(_) => return Time(next),
                Err(seen) => last = seen,
            }
        }
    }
}
