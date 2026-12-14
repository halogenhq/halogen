package form

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"
	"time"

	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// TimePicker is a field that picks a time of day, which its column holds as
// text, HH:MM:SS, and which no time zone shifts.
type TimePicker struct {
	field[*TimePicker]

	seconds *bool
	native  bool
	minTime string
	maxTime string
	steps   steps
}

// NewTimePicker returns a picker of the time of day that the column of
// field holds, a pointer to a string field of the probe that the resource's
// form function receives:
//
//	form.NewTimePicker(&i.SendAt).WithoutSeconds()
func NewTimePicker[V ~string | ~*string](field *V) *TimePicker {
	t := &TimePicker{}
	t.field = newField(t, field)

	return t
}

// WithoutSeconds picks hours and minutes alone.
func (t *TimePicker) WithoutSeconds() *TimePicker {
	t.seconds = new(false)

	return t
}

// Seconds picks the seconds too, even when the panel's FormDefaults leave
// them out, which they don't unless set.
func (t *TimePicker) Seconds() *TimePicker {
	t.seconds = new(true)

	return t
}

// followsSeconds reports whether the panel's FormDefaults decide whether the
// picker shows its seconds, as they do when neither the picker nor its
// steps say.
func (t *TimePicker) followsSeconds() bool {
	return t.seconds == nil && !t.steps.isSet()
}

// Native shows the browser's own time input.
func (t *TimePicker) Native() *TimePicker {
	t.native = true

	return t
}

// MinTime refuses times before at, written as 07:00 or 07:00:00, which the
// input doesn't offer either.
func (t *TimePicker) MinTime(at string) *TimePicker {
	t.minTime = t.clock(at)

	return t
}

// MaxTime refuses times after at, written as 10:00 or 10:00:00.
func (t *TimePicker) MaxTime(at string) *TimePicker {
	t.maxTime = t.clock(at)

	return t
}

// MinutesStep makes the time's minute a multiple of step, from 1 to 59, on
// whole minutes, and lists only the times it allows, which the panel checks
// too.
func (t *TimePicker) MinutesStep(step int) *TimePicker {
	if err := t.steps.set(&t.steps.minutes, "minutes", step, 59); err != nil {
		t.problems = append(t.problems, err)
	}

	return t
}

// Default sets the time the create page starts with, written as 08:30 or
// 08:30:00, which a create also writes when the request leaves the field
// out.
func (t *TimePicker) Default(at string) *TimePicker {
	t.setDefault(t.clock(at))

	return t
}

// clock returns at as HH:MM:SS, recording a problem when it isn't a time of
// day.
func (t *TimePicker) clock(at string) string {
	read, ok := momentOf(at, time.UTC)
	if !ok || read.hasDay {
		t.problems = append(t.problems, fmt.Errorf("%q isn't a time of day, such as 07:00 or 07:00:00", at))
		return at
	}

	return read.clock.Format(clockLayouts[0])
}

func (t *TimePicker) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	own := []validation.Rule{rule.DateFormat(clockLayouts...)}
	if t.minTime != "" {
		own = append(own, timeBound{at: t.minTime})
	}
	if t.maxTime != "" {
		own = append(own, timeBound{at: t.maxTime, max: true})
	}
	if t.steps.isSet() {
		own = append(own, onSteps{steps: t.steps, zone: time.UTC})
	}
	resolved, err := t.resolve(probe, own...)
	if err != nil {
		return schema.Component{}, nil, err
	}
	picker := &schema.TimePicker{FieldBase: resolved.base}
	for value, text := range map[**string]string{&picker.MinTime: t.minTime, &picker.MaxTime: t.maxTime} {
		if text != "" {
			*value = new(text)
		}
	}
	if t.steps.minutes > 0 {
		picker.MinutesStep = new(t.steps.minutes)
	}
	setFlags(map[**bool]bool{&picker.Native: t.native, &picker.WithoutSeconds: !t.steps.showsSeconds(t.seconds != nil && !*t.seconds)})
	component, err := schema.ComponentOf(schema.BuiltinComponent{TimePicker: picker})
	input := resolved.input
	input.Format = formatClock

	return component, []bind.Input{input}, errors.Join(err, kindOf(resolved.field.Column, resolved.field.Type, reflect.String, "a time picker writes text"))
}

// formatClock writes a time column's value as HH:MM:SS, which the picker
// shows and its rule takes. MySQL and MariaDB read the column with its
// fractional seconds, as 18:30:00.000000.
func formatClock(stored jsontext.Value) (jsontext.Value, error) {
	var at *string
	if len(stored) == 0 {
		return nil, nil
	}
	if err := json.Unmarshal(stored, &at); err != nil || at == nil {
		return stored, err
	}
	read, ok := momentOf(*at, time.UTC)
	if !ok || read.hasDay {
		return stored, nil
	}

	return json.Marshal(read.clock.Format(clockLayouts[0]))
}

// timeBound is the rule that a time of day is at or after at, or at or
// before it, both as HH:MM:SS.
type timeBound struct {
	at  string
	max bool
}

// Validate fails on a time past the bound.
func (r timeBound) Validate(_ context.Context, field validation.Field) error {
	read, ok := momentOf(field.Value, time.UTC)
	if !ok || !read.hasTime || read.hasDay {
		return nil
	}
	at := read.clock.Format(clockLayouts[0])
	if r.max && at > r.at {
		return &validation.Failure{Rule: "max_time", Message: "The :attribute field must be a time before or equal to :time.", Replace: map[string]string{"time": r.at}}
	}
	if !r.max && at < r.at {
		return &validation.Failure{Rule: "min_time", Message: "The :attribute field must be a time after or equal to :time.", Replace: map[string]string{"time": r.at}}
	}

	return nil
}

// kindOf returns a problem when a column of type t isn't of kind, saying
// why.
func kindOf(column string, t reflect.Type, kind reflect.Kind, why string) error {
	if valueType(t).Kind() == kind {
		return nil
	}

	return fmt.Errorf("the %s field's column is of type %s, but %s", column, t, why)
}
