package bind

import (
	"context"
	"time"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// Span is the columns that place a record in time on a calendar or a planner, from the column Start to the column End, ""
// for records without an end, whose moves write the two as their cells do.
type Span struct {
	Start, End string
	// Editable are the columns that a move and a resize write, by name, none
	// when the records keep their place.
	Editable map[string]Editable
	// Days is whether the columns hold dates, the end's the last day.
	Days bool
	// Color, when set, gives each record its color, or "" for the layout's own,
	// which the record's row carries under schema.LayoutColor.
	Color func(record any) schema.Color
}

// The day that text names, or else today in the panel's time zone.
func dayOf(ctx context.Context, text string) date.Date {
	if day, err := date.Parse(text); err == nil {
		return day
	}

	return date.TodayIn(ctx, i18n.Timezone(ctx))
}

// The days of the week around day, whichever day a week starts on, and the day after them.
func weekAround(day date.Date) (from, until date.Date) {
	return day.AddDays(-6), day.AddDays(7)
}

// The first day of day's month, and the first of the next one.
func monthOf(day date.Date) (from, until date.Date) {
	month := date.Date{Year: day.Year, Month: day.Month, Day: 1}

	return month, month.AddMonths(1)
}

// Keeps q's records to those of the days from first to the one before last: the
// ones that start on them, and the ones that started before and end later.
func (s *Span) within(ctx context.Context, q rows.Rows, first, last date.Date) rows.Rows {
	var from, until any = first, last
	ends := ConstraintGe
	if !s.Days {
		zone := i18n.Timezone(ctx)
		from, until, ends = first.In(zone).UTC(), last.In(zone).UTC(), ConstraintGt
	}
	within := Constraint{Column: s.Start, Op: ConstraintGe, Values: []any{from}}
	if s.End != "" {
		within = Constraint{Op: ConstraintAny, Groups: [][]Constraint{{within}, {{Column: s.End, Op: ends, Values: []any{from}}}}}
	}

	return Constrain(ctx, q, []Constraint{{Column: s.Start, Op: ConstraintLt, Values: []any{until}}, within})
}

// IsBackwards reports whether a record that takes the time from start to end,
// two moments as the wire holds them, ends before it starts.
func (s *Span) IsBackwards(start, end string) bool {
	if s.Days {
		first, err := date.Parse(start)
		last, other := date.Parse(end)
		return err == nil && other == nil && last.Before(first)
	}
	first, err := time.Parse(time.RFC3339Nano, start)
	last, other := time.Parse(time.RFC3339Nano, end)

	return err == nil && other == nil && last.Before(first)
}

// The span for a user who doesn't see the columns that out reports, and whether they see when a record starts.
func (s Span) without(out func(name string) bool) (Span, bool) {
	if s.End != "" && out(s.End) {
		// Without the end that it doesn't show, a move would leave it where it was.
		s.End, s.Editable = "", nil
	}

	return s, !out(s.Start)
}

// Spans returns those of the table's calendar and its planner.
func (t *Table) Spans() []Span {
	var spans []Span
	if t.Calendar != nil {
		spans = append(spans, t.Calendar.Span)
	}
	if t.Planner != nil {
		spans = append(spans, t.Planner.Span)
	}

	return spans
}

// LayoutColor returns the color that the layout which query asks for gives
// record, a pointer to a struct of the model's type, or "" for the layout's own.
func (t *Table) LayoutColor(query schema.TableQuery, record any) schema.Color {
	var color func(record any) schema.Color
	switch {
	case query.Layout == schema.ListLayoutCalendar && t.Calendar != nil:
		color = t.Calendar.Color
	case query.Layout == schema.ListLayoutPlanner && t.Planner != nil:
		color = t.Planner.Color
	}
	if color == nil {
		return ""
	}

	return color(record)
}

// SpanOf returns the one with an end whose move or resize writes column.
func (t *Table) SpanOf(column string) (Span, bool) {
	for _, span := range t.Spans() {
		if _, ok := span.Editable[column]; ok && span.End != "" {
			return span, true
		}
	}

	return Span{}, false
}
