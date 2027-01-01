use std::marker::PhantomData;

use laravel::time::civil::{Date, DateTime, Time};
use laravel::time::tz::TimeZone;
use laravel::time::{Timestamp, ToSpan, Weekday};
use schemars::Schema;
use serde_json::{Value, json};

use crate::codes::week_start;
use crate::form::json_schema::{self, string_matching};
use crate::i18n;
use crate::model_column::{DateTime as DateTimeValue, ModelColumn};
use crate::schema;
use crate::table::calendar::today;
use crate::table::{Constraint, DateRange, Filter, FilterSpec, FilterValue, TableFilter, filter};

/// Filters a date, date and time, or timestamp column on a range: the records from one day, until
/// another, or both, inclusive. The query string holds the range as `from..until`, either of which
/// may be left out, as in `filter[created_at]=2026-01-01..2026-01-31` or
/// `filter[created_at]=..2026-01-31`. With [`time`](Self::time), either end may name a minute too,
/// as in `filter[created_at]=2026-01-01T09:00..2026-01-01T17:30`, which keeps the records from the
/// start of the first minute to the end of the last. It may hold the name of a [`DateRange`] instead,
/// as in `filter[created_at]=last_7_days`, whose days move with today. The days and times of a
/// timestamp column are those of the panel's [time zone](crate::Panel::timezone), and those of a
/// `civil::DateTime` column are its own wall days and times.
///
/// The renderer draws the range on a calendar beside the named ranges, with a
/// time beside each end once the filter takes times.
///
/// ```ignore
/// DateFilter::new(Post::created_at).label("Created")
/// ```
pub struct DateFilter<M> {
    spec: DateFilterSpec,
    model: PhantomData<fn() -> M>,
}

struct DateFilterSpec {
    filter: Filter,
    moments: Moments,
    time: bool,
    default: Option<DateRange>,
}

impl<M> std::fmt::Debug for DateFilter<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DateFilter")
            .field("time", &self.spec.time)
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
            spec: DateFilterSpec {
                filter: Filter::new(column.name()),
                moments: Moments::of::<C::Value>(),
                time: false,
                default: None,
            },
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
            !self.spec.moments.without_time,
            "DateFilter `{}` takes no time: its column holds dates",
            self.spec.filter.name()
        );
        self.spec.time = true;
        self
    }

    /// Keeps the records in `range` when the list first opens, until the query string sets one of the
    /// table's filters.
    pub fn default(mut self, range: DateRange) -> Self {
        self.spec.default = Some(range);
        self
    }
}

filter!(DateFilter);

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

    pub(crate) fn without_time(self) -> bool {
        self.without_time
    }

    /// Whether the column holds wall times: a date has no time for a zone to shift.
    pub(crate) fn without_timezone(self) -> bool {
        self.without_timezone && !self.without_time
    }

    pub(crate) fn first(self, end: End) -> Option<Value> {
        self.at(end.first())
    }

    pub(crate) fn last(self, end: End) -> Option<Value> {
        if self.without_time {
            self.at(end.first())
        } else {
            self.at(end.last()?)
        }
    }

    // `None` for two open ends.
    pub(crate) fn within(self, column: &'static str, from: Option<End>, until: Option<End>) -> Option<Constraint> {
        let from = match from {
            Some(end) => Some(self.first(end)?),
            None => None,
        };
        let until = match until {
            Some(end) => Some(self.last(end)?),
            None => None,
        };
        match (from, until) {
            (Some(from), Some(until)) => Some(Constraint::Between(column, from, until)),
            (Some(from), None) => Some(Constraint::Gte(column, from)),
            (None, Some(until)) => Some(Constraint::Lte(column, until)),
            (None, None) => None,
        }
    }

    pub(crate) fn in_range(self, column: &'static str, range: DateRange) -> Option<Constraint> {
        let (from, until) = days_of(range, today(), week_start(&i18n::formatting_locale())).ok()?;
        self.within(column, from.map(End::Day), until.map(End::Day))
    }

    // What the `value` of a filter keeps of `column`.
    fn asked(self, column: &'static str, value: &str, with_time: bool) -> Option<Constraint> {
        if let Ok(range) = value.parse() {
            return self.in_range(column, range);
        }
        let (from, until) = value.split_once("..")?;
        let (from, until) = (End::parse(from, with_time).ok()?, End::parse(until, with_time).ok()?);
        self.within(column, from, until)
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

/// The first and the last moment of a filter's `value` on a column of timestamps.
pub(crate) fn period(value: &str) -> (Option<Timestamp>, Option<Timestamp>) {
    let moment = |value: Value| value.as_str().and_then(|text| text.parse::<Timestamp>().ok());
    match Moments::of::<Timestamp>().asked("", value, true) {
        Some(Constraint::Between(_, from, until)) => (moment(from), moment(until)),
        Some(Constraint::Gte(_, from)) => (moment(from), None),
        Some(Constraint::Lte(_, until)) => (None, moment(until)),
        _ => (None, None),
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum End {
    Day(Date),
    Minute(DateTime),
}

impl End {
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
        if with_time && time.second() == 0 && time.subsec_nanosecond() == 0 {
            Ok(Some(Self::Minute(day.to_datetime(time))))
        } else {
            Err(())
        }
    }

    fn first(self) -> DateTime {
        match self {
            Self::Day(day) => day.to_datetime(Time::midnight()),
            Self::Minute(minute) => minute,
        }
    }

    // laravel-rust stores microseconds.
    fn last(self) -> Option<DateTime> {
        let next = match self {
            Self::Day(day) => day.tomorrow().ok()?.to_datetime(Time::midnight()),
            Self::Minute(minute) => minute.checked_add(1.minute()).ok()?,
        };
        next.checked_sub(1.microsecond()).ok()
    }
}

impl FilterSpec for DateFilterSpec {
    fn to_schema(&self) -> schema::Filter {
        schema::DateFilter {
            filter: self.filter.base(),
            time: self.time,
            default: self.default,
        }
        .into()
    }

    fn filter(&self) -> &Filter {
        &self.filter
    }

    /// A range of valid ends keeps the records between them. A range with an invalid end, with a
    /// time on a filter that takes none, or without any end, is ignored.
    /// The name of a [`DateRange`], or `from..until`, either of which may be left out, each a day such as
    /// `2026-01-31`, with a filter that takes [`time`](DateFilter::time)s, or a minute such as
    /// `2026-01-31T17:30`.
    fn json_schema(&self) -> Schema {
        let end = if self.time {
            "[0-9]{4}-[0-9]{2}-[0-9]{2}(?:T[0-9]{2}:[0-9]{2})?"
        } else {
            "[0-9]{4}-[0-9]{2}-[0-9]{2}"
        };
        let mut range = json_schema::schema(json!({
            "anyOf": [
                { "type": "string", "enum": DateRange::ALL },
                string_matching(&format!("(?:{end})?\\.\\.(?:{end})?")),
            ],
        }));
        range.insert(
            "description".into(),
            "A range that moves with today, or the range `from..until`, inclusive, either end of which may be left out."
                .into(),
        );
        range
    }

    fn constraint(&self, value: &FilterValue) -> Option<Constraint> {
        self.moments.asked(self.filter.column()?, value.as_str()?, self.time)
    }
}

impl<M: 'static> TableFilter<M> for DateFilter<M> {
    fn into_spec(self: Box<Self>) -> Box<dyn FilterSpec> {
        Box::new(self.spec)
    }
}

// The first day of a named range and its last, as `conformance/vectors/date-ranges.json` has them.
fn days_of(
    range: DateRange,
    today: Date,
    week_start: Weekday,
) -> Result<(Option<Date>, Option<Date>), laravel::time::Error> {
    let week = today.checked_sub(today.weekday().since(week_start).days())?;
    let month = today.first_of_month();
    let quarter = month.checked_sub(((month.month() - 1) % 3).months())?;
    let (from, until) = match range {
        DateRange::Today => (today, today),
        DateRange::Yesterday => (today.yesterday()?, today.yesterday()?),
        DateRange::Last7Days => (today.checked_sub(6.days())?, today),
        DateRange::Last30Days => (today.checked_sub(29.days())?, today),
        DateRange::Next7Days => (today, today.checked_add(6.days())?),
        DateRange::Next30Days => (today, today.checked_add(29.days())?),
        DateRange::ThisWeek => (week, week.checked_add(6.days())?),
        DateRange::LastWeek => (week.checked_sub(7.days())?, week.yesterday()?),
        DateRange::ThisMonth => (month, today.last_of_month()),
        DateRange::LastMonth => (month.checked_sub(1.month())?, month.yesterday()?),
        DateRange::ThisQuarter => (quarter, quarter.checked_add(3.months())?.yesterday()?),
        DateRange::LastQuarter => (quarter.checked_sub(3.months())?, quarter.yesterday()?),
        DateRange::ThisYear => (today.first_of_year(), today.last_of_year()),
        DateRange::BeforeToday => return Ok((None, Some(today.yesterday()?))),
        DateRange::AfterToday => return Ok((Some(today.tomorrow()?), None)),
    };
    Ok((Some(from), Some(until)))
}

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
            serde_json::to_value(filter.spec.to_schema()).unwrap(),
            json!({ "component": "DateFilter", "name": "created_at", "label": "Created" })
        );
        assert_eq!(
            filter.spec.constraint(&"2026-01-01T09:00..".into()),
            None,
            "the filter takes no time"
        );
        assert_eq!(
            filter.spec.constraint(&"2026-01-01..2026-01-31".into()),
            Some(Constraint::Between(
                "created_at",
                json!("2026-01-01T00:00:00Z"),
                json!("2026-01-31T23:59:59.999999Z")
            ))
        );
        assert_eq!(
            filter.spec.constraint(&"2026-01-01..".into()),
            Some(Constraint::Gte("created_at", json!("2026-01-01T00:00:00Z")))
        );
        assert_eq!(
            filter.spec.constraint(&"..2026-01-31".into()),
            Some(Constraint::Lte("created_at", json!("2026-01-31T23:59:59.999999Z")))
        );
    }

    #[test]
    fn a_range_of_minutes_keeps_the_timestamps_from_the_first_to_the_end_of_the_last() {
        let filter = DateFilter::<Post>::new(Post::CREATED_AT).time();
        assert_eq!(
            serde_json::to_value(filter.spec.to_schema()).unwrap()["time"],
            json!(true)
        );
        assert_eq!(
            filter.spec.constraint(&"2026-01-01T09:00..2026-01-01T17:30".into()),
            Some(Constraint::Between(
                "created_at",
                json!("2026-01-01T09:00:00Z"),
                json!("2026-01-01T17:30:59.999999Z")
            ))
        );
        assert_eq!(
            filter.spec.constraint(&"2026-01-01T09:00..2026-01-02".into()),
            Some(Constraint::Between(
                "created_at",
                json!("2026-01-01T09:00:00Z"),
                json!("2026-01-02T23:59:59.999999Z")
            ))
        );
    }

    #[test]
    fn a_source_reads_the_first_and_the_last_moment_that_a_filter_asks_for() {
        let at = |text: &str| Some(text.parse::<Timestamp>().unwrap());
        assert_eq!(
            period("2026-01-01..2026-01-31"),
            (at("2026-01-01T00:00:00Z"), at("2026-01-31T23:59:59.999999Z"))
        );
        assert_eq!(period("2026-01-01T09:00.."), (at("2026-01-01T09:00:00Z"), None));
        assert_eq!(period("..2026-01-31"), (None, at("2026-01-31T23:59:59.999999Z")));
        assert_eq!(period("whenever"), (None, None));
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
            filter.spec.constraint(&"2026-01-01..2026-01-31".into()),
            Some(Constraint::Between(
                "expires_on",
                json!("2026-01-01"),
                json!("2026-01-31")
            ))
        );
        assert_eq!(
            filter.spec.constraint(&"2026-01-01T09:00..".into()),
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
        let Some(Constraint::Between(_, from, until)) = filter.spec.constraint(&"2026-01-01..2026-01-31".into()) else {
            panic!("a range of days is a between");
        };
        assert_eq!(
            (&from, &until),
            (&json!("2026-01-01T00:00:00"), &json!("2026-01-31T23:59:59.999999"))
        );
        let until: civil::DateTime = serde_json::from_value(until).unwrap();
        assert_eq!(until, civil::date(2026, 1, 31).at(23, 59, 59, 999_999_000));
        assert_eq!(
            filter.spec.constraint(&"..2026-01-31T08:45".into()),
            Some(Constraint::Lte("remind_at", json!("2026-01-31T08:45:59.999999")))
        );
    }

    // `conformance/vectors/date-ranges.json` holds the days that every language gives a named range.
    #[test]
    fn a_named_range_stands_for_its_days() {
        let vectors: Value = serde_json::from_str(include_str!("../../../../../conformance/vectors/date-ranges.json"))
            .expect("the range vectors are JSON");
        let cases = vectors["cases"].as_array().expect("the range cases");
        assert!(!cases.is_empty());
        for case in cases {
            let text = |key: &str| case[key].as_str().expect("the moment, the zone and the range are text");
            let zone = TimeZone::get(text("timezone")).unwrap();
            let today = text("now").parse::<Timestamp>().unwrap().to_zoned_datetime(zone).date();
            let (from, until) = days_of(text("range").parse().unwrap(), today, week_start(text("locale"))).unwrap();
            assert_eq!(json!([from, until]), json!([case["from"], case["until"]]), "{case}");
        }
    }

    #[test]
    fn a_filter_opens_on_a_named_range_and_describes_them_all() {
        let filter = DateFilter::<Post>::new(Post::CREATED_AT).default(DateRange::Last7Days);
        assert_eq!(
            serde_json::to_value(filter.spec.to_schema()).unwrap()["default"],
            json!("last_7_days")
        );
        let schema = filter.spec.json_schema().to_value();
        assert_eq!(schema["anyOf"][0]["enum"][2], json!("last_7_days"));
        assert_eq!(filter.spec.constraint(&"last_9_days".into()), None);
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
            assert_eq!(filter.spec.constraint(&value.into()), None, "{value:?}");
        }
        assert_eq!(filter.spec.constraint(&["2026-01-01.."].into()), None);
    }
}
