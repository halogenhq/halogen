package bind

import (
	"context"
	"time"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// Calendar is the layout that shows a list's records on the days that they
// take, from the column Start to the column End, "" for records without an
// end, whose moves write the two as their cells do.
type Calendar struct {
	Start, End string
	// Editable are the columns that a move and a resize write, by name, none
	// when the records keep their place.
	Editable map[string]Editable
	// Days is whether the columns hold dates, the end's the last day.
	Days bool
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
		query.Date = date.TodayIn(ctx, i18n.Timezone(ctx)).String()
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
	month := date.Date{Year: day.Year, Month: day.Month, Day: 1}
	switch view {
	case schema.CalendarViewWeek:
		return day.AddDays(-6), day.AddDays(7)
	case schema.CalendarViewDay:
		return day, day.AddDays(1)
	case schema.CalendarViewAgenda:
		return month, month.AddMonths(1)
	default:
		return month.AddDays(-7), month.AddMonths(1).AddDays(7)
	}
}

// On keeps q's records to those of the days that query's calendar shows: the
// ones that start on them, and the ones that started before and end later.
func (c *Calendar) On(ctx context.Context, q rows.Rows, query schema.TableQuery) rows.Rows {
	c.Shown(ctx, &query)
	day, err := date.Parse(query.Date)
	if err != nil {
		return q
	}
	first, last := CalendarDays(query.Calendar, day)
	var from, until any = first, last
	ends := ConstraintGe
	if !c.Days {
		zone := i18n.Timezone(ctx)
		from, until, ends = first.In(zone).UTC(), last.In(zone).UTC(), ConstraintGt
	}
	within := Constraint{Column: c.Start, Op: ConstraintGe, Values: []any{from}}
	if c.End != "" {
		within = Constraint{Op: ConstraintAny, Groups: [][]Constraint{{within}, {{Column: c.End, Op: ends, Values: []any{from}}}}}
	}

	return Constrain(ctx, q, []Constraint{{Column: c.Start, Op: ConstraintLt, Values: []any{until}}, within})
}

// IsBackwards reports whether a record that takes the time from start to end,
// two moments as the wire holds them, ends before it starts.
func (c *Calendar) IsBackwards(start, end string) bool {
	if c.Days {
		first, err := date.Parse(start)
		last, other := date.Parse(end)
		return err == nil && other == nil && last.Before(first)
	}
	first, err := time.Parse(time.RFC3339Nano, start)
	last, other := time.Parse(time.RFC3339Nano, end)

	return err == nil && other == nil && last.Before(first)
}

// Without returns the calendar for a user who doesn't see the columns that
// out reports, nil when they don't see when a record starts.
func (c *Calendar) Without(out func(name string) bool) *Calendar {
	switch {
	case c == nil || out(c.Start):
		return nil
	case c.End != "" && out(c.End):
		shown := *c
		// Without the end that it doesn't show, a move would leave it where it was.
		shown.End, shown.Editable = "", nil
		return &shown
	}

	return c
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
