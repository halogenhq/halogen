// Package sparkline holds the trend that a sparkline column and a sparkline
// entry share: what it computes over a relationship's records, per bucket of
// a date column of theirs.
package sparkline

import (
	"errors"
	"fmt"
	"reflect"
	"time"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// Trend is what a sparkline's setters collect: how many related records
// each of the last 30 days holds, unless they say otherwise.
type Trend struct {
	relation  any
	date      string
	aggregate rows.Aggregate
	calendar  rows.Calendar
	last      int
	related   rows.Model
	computed  bind.RelatedColumns
	problem   error
}

// Of returns the trend of the records of R that relation, a pointer to the
// probe's field of a relationship to several, relates to each record, by
// their date column.
func Of[R, V any](relation *[]R, date func(record *R) *V) *Trend {
	column, err := bind.ColumnBy(date)

	return &Trend{
		relation: relation, date: column, problem: err, last: 30, related: rows.ModelOf[R](),
		calendar: rows.Calendar{Interval: schema.IntervalDay, WeekStart: time.Monday},
	}
}

// Compute draws function over column, none for a count.
func (t *Trend) Compute(function rows.Function, column bind.RelatedColumns) {
	t.aggregate, t.computed = rows.Aggregate{Function: function, Column: column.Name()}, column
}

// Per buckets the related records per interval.
func (t *Trend) Per(interval schema.Interval) { t.calendar.Interval = interval }

// Last keeps the last count buckets.
func (t *Trend) Last(count int) { t.last = max(count, 1) }

// Bind resolves the trend against probe.
func (t *Trend) Bind(probe *bind.Probe) (bind.Trend, error) {
	if t.problem != nil {
		return bind.Trend{}, t.problem
	}
	relation, err := probe.Relation(t.relation)
	if err != nil {
		return bind.Trend{}, err
	}
	if err := t.computed.Check(relation.Related); err != nil {
		return bind.Trend{}, fmt.Errorf("the %s sparkline: %w", relation.Name, err)
	}
	name := relation.Name + "_trend_" + t.date
	switch relation.Kind {
	case "has_many", "morph_many", "belongs_to_many", "morph_to_many", "morphed_by_many":
	default:
		return bind.Trend{}, fmt.Errorf("the %s sparkline can't read a %s relationship: draw one whose records name the record themselves or through a join table", name, relation.Kind)
	}
	for field := range relation.Related.Fields() {
		if field.Tag.Get("model") == "join" {
			return bind.Trend{}, fmt.Errorf("the %s sparkline can't read a relationship that loads its join row: declare one to the related model itself", name)
		}
	}
	date, err := bind.ColumnOf(relation.Related, t.date)
	if err != nil {
		return bind.Trend{}, err
	}
	var problems []error
	if !rows.IsMoment(date.Type) {
		problems = append(problems, fmt.Errorf("the %s sparkline buckets %s by %s, a %s: name a date or a time column", name, relation.Name, t.date, date.Type))
	}
	aggregate := t.aggregate
	if aggregate.Column != "" {
		field, err := bind.ColumnOf(relation.Related, aggregate.Column)
		if err != nil {
			return bind.Trend{}, err
		}
		kind, ok := rows.KindOf(field.Type)
		if !ok {
			problems = append(problems, fmt.Errorf("the %s sparkline computes %s, a %s: name a column of numbers", name, aggregate.Column, field.Type))
		}
		aggregate.Kind = kind
	}
	if !t.calendar.IsValid() {
		problems = append(problems, fmt.Errorf("the %s sparkline per %q: give Per one of the intervals of schema.Interval", name, t.calendar.Interval))
	}

	return bind.Trend{
		Field:    bind.Field{Column: name, Type: reflect.TypeFor[[]float64]()},
		Relation: relation, Date: t.date, OfDays: rows.IsDay(date.Type), Aggregate: aggregate, Calendar: t.calendar, Last: t.last, Related: t.related,
	}, errors.Join(problems...)
}
