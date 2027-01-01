use super::*;
use crate::Value;

/// A moment between two seconds is stored as the earlier one, before 1970 too.
#[test]
fn a_moment_is_stored_as_the_second_it_is_in() {
    for (text, seconds, millis) in [
        ("1970-01-01T00:00:01.0015Z", 1_i64, 1_001_i64),
        ("1970-01-01T00:00:00Z", 0, 0),
        ("1969-12-31T23:59:59.9995Z", -1, -1),
        ("1969-12-31T23:59:58.5Z", -2, -1_500),
        ("1969-12-31T23:59:58Z", -2, -2_000),
    ] {
        let at: Timestamp = text.parse().expect("a timestamp");
        assert_eq!(Value::from(TimestampSeconds(at)), seconds.into(), "{text}");
        assert_eq!(Value::from(TimestampMillis(at)), millis.into(), "{text}");
    }
    let at = from_millis(-1_500).expect("a timestamp in range");
    assert_eq!(at.to_string(), "1969-12-31T23:59:58.5Z");
    assert!(from_seconds(i64::MAX).is_none());
}
