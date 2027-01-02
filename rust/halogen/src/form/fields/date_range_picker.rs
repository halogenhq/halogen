use std::cmp::Ordering;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::time::tz::TimeZone;
use laravel::time::{Timestamp, Weekday, civil};
use laravel::validation::{self, InputValue, Message, Rule, RuleError, ValidationRule};

use super::date_time_picker::{BoundZone, Date, DateTimePicker, DateTimePickerSpec};
use crate::form::field::FieldAbility;
use crate::form::word;
use crate::form::{
    Expression, Field, FieldAccess, FormComponent, FormComponentSpec, FormValue, Lock, Operation, RuleKind,
};
use crate::i18n::Label;
use crate::model_column::{DateTime, Marker, ModelColumn};
use crate::schema::{self, ColumnSpan, Responsive, Visibility};

macro_rules! both {
    ($range:ident, $($call:tt)+) => {{
        let mut range = $range;
        range.spec.start = DateTimePicker::<M, S>::from_spec(range.spec.start).$($call)+.spec;
        range.spec.end = DateTimePicker::<M, E>::from_spec(range.spec.end).$($call)+.spec;
        range
    }};
}

/// A range of dates, or of dates and times, from a start to an end, that one calendar picks:
/// `DateRangePicker::new(start, end)` writes the two columns, each as a
/// [`DateTimePicker`] writes its own, and requires the end to be on or after the start.
///
/// The calendar picks the range's first day, then its last, and with a time, each end has a time
/// input of its own. The range is whole or empty: it writes both ends or, on two nullable columns,
/// neither, and a start that the model requires makes the range required. Its modifiers apply to both
/// ends, which take their labels from their columns unless [`start_label`](Self::start_label) and
/// [`end_label`](Self::end_label) set others.
///
/// ```ignore
/// DateRangePicker::new(Meetup::starts_at, Meetup::ends_at)
///     .label("When")
///     .timezone("Asia/Ho_Chi_Minh")
///     .minutes_step(15)
/// ```
pub struct DateRangePicker<M, S, E> {
    spec: DateRangePickerSpec,
    model: Marker<(M, S, E)>,
}

struct DateRangePickerSpec {
    label: Option<Label>,
    hidden_label: bool,
    helper_text: Option<Label>,
    column_span: Responsive<ColumnSpan>,
    column_start: Responsive<u8>,
    column_order: Responsive<i16>,
    start: DateTimePickerSpec,
    end: DateTimePickerSpec,
}

impl<M, S, E> std::fmt::Debug for DateRangePicker<M, S, E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DateRangePicker")
            .field("helper_text", &self.spec.helper_text)
            .finish_non_exhaustive()
    }
}

impl<M, S, E> DateRangePicker<M, S, E>
where
    S: DateTime + FormValue,
    E: DateTime + FormValue,
{
    /// A range that writes its first moment to `start` and its last to `end`, labelled from the
    /// start's column unless `label` sets another.
    ///
    /// # Panics
    ///
    /// When the columns hold different kinds of dates, such as an instant and a calendar date, so
    /// that the panel fails to boot.
    #[track_caller]
    pub fn new<CS, CE>(start: CS, end: CE) -> Self
    where
        CS: ModelColumn<M, Value = S>,
        CE: ModelColumn<M, Value = E>,
    {
        let (start, mut end) = (DateTimePicker::new(start).spec, DateTimePicker::new(end).spec);
        let (first, last) = (start.field.name(), end.field.name());
        assert!(
            S::WITHOUT_TIME == E::WITHOUT_TIME && S::WITHOUT_TIMEZONE == E::WITHOUT_TIMEZONE,
            "the `{first}` and `{last}` columns of a range hold different kinds of dates"
        );
        let rule = EndsFromStart {
            start: first,
            zone: Arc::clone(&end.zone),
        };
        end.field.rules_mut().add(RuleKind::AfterOrEqual, Rule::custom(rule));
        let mut range = DateRangePickerSpec {
            label: None,
            hidden_label: false,
            helper_text: None,
            column_span: Responsive::default(),
            column_start: Responsive::default(),
            column_order: Responsive::default(),
            start,
            end,
        };
        if <S as DateTime>::NULLABLE {
            for (end, other) in [(&mut range.start, last), (&mut range.end, first)] {
                end.field.rules_mut().add_keyed(
                    RuleKind::Required,
                    "validation.required_with",
                    Rule::required_with([other]),
                );
            }
        }
        let range = Self {
            spec: range,
            model: PhantomData,
        };
        if <S as DateTime>::NULLABLE {
            range
        } else {
            range.required()
        }
    }
}

impl<M, S, E> DateRangePicker<M, S, E> {
    /// Sets the label of the range, which names its inputs together.
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.spec.label = Some(label.into());
        self
    }

    /// Hides the label of the range from sight, where its ends say enough. Screen readers still read it out.
    pub fn hidden_label(mut self) -> Self {
        self.spec.hidden_label = true;
        self
    }

    /// Labels the range's first end, in place of its column's name.
    pub fn start_label(mut self, label: impl Into<Label>) -> Self {
        self.spec.start.field.set_label(label.into());
        self
    }

    /// Labels the range's last end, as [`start_label`](Self::start_label) labels its first.
    pub fn end_label(mut self, label: impl Into<Label>) -> Self {
        self.spec.end.field.set_label(label.into());
        self
    }

    /// Shows a hint below the range's inputs.
    pub fn helper_text(mut self, text: impl Into<Label>) -> Self {
        self.spec.helper_text = Some(text.into());
        self
    }

    /// Requires both ends on both pages.
    pub fn required(self) -> Self {
        both!(self, required())
    }

    /// Requires both ends while `expression` holds, both in the browser and on the server.
    pub fn required_when(self, expression: Expression<M>) -> Self {
        both!(self, required_when(expression.clone()))
    }

    /// Shows the range disabled on every page, where it submits neither end and the server neither
    /// validates nor writes them.
    pub fn disabled(self) -> Self {
        both!(self, disabled())
    }

    /// Disables the range while `expression` holds, so that it submits neither end.
    pub fn disabled_when(self, expression: Expression<M>) -> Self {
        both!(self, disabled_when(expression.clone()))
    }

    /// Picks dates only, as [`DateTimePicker::without_time`] does for each end.
    pub fn without_time(self) -> Self {
        both!(self, without_time())
    }

    /// Picks hours and minutes only.
    pub fn without_seconds(self) -> Self {
        both!(self, without_seconds())
    }

    /// Picks the seconds too, even when the panel's [`FormDefaults`](crate::form::FormDefaults)
    /// leave them out.
    pub fn seconds(self) -> Self {
        both!(self, seconds())
    }

    /// Shows the instants in the IANA time zone `zone`, as [`DateTimePicker::timezone`] does.
    ///
    /// # Panics
    ///
    /// As [`DateTimePicker::timezone`] does, so that the panel fails to boot.
    #[track_caller]
    pub fn timezone(self, zone: &str) -> Self {
        both!(self, timezone(zone))
    }

    /// Rejects dates before `date` at either end.
    pub fn min_date(self, date: civil::Date) -> Self {
        both!(self, min_date(date))
    }

    /// Rejects dates after `date` at either end.
    pub fn max_date(self, date: civil::Date) -> Self {
        both!(self, max_date(date))
    }

    /// Requires a start after `date`, as [`DateTimePicker::after_date`] does.
    pub fn after_date(mut self, date: Date) -> Self {
        self.spec.start = DateTimePicker::<M, S>::from_spec(self.spec.start).after_date(date).spec;
        self
    }

    /// Requires an end before `date`, as [`DateTimePicker::before_date`] does.
    pub fn before_date(mut self, date: Date) -> Self {
        self.spec.end = DateTimePicker::<M, E>::from_spec(self.spec.end).before_date(date).spec;
        self
    }

    /// Rejects `dates` at either end, which the calendar won't pick, as
    /// [`DateTimePicker::disabled_dates`] does.
    pub fn disabled_dates(self, dates: impl IntoIterator<Item = civil::Date>) -> Self {
        let dates: Vec<_> = dates.into_iter().collect();
        both!(self, disabled_dates(dates.iter().copied()))
    }

    /// Starts the calendar's weeks on `day`.
    pub fn first_day_of_week(self, day: Weekday) -> Self {
        both!(self, first_day_of_week(day))
    }

    /// Lets each end's minute be a multiple of `step` only, as [`DateTimePicker::minutes_step`]
    /// does.
    ///
    /// # Panics
    ///
    /// When `step` isn't from 1 to 59, so that the panel fails to boot.
    #[track_caller]
    pub fn minutes_step(self, step: u8) -> Self {
        both!(self, minutes_step(step))
    }

    /// Sets how many of its grid's columns the range spans: a number at every container size,
    /// or [`Responsive`] of numbers or `ColumnSpan`s.
    pub fn column_span(mut self, span: impl Into<Responsive<ColumnSpan>>) -> Self {
        self.spec.column_span = span.into();
        self
    }

    /// Spans every column of its grid, on every screen.
    pub fn column_span_full(mut self) -> Self {
        self.spec.column_span = Responsive::all(ColumnSpan::Full);
        self
    }

    /// Starts the range at a column of its grid.
    pub fn column_start(mut self, start: impl Into<Responsive<u8>>) -> Self {
        self.spec.column_start = start.into().map(|n| n.max(1));
        self
    }

    /// Places it in its grid's order at every size, before the components without one below zero and
    /// after them above it, or at each size of a [`Responsive`](crate::schema::Responsive), as in
    /// `column_order(Responsive::new(-1).from(ContainerSize::Xl2, 0))`.
    pub fn column_order(mut self, order: impl Into<Responsive<i16>>) -> Self {
        self.spec.column_order = order.into();
        self
    }

    /// Hides the range, and both its ends, on the create, edit or View page.
    pub fn hidden_on(self, operation: Operation) -> Self {
        self.hide(Visibility {
            hidden_on: vec![operation],
            ..Visibility::default()
        })
    }

    /// Shows the range on `operation`'s page only, or with more calls, on their pages only.
    pub fn visible_on(self, operation: Operation) -> Self {
        both!(self, visible_on(operation))
    }

    /// Shows the range only to the users that `ability` allows, a `#[policy]` method without a record
    /// such as `MeetupPolicy::plan`. For any other user, the pages leave it and both its values out,
    /// and the server neither validates nor writes them.
    pub fn visible_for<U, Mk>(self, ability: impl crate::IntoAbility<U, (), Mk>) -> Self
    where
        U: Send + Sync + 'static,
    {
        let ability = FieldAbility::new(ability);
        self.each(|field| field.set_visible_to(ability.clone()))
    }

    /// Lets only the users that `ability` allows change the range, as
    /// [`visible_for`](Self::visible_for) lets them see it. Any other user sees it read-only.
    pub fn editable_for<U, Mk>(self, ability: impl crate::IntoAbility<U, (), Mk>) -> Self
    where
        U: Send + Sync + 'static,
    {
        let ability = FieldAbility::new(ability);
        self.each(|field| field.set_editable_by(ability.clone()))
    }

    /// Shows the range only while `expression` holds over the form's live values. A range it hides
    /// submits neither end.
    pub fn visible_when(self, expression: Expression<M>) -> Self {
        self.hide(Visibility {
            visible_when: Some(expression.into()),
            ..Visibility::default()
        })
    }

    /// Hides the range while `expression` holds, as [`visible_when`](Self::visible_when) shows it.
    pub fn hidden_when(self, expression: Expression<M>) -> Self {
        self.hide(Visibility {
            hidden_when: Some(expression.into()),
            ..Visibility::default()
        })
    }

    fn each(mut self, set: impl Fn(&mut Field)) -> Self {
        set(&mut self.spec.start.field);
        set(&mut self.spec.end.field);
        self
    }

    fn hide(self, layout: Visibility) -> Self {
        self.each(|field| field.hide_with(&layout))
    }
}

impl DateRangePickerSpec {
    fn to_builtin(&self, start: schema::Component, end: schema::Component) -> schema::DateRangePicker {
        schema::DateRangePicker {
            label: self
                .label
                .as_ref()
                .map_or_else(|| self.start.field.label(), Label::text),
            hidden_label: self.hidden_label,
            helper_text: self.helper_text.as_ref().map(Label::text),
            column_span: self.column_span,
            column_start: self.column_start,
            column_order: self.column_order,
            visibility: self.start.field.visibility(),
            children: vec![start, end],
        }
    }
}

impl<M: 'static, S: 'static, E: 'static> FormComponent<M> for DateRangePicker<M, S, E> {
    fn into_spec(self: Box<Self>) -> Box<dyn FormComponentSpec> {
        Box::new(self.spec)
    }
}

impl FormComponentSpec for DateRangePickerSpec {
    fn to_schema(&self) -> schema::Component {
        let (start, end) = (self.start.to_builtin().into(), self.end.to_builtin().into());
        self.to_builtin(start, end).into()
    }

    // The range shows only while the user sees both its ends.
    fn to_schema_for(&self, access: &FieldAccess) -> Option<schema::Component> {
        let start = self.start.to_schema_for(access)?;
        let end = self.end.to_schema_for(access)?;
        Some(self.to_builtin(start, end).into())
    }

    fn fields(&self) -> Vec<&Field> {
        vec![&self.start.field, &self.end.field]
    }

    fn hide_with(&mut self, layout: &Visibility) {
        self.start.field.hide_with(layout);
        self.end.field.hide_with(layout);
    }

    fn lock_with(&mut self, layout: &Lock) {
        self.start.field.lock_with(layout);
        self.end.field.lock_with(layout);
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::form) enum Moment {
    Instant(Timestamp),
    WallTime(civil::DateTime),
    Day(civil::Date),
}

impl Moment {
    pub(in crate::form) fn of(text: &str) -> Option<Self> {
        text.parse()
            .map(Self::Instant)
            .or_else(|_| text.parse().map(Self::WallTime))
            .or_else(|_| text.parse().map(Self::Day))
            .ok()
    }

    fn compare(self, other: Self) -> Option<Ordering> {
        match (self, other) {
            (Self::Instant(one), Self::Instant(other)) => Some(one.cmp(&other)),
            (Self::WallTime(one), Self::WallTime(other)) => Some(one.cmp(&other)),
            (Self::Day(one), Self::Day(other)) => Some(one.cmp(&other)),
            _ => None,
        }
    }

    /// What a rule compares: the midnight of the day that a picker without a time shows, or else the moment, in UTC.
    pub(in crate::form) fn compared(self, is_day: bool) -> civil::DateTime {
        let at = match self {
            Self::Instant(at) => at.to_zoned_datetime(TimeZone::UTC).datetime(),
            Self::WallTime(at) => at,
            Self::Day(day) => day.to_datetime(civil::Time::midnight()),
        };
        if is_day {
            at.date().to_datetime(civil::Time::midnight())
        } else {
            at
        }
    }
}

// An end or a start that is no date is left for its own field to reject, so that a start that isn't one names only the
// start.
#[derive(Debug, Clone)]
struct EndsFromStart {
    start: &'static str,
    zone: Arc<BoundZone>,
}

impl ValidationRule for EndsFromStart {
    async fn validate(&self, field: &validation::Field<'_>) -> Result<(), RuleError> {
        let moment = |value: Option<&InputValue>| value?.as_str().and_then(Moment::of);
        let (Some(end), Some(start)) = (moment(field.value), moment(field.get(self.start))) else {
            return Ok(());
        };
        let order = if self.zone.is_date_only() {
            Some(end.compared(true).cmp(&start.compared(true)))
        } else {
            end.compare(start)
        };
        match order {
            Some(Ordering::Less) => Err(field.reject(
                Message::new(word("validation.after_or_equal").await).with("date", field.other_label(self.start)),
            )),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use laravel::Application;
    use laravel::validation::ValidationError;
    use serde_json::{Value, json};

    use super::*;
    use crate::form::{Form, field};
    use crate::model_column::fixtures::Post;
    use crate::ready::ready;

    fn errors(form: &Form<Post>, input: Value) -> Vec<String> {
        let Value::Object(input) = input else { unreachable!() };
        let rules = form
            .spec
            .rules(Operation::Edit, |_| -> Rule { unreachable!("no field is unique") });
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

    fn schema<S, E>(range: &DateRangePicker<Post, S, E>) -> Value {
        serde_json::to_value(range.spec.to_schema()).unwrap()
    }

    #[test]
    fn a_range_holds_a_picker_for_each_end() {
        let range = DateRangePicker::new(Post::PUBLISHED_AT, Post::CREATED_AT).minutes_step(15);
        let picked = schema(&range);
        assert_eq!(
            (&picked["component"], &picked["label"]),
            (&json!("DateRangePicker"), &json!("Published at"))
        );
        let [start, end] = [&picked["children"][0], &picked["children"][1]];
        assert_eq!(
            (&start["name"], &end["name"]),
            (&json!("published_at"), &json!("created_at"))
        );
        assert_eq!((&start["minutesStep"], &end["minutesStep"]), (&json!(15), &json!(15)));
        assert_eq!(range.spec.fields().len(), 2);
        let labelled = DateRangePicker::new(Post::PUBLISHED_AT, Post::CREATED_AT).label("Run");
        assert_eq!(schema(&labelled)["label"], json!("Run"));
    }

    #[test]
    fn a_ranges_conditions_reach_both_ends() {
        let range = DateRangePicker::new(Post::PUBLISHED_AT, Post::CREATED_AT)
            .visible_on(Operation::Edit)
            .required_when(field(Post::TITLE).filled())
            .disabled_when(field(Post::PUBLISHED).is_true());
        let picked = schema(&range);
        assert_eq!(picked["hiddenOn"], json!(["create", "view"]));
        for end in picked["children"].as_array().unwrap() {
            assert_eq!(end["hiddenOn"], json!(["create", "view"]));
            assert_eq!(end["requiredWhen"], json!({ "op": "filled", "field": "title" }));
            assert_eq!(end["disabledWhen"], json!({ "op": "isTrue", "field": "published" }));
        }
        let disabled = schema(&DateRangePicker::new(Post::PUBLISHED_AT, Post::CREATED_AT).disabled());
        assert_eq!(disabled["children"][0]["disabled"], json!(true));
        assert_eq!(disabled["children"][1]["disabled"], json!(true));
    }

    #[test]
    fn a_range_is_seen_and_changed_by_the_users_that_its_abilities_allow() {
        let range = || DateRangePicker::new(Post::PUBLISHED_AT, Post::CREATED_AT);
        let form = Form::<Post>::new().components((range().visible_for(|admin: &bool| *admin),));
        let access = ready(form.spec.access(&false)).unwrap();
        assert!(access.is_hidden("published_at") && access.is_hidden("created_at"));
        assert_eq!(
            serde_json::to_value(form.spec.to_schema_for(&access)).unwrap()["components"],
            json!([])
        );
        let form = Form::<Post>::new().components((range().editable_for(|admin: &bool| *admin),));
        let access = ready(form.spec.access(&false)).unwrap();
        assert!(access.is_read_only("published_at") && access.is_read_only("created_at"));
    }

    fn application() -> Application {
        Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .create()
    }

    // `laravel::now()` needs the application.
    #[laravel::test(app = application)]
    async fn a_range_ends_before_a_date(_app: Application) {
        let range = DateRangePicker::new(Post::PUBLISHED_AT, Post::PUBLISHED_UNTIL);
        let form = Form::<Post>::new().components((range.before_date(Date::Today),));
        let run = |end: &str| json!({ "published_at": "2001-12-06T10:00:00Z", "published_until": end });
        assert_eq!(errors(&form, run("2001-12-09T10:00:00Z")), Vec::<String>::new());
        assert_eq!(errors(&form, run("2999-12-10T10:00:00Z")).len(), 1);
    }

    #[test]
    fn each_end_takes_a_label_of_its_own() {
        let range = DateRangePicker::new(Post::PUBLISHED_AT, Post::CREATED_AT)
            .label("Days")
            .start_label("From")
            .end_label("To");
        let picked = schema(&range);
        assert_eq!(picked["label"], json!("Days"));
        assert_eq!(
            (&picked["children"][0]["label"], &picked["children"][1]["label"]),
            (&json!("From"), &json!("To"))
        );
        let unlabelled = schema(&DateRangePicker::new(Post::PUBLISHED_AT, Post::CREATED_AT));
        assert_eq!(
            unlabelled["children"][1]["label"],
            json!("Created at"),
            "an end is named after its column"
        );
    }

    #[test]
    fn a_range_ends_on_or_after_its_start_and_is_whole_or_empty() {
        let form = Form::<Post>::new().components((DateRangePicker::new(Post::PUBLISHED_AT, Post::PUBLISHED_UNTIL),));
        let start = "2026-12-06T10:00:00Z";
        assert_eq!(
            errors(&form, json!({ "published_at": start, "published_until": start })),
            Vec::<String>::new()
        );
        assert_eq!(
            errors(&form, json!({ "published_at": null, "published_until": null })),
            Vec::<String>::new()
        );
        assert_eq!(
            errors(
                &form,
                json!({ "published_at": start, "published_until": "2026-12-06T09:59:00Z" })
            ),
            ["The published until field must be a date after or equal to published at."]
        );
        assert_eq!(
            errors(&form, json!({ "published_at": start, "published_until": null })),
            ["The published until field is required when published at is present."]
        );
    }

    #[test]
    fn a_range_without_a_time_compares_its_days_whatever_the_time_behind_either() {
        let form = Form::<Post>::new()
            .components((DateRangePicker::new(Post::PUBLISHED_AT, Post::PUBLISHED_UNTIL).without_time(),));
        // The user picks the end alone, and the form writes it as its midnight.
        let picked = |day: &str| {
            let input = json!({ "published_at": "2026-12-06T10:00:00Z", "published_until": day });
            let Value::Object(input) = input else { unreachable!() };
            Value::Object(form.spec.dehydrate(Operation::Edit, input, None).unwrap())
        };
        assert_eq!(errors(&form, picked("2026-12-06")), Vec::<String>::new());
        assert_eq!(
            errors(&form, picked("2026-12-05")),
            ["The published until field must be a date after or equal to published at."]
        );
    }

    #[test]
    #[should_panic(expected = "the `published_at` and `expires_on` columns of a range hold different kinds of dates")]
    fn both_ends_hold_one_kind_of_date() {
        let _ = DateRangePicker::new(Post::PUBLISHED_AT, Post::EXPIRES_ON);
    }
}
