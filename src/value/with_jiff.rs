use super::impl_timestamp;
use crate::{DbErr, TryGetError, prelude::Timestamp};
use std::ops::{Deref, DerefMut};

/// A [`Timestamp`] stored as a Unix timestamp (seconds) `i64` in the database.
#[derive(Copy, Clone, PartialEq, Eq, Hash)]
pub struct TimestampSeconds(pub Timestamp);

/// A [`Timestamp`] stored as a Unix timestamp in milliseconds (`i64`) in the database.
#[derive(Copy, Clone, PartialEq, Eq, Hash)]
pub struct TimestampMillis(pub Timestamp);

// Both print as the timestamp they hold.
impl std::fmt::Debug for TimestampSeconds {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(&self.0, f)
    }
}

impl std::fmt::Debug for TimestampMillis {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(&self.0, f)
    }
}

impl_timestamp!(TimestampSeconds, Timestamp, from_seconds, to_seconds);

impl_timestamp!(TimestampMillis, Timestamp, from_millis, to_millis);

fn from_seconds(ts: i64) -> Option<TimestampSeconds> {
    Timestamp::from_second(ts).ok().map(TimestampSeconds)
}

/// The whole second `ts` is in. `as_second` cuts toward 1970, which before it is the next one.
fn to_seconds(ts: TimestampSeconds) -> i64 {
    ts.0.as_second() - i64::from(ts.0.subsec_nanosecond() < 0)
}

fn from_millis(ts: i64) -> Option<TimestampMillis> {
    Timestamp::from_millisecond(ts).ok().map(TimestampMillis)
}

/// The whole millisecond `ts` is in, counted as [`to_seconds`] counts seconds.
fn to_millis(ts: TimestampMillis) -> i64 {
    ts.0.as_millisecond() - i64::from(ts.0.subsec_nanosecond() % 1_000_000 < 0)
}

#[cfg(test)]
#[path = "../../tests/unit/unix_timestamp_tests.rs"]
mod tests;
