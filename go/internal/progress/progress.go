// Package progress is what a progress column and a progress entry share: what
// fills their bar, and what colors it.
package progress

import (
	"errors"
	"fmt"
	"math"
	"reflect"
	"slices"

	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// LowerIsBetter is the thresholds of a bar that is worse the fuller it is.
var LowerIsBetter = []schema.ProgressThreshold{{From: 75, Color: schema.ColorWarning}, {From: 100, Color: schema.ColorDanger}}

// Bar is what a progress column or entry declares of its bar.
type Bar struct {
	// Color is the color of the bar below its thresholds.
	Color schema.Color
	// Thresholds are the colors of the bar from a share of its maximum up, in
	// the order of their shares.
	Thresholds []schema.ProgressThreshold

	field any
	fixed *float64
	model reflect.Type
	value func(record any) float64
}

// FillAtField fills the bar at the column of field, a pointer to a field of
// the probe.
func (b *Bar) FillAtField(field any) {
	b.field, b.fixed, b.value = field, nil, nil
}

// FillAt fills the bar at value on every record.
func (b *Bar) FillAt(value float64) {
	b.field, b.fixed, b.value = nil, &value, nil
}

// FillWith fills the bar at what value returns for a record of model.
func (b *Bar) FillWith(model reflect.Type, value func(record any) float64) {
	b.field, b.fixed, b.model, b.value = nil, nil, model, value
}

// Bind returns the maximum of every record, or what reads each record's own,
// for the bar of the column or entry name, whose values are of type shown.
func (b *Bar) Bind(probe *bind.Probe, name string, shown reflect.Type) (*float64, *bind.Maximum, error) {
	var problems []error
	if !isNumber(shown) {
		problems = append(problems, fmt.Errorf("the %s bar shows a number, which a %s isn't", name, shown))
	}
	for _, threshold := range b.Thresholds {
		if threshold.From < 0 {
			problems = append(problems, fmt.Errorf("the %s bar takes a color from a share of its maximum, in percent, not from %d", name, threshold.From))
		}
	}
	var maximum *bind.Maximum
	switch {
	case b.field != nil:
		field, err := probe.Resolve(b.field)
		switch {
		case err != nil:
			problems = append(problems, fmt.Errorf("the %s bar's maximum: %w", name, err))
		case !isNumber(field.Type):
			problems = append(problems, fmt.Errorf("the %s bar fills at a number, which the %s column, whose type is %s, doesn't hold", name, field.Column, field.Type))
		default:
			maximum = &bind.Maximum{Name: name, Column: field.Column}
		}
	case b.value != nil:
		if b.model != probe.Type() {
			problems = append(problems, fmt.Errorf("the %s bar's MaxFunc takes a *%s, but it shows the records of %s: write it over *%s", name, b.model.Name(), probe.Model(), probe.Model()))
		}
		maximum = &bind.Maximum{Name: name, Value: b.value}
	case b.fixed == nil:
		problems = append(problems, fmt.Errorf("nothing says what fills the %s bar: set its maximum with Max, MaxValue or MaxFunc", name))
	case !(*b.fixed > 0) || math.IsInf(*b.fixed, 0):
		problems = append(problems, fmt.Errorf("the %s bar fills at a number above zero, not at %v", name, *b.fixed))
	}

	return b.fixed, maximum, errors.Join(problems...)
}

// AddThresholds returns thresholds with added, in the order of their shares.
// A later color of a share replaces the earlier one.
func AddThresholds(thresholds, added []schema.ProgressThreshold) []schema.ProgressThreshold {
	merged := slices.Clone(thresholds)
	for _, threshold := range added {
		merged = slices.DeleteFunc(merged, func(other schema.ProgressThreshold) bool { return other.From == threshold.From })
		merged = append(merged, threshold)
	}
	slices.SortFunc(merged, func(a, b schema.ProgressThreshold) int { return int(a.From - b.From) })

	return merged
}

func isNumber(t reflect.Type) bool {
	if t == nil {
		return false
	}
	if t.Kind() == reflect.Pointer {
		t = t.Elem()
	}
	switch t.Kind() {
	case reflect.Int, reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64,
		reflect.Uint, reflect.Uint8, reflect.Uint16, reflect.Uint32, reflect.Uint64,
		reflect.Float32, reflect.Float64:
		return true
	}

	return t == reflect.TypeFor[numeric.Decimal]()
}
