package table

import (
	"context"
	"fmt"
	"reflect"
	"strings"
	"time"

	"go.laravel.com/date"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/codes"
	"halogenhq.dev/halogen/internal/localize"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/schema"
)

// DateFilter keeps the records whose date or instant column falls in a
// range of days, ?filter[name]=from..until, either end of which may be
// open, or with Time, a range of minutes, as 2026-01-01T09:00.., or in a
// schema.DateRange, ?filter[name]=last_7_days, whose days move with today.
type DateFilter struct {
	filter

	time   bool
	opened schema.DateRange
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
	return &DateFilter{filter: newFieldFilter(field)}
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

// Promoted shows the filter as a button of its own beside the list's search,
// as a select filter's Promoted does.
func (f *DateFilter) Promoted() *DateFilter {
	f.promoted = true

	return f
}

// VisibleFor shows the filter only to the users whom ability allows, as a
// ternary filter's VisibleFor does.
func (f *DateFilter) VisibleFor[U any, A ~func() auth.Ability[U]](ability A) *DateFilter {
	f.visibleFor = bind.AbilityOf(ability)

	return f
}

// Label sets the filter's label in place of the one its column's name gives.
func (f *DateFilter) Label[T i18n.Words](label T) *DateFilter {
	f.label, f.labelKey = messages.WordsOf(label)

	return f
}

// Default keeps the records in named while the query string sets none of the
// table's filters.
func (f *DateFilter) Default(named schema.DateRange) *DateFilter {
	f.opened = named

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
	var opened *schema.FilterValue
	if f.opened != "" {
		if !isDateRange(string(f.opened)) {
			return schema.Filter{}, bind.Filter{}, fmt.Errorf("the %s date filter opens on %q: give Default a range such as schema.DateRangeLast7Days", field.Column, f.opened)
		}
		opened = &schema.FilterValue{Value: string(f.opened)}
	}
	shown := schema.DateFilter{FilterBase: f.base(field.Column, cmpLabel(f.label, field)), Default: f.opened}
	if f.time {
		shown.Time = new(true)
	}
	filter, err := schema.FilterOf(schema.BuiltinFilter{DateFilter: &shown})
	withTime := f.time
	bound := bind.Filter{
		Name:    field.Column,
		Column:  field.Column,
		Default: opened,
		Constrain: func(ctx context.Context, value schema.FilterValue) ([]bind.Constraint, error) {
			first, last, ok := askedEnds(ctx, value.Value, withTime)
			if !ok {
				return nil, nil
			}
			if within, ok := betweenEnds(field.Column, first, last, days, i18n.Timezone(ctx)); ok {
				return []bind.Constraint{within}, nil
			}
			return nil, nil
		},
	}

	return filter, bound, err
}

// Period returns the first and the last moment that value, a DateFilter's,
// asks for, for a source of rows with a time.Time:
//
//	from, until := table.Period(ctx, query.Filters["taken_at"])
//
// The days are those of the request's time zone, and a range such as the last
// seven days is counted from today. An open end is nil, as both are for a
// value that asks for nothing.
func Period(ctx context.Context, value schema.FilterValue) (from, until *time.Time) {
	first, last, ok := askedEnds(ctx, value.Value, true)
	if !ok {
		return nil, nil
	}
	zone := i18n.Timezone(ctx)
	if at, ok := first.first(false, zone).(time.Time); ok {
		from = &at
	}
	if at, ok := last.last(false, zone).(time.Time); ok {
		until = &at
	}

	return from, until
}

// askedEnds returns the ends of the range that a filter's value asks for, and
// false for one that is no range.
func askedEnds(ctx context.Context, value string, withTime bool) (first, last end, ok bool) {
	if isDateRange(value) {
		first, last = rangeEnds(schema.DateRange(value), date.TodayIn(ctx, i18n.Timezone(ctx)), codes.WeekStart(i18n.FormattingLocale(ctx)))

		return first, last, true
	}
	from, until, ok := strings.Cut(value, "..")
	if !ok {
		return end{}, end{}, false
	}
	if first, ok = parseEnd(from, withTime); !ok {
		return end{}, end{}, false
	}
	last, ok = parseEnd(until, withTime)

	return first, last, ok
}

type end struct {
	day  date.Date
	at   *time.Time
	open bool
}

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

func (e end) first(days bool, zone *time.Location) any {
	switch {
	case e.open:
		return nil
	case days:
		return e.day
	case e.at != nil:
		return e.wall(zone).UTC()
	}

	return localize.At(e.day.In(time.UTC), zone).UTC()
}

// Its day, or the last microsecond of its day or of its minute.
func (e end) last(days bool, zone *time.Location) any {
	switch {
	case e.open:
		return nil
	case days:
		return e.day
	case e.at != nil:
		return e.wall(zone).Add(time.Minute - time.Microsecond).UTC()
	}

	return localize.At(e.day.AddDays(1).In(time.UTC), zone).Add(-time.Microsecond).UTC()
}

func (e end) wall(zone *time.Location) time.Time {
	return localize.At(time.Date(e.day.Year, e.day.Month, e.day.Day, e.at.Hour(), e.at.Minute(), 0, 0, time.UTC), zone)
}

func cmpLabel(label string, field bind.Field) string {
	if label != "" {
		return label
	}

	return field.Label()
}
