package table

import (
	"context"
	"fmt"
	"reflect"
	"strings"
	"time"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// DateFilter keeps the records whose date or instant column falls in a
// range of days, ?filter[name]=from..until, either end of which may be
// open, or with Time, a range of minutes, as 2026-01-01T09:00..
type DateFilter struct {
	filter

	time bool
}

// NewDateFilter returns a filter of the column of field, a pointer to a
// time.Time or a date.Date field of the probe that the resource's table
// function receives:
//
//	table.NewDateFilter(&p.CreatedAt).Label("Received")
//
// An instant's range is of the request's time zone: from the first moment
// of its first day to the last of its last.
func NewDateFilter[V any](field *V) *DateFilter {
	return &DateFilter{filter: filter{ptr: field}}
}

// Name sets the filter's key in the query string, ?filter[name]=, in place
// of its column's name.
func (f *DateFilter) Name(name string) *DateFilter {
	f.name = name

	return f
}

// AlwaysVisible shows the filter whatever the user chooses, as a select
// filter's AlwaysVisible does.
func (f *DateFilter) AlwaysVisible() *DateFilter {
	f.alwaysOn = true

	return f
}

// Label sets the filter's label in place of the one its column's name
// gives: words, or a catalog's label, which reads in the request's locale.
func (f *DateFilter) Label[T i18n.Words](label T) *DateFilter {
	f.label, f.labelKey = i18n.WordsOf(label)

	return f
}

// Time takes a time of day at either end, to the minute, beside its day,
// which a column of dates holds none of.
func (f *DateFilter) Time() *DateFilter {
	f.time = true

	return f
}

func (f *DateFilter) bind(probe *bind.Probe) (schema.Filter, bind.Filter, error) {
	field, err := probe.Resolve(f.ptr)
	if err != nil {
		return schema.Filter{}, bind.Filter{}, err
	}
	held := field.Type
	if held.Kind() == reflect.Pointer {
		held = held.Elem()
	}
	days := held == reflect.TypeFor[date.Date]()
	switch {
	case !days && held != reflect.TypeFor[time.Time]():
		return schema.Filter{}, bind.Filter{}, fmt.Errorf("the %s date filter keeps its column, whose type %s is neither a time.Time nor a date.Date", field.Column, field.Type)
	case days && f.time:
		return schema.Filter{}, bind.Filter{}, fmt.Errorf("the %s date filter takes no time: its column holds dates, so drop Time", field.Column)
	}
	shown := schema.DateFilter{FilterBase: f.base(field.Column, cmpLabel(f.label, field))}
	if f.time {
		shown.Time = new(true)
	}
	filter, err := schema.FilterOf(schema.BuiltinFilter{DateFilter: &shown})
	withTime := f.time
	bound := bind.Filter{
		Name:   field.Column,
		Column: field.Column,
		Constrain: func(ctx context.Context, value schema.FilterValue) ([]bind.Constraint, error) {
			text, until, ok := strings.Cut(value.Value, "..")
			if !ok {
				return nil, nil
			}
			first, ok := parseEnd(text, withTime)
			if !ok {
				return nil, nil
			}
			last, ok := parseEnd(until, withTime)
			if !ok {
				return nil, nil
			}
			zone := i18n.Timezone(ctx)
			from, to := first.first(days, zone), last.last(days, zone)
			switch {
			case from != nil && to != nil:
				return []bind.Constraint{{Column: field.Column, Op: bind.ConstraintBetween, Values: []any{from, to}}}, nil
			case from != nil:
				return []bind.Constraint{{Column: field.Column, Op: bind.ConstraintGe, Values: []any{from}}}, nil
			case to != nil:
				return []bind.Constraint{{Column: field.Column, Op: bind.ConstraintLe, Values: []any{to}}}, nil
			}
			return nil, nil
		},
	}

	return filter, bound, err
}

// end is one end of a date filter's range: a day, or a day and a minute,
// or none for an open end.
type end struct {
	day  date.Date
	at   *time.Time
	open bool
}

// parseEnd returns the end that text names, and false for text that names
// neither a day nor, with withTime, a minute.
func parseEnd(text string, withTime bool) (end, bool) {
	text = strings.TrimSpace(text)
	if text == "" {
		return end{open: true}, true
	}
	day, clock, timed := strings.Cut(text, "T")
	parsed, err := date.Parse(day)
	if err != nil {
		return end{}, false
	}
	if !timed {
		return end{day: parsed}, true
	}
	at, err := time.Parse("15:04", clock)
	if !withTime || err != nil {
		return end{}, false
	}

	return end{day: parsed, at: &at}, true
}

// first returns the column's value at the first moment that e keeps, of a
// column of days or of instants in zone, or nil for an open end.
func (e end) first(days bool, zone *time.Location) any {
	switch {
	case e.open:
		return nil
	case days:
		return e.day
	case e.at != nil:
		return e.wall(zone).UTC()
	}

	return e.day.In(zone).UTC()
}

// last returns the column's value at the last moment that e keeps: its day,
// or the last microsecond of its day or of its minute.
func (e end) last(days bool, zone *time.Location) any {
	switch {
	case e.open:
		return nil
	case days:
		return e.day
	case e.at != nil:
		return e.wall(zone).Add(time.Minute - time.Microsecond).UTC()
	}

	return e.day.AddDays(1).In(zone).Add(-time.Microsecond).UTC()
}

// wall returns the instant of e's day and minute on the wall clocks of
// zone, the moment after a gap that a change of the clocks skips.
func (e end) wall(zone *time.Location) time.Time {
	return time.Date(e.day.Year, e.day.Month, e.day.Day, e.at.Hour(), e.at.Minute(), 0, 0, zone)
}

// cmpLabel returns label, or else the one that field's column gives.
func cmpLabel(label string, field bind.Field) string {
	if label != "" {
		return label
	}

	return field.Label()
}
