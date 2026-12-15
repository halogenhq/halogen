use std::time::Duration;

use laravel::time::tz::TimeZone;
use laravel::time::{Timestamp, ZonedDateTimeArithmetic};

// As the framework counts a lifetime, whose own `exact_duration` is private. Outside the application, as when a unit
// test builds a panel, now is the system's clock.
pub(crate) fn exact(length: impl Into<ZonedDateTimeArithmetic>) -> Duration {
    let now = match laravel::context::Context::current() {
        Some(_) => laravel::now(),
        None => Timestamp::now().to_zoned_datetime(TimeZone::UTC),
    };
    let Ok(later) = now.checked_add(length) else {
        return Duration::MAX;
    };
    Duration::try_from(later.timestamp().duration_since(now.timestamp())).unwrap_or(Duration::ZERO)
}

#[cfg(test)]
mod tests {
    use laravel::time::ToSpan;

    use super::*;

    #[test]
    fn a_length_is_its_fixed_duration_and_a_negative_one_is_zero() {
        assert_eq!(exact(5.seconds()), Duration::from_secs(5));
        assert_eq!(exact(Duration::from_millis(1500)), Duration::from_millis(1500));
        assert_eq!(exact(-5.seconds()), Duration::ZERO);
        assert!(exact(1.month()) >= Duration::from_secs(28 * 24 * 60 * 60));
    }
}
