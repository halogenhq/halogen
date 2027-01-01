use std::marker::PhantomData;

use laravel::time::civil::{self, Date};
use laravel::time::{Timestamp, ToSpan};

use super::filters::date_filter::{End, Moments};
use super::{Constraint, Table, TableSpec};
use crate::i18n;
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
    start: &'static str,
    end: Option<&'static str>,
    title: Option<&'static str>,
    color: Option<Color>,
    view: Option<CalendarView>,
    without_moves: bool,
    moments: Moments,
}

impl<M, V: DateTime> Calendar<M, V> {
    /// A calendar of the records from the moment that `start` holds, a column of dates, of wall times
    /// or of timestamps.
    pub fn new<C: ModelColumn<M, Value = V>>(start: C) -> Self {
        Self {
            spec: CalendarSpec {
                start: start.name(),
                end: None,
                title: None,
                color: None,
                view: None,
                without_moves: false,
                moments: Moments::of::<V>(),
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
        assert!(
            Moments::of::<C::Value>() == self.spec.moments,
            "the calendar starts a record at `{}` and ends it at `{}`, which hold moments of two kinds: give it two \
             columns of dates, of wall times or of timestamps",
            self.spec.start,
            end.name(),
        );
        self.spec.end = Some(end.name());
        self
    }

    /// Names each record by `title`, in place of the resource's record title.
    pub fn title<C: ModelColumn<M>>(mut self, title: C) -> Self {
        self.spec.title = Some(title.name());
        self
    }

    /// Draws the records in `color`, in place of the panel's primary color.
    pub fn color(mut self, color: Color) -> Self {
        self.spec.color = Some(color);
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
        self.spec.without_moves = true;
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
        [Some(self.start), self.end, self.title].into_iter().flatten()
    }

    /// The columns that a move and a resize write.
    pub(crate) fn written(self) -> impl Iterator<Item = &'static str> {
        [Some(self.start), self.end]
            .into_iter()
            .flatten()
            .filter(move |_| !self.without_moves)
    }

    /// The columns of the start and the end, when a move or a resize writes `column`.
    pub(crate) fn span_of(self, column: &str) -> Option<(&'static str, &'static str)> {
        let end = self.end?;
        self.written()
            .any(|written| written == column)
            .then_some((self.start, end))
    }

    fn to_schema(self) -> schema::Calendar {
        schema::Calendar {
            start: self.start.to_owned(),
            end: self.end.map(str::to_owned),
            title: self.title.map(str::to_owned),
            color: self.color,
            default_view: self.view,
            without_moves: self.without_moves,
            without_time: self.moments.without_time(),
            without_timezone: self.moments.without_timezone(),
        }
    }

    /// What keeps the records of the days that `query`'s calendar shows: the ones that start on them,
    /// and the ones that started before and end later.
    pub(crate) fn constraint(self, query: &TableQuery) -> Option<Constraint> {
        let view = query.calendar.or(self.view).unwrap_or_default();
        let day = query.date.as_deref().and_then(|date| date.parse().ok());
        let (from, until) = shown_days(view, day.unwrap_or_else(today))?;
        let from = self.moments.first(End::Day(from))?;
        let until = self.moments.first(End::Day(until))?;
        let starts = Constraint::Gte(self.start, from.clone());
        let within = match self.end {
            Some(end) if self.moments.without_time() => Constraint::Any(vec![starts, Constraint::Gte(end, from)]),
            Some(end) => Constraint::Any(vec![starts, Constraint::Gt(end, from)]),
            None => starts,
        };
        Some(Constraint::All(vec![Constraint::Lt(self.start, until), within]))
    }
}

/// Whether a record that takes the time from `start` to `end`, two moments as the wire holds them, ends before it
/// starts.
pub(crate) fn is_backwards(start: &str, end: &str) -> bool {
    fn moments<T: std::str::FromStr>(start: &str, end: &str) -> Option<(T, T)> {
        Some((start.parse().ok()?, end.parse().ok()?))
    }
    match moments::<Timestamp>(start, end) {
        Some((start, end)) => end < start,
        None => moments::<civil::DateTime>(start, end).is_some_and(|(start, end)| end < start),
    }
}

/// The days that `view` may show around `day`, whichever day a week starts on, and the day after them.
fn shown_days(view: CalendarView, day: Date) -> Option<(Date, Date)> {
    let month = day.first_of_month();
    let next = month.checked_add(1.month()).ok()?;
    Some(match view {
        CalendarView::Month => (month.checked_sub(7.days()).ok()?, next.checked_add(7.days()).ok()?),
        CalendarView::Week => (day.checked_sub(6.days()).ok()?, day.checked_add(7.days()).ok()?),
        CalendarView::Day => (day, day.tomorrow().ok()?),
        CalendarView::Agenda => (month, next),
    })
}

pub(super) fn today() -> Date {
    laravel::now().with_time_zone(i18n::timezone()).date()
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
        let calendar = self.calendar.filter(|calendar| !self.is_withheld(calendar.start))?;
        let is_shown = |name: &&'static str| !self.is_withheld(name);
        let end = calendar.end.filter(is_shown);
        Some(CalendarSpec {
            end,
            title: calendar.title.filter(is_shown),
            // Without the end that it doesn't show, a move would leave it where it was.
            without_moves: calendar.without_moves || end != calendar.end,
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
        assert_eq!(table.shown_calendar().unwrap().written().count(), 0);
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
    fn a_record_ends_no_earlier_than_it_starts() {
        assert!(is_backwards("2026-12-24T11:00:00Z", "2026-12-24T17:30:00+07:00"));
        assert!(!is_backwards("2026-12-24T11:00:00Z", "2026-12-24T18:00:00+07:00"));
        assert!(is_backwards("2026-12-24T11:00:00", "2026-12-24T10:00:00"));
        assert!(is_backwards("2026-12-24", "2026-12-23"));
        assert!(!is_backwards("2026-12-24", "someday"));
    }

    #[test]
    #[should_panic(expected = "which hold moments of two kinds")]
    fn a_calendar_starts_and_ends_at_moments_of_one_kind() {
        let _ = Calendar::new(Post::CREATED_AT).end(Post::EXPIRES_ON);
    }
}
