use laravel::time::Timestamp;
use laravel::time::civil::Date;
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

/// The first moment of `day` in `zone`, which a daylight saving change may move off midnight.
pub(crate) fn start_of_day(day: Date, zone: &TimeZone) -> Option<Timestamp> {
    day.to_zoned_datetime(zone.clone())
        .and_then(|day| day.start_of_day())
        .map(|start| start.timestamp())
        .ok()
}

#[cfg(test)]
mod tests {
    use laravel::time::civil;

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

    #[test]
    fn a_day_starts_at_its_zones_midnight() {
        let hanoi = TimeZone::get("Asia/Ho_Chi_Minh").unwrap();
        let start = start_of_day(civil::date(2026, 3, 4), &hanoi).unwrap();
        assert_eq!(start.to_string(), "2026-03-03T17:00:00Z");
        // São Paulo skipped midnight to 01:00 on 2018-11-04.
        let sao_paulo = TimeZone::get("America/Sao_Paulo").unwrap();
        let start = start_of_day(civil::date(2018, 11, 4), &sao_paulo).unwrap();
        assert_eq!(start.to_string(), "2018-11-04T03:00:00Z");
    }
}
