use laravel::time::tz::TimeZone;

/// The context key of the request's time zone, an IANA name. It is hidden, as the locale is, and
/// the jobs that the request dispatches inherit it.
const TIMEZONE: &str = "halogen.timezone";

/// The time zone of a panel that sets none, as laravel-rust's clock and scheduler keep UTC.
pub(crate) const UTC: &str = "UTC";

/// The time zone of the current panel request, which [`Panel::timezone`](crate::Panel::timezone) or
/// [`Panel::timezone_using`](crate::Panel::timezone_using) chose: the zone that the panel shows and
/// reads dates in. A job that the request dispatches, such as a queued export, inherits it. Outside a
/// panel's request, as in a console command, it is UTC.
///
/// A host's page buckets its records into the user's days with it, as the panel's columns show them:
///
/// ```ignore
/// let day = meetup.starts_at.to_zoned_datetime(halogen::i18n::timezone()).date();
/// ```
pub fn timezone() -> TimeZone {
    TimeZone::get(&timezone_name()).unwrap_or(TimeZone::UTC)
}

/// The IANA name of the request's [`timezone`].
pub(crate) fn timezone_name() -> String {
    super::hidden(TIMEZONE).unwrap_or_else(|| UTC.to_owned())
}

pub(crate) fn set_timezone(zone: &str) {
    laravel::context::add_hidden(TIMEZONE, zone);
}

/// The problem with `zone`, when it isn't a zone of the IANA database.
pub(crate) fn zone_problem(zone: &str) -> Option<String> {
    TimeZone::get(zone)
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
