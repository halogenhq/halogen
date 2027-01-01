package bind

import (
	"context"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// Calendar is the layout that shows a list's records on the days that they
// take.
type Calendar struct {
	Span
	View schema.CalendarView
	// Color, when set, gives each record its color, or "" for the calendar's
	// own, which the record's row carries under schema.LayoutColor.
	Color func(record any) schema.Color
}

// Shown sets what query's calendar shows where the query string doesn't say:
// its default view, and today in the panel's time zone.
func (c *Calendar) Shown(ctx context.Context, query *schema.TableQuery) {
	if query.Calendar == "" {
		query.Calendar = c.View
	}
	if query.Date == "" {
		query.Date = dayOf(ctx, "").String()
	}
}

// LayoutColor returns the color that the layout which query asks for gives
// record, a pointer to a struct of the model's type, or "" for the layout's own.
func (t *Table) LayoutColor(query schema.TableQuery, record any) schema.Color {
	if query.Layout != schema.ListLayoutCalendar || t.Calendar == nil || t.Calendar.Color == nil {
		return ""
	}

	return t.Calendar.Color(record)
}

// CalendarDays returns the days that view may show around day, whichever day
// a week starts on, and the day after them.
func CalendarDays(view schema.CalendarView, day date.Date) (from, until date.Date) {
	switch view {
	case schema.CalendarViewWeek:
		return weekAround(day)
	case schema.CalendarViewDay:
		return day, day.AddDays(1)
	case schema.CalendarViewAgenda:
		return monthOf(day)
	default:
		from, until = monthOf(day)
		return from.AddDays(-7), until.AddDays(7)
	}
}

// On keeps q's records to those of the days that query's calendar shows.
func (c *Calendar) On(ctx context.Context, q rows.Rows, query schema.TableQuery) rows.Rows {
	c.Shown(ctx, &query)
	from, until := CalendarDays(query.Calendar, dayOf(ctx, query.Date))

	return c.within(ctx, q, from, until)
}

// Without returns the calendar for a user who doesn't see the columns that
// out reports, nil when they don't see when a record starts.
func (c *Calendar) Without(out func(name string) bool) *Calendar {
	if c == nil {
		return nil
	}
	span, starts := c.without(out)
	if !starts {
		return nil
	}

	shown := *c
	shown.Span = span

	return &shown
}

// ShownCalendar is what Calendar.Without is to the calendar's schema.
func ShownCalendar(declared *schema.Calendar, out func(name string) bool) *schema.Calendar {
	if declared == nil || out(declared.Start) {
		return nil
	}
	shown := *declared
	if shown.End != "" && out(shown.End) {
		shown.End, shown.WithoutMoves = "", new(true)
	}
	if shown.Title != "" && out(shown.Title) {
		shown.Title = ""
	}

	return &shown
}
