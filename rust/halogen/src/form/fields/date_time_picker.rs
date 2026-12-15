use std::cmp::Ordering as Order;
use std::marker::PhantomData;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, OnceLock};

use laravel::time::tz::TimeZone;
use laravel::time::{Timestamp, Weekday, civil};
use laravel::validation::{self, InputValue, Message, Rule, RuleError, ValidationRule};
use serde::Serialize;
use serde_json::Value;

use crate::form::input::is_date;
use crate::form::rules::date_rules;
use crate::form::{Field, FormDefaults, FormValue, RuleKind, field};
use crate::i18n;
use crate::model_column::{DateTime, ModelColumn};
use crate::schema::{self, Icon};

/// A date and time input, bound to a `Timestamp`, `civil::Date` or `civil::DateTime` column, or an
/// `Option` of one: a text input of the date with a calendar in a popup, which the keyboard runs
/// alone, beside an input of the time, or with [`native`](Self::native), the browser's own input.
///
/// On a `Timestamp` column, the browser shows the instant in the panel's
/// [time zone](crate::Panel::timezone), which it names next to the input, and sends it back as an
/// RFC 3339 string. On a `civil::DateTime` column, it picks a
/// wall time, a date and a time of day that no time zone shifts, and sends it as
/// `YYYY-MM-DDTHH:MM:SS`. On a `Date` column, or with [`without_time`](Self::without_time), it picks
/// a date only and sends it as `YYYY-MM-DD`. An empty input sends `null`.
///
/// ```ignore
/// DateTimePicker::new(Post::published_at).min_date(civil::date(2020, 1, 1)).without_seconds()
/// DatePicker::new(Post::starts_on).default(civil::date(2026, 1, 1))
/// ```
pub struct DateTimePicker<M, V> {
    pub(super) field: Field,
    without_time: bool,
    without_timezone: bool,
    seconds: Option<bool>,
    /// The zone that the bounds read an instant's date in, which they share with the picker, as its
    /// later modifiers set it too.
    zone: Arc<BoundZone>,
    min_date: Option<civil::Date>,
    max_date: Option<civil::Date>,
    prefix_icon: Option<Icon>,
    suffix_icon: Option<Icon>,
    native: bool,
    first_day_of_week: Option<Weekday>,
    disabled_dates: Vec<civil::Date>,
    /// The steps of the time, which the steps' rule shares, as the picker's later modifiers set them
    /// too.
    steps: Arc<Steps>,
    without_closing_on_date_selection: bool,
    default_focused_date: Option<civil::Date>,
    model: PhantomData<fn() -> (M, V)>,
}

impl<M, V> std::fmt::Debug for DateTimePicker<M, V> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DateTimePicker")
            .field("without_time", &self.without_time)
            .field("without_timezone", &self.without_timezone)
            .field("seconds", &self.seconds)
            .field("native", &self.native)
            .field(
                "without_closing_on_date_selection",
                &self.without_closing_on_date_selection,
            )
            .finish_non_exhaustive()
    }
}

/// A date picker: [`DateTimePicker::new(column).without_time()`](DateTimePicker::without_time), as
/// Filament names it. It has no builder of its own, so a date picker takes every modifier of a
/// date and time picker.
pub enum DatePicker {}

impl std::fmt::Debug for DatePicker {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("DatePicker").finish_non_exhaustive()
    }
}

impl DatePicker {
    #[expect(
        clippy::new_ret_no_self,
        reason = "a date picker is a date and time picker without the time"
    )]
    /// A date picker that writes `column`, labelled from the column's name unless `label` sets another.
    pub fn new<M, C>(column: C) -> DateTimePicker<M, C::Value>
    where
        C: ModelColumn<M>,
        C::Value: DateTime + FormValue,
    {
        DateTimePicker::new(column).without_time()
    }
}

impl<M, V: DateTime + FormValue> DateTimePicker<M, V> {
    /// A date and time picker that writes `column`, labelled from the column's name unless `label` sets another.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M, Value = V>,
    {
        let mut field = Field::of(&column, <V as DateTime>::NULLABLE);
        field.set_json_schema(V::json_schema);
        if V::WITHOUT_TIME {
            field.rules_mut().add(RuleKind::Date, Rule::date());
        } else if !V::WITHOUT_TIMEZONE {
            field.rules_mut().add(RuleKind::Date, Rule::datetime());
        }
        Self {
            field,
            without_time: V::WITHOUT_TIME,
            without_timezone: V::WITHOUT_TIMEZONE,
            seconds: None,
            zone: Arc::default(),
            min_date: None,
            max_date: None,
            prefix_icon: None,
            suffix_icon: None,
            native: false,
            first_day_of_week: None,
            disabled_dates: Vec::new(),
            steps: Arc::default(),
            without_closing_on_date_selection: false,
            default_focused_date: None,
            model: PhantomData,
        }
    }

    /// Sets the value the create page starts with, which a create also writes when the input leaves
    /// the field out: a value of the column, such as a `Timestamp` on a `Timestamp` column, or after
    /// [`without_time`](Self::without_time), a `civil::Date` too. A required column needs one, unless
    /// the field is required on create.
    ///
    /// # Panics
    ///
    /// When the value isn't one the column takes, so that the panel fails to boot.
    #[track_caller]
    pub fn default<D: Serialize>(mut self, value: D) -> Self {
        let name = self.field.name();
        let value = serde_json::to_value(value)
            .ok()
            .filter(|value| V::decode(self.field.dehydrate_state(value.clone())).is_some())
            .unwrap_or_else(|| panic!("the default of the `{name}` picker isn't a value of its column"));
        self.field.set_default(value);
        self
    }

    /// Sets the value the create page starts with for the user who opens it, which `default` gives,
    /// as in `default_with(|user: &User| Timestamp::now())`. A create also writes it when the input leaves
    /// the field out, as with [`default`](Self::default).
    ///
    /// A value that isn't one the column takes is a server error when the page opens.
    pub fn default_with<U, D>(mut self, default: impl Fn(&U) -> D + Send + Sync + 'static) -> Self
    where
        U: Send + Sync + 'static,
        D: Serialize,
    {
        self.field.set_default_with(default, |value| {
            serde_json::to_value(value)
                .ok()
                .filter(|value| V::decode(value.clone()).is_some())
        });
        self
    }
}

impl<M, V> DateTimePicker<M, V> {
    /// Picks a date only. On a `Timestamp` column, the field writes midnight UTC of the chosen date,
    /// so that the date reads the same in every time zone, and on a `civil::DateTime` column, the
    /// date's midnight. A `Date` column picks a date only anyway.
    pub fn without_time(mut self) -> Self {
        if !self.without_time {
            self.without_time = true;
            self.zone.date_only.store(true, Ordering::Relaxed);
            self.field.set_json_schema(<civil::Date as FormValue>::json_schema);
            let zone = if self.without_timezone { "" } else { "Z" };
            self.field.add_dehydrate(move |value| midnight(value, zone));
        }
        self
    }

    /// Picks hours and minutes only. The instant written then has no seconds.
    pub fn without_seconds(mut self) -> Self {
        self.seconds = Some(false);
        self
    }

    /// Picks the seconds too, even when the panel's [`FormDefaults`] leave them out, which they don't
    /// unless told to.
    pub fn seconds(mut self) -> Self {
        self.seconds = Some(true);
        self
    }

    /// Shows an instant in the IANA time zone `zone`, such as `"Asia/Ho_Chi_Minh"`, rather than in
    /// the panel's, which the input names beside it, and reads its [`min_date`](Self::min_date) and
    /// [`max_date`](Self::max_date) there. The browser still sends the instant in UTC, so only what
    /// the user reads and types changes.
    ///
    /// # Panics
    ///
    /// When `zone` isn't a time zone of the IANA database, or the column is a `civil::Date` or
    /// `civil::DateTime`, which no time zone shifts, or the picker has a zone already, so that the
    /// panel fails to boot.
    #[track_caller]
    pub fn timezone(self, zone: &str) -> Self {
        let name = self.field.name();
        assert!(
            !self.without_timezone,
            "the `{name}` picker shows a date or a wall time, which no time zone shifts, so it takes no `timezone`"
        );
        if let Err(error) = TimeZone::get(zone) {
            panic!("`{zone}` isn't a time zone: {error}");
        }
        if self.zone.picker.set(zone.to_owned()).is_err() {
            panic!("the `{name}` picker has a time zone already");
        }
        self
    }

    /// Shows an icon before the input.
    pub fn prefix_icon(mut self, icon: Icon) -> Self {
        self.prefix_icon = Some(icon);
        self
    }

    /// Shows an icon after the input.
    pub fn suffix_icon(mut self, icon: Icon) -> Self {
        self.suffix_icon = Some(icon);
        self
    }

    /// Rejects dates before `date`. The browser's picker doesn't offer them either. An instant's date
    /// is its date in the picker's [`timezone`](Self::timezone), or else in the panel's, a wall
    /// time's date is its own, and after [`without_time`](Self::without_time), the instant's date
    /// is its date in UTC, which is the date picked. Each call adds a bound, so the latest of them holds.
    pub fn min_date(mut self, date: civil::Date) -> Self {
        self.min_date = self.min_date.max(Some(date));
        let bound = Bound::new(Limit::Min(date), &self.zone);
        self.field.rules_mut().add(RuleKind::MinDate, Rule::custom(bound));
        self
    }

    /// Rejects dates after `date`, as [`min_date`](Self::min_date) rejects dates before it. Each call
    /// adds a bound, so the earliest of them holds.
    pub fn max_date(mut self, date: civil::Date) -> Self {
        self.max_date = Some(self.max_date.map_or(date, |max| max.min(date)));
        let bound = Bound::new(Limit::Max(date), &self.zone);
        self.field.rules_mut().add(RuleKind::MaxDate, Rule::custom(bound));
        self
    }

    /// Requires a value after `date`, read when the form validates: [`Date::Today`] takes a later
    /// day, and [`Date::Now`] a later moment, as in
    /// `DateTimePicker::new(Issue::send_at).after_date(Date::Now)`. Today is today in the picker's
    /// [`timezone`](Self::timezone), or else in the panel's, and a wall time compares with the time
    /// it is there now.
    pub fn after_date(mut self, date: Date) -> Self {
        let rule = Relative {
            order: Order::Greater,
            date,
            zone: Arc::clone(&self.zone),
        };
        self.field.rules_mut().add(RuleKind::AfterDate, Rule::custom(rule));
        self
    }

    /// Requires a value before `date`, as [`after_date`](Self::after_date) requires one after it.
    pub fn before_date(mut self, date: Date) -> Self {
        let rule = Relative {
            order: Order::Less,
            date,
            zone: Arc::clone(&self.zone),
        };
        self.field.rules_mut().add(RuleKind::BeforeDate, Rule::custom(rule));
        self
    }

    /// Shows the browser's own date and time input rather than the calendar and the time input,
    /// which the browser draws and words in its own way. It takes the bounds, but neither the
    /// calendar's options nor the steps' list, which the server still checks.
    pub fn native(mut self) -> Self {
        self.native = true;
        self
    }

    /// Starts the calendar's weeks on `day`, such as `Weekday::Monday`, rather than on the day the
    /// user's locale starts them.
    pub fn first_day_of_week(mut self, day: Weekday) -> Self {
        self.first_day_of_week = Some(day);
        self
    }

    /// Rejects `dates`, which the calendar shows struck through and won't pick, as in
    /// `disabled_dates([civil::date(2026, 12, 25)])`. An instant's date is read as
    /// [`min_date`](Self::min_date) reads it. Each call adds dates.
    pub fn disabled_dates(mut self, dates: impl IntoIterator<Item = civil::Date>) -> Self {
        let dates: Vec<_> = dates.into_iter().collect();
        let rule = Unavailable {
            dates: dates.clone(),
            zone: Arc::clone(&self.zone),
        };
        self.field.rules_mut().add(RuleKind::DisabledDates, Rule::custom(rule));
        self.disabled_dates.extend(dates);
        self
    }

    /// Lets the time's hour be a multiple of `step` only, such as every second hour with `2`. The
    /// time input then lists the times that its steps allow, and the server rejects any other. A
    /// picker with an hours or minutes step picks whole minutes, unless
    /// [`seconds_step`](Self::seconds_step) steps the seconds too.
    ///
    /// # Panics
    ///
    /// When `step` isn't from 1 to 23, so that the panel fails to boot.
    #[track_caller]
    pub fn hours_step(mut self, step: u8) -> Self {
        self.steps.set(Unit::Hours, &self.field, step);
        self.add_steps_rule();
        self
    }

    /// Lets the time's minute be a multiple of `step` only, such as a quarter of an hour with `15`,
    /// as [`hours_step`](Self::hours_step) does the hour.
    ///
    /// # Panics
    ///
    /// When `step` isn't from 1 to 59, so that the panel fails to boot.
    #[track_caller]
    pub fn minutes_step(mut self, step: u8) -> Self {
        self.steps.set(Unit::Minutes, &self.field, step);
        self.add_steps_rule();
        self
    }

    /// Lets the time's second be a multiple of `step` only, and shows the seconds, as
    /// [`hours_step`](Self::hours_step) does the hour.
    ///
    /// # Panics
    ///
    /// When `step` isn't from 1 to 59, so that the panel fails to boot.
    #[track_caller]
    pub fn seconds_step(mut self, step: u8) -> Self {
        self.steps.set(Unit::Seconds, &self.field, step);
        self.seconds = Some(true);
        self.add_steps_rule();
        self
    }

    /// Keeps the calendar open once a date is picked, where picking a date closes it by default: the
    /// time has an input of its own beside the date's, so the calendar has nothing more to pick.
    pub fn without_closing_on_date_selection(mut self) -> Self {
        self.without_closing_on_date_selection = true;
        self
    }

    /// Opens the calendar on `date` while the input is empty, rather than on today, such as the day
    /// of an event that most entries belong to.
    pub fn default_focused_date(mut self, date: civil::Date) -> Self {
        self.default_focused_date = Some(date);
        self
    }

    /// Adds the steps' rule once. It shares the steps with the picker, whose later modifiers set
    /// them too, since an hours or minutes step without a seconds step asks for whole minutes.
    fn add_steps_rule(&mut self) {
        if Arc::strong_count(&self.steps) == 1 {
            let rule = OnSteps {
                steps: Arc::clone(&self.steps),
                zone: Some(Arc::clone(&self.zone)),
            };
            self.field.rules_mut().add(RuleKind::MultipleOf, Rule::custom(rule));
        }
    }

    pub(super) fn to_builtin(&self) -> schema::DateTimePicker {
        let seconds = self
            .steps
            .shows_seconds(self.seconds.unwrap_or_else(|| FormDefaults::current().has_seconds()));
        schema::DateTimePicker {
            field: self.field.base(),
            without_time: self.without_time,
            // A date has no time zone either, which `without_time` already says.
            without_timezone: self.without_timezone && !self.without_time,
            min_date: self.min_date.map(|date| date.to_string()),
            max_date: self.max_date.map(|date| date.to_string()),
            without_seconds: !seconds,
            timezone: self.zone.picker.get().cloned(),
            prefix_icon: self.prefix_icon,
            suffix_icon: self.suffix_icon,
            // A date fits 10rem with the calendar's trigger, and a suffix icon takes 1rem more.
            input_width: if self.suffix_icon.is_some() { "11rem" } else { "10rem" }.into(),
            native: self.native,
            first_day_of_week: self.first_day_of_week.map(|day| day.to_sunday_zero_offset() as u8),
            disabled_dates: self.disabled_dates.iter().map(ToString::to_string).collect(),
            hours_step: self.steps.get(Unit::Hours),
            minutes_step: self.steps.get(Unit::Minutes),
            seconds_step: self.steps.get(Unit::Seconds),
            without_closing_on_date_selection: self.without_closing_on_date_selection,
            default_focused_date: self.default_focused_date.map(|date| date.to_string()),
        }
    }
}

field!(DateTimePicker<V>);
date_rules!(DateTimePicker<V> where V: DateTime);

/// What a column with a time of day stores for the date `YYYY-MM-DD`: its midnight, in UTC when
/// `zone` is `Z`. Any other value is left for the column to reject.
fn midnight(value: Value, zone: &str) -> Value {
    match value {
        Value::String(date) if is_date(&date) => Value::String(format!("{date}T00:00:00{zone}")),
        value => value,
    }
}

/// A moment that a picker's [`after_date`](DateTimePicker::after_date) and
/// [`before_date`](DateTimePicker::before_date) compare its value with, as the form validates it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Date {
    /// Today: a value after it is on a later day, and one before it on an earlier day.
    Today,
    /// The current moment, as Laravel's `after:now` reads it: a value after it is a moment to
    /// come, and a date is its midnight.
    Now,
}

/// A value after or before today or now. laravel-rust's `after_today` reads today in UTC and has no
/// rule for the current moment (U46), so the rule reads `laravel::now()` itself, in the zone that the
/// picker shows. Input that is neither a date nor an instant is left for the column to reject.
#[derive(Debug, Clone)]
struct Relative {
    order: Order,
    date: Date,
    zone: Arc<BoundZone>,
}

impl ValidationRule for Relative {
    async fn validate(&self, field: &validation::Field<'_>) -> Result<(), RuleError> {
        let Some(text) = field.value.and_then(InputValue::as_str) else {
            return Ok(());
        };
        let zone = self.zone.shown();
        match compare(text, laravel::now().timestamp(), &zone, self.date) {
            Some(order) if order != self.order => {
                let message = match self.order {
                    Order::Greater => Message::new("The :attribute field must be a date after :date."),
                    _ => Message::new("The :attribute field must be a date before :date."),
                };
                let date = match self.date {
                    Date::Today => "today",
                    Date::Now => "now",
                };
                Err(field.reject(message.with("date", date)))
            }
            _ => Ok(()),
        }
    }
}

/// How the picker's value `text` compares with `date` at the moment `now`, in `zone`: a date and an
/// instant with today by their day, and with now by their moment, a date as its midnight, and a wall
/// time as the time it is in `zone`. `None` for a value that is neither.
fn compare(text: &str, now: Timestamp, zone: &TimeZone, date: Date) -> Option<Order> {
    let here = now.to_zoned_datetime(zone.clone());
    if is_date(text) {
        let day = text.parse::<civil::Date>().ok()?;
        return Some(match date {
            Date::Today => day.cmp(&here.date()),
            // A day's midnight is never now: today's has passed, and a later day's is to come.
            Date::Now if day > here.date() => Order::Greater,
            Date::Now => Order::Less,
        });
    }
    if let Ok(at) = text.parse::<Timestamp>() {
        return Some(match date {
            Date::Today => at.to_zoned_datetime(zone.clone()).date().cmp(&here.date()),
            Date::Now => at.cmp(&now),
        });
    }
    let wall = text.parse::<civil::DateTime>().ok()?;
    Some(match date {
        Date::Today => wall.date().cmp(&here.date()),
        Date::Now => wall.cmp(&here.datetime()),
    })
}

/// The earliest or latest date a picker accepts, with the zone that an instant's date is read in.
/// laravel-rust's `after_or_equal` and `before_or_equal` compare with
/// another field, never with a literal date. Input that is neither a date nor an instant is left for
/// the column to reject.
#[derive(Debug, Clone)]
struct Bound {
    limit: Limit,
    zone: Arc<BoundZone>,
}

impl BoundZone {
    /// The zone that the picker shows: its own, or else the request's.
    fn shown(&self) -> TimeZone {
        self.picker
            .get()
            .and_then(|zone| TimeZone::get(zone).ok())
            .unwrap_or_else(i18n::timezone)
    }
}

/// What a picker's bounds read an instant's date in.
#[derive(Debug, Default)]
pub(super) struct BoundZone {
    /// The zone that [`DateTimePicker::timezone`] sets.
    picker: OnceLock<String>,
    /// Whether the picker picks a date only, which it writes as midnight UTC.
    date_only: AtomicBool,
}

#[derive(Debug, Clone, Copy)]
enum Limit {
    Min(civil::Date),
    Max(civil::Date),
}

impl Bound {
    fn new(limit: Limit, zone: &Arc<BoundZone>) -> Self {
        Self {
            limit,
            zone: Arc::clone(zone),
        }
    }
}

impl BoundZone {
    /// The zone of an instant's date: UTC for a date only, which no zone shifts, or else the
    /// picker's own, or else the request's.
    fn of_dates(&self) -> TimeZone {
        if self.date_only.load(Ordering::Relaxed) {
            return TimeZone::UTC;
        }
        self.shown()
    }
}

/// The date of the picker's value `text` in `zone`: a date itself, an instant's date there, and a
/// wall time's own date. `None` for a value that is none of them.
fn date_of(text: &str, zone: impl FnOnce() -> TimeZone) -> Option<civil::Date> {
    if is_date(text) {
        return text.parse().ok();
    }
    text.parse::<Timestamp>()
        .map(|at| at.to_zoned_datetime(zone()).date())
        .or_else(|_| text.parse::<civil::DateTime>().map(|at| at.date()))
        .ok()
}

impl ValidationRule for Bound {
    async fn validate(&self, field: &validation::Field<'_>) -> Result<(), RuleError> {
        let Some(text) = field.value.and_then(InputValue::as_str) else {
            return Ok(());
        };
        let date = date_of(text, || self.zone.of_dates());
        match (self.limit, date) {
            (Limit::Min(min), Some(date)) if date < min => Err(field.reject(
                Message::new("The :attribute field must be a date after or equal to :date.")
                    .with("date", min.to_string()),
            )),
            (Limit::Max(max), Some(date)) if date > max => Err(field.reject(
                Message::new("The :attribute field must be a date before or equal to :date.")
                    .with("date", max.to_string()),
            )),
            _ => Ok(()),
        }
    }
}

/// The dates that a picker's [`disabled_dates`](DateTimePicker::disabled_dates) rejects, each read
/// as the bounds read a date.
#[derive(Debug, Clone)]
struct Unavailable {
    dates: Vec<civil::Date>,
    zone: Arc<BoundZone>,
}

impl ValidationRule for Unavailable {
    async fn validate(&self, field: &validation::Field<'_>) -> Result<(), RuleError> {
        let Some(text) = field.value.and_then(InputValue::as_str) else {
            return Ok(());
        };
        match date_of(text, || self.zone.of_dates()) {
            Some(date) if self.dates.contains(&date) => Err(field.reject(
                Message::new("The :attribute field must be a date that can be picked, which :date isn't.")
                    .with("date", date.to_string()),
            )),
            _ => Ok(()),
        }
    }
}

/// A unit of a time that a step applies to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Unit {
    Hours,
    Minutes,
    Seconds,
}

impl Unit {
    fn name(self) -> &'static str {
        match self {
            Self::Hours => "hours",
            Self::Minutes => "minutes",
            Self::Seconds => "seconds",
        }
    }

    /// The largest step of the unit, short of the whole of the next one.
    fn max_step(self) -> u8 {
        match self {
            Self::Hours => 23,
            Self::Minutes | Self::Seconds => 59,
        }
    }
}

/// The steps of a time's hours, minutes and seconds, each `0` while it has none. The steps' rule
/// shares them with the picker, whose later modifiers set them too.
#[derive(Debug, Default)]
pub(super) struct Steps {
    hours: AtomicU8,
    minutes: AtomicU8,
    seconds: AtomicU8,
}

impl Steps {
    fn of(&self, unit: Unit) -> &AtomicU8 {
        match unit {
            Unit::Hours => &self.hours,
            Unit::Minutes => &self.minutes,
            Unit::Seconds => &self.seconds,
        }
    }

    /// The step of `unit`, if it has one.
    pub(super) fn get(&self, unit: Unit) -> Option<u8> {
        Some(self.of(unit).load(Ordering::Relaxed)).filter(|step| *step > 0)
    }

    /// Sets the step of `unit` of `field`'s picker.
    ///
    /// # Panics
    ///
    /// When `step` isn't from 1 to the unit's largest step, so that the panel fails to boot.
    #[track_caller]
    pub(super) fn set(&self, unit: Unit, field: &Field, step: u8) {
        let (name, max) = (unit.name(), unit.max_step());
        assert!(
            (1..=max).contains(&step),
            "the `{}` picker's {name} step is {step}, which isn't from 1 to {max}",
            field.name()
        );
        self.of(unit).store(step, Ordering::Relaxed);
    }

    /// Whether the picker shows the seconds, which `seconds` says unless a step of the hours or the
    /// minutes asks for whole minutes, which a step of the seconds overrules.
    pub(super) fn shows_seconds(&self, seconds: bool) -> bool {
        match (self.get(Unit::Hours), self.get(Unit::Minutes), self.get(Unit::Seconds)) {
            (_, _, Some(_)) => true,
            (None, None, None) => seconds,
            _ => false,
        }
    }

    /// The unit of `time` that is off its step, with the step, if one is: a stepped hour or minute
    /// without a step of the seconds asks for whole minutes.
    fn off_step(&self, time: civil::Time) -> Option<(Unit, u8)> {
        let whole_minutes = self.get(Unit::Hours).or(self.get(Unit::Minutes)).is_some();
        let seconds = self.get(Unit::Seconds).or(whole_minutes.then_some(60));
        [
            (Unit::Hours, self.get(Unit::Hours), time.hour()),
            (Unit::Minutes, self.get(Unit::Minutes), time.minute()),
            (Unit::Seconds, seconds, time.second()),
        ]
        .into_iter()
        .find_map(|(unit, step, value)| {
            let step = step?;
            (!(value as u8).is_multiple_of(step) || (unit == Unit::Seconds && time.subsec_nanosecond() != 0))
                .then_some((unit, step))
        })
    }
}

/// The steps of a picker's time, as its `hours_step`, `minutes_step` and `seconds_step` set them.
/// An instant's time is read in the zone that the picker shows, and a date only has none to check.
/// Input that is no time is left for the column to reject.
#[derive(Debug, Clone)]
pub(super) struct OnSteps {
    pub(super) steps: Arc<Steps>,
    /// The picker's zone, which a time of day has none of.
    pub(super) zone: Option<Arc<BoundZone>>,
}

impl OnSteps {
    fn time_of(&self, text: &str) -> Option<civil::Time> {
        if let Some(zone) = &self.zone {
            if is_date(text) || zone.date_only.load(Ordering::Relaxed) {
                return None;
            }
            return text
                .parse::<Timestamp>()
                .map(|at| at.to_zoned_datetime(zone.shown()).time())
                .or_else(|_| text.parse::<civil::DateTime>().map(|at| at.time()))
                .ok();
        }
        text.parse().ok()
    }
}

impl ValidationRule for OnSteps {
    async fn validate(&self, field: &validation::Field<'_>) -> Result<(), RuleError> {
        let Some(text) = field.value.and_then(InputValue::as_str) else {
            return Ok(());
        };
        let Some((unit, step)) = self.time_of(text).and_then(|time| self.steps.off_step(time)) else {
            return Ok(());
        };
        let message = match (unit, step) {
            (Unit::Seconds, 60) => Message::new("The :attribute field must be a time in whole minutes."),
            _ => Message::new("The :attribute field's :unit must be a multiple of :step.")
                .with("unit", unit.name())
                .with("step", step.to_string()),
        };
        Err(field.reject(message))
    }
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use laravel::validation::ValidationError;
    use serde_json::json;

    use super::*;
    use crate::form::{Form, FormComponent, Operation};
    use crate::model_column::fixtures::Post;

    fn schema<V: 'static>(picker: DateTimePicker<Post, V>) -> Value {
        serde_json::to_value(FormComponent::<Post>::to_schema(&picker)).unwrap()
    }

    fn input(value: Value) -> serde_json::Map<String, Value> {
        let Value::Object(input) = value else { unreachable!() };
        input
    }

    /// The errors of `input`, validated without waiting, as rules without the database don't.
    fn errors(form: &Form<Post>, value: Value) -> Vec<String> {
        let input = input(value);
        let rules = form.rules(Operation::Edit, |_| -> Rule { unreachable!("no field is unique") });
        let mut validation = pin!(rules.validate(&input));
        let Poll::Ready(result) = validation.as_mut().poll(&mut Context::from_waker(Waker::noop())) else {
            panic!("validation waited");
        };
        match result {
            Ok(_) => Vec::new(),
            Err(ValidationError::Invalid(invalid)) => invalid.errors().values().flatten().cloned().collect(),
            Err(error) => panic!("validation failed to run: {error:?}"),
        }
    }

    #[test]
    fn a_date_column_picks_a_date_only() {
        let expires = DateTimePicker::new(Post::EXPIRES_ON);
        assert!(expires.without_time && expires.field.is_nullable());
        let expires = schema(expires);
        assert_eq!(expires["withoutTime"], json!(true));
        assert_eq!(expires["label"], json!("Expires on"));
        assert_eq!(expires.get("minDate"), None);

        let published = schema(DateTimePicker::new(Post::PUBLISHED_AT));
        assert_eq!(published.get("withoutTime"), None);
        assert_eq!(published["label"], json!("Published at"));
    }

    #[test]
    fn a_date_picker_is_a_date_time_picker_without_time() {
        assert_eq!(
            schema(DatePicker::new(Post::EXPIRES_ON)),
            schema(DateTimePicker::new(Post::EXPIRES_ON))
        );
        assert_eq!(
            schema(DatePicker::new(Post::PUBLISHED_AT)),
            schema(DateTimePicker::new(Post::PUBLISHED_AT).without_time())
        );
        assert_eq!(
            schema(DatePicker::new(Post::PUBLISHED_AT))["component"],
            "DateTimePicker"
        );
    }

    #[test]
    fn a_timestamp_without_time_writes_midnight_utc() {
        let form = Form::<Post>::new().components((DatePicker::new(Post::PUBLISHED_AT),));
        assert_eq!(
            form.dehydrate(Operation::Edit, input(json!({ "published_at": "2026-12-02" })), None)
                .unwrap()["published_at"],
            json!("2026-12-02T00:00:00Z")
        );
        for kept in [json!(null), json!("2026-12-02T10:00:00Z"), json!("soon")] {
            assert_eq!(
                form.dehydrate(Operation::Edit, input(json!({ "published_at": kept.clone() })), None)
                    .unwrap()["published_at"],
                kept
            );
        }

        let dates = Form::<Post>::new().components((DatePicker::new(Post::EXPIRES_ON),));
        assert_eq!(
            dates
                .dehydrate(Operation::Edit, input(json!({ "expires_on": "2026-12-02" })), None)
                .unwrap()["expires_on"],
            json!("2026-12-02")
        );
    }

    #[test]
    fn a_date_and_time_column_picks_a_wall_time() {
        let remind = DateTimePicker::new(Post::REMIND_AT);
        assert!(remind.field.is_nullable());
        let remind = schema(remind);
        assert_eq!(remind["withoutTimezone"], json!(true));
        assert_eq!(remind.get("withoutTime"), None);
        assert_eq!(
            schema(DateTimePicker::new(Post::PUBLISHED_AT)).get("withoutTimezone"),
            None
        );

        let form =
            Form::<Post>::new().components((DateTimePicker::new(Post::REMIND_AT).min_date(civil::date(2026, 1, 1)),));
        assert_eq!(
            errors(&form, json!({ "remind_at": "2026-12-04T18:30:00" })),
            Vec::<String>::new()
        );
        assert_eq!(errors(&form, json!({ "remind_at": "2025-12-31T23:59:00" })).len(), 1);

        let days = Form::<Post>::new().components((DatePicker::new(Post::REMIND_AT),));
        assert_eq!(
            days.dehydrate(Operation::Edit, input(json!({ "remind_at": "2026-12-02" })), None)
                .unwrap()["remind_at"],
            json!("2026-12-02T00:00:00")
        );
    }

    #[test]
    #[should_panic(expected = "the `remind_at` picker shows a date or a wall time, which no time zone shifts")]
    fn a_wall_time_takes_no_time_zone() {
        let _ = DateTimePicker::new(Post::REMIND_AT).timezone("Asia/Ho_Chi_Minh");
    }

    #[test]
    fn a_default_is_a_value_of_the_column() {
        let on = civil::date(2026, 6, 1);
        assert_eq!(
            schema(DatePicker::new(Post::EXPIRES_ON).default(on))["default"],
            json!("2026-06-01")
        );
        assert_eq!(
            schema(DatePicker::new(Post::PUBLISHED_AT).default(on))["default"],
            json!("2026-06-01")
        );
        let at: Timestamp = "2026-06-01T10:30:00Z".parse().unwrap();
        assert_eq!(
            schema(DateTimePicker::new(Post::PUBLISHED_AT).default(at))["default"],
            json!("2026-06-01T10:30:00Z")
        );
    }

    #[test]
    #[should_panic(expected = "the default of the `expires_on` picker isn't a value of its column")]
    fn a_date_column_takes_no_instant() {
        let at: Timestamp = "2026-06-01T10:30:00Z".parse().unwrap();
        let _ = DatePicker::new(Post::EXPIRES_ON).default(at);
    }

    #[test]
    #[should_panic(expected = "the default of the `published_at` picker isn't a value of its column")]
    fn a_timestamp_with_time_takes_no_date() {
        let _ = DateTimePicker::new(Post::PUBLISHED_AT).default(civil::date(2026, 6, 1));
    }

    #[test]
    fn display_options_reach_the_schema() {
        let picker = schema(
            DateTimePicker::new(Post::PUBLISHED_AT)
                .without_seconds()
                .timezone("Asia/Ho_Chi_Minh")
                .prefix_icon(Icon::Calendar),
        );
        assert_eq!(picker["withoutSeconds"], json!(true));
        assert_eq!(picker["timezone"], json!("Asia/Ho_Chi_Minh"));
        assert_eq!(picker["prefixIcon"], json!("calendar"));
        assert!(picker.get("suffixIcon").is_none());
    }

    #[test]
    #[should_panic(expected = "`Mars/Olympus` isn't a time zone")]
    fn a_timezone_is_an_iana_zone() {
        let _ = DateTimePicker::new(Post::PUBLISHED_AT).timezone("Mars/Olympus");
    }

    #[test]
    fn today_and_now_compare_by_the_day_and_by_the_moment() {
        let now: Timestamp = "2026-12-06T16:30:00Z".parse().unwrap();
        let hanoi = TimeZone::get("Asia/Ho_Chi_Minh").unwrap();
        let cases = [
            // 23:30 in Hanoi, so its today is the 6th, and its tomorrow begins in half an hour.
            ("2026-12-06", Date::Today, Order::Equal),
            ("2026-12-07", Date::Today, Order::Greater),
            ("2026-12-06T17:00:00Z", Date::Today, Order::Greater),
            ("2026-12-06T16:00:00Z", Date::Today, Order::Equal),
            ("2026-12-06T23:00:00", Date::Today, Order::Equal),
            ("2026-12-06", Date::Now, Order::Less),
            ("2026-12-07", Date::Now, Order::Greater),
            ("2026-12-06T16:30:01Z", Date::Now, Order::Greater),
            ("2026-12-06T23:31:00+07:00", Date::Now, Order::Greater),
            ("2026-12-06T16:29:59Z", Date::Now, Order::Less),
            ("2026-12-06T23:29:00", Date::Now, Order::Less),
            ("2026-12-06T23:31:00", Date::Now, Order::Greater),
        ];
        for (text, date, order) in cases {
            assert_eq!(compare(text, now, &hanoi, date), Some(order), "{text} against {date:?}");
        }
        assert_eq!(compare("tomorrow", now, &hanoi, Date::Now), None);
    }

    #[test]
    fn bounds_hint_the_strictest_dates() {
        let picker = DatePicker::new(Post::EXPIRES_ON)
            .min_date(civil::date(2026, 1, 1))
            .min_date(civil::date(2025, 1, 1))
            .max_date(civil::date(2026, 12, 31))
            .max_date(civil::date(2027, 6, 30));
        let picker = schema(picker);
        assert_eq!(picker["minDate"], json!("2026-01-01"));
        assert_eq!(picker["maxDate"], json!("2026-12-31"));
    }

    #[test]
    fn dates_are_validated_within_the_bounds() {
        let form = Form::<Post>::new().components((DatePicker::new(Post::EXPIRES_ON)
            .label("Expiry")
            .min_date(civil::date(2026, 1, 1))
            .max_date(civil::date(2026, 12, 31)),));
        for valid in [json!("2026-01-01"), json!("2026-12-31"), json!(null)] {
            assert_eq!(errors(&form, json!({ "expires_on": valid })), Vec::<String>::new());
        }
        assert_eq!(
            errors(&form, json!({ "expires_on": "2025-12-31" })),
            ["The expiry field must be a date after or equal to 2026-01-01."]
        );
        assert_eq!(
            errors(&form, json!({ "expires_on": "2027-01-01" })),
            ["The expiry field must be a date before or equal to 2026-12-31."]
        );
        for invalid in ["2026-02-30", "2026-06-01T00:00:00Z", "01/06/2026"] {
            assert_eq!(
                errors(&form, json!({ "expires_on": invalid })),
                ["The expiry field must be a valid date."],
                "{invalid}"
            );
        }
    }

    /// Outside a request, the panel's zone is UTC.
    #[test]
    fn instants_are_bounded_by_their_date_in_the_panels_zone() {
        let form = Form::<Post>::new().components((DateTimePicker::new(Post::PUBLISHED_AT)
            .min_date(civil::date(2026, 1, 1))
            .max_date(civil::date(2026, 12, 31)),));
        for valid in [
            "2026-01-01T00:00:00Z",
            "2026-01-01T07:00:00+07:00",
            "2026-12-31T23:59:59Z",
            "2027-01-01T06:00:00+07:00",
        ] {
            assert_eq!(
                errors(&form, json!({ "published_at": valid })),
                Vec::<String>::new(),
                "{valid}"
            );
        }
        assert_eq!(
            errors(&form, json!({ "published_at": "2026-01-01T06:59:59+07:00" })),
            ["The published at field must be a date after or equal to 2026-01-01."]
        );
        assert_eq!(
            errors(&form, json!({ "published_at": "2027-01-01T00:00:00Z" })),
            ["The published at field must be a date before or equal to 2026-12-31."]
        );
    }

    #[test]
    fn an_instant_is_a_date_and_time_with_an_offset() {
        let form = Form::<Post>::new().components((DateTimePicker::new(Post::PUBLISHED_AT).label("Publish at"),));
        for invalid in ["someday", "2026-12-02T10:30:00", "2026-12-02"] {
            assert_eq!(
                errors(&form, json!({ "published_at": invalid })),
                ["The publish at field must be a valid date."],
                "{invalid}"
            );
        }
    }

    #[test]
    fn instants_are_bounded_by_their_date_in_the_pickers_own_zone() {
        let form = Form::<Post>::new().components((DateTimePicker::new(Post::PUBLISHED_AT)
            .min_date(civil::date(2026, 1, 1))
            .timezone("Asia/Ho_Chi_Minh"),));
        assert_eq!(
            errors(&form, json!({ "published_at": "2025-12-31T17:00:00Z" })),
            Vec::<String>::new(),
            "midnight in Hanoi is on the bound's day"
        );
        assert_eq!(
            errors(&form, json!({ "published_at": "2025-12-31T16:59:59Z" })),
            ["The published at field must be a date after or equal to 2026-01-01."]
        );
    }

    #[test]
    fn a_date_only_instant_is_bounded_by_its_date_in_utc() {
        for picker in [
            DatePicker::new(Post::PUBLISHED_AT)
                .timezone("America/New_York")
                .min_date(civil::date(2026, 1, 1)),
            DateTimePicker::new(Post::PUBLISHED_AT)
                .timezone("America/New_York")
                .min_date(civil::date(2026, 1, 1))
                .without_time(),
        ] {
            let form = Form::<Post>::new().components((picker,));
            let picked = form
                .dehydrate(Operation::Edit, input(json!({ "published_at": "2026-01-01" })), None)
                .unwrap();
            assert_eq!(errors(&form, Value::Object(picked)), Vec::<String>::new());
            assert_eq!(
                errors(&form, json!({ "published_at": "2025-12-31T00:00:00Z" })),
                ["The published at field must be a date after or equal to 2026-01-01."]
            );
        }
    }

    #[test]
    #[should_panic(expected = "the `published_at` picker has a time zone already")]
    fn a_picker_has_one_time_zone() {
        let _ = DateTimePicker::new(Post::PUBLISHED_AT)
            .timezone("Asia/Ho_Chi_Minh")
            .timezone("Europe/Berlin");
    }

    #[test]
    fn the_calendars_options_reach_the_schema() {
        let picker = schema(
            DateTimePicker::new(Post::PUBLISHED_AT)
                .native()
                .first_day_of_week(Weekday::Monday)
                .without_closing_on_date_selection()
                .default_focused_date(civil::date(2026, 9, 1)),
        );
        assert_eq!(
            (&picker["native"], &picker["firstDayOfWeek"]),
            (&json!(true), &json!(1))
        );
        assert_eq!(picker["withoutClosingOnDateSelection"], json!(true));
        assert_eq!(picker["defaultFocusedDate"], json!("2026-09-01"));
        let plain = schema(DateTimePicker::new(Post::PUBLISHED_AT));
        for absent in [
            "native",
            "firstDayOfWeek",
            "disabledDates",
            "minutesStep",
            "withoutClosingOnDateSelection",
        ] {
            assert!(plain.get(absent).is_none(), "{absent}");
        }
    }

    #[test]
    fn disabled_dates_are_neither_offered_nor_accepted() {
        let picker = DatePicker::new(Post::EXPIRES_ON)
            .label("Expiry")
            .disabled_dates([civil::date(2026, 12, 25), civil::date(2026, 1, 1)]);
        assert_eq!(
            schema(DatePicker::new(Post::EXPIRES_ON).disabled_dates([civil::date(2026, 12, 25)]))["disabledDates"],
            json!(["2026-12-25"])
        );
        let form = Form::<Post>::new().components((picker,));
        assert_eq!(
            errors(&form, json!({ "expires_on": "2026-12-24" })),
            Vec::<String>::new()
        );
        assert_eq!(
            errors(&form, json!({ "expires_on": "2026-12-25" })),
            ["The expiry field must be a date that can be picked, which 2026-12-25 isn't."]
        );
    }

    #[test]
    fn steps_list_their_times_and_reject_the_others_in_the_pickers_zone() {
        let picker = DateTimePicker::new(Post::PUBLISHED_AT)
            .label("Start")
            .timezone("Asia/Ho_Chi_Minh")
            .seconds()
            .minutes_step(15);
        let stepped = schema(DateTimePicker::new(Post::PUBLISHED_AT).hours_step(2).minutes_step(15));
        assert_eq!(
            (&stepped["hoursStep"], &stepped["minutesStep"]),
            (&json!(2), &json!(15))
        );
        assert_eq!(stepped["withoutSeconds"], json!(true));

        let form = Form::<Post>::new().components((picker,));
        for valid in ["2026-12-06T11:45:00Z", "2026-12-06T18:30:00+07:00"] {
            assert_eq!(
                errors(&form, json!({ "published_at": valid })),
                Vec::<String>::new(),
                "{valid}"
            );
        }
        assert_eq!(
            errors(&form, json!({ "published_at": "2026-12-06T11:40:00Z" })),
            ["The start field's minutes must be a multiple of 15."]
        );
        assert_eq!(
            errors(&form, json!({ "published_at": "2026-12-06" })),
            ["The start field must be a valid date."],
            "a date without a time is on no step"
        );
        assert_eq!(
            errors(&form, json!({ "published_at": "2026-12-06T11:45:30Z" })),
            ["The start field must be a time in whole minutes."]
        );

        let seconds = Form::<Post>::new().components((DateTimePicker::new(Post::REMIND_AT).seconds_step(10),));
        assert_eq!(
            errors(&seconds, json!({ "remind_at": "2026-12-06T10:00:20" })),
            Vec::<String>::new()
        );
        assert_eq!(errors(&seconds, json!({ "remind_at": "2026-12-06T10:00:25" })).len(), 1);
    }

    #[test]
    #[should_panic(expected = "the `published_at` picker's hours step is 24, which isn't from 1 to 23")]
    fn an_hours_step_is_less_than_a_day() {
        let _ = DateTimePicker::new(Post::PUBLISHED_AT).hours_step(24);
    }
}
