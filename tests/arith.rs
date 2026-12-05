use time_ns::{Span, Time};

fn samples() -> Vec<i64> {
    let mut v = vec![
        i64::MIN,
        i64::MIN + 1,
        -86_400_000_000_000,
        -1_000_000_007,
        -1,
        0,
        1,
        1_000_000_007,
        86_400_000_000_000,
        i64::MAX - 1,
        i64::MAX,
    ];
    let mut x: u64 = 0x9e37_79b9_7f4a_7c15;
    for _ in 0..300 {
        x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = x;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        let n = i64::from_ne_bytes(z.to_ne_bytes());
        v.push(n);
        v.push(n >> 16);
    }
    v
}

fn exact(ns: i128) -> Option<i64> {
    i64::try_from(ns).ok()
}

#[test]
fn checked_ops_fail_exactly_when_the_true_result_leaves_i64() {
    let all = samples();
    for &a in &all {
        for &b in &all {
            let (wa, wb) = (i128::from(a), i128::from(b));
            let time = Time::from_unix_ns(a);
            let span = Span::nanoseconds(a);
            let by = Span::nanoseconds(b);
            let quotient = if b == 0 { None } else { exact(wa / wb) };
            assert_eq!(time.checked_add(by).map(Time::unix_ns), exact(wa + wb));
            assert_eq!(time.checked_sub(by).map(Time::unix_ns), exact(wa - wb));
            let since = time.checked_since(Time::from_unix_ns(b));
            assert_eq!(since.map(Span::ns), exact(wa - wb));
            assert_eq!(span.checked_add(by).map(Span::ns), exact(wa + wb));
            assert_eq!(span.checked_sub(by).map(Span::ns), exact(wa - wb));
            assert_eq!(span.checked_mul(b).map(Span::ns), exact(wa * wb));
            assert_eq!(span.checked_div(b).map(Span::ns), quotient);
        }
    }
}

#[test]
fn subtraction_and_addition_undo_each_other() {
    let s = samples();
    for &a in &s {
        for &b in &s {
            let (t, u) = (Time::from_unix_ns(a), Time::from_unix_ns(b));
            if let Some(d) = t.checked_since(u) {
                assert_eq!(u + d, t);
                assert_eq!(t - d, u);
            }
        }
    }
}

#[test]
fn adding_a_span_preserves_order() {
    let s = samples();
    let d = Span::seconds(5);
    for &a in &s {
        for &b in &s {
            let (t, u) = (Time::from_unix_ns(a), Time::from_unix_ns(b));
            if let (Some(x), Some(y)) = (t.checked_add(d), u.checked_add(d)) {
                assert_eq!(t.cmp(&u), x.cmp(&y));
            }
        }
    }
}

#[test]
fn units() {
    assert_eq!(Span::microseconds(1).ns(), 1_000);
    assert_eq!(Span::milliseconds(1).ns(), 1_000_000);
    assert_eq!(Span::seconds(1).ns(), 1_000_000_000);
    assert_eq!(Span::minutes(1), Span::seconds(60));
    assert_eq!(Span::hours(1), Span::minutes(60));
    assert_eq!(Span::days(1), Span::hours(24));
    assert_eq!(Span::days(-106_751).ns(), -9_223_286_400_000_000_000);
    assert_eq!(Span::days(106_751).ns(), 9_223_286_400_000_000_000);
}

#[test]
#[should_panic(expected = "span is outside")]
fn days_past_the_range_panic() {
    let _ = Span::days(106_752);
}

#[test]
fn u64_feeds_convert_only_inside_the_range() {
    assert_eq!(Time::from_unix_ns_u64(0), Some(Time::EPOCH));
    assert_eq!(
        Time::from_unix_ns_u64(i64::MAX.unsigned_abs()),
        Some(Time::MAX)
    );
    assert_eq!(Time::from_unix_ns_u64(i64::MAX.unsigned_abs() + 1), None);
    assert_eq!(Time::from_unix_ns_u64(u64::MAX), None);
}

#[test]
#[should_panic(expected = "Time + Span overflowed")]
fn time_plus_span_past_max_panics() {
    let _ = Time::MAX + Span::nanoseconds(1);
}

#[test]
#[should_panic(expected = "Time - Time overflowed")]
fn min_minus_max_panics() {
    let _ = Time::MIN - Time::MAX;
}

#[test]
#[should_panic(expected = "-Span::MIN overflowed")]
fn negating_min_panics() {
    let _ = -Span::MIN;
}

#[test]
#[should_panic(expected = "by zero")]
fn dividing_by_zero_panics() {
    let _ = Span::seconds(1) / 0;
}

#[test]
fn assign_ops_match_plain_ops() {
    let mut t = Time::EPOCH;
    t += Span::seconds(3);
    t -= Span::seconds(1);
    assert_eq!(t, Time::EPOCH + Span::seconds(2));
    let mut d = Span::ZERO;
    d += Span::milliseconds(5);
    d -= Span::milliseconds(2);
    assert_eq!(d, Span::milliseconds(3));
}

#[test]
fn spans_can_be_negative() {
    let early = Time::from_unix_ns(1_000);
    let late = Time::from_unix_ns(4_000);
    assert_eq!(early - late, Span::nanoseconds(-3_000));
    assert_eq!(-(early - late), late - early);
}
