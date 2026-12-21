use std::sync::LazyLock;

use laravel::time::tz::{TimeZone, TimeZoneDatabase};

// Hidden, as the locale is, and the jobs that the request dispatches inherit it.
const TIMEZONE: &str = "halogen.timezone";

pub(crate) const UTC: &str = "UTC";

/// The time zone of the current panel request, which [`Panel::timezone`](crate::Panel::timezone) or
/// [`Panel::timezone_with`](crate::Panel::timezone_with) chose: the zone that the panel shows and
/// reads dates in. A job that the request dispatches, such as a queued export, inherits it. Outside a
/// panel's request, as in a console command, it is UTC.
///
/// A host's page buckets its records into the user's days with it, as the panel's columns show them:
///
/// ```ignore
/// let day = meetup.starts_at.to_zoned_datetime(halogen::i18n::timezone()).date();
/// ```
pub fn timezone() -> TimeZone {
    time_zone(&timezone_name()).unwrap_or(TimeZone::UTC)
}

/// The time zone of the IANA database named `name`. Debian leaves the former names, such as `Asia/Saigon`, out of its
/// `tzdata`, so the database in the application's binary answers for what the server's lacks.
pub(crate) fn time_zone(name: &str) -> Result<TimeZone, laravel::time::Error> {
    static BUNDLED: LazyLock<TimeZoneDatabase> = LazyLock::new(TimeZoneDatabase::bundled);

    TimeZone::get(name).or_else(|error| BUNDLED.get(name).map_err(|_| error))
}

pub(crate) fn timezone_name() -> String {
    super::hidden(TIMEZONE).unwrap_or_else(|| UTC.to_owned())
}

pub(crate) fn set_timezone(zone: &str) {
    laravel::context::add_hidden(TIMEZONE, zone);
}

pub(crate) fn zone_problem(zone: &str) -> Option<String> {
    time_zone(zone)
        .err()
        .map(|error| format!("`{zone}` isn't a time zone of the IANA database, such as `Asia/Ho_Chi_Minh`: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outside_a_request_the_zone_is_utc() {
        assert_eq!(timezone_name(), "UTC");
        assert_eq!(timezone(), TimeZone::UTC);
    }

    #[test]
    fn a_zone_is_one_of_the_iana_database() {
        assert_eq!(zone_problem("Asia/Ho_Chi_Minh"), None);
        let problem = zone_problem("Mars/Olympus").unwrap();
        assert!(
            problem.starts_with("`Mars/Olympus` isn't a time zone of the IANA database"),
            "{problem}"
        );
    }
}
