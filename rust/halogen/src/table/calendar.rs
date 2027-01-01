use std::marker::PhantomData;

use laravel::time::ToSpan;
use laravel::time::civil::Date;

use super::span::{Span, day_of, month_of, today, week_around};
use super::{Constraint, Table, TableSpec};
use crate::model_column::{DateTime, ModelColumn};
use crate::resource::{ErasedRecord, RecordFn, TableQuery};
use crate::schema;
use crate::schema::Color;
use crate::schema::props::{CalendarView, ListLayout};

/// A layout that shows a table's records on the days that they take, by month, week, day or as an
/// agenda, which the list offers beside its rows at `?layout=calendar`. The list reads the records of
/// the days that it shows alone, under its search, filters and tab.
///
/// ```ignore
/// Table::new()
///     .columns((TextColumn::new(Meetup::title), TextColumn::new(Meetup::starts_at).date_time()))
///     .calendar(Calendar::new(Meetup::starts_at).end(Meetup::ends_at).title(Meetup::title))
/// ```
///
/// A timestamp shows in the panel's [time zone](crate::Panel::timezone), and a `civil::DateTime` at its
/// own wall time. A record that the user moves to another time writes its start, and its end by as
/// much, as the table's editable cells do, through the form's fields of the same names:
/// `PATCH {panel}/{resource}/{key}/columns/{start}` checks the policy's `update`, the fields' access and
/// rules and the record's version, and the record goes back when the write fails. A time that the user
/// selects opens the create page with the start and the end filled in.
pub struct Calendar<M, V> {
    spec: CalendarSpec,
    color: Option<RecordFn<Option<Color>>>,
    model: PhantomData<fn() -> (M, V)>,
}

impl<M, V> std::fmt::Debug for Calendar<M, V> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.spec.fmt(formatter)
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct CalendarSpec {
    pub(super) span: Span,
    view: Option<CalendarView>,
}

impl<M, V: DateTime> Calendar<M, V> {
    /// A calendar of the records from the moment that `start` holds, a column of dates, of wall times
    /// or of timestamps.
    pub fn new<C: ModelColumn<M, Value = V>>(start: C) -> Self {
        Self {
            spec: CalendarSpec {
                span: Span::starting_at::<M, C>(&start),
                view: None,
            },
            color: None,
            model: PhantomData,
        }
    }

    /// Shows each record until the moment that `end` holds, which the user also changes by resizing the
    /// record: the moment itself, or the last day for a column of dates.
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
        self.spec.span.end_at::<M, C>("calendar", &end);
        self
    }

    /// Names each record by `title`, in place of the resource's record title.
    pub fn title<C: ModelColumn<M>>(mut self, title: C) -> Self {
        self.spec.span.title = Some(title.name());
        self
    }

    /// Draws the records in `color`, in place of the panel's primary color.
    pub fn color(mut self, color: Color) -> Self {
        self.spec.span.color = Some(color);
        self
    }

    /// Draws each record in the color that `color` gives it, or in the calendar's own for `None`, as in
    /// `color_with(|meetup: &Meetup| meetup.kind.color())`. The list runs it on the server, for each
    /// record, and its rows keep their look. Nobody reads a color alone, so the title says what it does.
    pub fn color_with(mut self, color: impl Fn(&M) -> Option<Color> + Send + Sync + 'static) -> Self
    where
        M: 'static,
    {
        self.color = Some(RecordFn::new(color));
        self
    }

    /// Opens the calendar on `view`, in place of the month.
    pub fn default_view(mut self, view: CalendarView) -> Self {
        self.spec.view = Some(view);
        self
    }

    /// Keeps each record at its time, which only its edit page then changes.
    pub fn without_moves(mut self) -> Self {
        self.spec.span.without_moves = true;
        self
    }
}

impl<M: 'static> Table<M> {
    /// Offers a [`Calendar`] of the records beside the table's rows, which the user chooses from the
    /// View button.
    pub fn calendar<V>(mut self, calendar: Calendar<M, V>) -> Self {
        self.spec.calendar = Some(calendar.spec);
        self.spec.calendar_color = calendar.color;
        self
    }
}

impl CalendarSpec {
    pub(crate) fn columns(self) -> impl Iterator<Item = &'static str> {
        self.span.columns()
    }

    pub(super) fn is_movable(self) -> bool {
        self.span.written().next().is_some()
    }

    fn to_schema(self) -> schema::Calendar {
        schema::Calendar {
            start: self.span.start().to_owned(),
            end: self.span.end().map(str::to_owned),
            title: self.span.title.map(str::to_owned),
            color: self.span.color,
            default_view: self.view,
            without_moves: self.span.without_moves,
            without_time: self.span.moments().without_time(),
            without_timezone: self.span.moments().without_timezone(),
        }
    }

    /// What keeps the records of the days that `query`'s calendar shows.
    pub(crate) fn constraint(self, query: &TableQuery) -> Option<Constraint> {
        let view = query.calendar.or(self.view).unwrap_or_default();
        let (from, until) = shown_days(view, day_of(query.date.as_deref()))?;
        self.span.within(from, until)
    }
}

/// The days that `view` may show around `day`, whichever day a week starts on, and the day after them.
fn shown_days(view: CalendarView, day: Date) -> Option<(Date, Date)> {
    let (month, next) = month_of(day)?;
    Some(match view {
        CalendarView::Month => (month.checked_sub(7.days()).ok()?, next.checked_add(7.days()).ok()?),
        CalendarView::Week => week_around(day)?,
        CalendarView::Day => (day, day.tomorrow().ok()?),
        CalendarView::Agenda => (month, next),
    })
}

/// Sets what the calendar of `query` shows where the query string doesn't say: its default view, and
/// today in the panel's time zone.
pub(crate) fn shown(query: &mut TableQuery, calendar: &schema::Calendar) {
    query.calendar.get_or_insert(calendar.default_view.unwrap_or_default());
    query.date.get_or_insert_with(|| today().to_string());
}

impl TableSpec {
    /// The table's calendar, without what the user may not see of it: none when that is when a record
    /// starts.
    pub(crate) fn shown_calendar(&self) -> Option<CalendarSpec> {
        let calendar = self.calendar?;
        Some(CalendarSpec {
            span: calendar.span.shown_in(self)?,
            ..calendar
        })
    }

    /// The calendar that `query` lays the list out on.
    pub(crate) fn calendar_of(&self, query: &TableQuery) -> Option<CalendarSpec> {
        self.shown_calendar()
            .filter(|_| query.layout == Some(ListLayout::Calendar))
    }

    /// The color that the layout which `query` asks for gives `record`, in place of the layout's own.
    pub(crate) fn layout_color(&self, query: &TableQuery, record: &ErasedRecord<'_>) -> Option<Color> {
        self.calendar_of(query)?;
        self.calendar_color.as_ref()?.call(record)
    }

    pub(super) fn calendar_schema(&self) -> Option<schema::Calendar> {
        self.shown_calendar().map(CalendarSpec::to_schema)
    }

    pub(super) fn calendar_problems(&self, owner: &str) -> Vec<String> {
        if self.calendar.is_none() || !self.pagination_mode().is_cursor() {
            return Vec::new();
        }
        vec![format!(
            "{owner}'s calendar shows every record of its days at once: remove `cursor_paginate()` or \
             `infinite_scroll()`, or the calendar"
        )]
    }
}

#[cfg(test)]
mod tests {
    use laravel::time::civil::date;
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;
    use crate::table::{LazyStates, TextColumn};

    fn table<V>(calendar: Calendar<Post, V>) -> TableSpec {
        Table::<Post>::new()
            .columns((TextColumn::new(Post::TITLE),))
            .calendar(calendar)
            .spec
    }

    #[test]
    fn a_calendar_names_its_columns_and_what_they_hold() {
        let calendar = Calendar::new(Post::EXPIRES_ON)
            .title(Post::TITLE)
            .color(Color::Success)
            .default_view(CalendarView::Agenda)
            .without_moves();
        assert_eq!(
            serde_json::to_value(table(calendar).calendar_schema()).unwrap(),
            json!({
                "start": "expires_on",
                "title": "title",
                "color": "success",
                "defaultView": "agenda",
                "withoutMoves": true,
                "withoutTime": true,
            })
        );
        assert_eq!(
            serde_json::to_value(table(Calendar::new(Post::CREATED_AT)).calendar_schema()).unwrap(),
            json!({ "start": "created_at" })
        );
        assert_eq!(
            serde_json::to_value(table(Calendar::new(Post::REMIND_AT)).calendar_schema()).unwrap(),
            json!({ "start": "remind_at", "withoutTimezone": true })
        );
    }

    #[test]
    fn a_calendar_that_hides_its_end_keeps_the_records_in_place() {
        let mut table = table(Calendar::new(Post::PUBLISHED_AT).end(Post::CREATED_AT));
        table.withheld.push("created_at");
        assert_eq!(
            serde_json::to_value(table.calendar_schema()).unwrap(),
            json!({ "start": "published_at", "withoutMoves": true })
        );
        assert_eq!(table.shown_calendar().unwrap().span.written().count(), 0);
    }

    #[test]
    fn a_view_shows_the_days_around_its_date() {
        let day = date(2026, 12, 24);
        assert_eq!(
            shown_days(CalendarView::Month, day),
            Some((date(2026, 11, 24), date(2027, 1, 8)))
        );
        assert_eq!(
            shown_days(CalendarView::Week, day),
            Some((date(2026, 12, 18), date(2026, 12, 31)))
        );
        assert_eq!(
            shown_days(CalendarView::Day, day),
            Some((date(2026, 12, 24), date(2026, 12, 25)))
        );
        assert_eq!(
            shown_days(CalendarView::Agenda, day),
            Some((date(2026, 12, 1), date(2027, 1, 1)))
        );
    }

    #[test]
    fn a_calendar_keeps_the_records_of_its_days() {
        let table = table(Calendar::new(Post::CREATED_AT));
        let query = TableQuery::parse("layout=calendar&calendar=day&date=2026-12-24");
        let calendar = table.calendar_of(&query).unwrap();
        assert_eq!(
            calendar.constraint(&query),
            Some(Constraint::All(vec![
                Constraint::Lt("created_at", json!("2026-12-25T00:00:00Z")),
                Constraint::Gte("created_at", json!("2026-12-24T00:00:00Z")),
            ]))
        );
        assert!(table.calendar_of(&TableQuery::default()).is_none());
    }

    #[test]
    fn a_calendar_colors_a_record_and_the_rows_keep_their_look() {
        let table = table(
            Calendar::new(Post::CREATED_AT)
                .color(Color::Info)
                .color_with(|_: &Post| Some(Color::Danger)),
        );
        let record = ErasedRecord::new("posts", &Post);
        let on_calendar = TableQuery::parse("layout=calendar&date=2026-12-24");
        assert_eq!(table.layout_color(&on_calendar, &record), Some(Color::Danger));
        assert_eq!(table.layout_color(&TableQuery::default(), &record), None);
        assert!(table.computed_states(&record, LazyStates::Inline).is_empty());
    }

    #[test]
    #[should_panic(expected = "which hold moments of two kinds")]
    fn a_calendar_starts_and_ends_at_moments_of_one_kind() {
        let _ = Calendar::new(Post::CREATED_AT).end(Post::EXPIRES_ON);
    }
}
