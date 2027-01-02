use std::marker::PhantomData;

use laravel::db::{self, Builder, Condition, Expr};
use laravel::model::Model;
use laravel::time::civil::{Date, DateTime, Time};
use laravel::time::tz::TimeZone;
use laravel::time::{Timestamp, ToSpan, Weekday};
use schemars::Schema;
use serde_json::{Value, json};

use crate::codes::week_start;
use crate::form::json_schema::{self, string_matching};
use crate::i18n;
use crate::model_column::{DateTime as DateTimeValue, HasQuery, ModelColumn};
use crate::schema;
use crate::table::calendar::today;
use crate::table::callback::{Argument, QueryClosure};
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
/// time beside each end once the filter takes times. A date that another record holds takes a filter
/// of a [`query`](Self::query).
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
        Self::with_filter(Filter::new(column.name()), Moments::of::<C::Value>())
    }

    /// A filter of dates on no column, which keeps the records that its [`query_with`](Self::query_with) keeps for
    /// the chosen period, such as the orders of the customers who joined in it:
    ///
    /// ```ignore
    /// DateFilter::query("customer_since").query_with(|query, _user: &User, period| {
    ///     let customers = period.filter(Customer::query(), Customer::created_at).select_column(Customer::id);
    ///     query.filter(Order::customer_id.is_in(customers))
    /// })
    /// ```
    pub fn query(name: &'static str) -> Self {
        Self::with_filter(Filter::query(name), Moments::of::<Timestamp>())
    }

    fn with_filter(filter: Filter, moments: Moments) -> Self {
        Self {
            spec: DateFilterSpec {
                filter,
                moments,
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

impl<M: HasQuery> DateFilter<M> {
    /// Keeps the records that `query` keeps of the model's query for the panel's user and the period that they chose,
    /// on a filter that [`query`](Self::query) names. A filter without a period keeps every record, and runs no
    /// closure. On a filter of a column, which compares the column, the panel fails to boot.
    pub fn query_with<U, F>(mut self, query: F) -> Self
    where
        U: Send + Sync + 'static,
        F: Fn(M::Query, &U, ChosenPeriod) -> M::Query + Send + Sync + 'static,
    {
        self.spec.filter.set_closure(QueryClosure::new(
            move |builder: M::Query, user: &U, argument: &Argument| match argument {
                Argument::Period(period) => query(builder, user, *period),
                _ => builder,
            },
        ));
        self
    }
}

filter!(DateFilter);

/// The period that a user chose in a filter of a [`query`](DateFilter::query), one end of which may be open.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChosenPeriod {
    from: Option<End>,
    until: Option<End>,
}

impl ChosenPeriod {
    /// The records of `query` whose `column` falls in the period, both ends included, as a filter of that column keeps
    /// them: the days and times of a timestamp are those of the panel's [time zone](crate::Panel::timezone).
    pub fn filter<M, C>(self, query: Builder<M>, column: C) -> Builder<M>
    where
        M: Model,
        C: ModelColumn<M>,
        C::Value: DateTimeValue,
    {
        let name = db::col(format!("{}.{}", M::META.table, column.name()));
        match self.holds(name, Moments::of::<C::Value>()) {
            Some(condition) => query.filter(condition),
            None => query,
        }
    }

    /// Its first moment, or `None` for an open end.
    pub fn first(self) -> Option<Timestamp> {
        timestamp(self.from?.first(), &i18n::timezone())
    }

    /// Its last moment, or `None` for an open end.
    pub fn last(self) -> Option<Timestamp> {
        timestamp(self.until?.last()?, &i18n::timezone())
    }

    fn holds(self, column: Expr, moments: Moments) -> Option<Condition> {
        let from = self.from.and_then(|end| moments.bound(end.first()));
        let until = self.until.and_then(|end| moments.bound(moments.last_of(end)?));
        match (from, until) {
            (Some(from), Some(until)) => Some(column.between(from, until)),
            (Some(from), None) => Some(column.ge(from)),
            (None, Some(until)) => Some(column.le(until)),
            (None, None) => None,
        }
    }
}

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
        self.at(self.last_of(end)?)
    }

    fn last_of(self, end: End) -> Option<DateTime> {
        if self.without_time {
            Some(end.first())
        } else {
            end.last()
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
        let ChosenPeriod { from, until } = named(range)?;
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

    fn bound(self, moment: DateTime) -> Option<Expr> {
        Some(match (self.without_time, self.without_timezone) {
            (true, _) => db::expr(moment.date()),
            (false, true) => db::expr(moment),
            (false, false) => db::expr(timestamp(moment, &i18n::timezone())?),
        })
    }
}

fn named(range: DateRange) -> Option<ChosenPeriod> {
    let (from, until) = days_of(range, today(), week_start(&i18n::formatting_locale())).ok()?;
    Some(ChosenPeriod {
        from: from.map(End::Day),
        until: until.map(End::Day),
    })
}

// What the `value` of a filter asks for.
fn chosen(value: &str, with_time: bool) -> Option<ChosenPeriod> {
    if let Ok(range) = value.parse() {
        return named(range);
    }
    let (from, until) = value.split_once("..")?;
    Some(ChosenPeriod {
        from: End::parse(from, with_time).ok()?,
        until: End::parse(until, with_time).ok()?,
    })
}

/// The first and the last moment of a filter's `value` on a column of timestamps.
pub(crate) fn period(value: &str) -> (Option<Timestamp>, Option<Timestamp>) {
    chosen(value, true).map_or((None, None), |period| (period.first(), period.last()))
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
        let period = chosen(value.as_str()?, self.time)?;
        let column = self.filter.column().unwrap_or_else(|| self.filter.name());
        let within = self.moments.within(column, period.from, period.until)?;
        if self.filter.is_query() {
            return self.filter.queried(Argument::Period(period));
        }
        Some(within)
    }

    fn problems(&self, owner: &str) -> Vec<String> {
        match (self.filter.column(), self.filter.closure()) {
            (Some(column), Some(_)) => vec![format!(
                "{owner}'s `{}` filter is a filter of the `{column}` column, which it compares: drop its `query_with`, \
                 or name a filter of a query with `DateFilter::query`",
                self.filter.name()
            )],
            _ => Vec::new(),
        }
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
    timestamp(moment, zone).map(|moment| moment.to_string())
}

fn timestamp(moment: DateTime, zone: &TimeZone) -> Option<Timestamp> {
    Some(moment.to_zoned_datetime(zone.clone()).ok()?.timestamp())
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
    fn a_filter_of_a_query_runs_its_closure_over_the_chosen_period() {
        let filter =
            DateFilter::<Post>::query("customer_since")
                .time()
                .query_with(|mut query, user: &String, period| {
                    query.push(format!("{user}: {:?} to {:?}", period.first(), period.last()));
                    query
                });
        assert_eq!(filter.spec.filter().column(), None);
        let kept = |value: &str| match filter.spec.constraint(&value.into()) {
            Some(Constraint::Query(callback)) => callback.queried(&"ann".to_owned()),
            other => panic!("{value:?} keeps {other:?}"),
        };
        assert_eq!(
            kept("2026-01-01..2026-01-01T09:30"),
            ["ann: Some(2026-01-01T00:00:00Z) to Some(2026-01-01T09:30:59.999999Z)"]
        );
        assert_eq!(kept("2026-01-01.."), ["ann: Some(2026-01-01T00:00:00Z) to None"]);
        assert!(matches!(
            filter.spec.constraint(&"last_7_days".into()),
            Some(Constraint::Query(_))
        ));
        for value in ["", "..", "soon"] {
            assert_eq!(filter.spec.constraint(&value.into()), None, "{value:?}");
        }
    }

    #[test]
    fn a_chosen_period_compares_a_column_as_its_own_filter_does() {
        let holds = |value: &str, moments: Moments| {
            let condition = chosen(value, true).unwrap().holds(db::col("posts.at"), moments);
            format!("{:?}", condition.unwrap())
        };
        let at = |text: &str| text.parse::<Timestamp>().unwrap();
        let column = || db::col("posts.at");
        assert_eq!(
            holds("2026-01-01..2026-01-31", Moments::of::<Timestamp>()),
            format!(
                "{:?}",
                column().between(at("2026-01-01T00:00:00Z"), at("2026-01-31T23:59:59.999999Z"))
            )
        );
        assert_eq!(
            holds("..2026-01-31T09:00", Moments::of::<Option<Date>>()),
            format!("{:?}", column().le(civil::date(2026, 1, 31)))
        );
        assert_eq!(
            holds("2026-01-01T09:00..", Moments::of::<DateTime>()),
            format!("{:?}", column().ge(civil::date(2026, 1, 1).at(9, 0, 0, 0)))
        );
    }

    #[test]
    fn a_filter_of_a_column_takes_no_closure() {
        let filter = DateFilter::<Post>::new(Post::PUBLISHED_AT).query_with(|query, _: &String, _| query);
        assert_eq!(
            filter.spec.problems("Posts"),
            [
                "Posts's `published_at` filter is a filter of the `published_at` column, which it compares: drop its \
              `query_with`, or name a filter of a query with `DateFilter::query`"
            ]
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
