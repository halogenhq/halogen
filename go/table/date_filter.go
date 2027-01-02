package table

import (
	"cmp"
	"context"
	"errors"
	"fmt"
	"reflect"
	"strings"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/codes"
	"halogenhq.dev/halogen/internal/localize"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// DateFilter keeps the records whose date or instant column falls in a
// range of days, ?filter[name]=from..until, either end of which may be
// open, or with Time, a range of minutes, as 2026-01-01T09:00.., or in a
// schema.DateRange, ?filter[name]=last_7_days, whose days move with today. One
// that [NewQueryDateFilter] returns keeps the records of a query of its own.
type DateFilter struct {
	filter

	query  *bind.ValuedNarrowing[ChosenPeriod]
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

// NewQueryDateFilter returns a filter named name, its key in
// ?filter[name]=, labelled from the name unless Label sets another, which
// keeps the records of the query that QueryFunc returns for the chosen
// period, such as the orders of the customers who joined in it:
//
//	table.NewQueryDateFilter("customer_since").QueryFunc(ofCustomersSince)
//
// The panel refuses to boot a filter without QueryFunc.
func NewQueryDateFilter(name string) *DateFilter {
	return &DateFilter{filter: newFilter(name)}
}

// QueryFunc sets the query of a filter that NewQueryDateFilter returns: what
// narrow returns from the list's query for the request's context, the user
// and the period that they chose. While the filter has no period, it keeps
// every record and narrow isn't called. It keeps no record for a guest. The
// resource checks M and U against its own when the panel registers.
func (f *DateFilter) QueryFunc[M any, U any](narrow func(ctx context.Context, query *model.Builder[M], user *U, period ChosenPeriod) (*model.Builder[M], error)) *DateFilter {
	f.query = bind.ValuedQueryOf(narrow)

	return f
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
	if f.ptr == nil {
		return f.bindQuery()
	}
	if f.query != nil {
		return schema.Filter{}, bind.Filter{}, errors.New("a date filter of a column compares it: drop QueryFunc, or name a filter of a query with NewQueryDateFilter")
	}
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
	filter, opened, err := f.schema(field.Column, cmpLabel(f.label, field))
	if err != nil {
		return schema.Filter{}, bind.Filter{}, err
	}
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

	return filter, bound, nil
}

func (f *DateFilter) bindQuery() (schema.Filter, bind.Filter, error) {
	filter, opened, err := f.schema(f.name, cmp.Or(f.label, bind.Field{Column: f.name}.Label()))
	narrow, withTime := f.query, f.time
	bound := bind.Filter{
		Name:         f.name,
		Default:      opened,
		Callbacks:    narrow.Callbacks(),
		WithoutQuery: narrow == nil,
		Constrain: func(ctx context.Context, value schema.FilterValue) ([]bind.Constraint, error) {
			first, last, ok := askedEnds(ctx, value.Value, withTime)
			if !ok || first.open && last.open {
				return nil, nil
			}
			period := ChosenPeriod{first: first, last: last, zone: i18n.Timezone(ctx)}
			return []bind.Constraint{{Op: bind.ConstraintScope, Scope: func(ctx context.Context, query rows.Rows) rows.Rows {
				return narrow.Apply(ctx, query, period)
			}}}, nil
		},
	}
	if f.name == "" {
		err = errors.Join(err, errors.New("a date filter of a query has no name, its key in ?filter[name]="))
	}

	return filter, bound, err
}

func (f *DateFilter) schema(name, label string) (schema.Filter, *schema.FilterValue, error) {
	if f.opened != "" && !isDateRange(string(f.opened)) {
		return schema.Filter{}, nil, fmt.Errorf("the %s date filter opens on %q: give Default a range such as schema.DateRangeLast7Days", name, f.opened)
	}
	shown := schema.DateFilter{FilterBase: f.base(name, label), Default: f.opened}
	if f.time {
		shown.Time = new(true)
	}
	filter, err := schema.FilterOf(schema.BuiltinFilter{DateFilter: &shown})

	return filter, defaultOf(string(f.opened)), err
}

// ChosenPeriod is the period that a user chose in a filter that
// [NewQueryDateFilter] returns, one end of which may be open.
type ChosenPeriod struct {
	first, last end
	zone        *time.Location
}

// Filter keeps the records of query whose column falls in the period, both
// ends included, as a filter of that column keeps them:
//
//	period.Filter(model.Query[models.Customer](), "created_at")
//
// The days and times of an instant are those of the request's time zone.
func (p ChosenPeriod) Filter[M any](query *model.Builder[M], column string) *model.Builder[M] {
	days := holdsDays[M](column)
	from, until := p.first.first(days, p.zone), p.last.last(days, p.zone)
	if from != nil {
		query = query.Where(column, ">=", from)
	}
	if until != nil {
		query = query.Where(column, "<=", until)
	}

	return query
}

// First returns the period's first moment, and nil for an open end.
func (p ChosenPeriod) First() *time.Time {
	return momentOf(p.first.first(false, p.zone))
}

// Last returns the period's last moment, and nil for an open end.
func (p ChosenPeriod) Last() *time.Time {
	return momentOf(p.last.last(false, p.zone))
}

func momentOf(moment any) *time.Time {
	if at, ok := moment.(time.Time); ok {
		return &at
	}

	return nil
}

func holdsDays[M any](column string) bool {
	t := reflect.TypeFor[M]()
	for _, field := range db.Fields(t) {
		if field.Column == column {
			held := t.FieldByIndex(field.Index).Type
			return held == reflect.TypeFor[date.Date]() || held == reflect.TypeFor[*date.Date]()
		}
	}

	return false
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
	period := ChosenPeriod{first: first, last: last, zone: i18n.Timezone(ctx)}

	return period.First(), period.Last()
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
