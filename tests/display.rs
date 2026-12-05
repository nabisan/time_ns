use time_ns::Time;

const NS: i64 = 1_000_000_000;

fn at(seconds: i64) -> String {
    Time::from_unix_ns(seconds * NS).to_string()
}

#[test]
fn fixed_points() {
    assert_eq!(Time::EPOCH.to_string(), "1970-01-01T00:00:00.000000000Z");
    assert_eq!(
        Time::from_unix_ns(-1).to_string(),
        "1969-12-31T23:59:59.999999999Z"
    );
    assert_eq!(Time::MIN.to_string(), "1677-09-21T00:12:43.145224192Z");
    assert_eq!(Time::MAX.to_string(), "2262-04-11T23:47:16.854775807Z");
    assert_eq!(at(-2_203_891_200), "1900-03-01T00:00:00.000000000Z");
    assert_eq!(at(951_782_400), "2000-02-29T00:00:00.000000000Z");
    assert_eq!(at(4_107_542_400), "2100-03-01T00:00:00.000000000Z");
    assert_eq!(at(1_764_892_800 - 1), "2025-12-04T23:59:59.000000000Z");
}

fn leap(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

fn by_walking(ns: i64) -> String {
    let mut days = ns.div_euclid(86_400 * NS);
    let rest = ns.rem_euclid(86_400 * NS);
    let mut year = 1970;
    while days < 0 {
        year -= 1;
        days += if leap(year) { 366 } else { 365 };
    }
    while days >= if leap(year) { 366 } else { 365 } {
        days -= if leap(year) { 366 } else { 365 };
        year += 1;
    }
    let lengths = [
        31,
        if leap(year) { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    let mut month = 0;
    while days >= lengths[month] {
        days -= lengths[month];
        month += 1;
    }
    let second = rest / NS;
    format!(
        "{year:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:09}Z",
        month + 1,
        days + 1,
        second / 3600,
        second / 60 % 60,
        second % 60,
        rest % NS
    )
}

#[test]
fn agrees_with_walking_the_calendar() {
    let mut x: u64 = 0x2545_f491_4f6c_dd1d;
    let mut values = vec![i64::MIN, i64::MIN + 1, -1, 0, 1, i64::MAX - 1, i64::MAX];
    for _ in 0..2000 {
        x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = x;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        values.push(i64::from_ne_bytes(z.to_ne_bytes()));
    }
    for ns in values {
        assert_eq!(Time::from_unix_ns(ns).to_string(), by_walking(ns), "{ns}");
    }
}
