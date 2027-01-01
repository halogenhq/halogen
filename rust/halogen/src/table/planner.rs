use std::fmt;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::time::civil::{Date, Time};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::board::{Lane, LaneColumn};
use super::columns::select_column::SelectColumn;
use super::filters::date_filter::End;
use super::span::{Span, day_of, month_of, today, week_around};
use super::{Constraint, Table, TableSpec, option_text};
use crate::form::FormValue;
use crate::model_column::{DateTime, HasKey, KeyOf, ModelColumn, Searchable};
use crate::resource::{BoxFuture, RecordFn, TableQuery};
use crate::schema;
use crate::schema::Color;
use crate::schema::props::{ListLayout, PlannerRow, PlannerView, UnavailableTime};

/// A layout that shows a table's records in a row for each related record, such as a room or a person,
/// over the hours of a day or the days of a week or a month, which the list offers beside its rows at
/// `?layout=planner`. The list reads the records of the days that it shows alone, under its search,
/// filters and tab.
///
/// ```ignore
/// Table::new()
///     .columns((TextColumn::new(Visit::reason), TextColumn::new(Visit::starts_at).date_time()))
///     .planner(
///         Planner::new(Visit::starts_at)
///             .end(Visit::ends_at)
///             .relationship(Visit::practitioner_id, Practitioner::name)
///             .hours(time(8, 0, 0, 0), time(18, 0, 0, 0)),
///     )
/// ```
///
/// A timestamp shows in the panel's [time zone](crate::Panel::timezone), and a `civil::DateTime` at its
/// own wall time. A record that the user moves writes its start, its end by as much and the key of its
/// row, as the table's editable cells do, through the form's fields of the same names:
/// `PATCH {panel}/{resource}/{key}/columns/{start}` checks the policy's `update`, the fields' access and
/// rules and the record's version, and the record goes back when the write fails. In a table with a
/// [`Board`](super::Board) by the same column, a move to another row asks its
/// [`can_move_with`](super::Board::can_move_with) too.
pub struct Planner<M, V, R = ()> {
    settings: Settings,
    color: Option<RecordFn<Option<Color>>>,
    rows: R,
    model: PhantomData<fn() -> (M, V)>,
}

impl<M, V, R> fmt::Debug for Planner<M, V, R> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Planner").finish_non_exhaustive()
    }
}

/// The rows of a [`Planner`], which [`Planner::relationship`] gives it: one for each record of `R`.
pub struct PlannerRows<R> {
    column: LaneColumn,
    unavailable: Option<Box<Unavailable>>,
    related: PhantomData<fn() -> R>,
}

impl<R> fmt::Debug for PlannerRows<R> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("PlannerRows").finish_non_exhaustive()
    }
}

// From the keys of the rows, and the first and the last moment that the planner shows.
type Unavailable = dyn Fn(Vec<Value>, Value, Value) -> BoxFuture<'static, Vec<(Value, Value, Value)>> + Send + Sync;

#[derive(Clone, Copy)]
struct Settings {
    span: Span,
    view: Option<PlannerView>,
    hours: Option<(Time, Time)>,
}

pub(crate) struct PlannerSpec {
    settings: Settings,
    color: Option<RecordFn<Option<Color>>>,
    rows: LaneColumn,
    unavailable: Option<Box<Unavailable>>,
}

/// A planner without what the user may not see of it.
pub(crate) struct ShownPlanner<'t> {
    spec: &'t PlannerSpec,
    settings: Settings,
}

impl<M, V: DateTime> Planner<M, V> {
    /// A planner of the records from the moment that `start` holds, a column of dates, of wall times or
    /// of timestamps. [`relationship`](Self::relationship) then gives it its rows.
    pub fn new<C: ModelColumn<M, Value = V>>(start: C) -> Self {
        Self {
            settings: Settings {
                span: Span::starting_at::<M, C>(&start),
                view: None,
                hours: None,
            },
            color: None,
            rows: (),
            model: PhantomData,
        }
    }

    /// Gives each record of a related model, `R`, a row: `key` is this model's foreign key column and
    /// `title` the related model's text column that names each row, as in
    /// `relationship(Visit::practitioner_id, Practitioner::name)`. A nullable column's planner starts with
    /// the records without one. The rows are the first [`OPTIONS_LIMIT`](crate::form::OPTIONS_LIMIT)
    /// records by title, unless [`options_limit`](Planner::options_limit) sets another number, of the
    /// related model's resource in the panel, in its query scope, for a user whom it allows to `view_any`.
    #[track_caller]
    pub fn relationship<K, T, R>(self, key: K, title: T) -> Planner<M, V, PlannerRows<R>>
    where
        K: ModelColumn<M>,
        K::Value: FormValue + KeyOf<R::Key>,
        T: ModelColumn<R>,
        T::Value: Searchable,
        R: HasKey,
    {
        Planner {
            settings: self.settings,
            color: self.color,
            rows: PlannerRows {
                column: LaneColumn::new(SelectColumn::<M, K::Value>::relationship(key, title)),
                unavailable: None,
                related: PhantomData,
            },
            model: PhantomData,
        }
    }
}

impl<M, V: DateTime, R> Planner<M, V, R> {
    /// Shows each record until the moment that `end` holds, which the user also changes by resizing the
    /// record: the moment itself, or the last day for a column of dates. A record without one takes an
    /// hour, or a day.
    ///
    /// # Panics
    ///
    /// When one of the two columns holds a date, a wall time or a timestamp and the other doesn't, so
    /// that the panel fails to boot.
    #[track_caller]
    pub fn end<C: ModelColumn<M>>(mut self, end: C) -> Self
    where
        C::Value: DateTime,
    {
        self.settings.span.end_at::<M, C>("planner", &end);
        self
    }

    /// Names each record by `title`, in place of the resource's record title.
    pub fn title<C: ModelColumn<M>>(mut self, title: C) -> Self {
        self.settings.span.title = Some(title.name());
        self
    }

    /// Draws the records in `color`, in place of the panel's primary color.
    pub fn color(mut self, color: Color) -> Self {
        self.settings.span.color = Some(color);
        self
    }

    /// Draws each record in the color that `color` gives it, or in the planner's own for `None`, as in
    /// `color_with(|visit: &Visit| visit.kind.color())`. The list runs it on the server, for each record,
    /// and its rows keep their look. Nobody reads a color alone, so the title says what it does.
    pub fn color_with(mut self, color: impl Fn(&M) -> Option<Color> + Send + Sync + 'static) -> Self
    where
        M: 'static,
    {
        self.color = Some(RecordFn::new(color));
        self
    }

    /// Opens the planner on `view`, in place of the day, or of the week for a column of dates.
    ///
    /// # Panics
    ///
    /// When `view` is the day and the planner starts at a column of dates, which have no hours, so that
    /// the panel fails to boot.
    #[track_caller]
    pub fn default_view(mut self, view: PlannerView) -> Self {
        assert!(
            view != PlannerView::Day || !V::WITHOUT_TIME,
            "the planner starts a record at `{}`, a column of dates, which have no hours for a day to show: open it on \
             the week or the month",
            self.settings.span.start(),
        );
        self.settings.view = Some(view);
        self
    }

    /// Shows the hours from `from` to `until` of a day, in place of all of them, as in
    /// `hours(time(8, 0, 0, 0), time(18, 0, 0, 0))`. Midnight ends the day. The day widens for a record
    /// outside them.
    ///
    /// # Panics
    ///
    /// When `until` isn't after `from`, or the planner starts at a column of dates, which have no hours, so
    /// that the panel fails to boot.
    #[track_caller]
    pub fn hours(mut self, from: Time, until: Time) -> Self {
        assert!(
            !V::WITHOUT_TIME,
            "the planner starts a record at `{}`, a column of dates, which have no hours: remove `hours(..)`",
            self.settings.span.start(),
        );
        assert!(
            until > from || until == Time::midnight(),
            "the planner's hours end at {until}, which isn't after {from}, when they start"
        );
        self.settings.hours = Some((from, until));
        self
    }

    /// Keeps each record at its time and in its row, which only its edit page then changes.
    pub fn without_moves(mut self) -> Self {
        self.settings.span.without_moves = true;
        self
    }
}

impl<M, V: DateTime, R: HasKey> Planner<M, V, PlannerRows<R>> {
    /// Shows a row for at most the first `limit` related records, rather than
    /// [`OPTIONS_LIMIT`](crate::form::OPTIONS_LIMIT).
    ///
    /// # Panics
    ///
    /// When `limit` is 0, so that the panel fails to boot.
    #[track_caller]
    pub fn options_limit(mut self, limit: u64) -> Self {
        if let Some(options) = self.rows.column.relationship_mut() {
            options.set_limit(limit);
        }
        self
    }

    /// Shades the time that a row isn't free, such as a person's leave or a room's repairs. `unavailable`
    /// runs once for each page, with the keys of its rows and the first and the last moment that the
    /// planner shows: the last day for a column of dates, and otherwise the moment that the period ends. It
    /// returns a row's key, a start and an end for each stretch. The shade refuses nothing, and
    /// [`user`](crate::user) tells who asks.
    ///
    /// ```ignore
    /// async fn on_leave(
    ///     people: Vec<i64>,
    ///     from: Timestamp,
    ///     until: Timestamp,
    /// ) -> laravel::Result<Vec<(i64, Timestamp, Timestamp)>> {
    ///     let leave = Leave::query()
    ///         .filter(Leave::practitioner_id.is_in(people))
    ///         .filter(Leave::starts_at.lt(until))
    ///         .filter(Leave::ends_at.gt(from))
    ///         .get()
    ///         .await?;
    ///     Ok(leave.iter().map(|leave| (leave.practitioner_id, leave.starts_at, leave.ends_at)).collect())
    /// }
    /// ```
    pub fn unavailable_with<F, Fut, I>(mut self, unavailable: F) -> Self
    where
        R::Key: Serialize + DeserializeOwned,
        F: Fn(Vec<R::Key>, V::Moment, V::Moment) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<I>> + Send + 'static,
        I: IntoIterator<Item = (R::Key, V::Moment, V::Moment)>,
    {
        self.rows.unavailable = Some(Box::new(move |rows, from, until| {
            let asked = || -> serde_json::Result<Fut> {
                let rows = rows.into_iter().map(serde_json::from_value).collect::<Result<_, _>>()?;
                let (from, until) = (serde_json::from_value(from)?, serde_json::from_value(until)?);
                Ok(unavailable(rows, from, until))
            };
            let asked = asked();
            Box::pin(async move {
                let stretches = asked?.await?.into_iter().map(|(row, start, end)| {
                    Ok((
                        serde_json::to_value(row)?,
                        serde_json::to_value(start)?,
                        serde_json::to_value(end)?,
                    ))
                });
                stretches.collect()
            })
        }));
        self
    }
}

impl<M: 'static> Table<M> {
    /// Offers a [`Planner`] of the records beside the table's rows, which the user chooses from the View
    /// button. One without a [`relationship`](Planner::relationship) has no rows, and doesn't compile.
    pub fn planner<V, R>(mut self, planner: Planner<M, V, PlannerRows<R>>) -> Self {
        self.spec.planner = Some(Arc::new(PlannerSpec {
            settings: planner.settings,
            color: planner.color,
            rows: planner.rows.column,
            unavailable: planner.rows.unavailable,
        }));
        self
    }
}

// What a planner shows, which a column of dates can't by the hour.
fn view_of(asked: Option<PlannerView>, set: Option<PlannerView>, without_time: bool) -> PlannerView {
    asked
        .filter(|view| !without_time || *view != PlannerView::Day)
        .or(set)
        .unwrap_or(if without_time {
            PlannerView::Week
        } else {
            PlannerView::Day
        })
}

/// The view that `planner` opens on.
pub(super) fn default_view(planner: &schema::Planner) -> PlannerView {
    view_of(None, planner.default_view, planner.without_time)
}

/// The days that `view` may show around `day`, whichever day a week starts on, and the day after them.
fn shown_days(view: PlannerView, day: Date) -> Option<(Date, Date)> {
    match view {
        PlannerView::Day => Some((day, day.tomorrow().ok()?)),
        PlannerView::Week => week_around(day),
        PlannerView::Month => month_of(day),
    }
}

/// Sets what the planner of `query` shows where the query string doesn't say, or asks for what it can't show: its
/// default view, and today in the panel's time zone.
pub(super) fn shown(query: &mut TableQuery, planner: &schema::Planner) {
    query.planner = Some(view_of(query.planner, planner.default_view, planner.without_time));
    query.date.get_or_insert_with(|| today().to_string());
}

impl PlannerSpec {
    pub(crate) fn span(&self) -> Span {
        self.settings.span
    }

    /// The column whose value is a record's row.
    pub(crate) fn rows(&self) -> &LaneColumn {
        &self.rows
    }
}

impl<'t> ShownPlanner<'t> {
    /// The color of each record that the planner gives one of its own.
    pub(super) fn record_color(&self) -> Option<&'t RecordFn<Option<Color>>> {
        self.spec.color.as_ref()
    }

    pub(crate) fn rows(&self) -> &LaneColumn {
        &self.spec.rows
    }

    pub(crate) fn columns(&self) -> impl Iterator<Item = &'static str> {
        self.settings
            .span
            .columns()
            .chain(std::iter::once(self.spec.rows.name()))
    }

    pub(super) fn is_movable(&self) -> bool {
        self.settings.span.written().next().is_some()
    }

    fn to_schema(&self) -> schema::Planner {
        let Settings { span, view, hours } = self.settings;
        schema::Planner {
            start: span.start().to_owned(),
            end: span.end().map(str::to_owned),
            row: self.spec.rows.name().to_owned(),
            title: span.title.map(str::to_owned),
            color: span.color,
            default_view: view,
            hours: hours.map(|(from, until)| schema::PlannerHours {
                from: from.strftime("%H:%M").to_string(),
                until: if until == Time::midnight() {
                    "24:00".to_owned()
                } else {
                    until.strftime("%H:%M").to_string()
                },
            }),
            without_moves: span.without_moves,
            without_time: span.moments().without_time(),
            without_timezone: span.moments().without_timezone(),
        }
    }

    fn shown_days(&self, query: &TableQuery) -> Option<(Date, Date)> {
        let without_time = self.settings.span.moments().without_time();
        shown_days(
            view_of(query.planner, self.settings.view, without_time),
            day_of(query.date.as_deref()),
        )
    }

    /// What keeps the records of the days that `query`'s planner shows.
    pub(crate) fn constraint(&self, query: &TableQuery) -> Option<Constraint> {
        let (from, until) = self.shown_days(query)?;
        self.settings.span.within(from, until)
    }

    /// The rows of `lanes`, with the time of `query`'s days that each isn't free.
    pub(crate) async fn read_rows(&self, lanes: Vec<Lane>, query: &TableQuery) -> laravel::Result<Vec<PlannerRow>> {
        let mut rows: Vec<PlannerRow> = lanes
            .into_iter()
            .map(|lane| PlannerRow {
                value: lane.value,
                label: lane.label,
                unavailable: Vec::new(),
            })
            .collect();
        let keys: Vec<Value> = rows
            .iter()
            .filter_map(|row| self.spec.rows.typed(row.value.as_deref()?))
            .collect();
        let Some(unavailable) = self.spec.unavailable.as_ref().filter(|_| !keys.is_empty()) else {
            return Ok(rows);
        };
        let moments = self.settings.span.moments();
        let period = self.shown_days(query).and_then(|(from, until)| {
            let until = if moments.without_time() {
                until.yesterday().ok()?
            } else {
                until
            };
            Some((moments.first(End::Day(from))?, moments.first(End::Day(until))?))
        });
        let Some((from, until)) = period else {
            return Ok(rows);
        };
        for (row, start, end) in unavailable(keys, from, until).await? {
            let key = option_text(&row);
            if let Some(row) = rows.iter_mut().find(|row| row.value.is_some() && row.value == key)
                && let (Value::String(start), Value::String(end)) = (start, end)
            {
                row.unavailable.push(UnavailableTime { start, end });
            }
        }
        Ok(rows)
    }
}

impl TableSpec {
    /// The table's planner, without what the user may not see of it: none when that is when a record starts or its row.
    pub(crate) fn shown_planner(&self) -> Option<ShownPlanner<'_>> {
        let spec = self.planner.as_deref()?;
        if self.is_withheld(spec.rows.name()) {
            return None;
        }
        Some(ShownPlanner {
            spec,
            settings: Settings {
                span: spec.settings.span.shown_in(self)?,
                ..spec.settings
            },
        })
    }

    /// The planner that `query` lays the list out on.
    pub(crate) fn planner_of(&self, query: &TableQuery) -> Option<ShownPlanner<'_>> {
        self.shown_planner()
            .filter(|_| query.layout == Some(ListLayout::Planner))
    }

    pub(super) fn planner_schema(&self) -> Option<schema::Planner> {
        self.shown_planner().map(|planner| planner.to_schema())
    }

    pub(super) fn planner_problems(&self, owner: &str) -> Vec<String> {
        let Some(planner) = &self.planner else {
            return Vec::new();
        };
        let mut problems = Vec::new();
        if self.pagination_mode().is_cursor() {
            problems.push(format!(
                "{owner}'s planner shows every record of its days at once: remove `cursor_paginate()` or \
                 `infinite_scroll()`, or the planner"
            ));
        }
        let span = planner.span();
        if let Some(calendar) = self.calendar.map(|calendar| calendar.span)
            && let (Some((start, ends)), Some((_, other))) = (calendar.of(span.start()), span.of(span.start()))
            && start == span.start()
            && ends != other
        {
            problems.push(format!(
                "{owner}'s calendar and planner both start a record at `{start}`, and end it at `{ends}` and at \
                 `{other}`: a move writes one end, so give both the same"
            ));
        }
        problems
    }
}

#[cfg(test)]
mod tests {
    use laravel::time::Timestamp;
    use laravel::time::civil::{date, time};
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::{Post, User};
    use crate::resource::ErasedRecord;
    use crate::table::{Calendar, TextColumn};

    fn table<V>(planner: Planner<Post, V, PlannerRows<User>>) -> TableSpec {
        Table::<Post>::new()
            .columns((TextColumn::new(Post::TITLE),))
            .planner(planner)
            .spec
    }

    fn lane(value: Option<&str>) -> Lane {
        Lane {
            value: value.map(str::to_owned),
            label: value.map(|value| format!("User {value}")),
        }
    }

    #[test]
    fn a_planner_names_its_columns_its_hours_and_what_they_hold() {
        let planner = Planner::new(Post::CREATED_AT)
            .title(Post::TITLE)
            .color(Color::Success)
            .default_view(PlannerView::Week)
            .hours(time(8, 0, 0, 0), time(0, 0, 0, 0))
            .without_moves()
            .relationship(Post::ID, User::NAME);
        assert_eq!(
            serde_json::to_value(table(planner).planner_schema()).unwrap(),
            json!({
                "start": "created_at",
                "row": "id",
                "title": "title",
                "color": "success",
                "defaultView": "week",
                "hours": { "from": "08:00", "until": "24:00" },
                "withoutMoves": true,
            })
        );
        let dates = Planner::new(Post::EXPIRES_ON).relationship(Post::ID, User::NAME);
        assert_eq!(
            serde_json::to_value(table(dates).planner_schema()).unwrap(),
            json!({ "start": "expires_on", "row": "id", "withoutTime": true })
        );
    }

    #[test]
    fn a_view_shows_the_days_around_its_date() {
        let day = date(2027, 1, 4);
        assert_eq!(shown_days(PlannerView::Day, day), Some((day, date(2027, 1, 5))));
        assert_eq!(
            shown_days(PlannerView::Week, day),
            Some((date(2026, 12, 29), date(2027, 1, 11)))
        );
        assert_eq!(
            shown_days(PlannerView::Month, day),
            Some((date(2027, 1, 1), date(2027, 2, 1)))
        );
    }

    #[test]
    fn a_planner_opens_on_the_day_and_one_of_dates_on_the_week() {
        let shows = |query: &str, planner: &schema::Planner| {
            let mut query = TableQuery::parse(&format!("{query}&date=2027-01-04"));
            shown(&mut query, planner);
            query.planner.unwrap()
        };
        let times = schema::Planner::default();
        let dates = schema::Planner {
            without_time: true,
            ..schema::Planner::default()
        };
        assert_eq!(shows("layout=planner", &times), PlannerView::Day);
        assert_eq!(shows("layout=planner&planner=month", &times), PlannerView::Month);
        assert_eq!(shows("layout=planner", &dates), PlannerView::Week);
        assert_eq!(shows("layout=planner&planner=day", &dates), PlannerView::Week);
    }

    #[test]
    fn a_planner_keeps_the_records_of_its_days() {
        let table = table(Planner::new(Post::CREATED_AT).relationship(Post::ID, User::NAME));
        let query = TableQuery::parse("layout=planner&date=2027-01-04");
        let planner = table.planner_of(&query).unwrap();
        assert_eq!(
            planner.constraint(&query),
            Some(Constraint::All(vec![
                Constraint::Lt("created_at", json!("2027-01-05T00:00:00Z")),
                Constraint::Gte("created_at", json!("2027-01-04T00:00:00Z")),
            ]))
        );
        assert!(table.planner_of(&TableQuery::default()).is_none());
    }

    #[test]
    fn a_planner_colors_a_record_and_the_rows_keep_their_look() {
        let table = table(
            Planner::new(Post::CREATED_AT)
                .color_with(|_: &Post| Some(Color::Danger))
                .relationship(Post::ID, User::NAME),
        );
        let record = ErasedRecord::new("posts", &Post);
        let on_planner = TableQuery::parse("layout=planner&date=2027-01-04");
        assert_eq!(table.layout_color(&on_planner, &record), Some(Color::Danger));
        for query in ["", "layout=calendar&date=2027-01-04"] {
            assert_eq!(table.layout_color(&TableQuery::parse(query), &record), None);
        }
    }

    #[tokio::test]
    async fn a_row_tells_when_it_isnt_free() {
        let planner = Planner::new(Post::CREATED_AT)
            .relationship(Post::ID, User::NAME)
            .unavailable_with(|rows: Vec<i64>, from: Timestamp, until: Timestamp| async move {
                assert_eq!(rows, [7, 9]);
                Ok([(7, from, until), (8, from, until)])
            });
        let table = table(planner);
        let query = TableQuery::parse("layout=planner&date=2027-01-04");
        let lanes = vec![lane(None), lane(Some("7")), lane(Some("9"))];
        let rows = table
            .planner_of(&query)
            .unwrap()
            .read_rows(lanes, &query)
            .await
            .unwrap();
        assert_eq!(
            serde_json::to_value(rows).unwrap(),
            json!([
                { "value": null },
                {
                    "value": "7",
                    "label": "User 7",
                    "unavailable": [{ "start": "2027-01-04T00:00:00Z", "end": "2027-01-05T00:00:00Z" }],
                },
                { "value": "9", "label": "User 9" },
            ])
        );
    }

    #[tokio::test]
    async fn a_planner_of_dates_asks_until_its_last_day() {
        let planner = Planner::new(Post::EXPIRES_ON)
            .relationship(Post::ID, User::NAME)
            .unavailable_with(|_: Vec<i64>, from: Date, until: Date| async move { Ok([(7, from, until)]) });
        let table = table(planner);
        let query = TableQuery::parse("layout=planner&planner=month&date=2027-01-04");
        let rows = table
            .planner_of(&query)
            .unwrap()
            .read_rows(vec![lane(Some("7"))], &query)
            .await
            .unwrap();
        assert_eq!(
            rows[0].unavailable,
            [UnavailableTime {
                start: "2027-01-01".into(),
                end: "2027-01-31".into(),
            }]
        );
    }

    #[test]
    #[should_panic(expected = "which have no hours for a day to show")]
    fn a_planner_of_dates_has_no_day() {
        let _ = Planner::new(Post::EXPIRES_ON).default_view(PlannerView::Day);
    }

    #[test]
    #[should_panic(expected = "which have no hours: remove")]
    fn a_planner_of_dates_has_no_hours() {
        let _ = Planner::new(Post::EXPIRES_ON).hours(time(8, 0, 0, 0), time(18, 0, 0, 0));
    }

    #[test]
    #[should_panic(expected = "which isn't after")]
    fn a_planners_hours_end_after_they_start() {
        let _ = Planner::new(Post::CREATED_AT).hours(time(18, 0, 0, 0), time(8, 0, 0, 0));
    }

    #[test]
    fn a_calendar_and_a_planner_that_move_one_start_move_one_end() {
        let spec = |end: bool| {
            let calendar = Calendar::new(Post::CREATED_AT);
            let calendar = if end {
                calendar.end(Post::PUBLISHED_AT)
            } else {
                calendar
            };
            Table::<Post>::new()
                .calendar(calendar)
                .planner(
                    Planner::new(Post::CREATED_AT)
                        .end(Post::CREATED_AT)
                        .relationship(Post::ID, User::NAME),
                )
                .spec
        };
        assert!(spec(false).planner_problems("Posts").is_empty());
        assert_eq!(spec(true).planner_problems("Posts").len(), 1);
    }
}
