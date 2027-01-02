use laravel::time::civil::{self, Date};
use laravel::time::{Timestamp, ToSpan};

use super::filters::date_filter::{End, Moments};
use super::planner::PlannerSpec;
use super::{Constraint, TableSpec};
use crate::i18n;
use crate::model_column::{DateTime, ModelColumn};
use crate::resource::{ErasedRecord, TableQuery};
use crate::schema::Color;
use crate::schema::props::ListLayout;

/// The columns that place a record in time on a calendar or a planner, and how it shows there.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Span {
    start: &'static str,
    end: Option<&'static str>,
    pub(super) title: Option<&'static str>,
    pub(super) color: Option<Color>,
    pub(super) without_moves: bool,
    moments: Moments,
}

impl Span {
    pub(super) fn starting_at<M, C: ModelColumn<M>>(start: &C) -> Self
    where
        C::Value: DateTime,
    {
        Self {
            start: start.name(),
            end: None,
            title: None,
            color: None,
            without_moves: false,
            moments: Moments::of::<C::Value>(),
        }
    }

    #[track_caller]
    pub(super) fn end_at<M, C: ModelColumn<M>>(&mut self, layout: &str, end: &C)
    where
        C::Value: DateTime,
    {
        assert!(
            Moments::of::<C::Value>() == self.moments,
            "the {layout} starts a record at `{}` and ends it at `{}`, which hold moments of two kinds: give it two \
             columns of dates, of wall times or of timestamps",
            self.start,
            end.name(),
        );
        self.end = Some(end.name());
    }

    pub(super) fn start(self) -> &'static str {
        self.start
    }

    pub(super) fn end(self) -> Option<&'static str> {
        self.end
    }

    pub(super) fn moments(self) -> Moments {
        self.moments
    }

    pub(super) fn columns(self) -> impl Iterator<Item = &'static str> {
        [Some(self.start), self.end, self.title].into_iter().flatten()
    }

    /// The columns that a move and a resize write.
    pub(super) fn written(self) -> impl Iterator<Item = &'static str> {
        [Some(self.start), self.end]
            .into_iter()
            .flatten()
            .filter(move |_| !self.without_moves)
    }

    /// The columns of the start and the end, when a move or a resize writes `column`.
    pub(super) fn of(self, column: &str) -> Option<(&'static str, &'static str)> {
        let end = self.end?;
        self.written()
            .any(|written| written == column)
            .then_some((self.start, end))
    }

    /// What keeps the records of the days from `from` to the one before `until`: the ones that start on them, and the
    /// ones that started before and end later.
    pub(super) fn within(self, from: Date, until: Date) -> Option<Constraint> {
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

    /// The span without what the user of `table` may not see of it: none when that is when a record starts.
    pub(super) fn shown_in(self, table: &TableSpec) -> Option<Self> {
        let is_shown = |name: &&'static str| !table.is_withheld(name);
        let end = self.end.filter(is_shown);
        is_shown(&self.start).then(|| Self {
            end,
            title: self.title.filter(is_shown),
            // Without the end that it doesn't show, a move would leave it where it was.
            without_moves: self.without_moves || end != self.end,
            ..self
        })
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

pub(super) fn today() -> Date {
    laravel::now().with_time_zone(i18n::timezone()).date()
}

/// The day that `date` names, or else today in the panel's time zone.
pub(super) fn day_of(date: Option<&str>) -> Date {
    date.and_then(|date| date.parse().ok()).unwrap_or_else(today)
}

/// The days of the week around `day`, whichever day a week starts on, and the day after them.
pub(super) fn week_around(day: Date) -> Option<(Date, Date)> {
    Some((day.checked_sub(6.days()).ok()?, day.checked_add(7.days()).ok()?))
}

/// The first day of `day`'s month, and the first of the next one.
pub(super) fn month_of(day: Date) -> Option<(Date, Date)> {
    let month = day.first_of_month();
    Some((month, month.checked_add(1.month()).ok()?))
}

impl TableSpec {
    /// The columns of the start and the end, when a move or a resize on the calendar or the planner writes `column`.
    pub(crate) fn span_of(&self, column: &str) -> Option<(&'static str, &'static str)> {
        let calendar = self.calendar.map(|calendar| calendar.span);
        let planner = self.planner.as_deref().map(PlannerSpec::span);
        calendar.into_iter().chain(planner).find_map(|span| span.of(column))
    }

    /// The color that the layout which `query` asks for gives `record`, in place of the layout's own.
    pub(crate) fn layout_color(&self, query: &TableQuery, record: &ErasedRecord<'_>) -> Option<Color> {
        let color = match query.layout? {
            ListLayout::Calendar => self.shown_calendar().and(self.calendar_color.as_ref()),
            ListLayout::Planner => self.shown_planner().and_then(|planner| planner.record_color()),
            ListLayout::Board => None,
        };
        color?.call(record)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_ends_no_earlier_than_it_starts() {
        assert!(is_backwards("2026-12-24T11:00:00Z", "2026-12-24T17:30:00+07:00"));
        assert!(!is_backwards("2026-12-24T11:00:00Z", "2026-12-24T18:00:00+07:00"));
        assert!(is_backwards("2026-12-24T11:00:00", "2026-12-24T10:00:00"));
        assert!(is_backwards("2026-12-24", "2026-12-23"));
        assert!(!is_backwards("2026-12-24", "someday"));
    }
}
