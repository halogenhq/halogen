use std::marker::PhantomData;

use laravel::time::ToSpan;
use laravel::time::civil::{Date, DateTime, Time};
use laravel::time::tz::TimeZone;
use schemars::Schema;
use serde_json::Value;

use crate::form::json_schema::string_matching;
use crate::i18n;
use crate::model_column::{DateTime as DateTimeValue, ModelColumn};
use crate::schema;
use crate::table::{Constraint, Filter, FilterValue, TableFilter, filter};

/// Filters a date, date and time, or timestamp column on a range: the records from one day, until
/// another, or both, inclusive. The query string holds the range as `from..until`, either of which
/// may be left out, as in `filter[created_at]=2026-01-01..2026-01-31` or
/// `filter[created_at]=..2026-01-31`. With [`time`](Self::time), either end may name a minute too,
/// as in `filter[created_at]=2026-01-01T09:00..2026-01-01T17:30`, which keeps the records from the
/// start of the first minute to the end of the last. The days and times of a timestamp column are
/// those of the panel's [time zone](crate::Panel::timezone), and those of a `civil::DateTime`
/// column are its own wall days and times.
///
/// The renderer draws the range on a calendar with presets, such as the last seven days, with a
/// time beside each end once the filter takes times.
///
/// ```ignore
/// DateFilter::new(Post::created_at).label("Created")
/// ```
pub struct DateFilter<M> {
    filter: Filter,
    moments: Moments,
    time: bool,
    model: PhantomData<fn() -> M>,
}

impl<M> std::fmt::Debug for DateFilter<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DateFilter")
            .field("time", &self.time)
            .finish_non_exhaustive()
    }
}

impl<M> DateFilter<M> {
    /// A filter of dates on `column`, labelled from the column's name unless `label` sets another.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: DateTimeValue,
    {
        Self {
            filter: Filter::new(column.name()),
            moments: Moments::of::<C::Value>(),
            time: false,
            model: PhantomData,
        }
    }

    /// Takes a time of day at either end, to the minute, beside its day.
    ///
    /// # Panics
    ///
    /// On a column of dates, which holds no time.
    #[track_caller]
    pub fn time(mut self) -> Self {
        assert!(
            !self.moments.without_time,
            "DateFilter `{}` takes no time: its column holds dates",
            self.filter.name()
        );
        self.time = true;
        self
    }
}

filter!(DateFilter);

/// How a date column compares with days and minutes: a column of dates with days, a date and time
/// with its own wall moments, and a timestamp with the moments of the request's time zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Moments {
    without_time: bool,
    without_timezone: bool,
}

impl Moments {
    pub(crate) fn of<T: DateTimeValue>() -> Self {
        Self {
            without_time: T::WITHOUT_TIME,
            without_timezone: T::WITHOUT_TIMEZONE,
        }
    }

    /// The column's value at the first moment that `end` keeps.
    pub(crate) fn first(self, end: End) -> Option<Value> {
        self.at(end.first())
    }

    /// The column's value at the last moment that `end` keeps.
    pub(crate) fn last(self, end: End) -> Option<Value> {
        match self.without_time {
            true => self.at(end.first()),
            false => self.at(end.last()?),
        }
    }

    fn at(self, moment: DateTime) -> Option<Value> {
        let text = match (self.without_time, self.without_timezone) {
            (true, _) => moment.date().to_string(),
            (false, true) => moment.to_string(),
            (false, false) => instant(moment, &i18n::timezone())?,
        };
        Some(Value::String(text))
    }
}

/// One end of a range: a day, or on a column with a time, a day and a minute.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum End {
    Day(Date),
    Minute(DateTime),
}

impl End {
    /// The end that `text` names, `None` for an open end, or an error for text that names neither
    /// a day nor, on a column with a time, a minute.
    pub(crate) fn parse(text: &str, with_time: bool) -> Result<Option<Self>, ()> {
        let text = text.trim();
        if text.is_empty() {
            return Ok(None);
        }
        let Some((day, time)) = text.split_once('T') else {
            return text.parse::<Date>().map(|day| Some(Self::Day(day))).map_err(drop);
        };
        let day = day.parse::<Date>().map_err(drop)?;
        let time = time.parse::<Time>().map_err(drop)?;
        match with_time && time.second() == 0 && time.subsec_nanosecond() == 0 {
            true => Ok(Some(Self::Minute(day.to_datetime(time)))),
            false => Err(()),
        }
    }

    /// The first moment the end keeps, as a wall date and time.
    fn first(self) -> DateTime {
        match self {
            Self::Day(day) => day.to_datetime(Time::midnight()),
            Self::Minute(minute) => minute,
        }
    }

    /// The last microsecond the end keeps, the precision that laravel-rust stores, as a wall date
    /// and time.
    fn last(self) -> Option<DateTime> {
        let next = match self {
            Self::Day(day) => day.tomorrow().ok()?.to_datetime(Time::midnight()),
            Self::Minute(minute) => minute.checked_add(1.minute()).ok()?,
        };
        next.checked_sub(1.microsecond()).ok()
    }
}

impl<M: 'static> TableFilter<M> for DateFilter<M> {
    fn to_schema(&self) -> schema::Filter {
        schema::DateFilter {
            filter: self.filter.base(),
            has_time: self.time,
        }
        .into()
    }

    fn filter(&self) -> &Filter {
        &self.filter
    }

    /// A range of valid ends keeps the records between them. A range with an invalid end, with a
    /// time on a filter that takes none, or without any end, is ignored.
    /// `from..until`, either of which may be left out, each a day such as `2026-01-31`, with a
    /// filter that takes [`time`](DateFilter::time)s, or a minute such as `2026-01-31T17:30`.
    fn json_schema(&self) -> Schema {
        let end = match self.time {
            true => "[0-9]{4}-[0-9]{2}-[0-9]{2}(?:T[0-9]{2}:[0-9]{2})?",
            false => "[0-9]{4}-[0-9]{2}-[0-9]{2}",
        };
        let mut range = string_matching(&format!("(?:{end})?\\.\\.(?:{end})?"));
        range.insert(
            "description".into(),
            "The range `from..until`, inclusive, either end of which may be left out.".into(),
        );
        range
    }

    fn constraint(&self, value: &FilterValue) -> Option<Constraint> {
        let column = self.filter.column()?;
        let (from, until) = value.as_str()?.split_once("..")?;
        let (from, until) = (End::parse(from, self.time).ok()?, End::parse(until, self.time).ok()?);
        let from = match from {
            Some(end) => Some(self.moments.first(end)?),
            None => None,
        };
        let until = match until {
            Some(end) => Some(self.moments.last(end)?),
            None => None,
        };
        match (from, until) {
            (Some(from), Some(until)) => Some(Constraint::Between(column, from, until)),
            (Some(from), None) => Some(Constraint::Gte(column, from)),
            (None, Some(until)) => Some(Constraint::Lte(column, until)),
            (None, None) => None,
        }
    }
}

/// The instant of the wall date and time `moment` in `zone`, in RFC 3339. A time that a change of
/// the clocks skips is the moment after the gap, as the zone's rules resolve it.
fn instant(moment: DateTime, zone: &TimeZone) -> Option<String> {
    moment
        .to_zoned_datetime(zone.clone())
        .ok()
        .map(|zoned| zoned.timestamp().to_string())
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
            filter.constraint(&"2026-01-01T09:00..".into()),
            None,
            "the filter takes no time"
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
    fn a_range_of_minutes_keeps_the_timestamps_from_the_first_to_the_end_of_the_last() {
        let filter = DateFilter::<Post>::new(Post::CREATED_AT).time();
        assert_eq!(
            serde_json::to_value(filter.to_schema()).unwrap()["hasTime"],
            json!(true)
        );
        assert_eq!(
            filter.constraint(&"2026-01-01T09:00..2026-01-01T17:30".into()),
            Some(Constraint::Between(
                "created_at",
                json!("2026-01-01T09:00:00Z"),
                json!("2026-01-01T17:30:59.999999Z")
            ))
        );
        assert_eq!(
            filter.constraint(&"2026-01-01T09:00..2026-01-02".into()),
            Some(Constraint::Between(
                "created_at",
                json!("2026-01-01T09:00:00Z"),
                json!("2026-01-02T23:59:59.999999Z")
            ))
        );
    }

    #[test]
    fn a_timestamps_days_and_times_are_those_of_the_zone() {
        let hanoi = TimeZone::get("Asia/Ho_Chi_Minh").unwrap();
        assert_eq!(
            instant(civil::date(2026, 1, 1).at(0, 0, 0, 0), &hanoi).as_deref(),
            Some("2025-12-31T17:00:00Z")
        );
        let last = End::Day(civil::date(2026, 1, 31)).last().unwrap();
        assert_eq!(instant(last, &hanoi).as_deref(), Some("2026-01-31T16:59:59.999999Z"));
        let minute = End::parse("2026-01-31T09:15", true).unwrap().unwrap();
        assert_eq!(instant(minute.first(), &hanoi).as_deref(), Some("2026-01-31T02:15:00Z"));
        // São Paulo skipped midnight to 01:00 on 2018-11-04, where that day starts.
        let sao_paulo = TimeZone::get("America/Sao_Paulo").unwrap();
        let first = End::Day(civil::date(2018, 11, 4)).first();
        assert_eq!(instant(first, &sao_paulo).as_deref(), Some("2018-11-04T03:00:00Z"));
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
        assert_eq!(
            filter.constraint(&"2026-01-01T09:00..".into()),
            None,
            "a column of dates has no times"
        );
    }

    #[test]
    #[should_panic(expected = "DateFilter `expires_on` takes no time: its column holds dates")]
    fn a_column_of_dates_takes_no_time() {
        let _ = DateFilter::<Post>::new(Post::EXPIRES_ON).time();
    }

    #[test]
    fn a_date_and_time_column_is_compared_with_its_own_wall_days_and_times() {
        let filter = DateFilter::<Post>::new(Post::REMIND_AT).time();
        let Some(Constraint::Between(_, from, until)) = filter.constraint(&"2026-01-01..2026-01-31".into()) else {
            panic!("a range of days is a between");
        };
        assert_eq!(
            (&from, &until),
            (&json!("2026-01-01T00:00:00"), &json!("2026-01-31T23:59:59.999999"))
        );
        let until: civil::DateTime = serde_json::from_value(until).unwrap();
        assert_eq!(until, civil::date(2026, 1, 31).at(23, 59, 59, 999_999_000));
        assert_eq!(
            filter.constraint(&"..2026-01-31T08:45".into()),
            Some(Constraint::Lte("remind_at", json!("2026-01-31T08:45:59.999999")))
        );
    }

    #[test]
    fn a_range_without_valid_ends_is_ignored() {
        let filter = DateFilter::<Post>::new(Post::CREATED_AT).time();
        for value in [
            "..",
            "2026-01-01",
            "2026-13-01..",
            "x..2026-01-01",
            "2026-01-01..soon",
            "2026-01-01T25:00..",
            "2026-01-01T09:00:30..",
        ] {
            assert_eq!(filter.constraint(&value.into()), None, "{value:?}");
        }
        assert_eq!(filter.constraint(&["2026-01-01.."].into()), None);
    }
}
