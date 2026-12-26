package entries

import (
	"context"
	"errors"
	"reflect"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/progress"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// ProgressEntry shows a number as a bar that fills as it nears a maximum,
// beside both as text, as a table's ProgressColumn does. Max, MaxValue or
// MaxFunc sets the maximum, without which the panel doesn't register.
type ProgressEntry struct {
	entry[*ProgressEntry]

	bar progress.Bar
}

// NewProgressEntry returns an entry of the number that the column of field, a
// pointer to a field of the probe, holds:
//
//	entries.NewProgressEntry(&p.ReservedSeats).Max(&p.Capacity).LowerIsBetter()
func NewProgressEntry[V any](field *V) *ProgressEntry {
	e := &ProgressEntry{}
	e.of(e, e.bindEntry, field)

	return e
}

// NewCountProgressEntry returns an entry of how many records relation, a
// pointer to the probe's field of a relationship, relates to the record, as
// [NewCountTextEntry] counts them. An infolist alone holds it.
func NewCountProgressEntry[R any](relation *R) *ProgressEntry {
	e := &ProgressEntry{}
	e.ofAggregate(e, e.bindEntry, relation, "count")

	return e
}

// NewSumProgressEntry returns an entry of the sum of column over the records
// that relation relates to the record, as [NewSumTextEntry] adds them up. An
// infolist alone holds it.
func NewSumProgressEntry[T, R, V any](relation *T, column func(record *R) *V) *ProgressEntry {
	e := &ProgressEntry{}
	e.ofAggregate(e, e.bindEntry, relation, "sum")
	e.relates(bind.RelatedBy(column))

	return e
}

// Max fills the bar at the record's value of the column of field, a pointer
// to a field of the probe. A user from whom the page withholds that column's
// own entry, or its field in a form, sees the value alone.
func (e *ProgressEntry) Max[V any](field *V) *ProgressEntry {
	e.bar.FillAtField(field)

	return e
}

// MaxValue fills the bar at value, which is above zero, on every record, as
// 100 for a percentage.
func (e *ProgressEntry) MaxValue(value float64) *ProgressEntry {
	e.bar.FillAt(value)

	return e
}

// MaxFunc fills the bar at the number that value returns for the record, or
// shows the entry's value alone for 0. The server runs it, for every user who
// sees the entry.
func (e *ProgressEntry) MaxFunc[M any](value func(record *M) float64) *ProgressEntry {
	e.bar.FillWith(reflect.TypeFor[M](), func(record any) float64 { return value(rows.As[M](record)) })

	return e
}

// Color sets the color of the bar below its Thresholds. A bar with neither
// is schema.ColorPrimary, and schema.ColorSuccess once it is full.
func (e *ProgressEntry) Color(color schema.Color) *ProgressEntry {
	e.bar.Color = color

	return e
}

// Thresholds colors the bar from a share of its maximum up, as
// table.ProgressThreshold(50, schema.ColorWarning) gives it. The highest
// share that the value reaches wins, and a later color of a share replaces
// the earlier one.
func (e *ProgressEntry) Thresholds(thresholds ...schema.ProgressThreshold) *ProgressEntry {
	e.bar.Thresholds = progress.AddThresholds(e.bar.Thresholds, thresholds)

	return e
}

// LowerIsBetter warns as the bar fills, for a value that is worse the closer
// it is to its maximum, such as a quota: schema.ColorWarning from 75% and
// schema.ColorDanger once it is full.
func (e *ProgressEntry) LowerIsBetter() *ProgressEntry {
	return e.Thresholds(progress.LowerIsBetter...)
}

func (e *ProgressEntry) bindEntry(probe *bind.Probe, place bind.EntryPlace) (schema.Component, func(ctx context.Context) (map[string]any, error), error) {
	b, err := e.bind(probe, place)
	if err != nil && b.entry.Name == "" {
		return schema.Component{}, nil, err
	}
	fixed, maximum, barErr := e.bar.Bind(probe, b.entry.Name, b.field)
	b.entry.Maximum = maximum
	bar := schema.ProgressEntry{EntryBase: b.base, MaxValue: fixed, Color: e.bar.Color, Thresholds: e.bar.Thresholds}

	return e.finish(probe, b, schema.BuiltinComponent{ProgressEntry: &bar}, errors.Join(err, barErr))
}
