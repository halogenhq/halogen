use std::marker::PhantomData;

use laravel::time::ToSpan;
use laravel::time::civil::Date;
use laravel::time::tz::TimeZone;
use serde_json::Value;

use crate::i18n;
use crate::model_column::{DateTime, ModelColumn};
use crate::schema;
use crate::table::{Constraint, Filter, FilterValue, TableFilter, filter};

/// Filters a date, date and time, or timestamp column on a range of days: the records from one
/// day, until another, or both, inclusive. The query string holds the range as `from..until`,
/// either of which may be left out, as in `filter[created_at]=2026-01-01..2026-01-31` or
/// `filter[created_at]=..2026-01-31`. The days of a timestamp column are those of the panel's
/// [time zone](crate::Panel::timezone), and those of a `civil::DateTime` column are its own wall days.
///
/// ```ignore
/// DateFilter::new(Post::created_at).label("Created")
/// ```
pub struct DateFilter<M> {
    filter: Filter,
    without_time: bool,
    without_timezone: bool,
    model: PhantomData<fn() -> M>,
}

impl<M> DateFilter<M> {
    /// A filter of dates on `column`, labelled from the column's name unless `label` sets another.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: DateTime,
    {
        Self {
            filter: Filter::new(column.name()),
            without_time: <C::Value as DateTime>::WITHOUT_TIME,
            without_timezone: <C::Value as DateTime>::WITHOUT_TIMEZONE,
            model: PhantomData,
        }
    }
}

filter!(DateFilter);

impl<M: 'static> TableFilter<M> for DateFilter<M> {
    fn to_schema(&self) -> schema::Filter {
        self.filter.to_schema("DateFilter")
    }

    fn filter(&self) -> &Filter {
        &self.filter
    }

    /// A range of valid days keeps the records between them. A range with an invalid day, or
    /// without any, is ignored.
    fn constraint(&self, value: &FilterValue) -> Option<Constraint> {
        let column = self.filter.column()?;
        let (from, until) = value.as_str()?.split_once("..")?;
        let day = |day: &str| match day.trim() {
            "" => Ok(None),
            day => day.parse::<Date>().map(Some),
        };
        let (from, until) = (day(from).ok()?, day(until).ok()?);
        // A date and time is compared with the first and the last moment of each day, and a
        // timestamp with those of the day in the request's zone.
        let (from, until) = match (self.without_time, self.without_timezone) {
            (true, _) => (from.map(|day| day.to_string()), until.map(|day| day.to_string())),
            (false, true) => (
                from.map(|day| format!("{day}T00:00:00")),
                until.map(|day| format!("{day}T23:59:59.999999")),
            ),
            (false, false) => {
                let zone = i18n::timezone();
                let moment = |day: Option<Date>, at: fn(Date, &TimeZone) -> Option<String>| match day {
                    Some(day) => at(day, &zone).map(Some),
                    None => Some(None),
                };
                (moment(from, first_moment)?, moment(until, last_moment)?)
            }
        };
        match (from.map(Value::String), until.map(Value::String)) {
            (Some(from), Some(until)) => Some(Constraint::Between(column, from, until)),
            (Some(from), None) => Some(Constraint::Gte(column, from)),
            (None, Some(until)) => Some(Constraint::Lte(column, until)),
            (None, None) => None,
        }
    }
}

/// The first moment of `day` in `zone`, in RFC 3339.
fn first_moment(day: Date, zone: &TimeZone) -> Option<String> {
    i18n::start_of_day(day, zone).map(|start| start.to_string())
}

/// The last microsecond of `day` in `zone`, the precision that laravel-rust stores, in RFC 3339.
fn last_moment(day: Date, zone: &TimeZone) -> Option<String> {
    let next = i18n::start_of_day(day.tomorrow().ok()?, zone)?;
    next.checked_sub(1.microsecond()).ok().map(|last| last.to_string())
}

#[cfg(test)]
mod tests {
    use laravel::time::civil;
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;

    #[test]
    fn a_range_of_days_keeps_the_timestamps_within_them() {
        let filter = DateFilter::<Post>::new(Post::CREATED_AT).label("Created");
        assert_eq!(
            serde_json::to_value(filter.to_schema()).unwrap(),
            json!({ "component": "DateFilter", "name": "created_at", "label": "Created" })
        );
        assert_eq!(
            filter.constraint(&"2026-01-01..2026-01-31".into()),
            Some(Constraint::Between(
                "created_at",
                json!("2026-01-01T00:00:00Z"),
                json!("2026-01-31T23:59:59.999999Z")
            ))
        );
        assert_eq!(
            filter.constraint(&"2026-01-01..".into()),
            Some(Constraint::Gte("created_at", json!("2026-01-01T00:00:00Z")))
        );
        assert_eq!(
            filter.constraint(&"..2026-01-31".into()),
            Some(Constraint::Lte("created_at", json!("2026-01-31T23:59:59.999999Z")))
        );
    }

    #[test]
    fn a_timestamps_days_are_those_of_the_zone() {
        let hanoi = TimeZone::get("Asia/Ho_Chi_Minh").unwrap();
        assert_eq!(
            first_moment(civil::date(2026, 1, 1), &hanoi).as_deref(),
            Some("2025-12-31T17:00:00Z")
        );
        assert_eq!(
            last_moment(civil::date(2026, 1, 31), &hanoi).as_deref(),
            Some("2026-01-31T16:59:59.999999Z")
        );
    }

    #[test]
    fn a_date_column_is_compared_with_the_days() {
        let filter = DateFilter::<Post>::new(Post::EXPIRES_ON);
        assert_eq!(
            filter.constraint(&"2026-01-01..2026-01-31".into()),
            Some(Constraint::Between(
                "expires_on",
                json!("2026-01-01"),
                json!("2026-01-31")
            ))
        );
    }

    #[test]
    fn a_date_and_time_column_is_compared_with_its_own_wall_days() {
        let filter = DateFilter::<Post>::new(Post::REMIND_AT);
        let Some(Constraint::Between(_, from, until)) = filter.constraint(&"2026-01-01..2026-01-31".into()) else {
            panic!("a range of days is a between");
        };
        assert_eq!(
            (&from, &until),
            (&json!("2026-01-01T00:00:00"), &json!("2026-01-31T23:59:59.999999"))
        );
        let until: civil::DateTime = serde_json::from_value(until).unwrap();
        assert_eq!(until, civil::date(2026, 1, 31).at(23, 59, 59, 999_999_000));
    }

    #[test]
    fn a_range_without_valid_days_is_ignored() {
        let filter = DateFilter::<Post>::new(Post::CREATED_AT);
        for value in ["..", "2026-01-01", "2026-13-01..", "x..2026-01-01", "2026-01-01..soon"] {
            assert_eq!(filter.constraint(&value.into()), None, "{value:?}");
        }
        assert_eq!(filter.constraint(&["2026-01-01.."].into()), None);
    }
}
