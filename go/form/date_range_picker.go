package form

import (
	"context"
	"errors"
	"fmt"
	"slices"
	"strings"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/validation"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// DateRangePicker is one calendar that picks a range of dates, or of dates
// and times, from its start to its end: a control over two pickers, each of
// which writes its own column.
type DateRangePicker struct {
	start, end  *DateTimePicker
	label       string
	helperText  string
	columnSpan  *schema.Responsive[schema.ColumnSpan]
	columnStart *schema.Responsive[int]
	columnOrder *schema.Responsive[int]
}

// NewDateRangePicker returns a range over the columns of start and end,
// pointers to fields of the probe that the resource's form function
// receives, which hold the same kind of moment. The end may not come before
// the start, and a range of columns that aren't nullable requires both:
//
//	form.NewDateRangePicker(&m.StartsAt, &m.EndsAt).Label("When").MinutesStep(15)
func NewDateRangePicker[S, E Moment](start *S, end *E) *DateRangePicker {
	return &DateRangePicker{start: NewDateTimePicker(start), end: NewDateTimePicker(end)}
}

// pickers returns the start's picker and the end's.
func (d *DateRangePicker) pickers() []*DateTimePicker {
	return []*DateTimePicker{d.start, d.end}
}

// Label sets the range's label, which names its group of inputs.
func (d *DateRangePicker) Label(label string) *DateRangePicker {
	d.label = label

	return d
}

// HelperText sets the text under the inputs.
func (d *DateRangePicker) HelperText(text string) *DateRangePicker {
	d.helperText = text

	return d
}

// Required requires both ends.
func (d *DateRangePicker) Required() *DateRangePicker {
	for _, picker := range d.pickers() {
		picker.Required()
	}

	return d
}

// WithoutTime picks dates alone.
func (d *DateRangePicker) WithoutTime() *DateRangePicker {
	for _, picker := range d.pickers() {
		picker.WithoutTime()
	}

	return d
}

// WithoutSeconds picks hours and minutes alone.
func (d *DateRangePicker) WithoutSeconds() *DateRangePicker {
	for _, picker := range d.pickers() {
		picker.WithoutSeconds()
	}

	return d
}

// Timezone shows both ends in the IANA time zone zone, as
// [DateTimePicker.Timezone] does.
func (d *DateRangePicker) Timezone(zone string) *DateRangePicker {
	for _, picker := range d.pickers() {
		picker.Timezone(zone)
	}

	return d
}

// MinDate rejects dates before day at either end.
func (d *DateRangePicker) MinDate(day date.Date) *DateRangePicker {
	for _, picker := range d.pickers() {
		picker.MinDate(day)
	}

	return d
}

// MaxDate rejects dates after day at either end.
func (d *DateRangePicker) MaxDate(day date.Date) *DateRangePicker {
	for _, picker := range d.pickers() {
		picker.MaxDate(day)
	}

	return d
}

// DisabledDates refuses days at either end, which the calendar shows but
// doesn't let the user pick.
func (d *DateRangePicker) DisabledDates(days ...date.Date) *DateRangePicker {
	for _, picker := range d.pickers() {
		picker.DisabledDates(days...)
	}

	return d
}

// FirstDayOfWeek starts the calendar's weeks on day.
func (d *DateRangePicker) FirstDayOfWeek(day time.Weekday) *DateRangePicker {
	for _, picker := range d.pickers() {
		picker.FirstDayOfWeek(day)
	}

	return d
}

// DefaultFocusedDate opens the calendar on day while the range is empty.
func (d *DateRangePicker) DefaultFocusedDate(day date.Date) *DateRangePicker {
	for _, picker := range d.pickers() {
		picker.DefaultFocusedDate(day)
	}

	return d
}

// HoursStep makes each end's hour a multiple of step, as
// [DateTimePicker.HoursStep] does.
func (d *DateRangePicker) HoursStep(step int) *DateRangePicker {
	for _, picker := range d.pickers() {
		picker.HoursStep(step)
	}

	return d
}

// MinutesStep makes each end's minute a multiple of step, as
// [DateTimePicker.MinutesStep] does.
func (d *DateRangePicker) MinutesStep(step int) *DateRangePicker {
	for _, picker := range d.pickers() {
		picker.MinutesStep(step)
	}

	return d
}

// SecondsStep makes each end's second a multiple of step, as
// [DateTimePicker.SecondsStep] does.
func (d *DateRangePicker) SecondsStep(step int) *DateRangePicker {
	for _, picker := range d.pickers() {
		picker.SecondsStep(step)
	}

	return d
}

// ColumnSpan spans columns of the form's grid, from 1 to 255.
func (d *DateRangePicker) ColumnSpan(columns int) *DateRangePicker {
	d.columnSpan = &schema.Responsive[schema.ColumnSpan]{Default: new(schema.NewColumnSpan(columns))}

	return d
}

// ColumnSpanFull spans every column of the form's grid.
func (d *DateRangePicker) ColumnSpanFull() *DateRangePicker {
	d.columnSpan = &schema.Responsive[schema.ColumnSpan]{Default: new(schema.ColumnSpanFull)}

	return d
}

// ColumnStart starts the range at a column of the form's grid.
func (d *DateRangePicker) ColumnStart(start schema.Responsive[int]) *DateRangePicker {
	d.columnStart = &start

	return d
}

// ColumnOrder sets where the range sits in the grid's order.
func (d *DateRangePicker) ColumnOrder(order schema.Responsive[int]) *DateRangePicker {
	d.columnOrder = &order

	return d
}

// HiddenOn hides the range on the pages of operations, where the panel
// writes neither end.
func (d *DateRangePicker) HiddenOn(operations ...halogen.Operation) *DateRangePicker {
	for _, picker := range d.pickers() {
		picker.HiddenOn(operations...)
	}

	return d
}

// VisibleWhen shows the range only while expression holds over the form's
// values.
func (d *DateRangePicker) VisibleWhen(expression *Expression) *DateRangePicker {
	for _, picker := range d.pickers() {
		picker.VisibleWhen(expression)
	}

	return d
}

// HiddenWhen hides the range while expression holds over the form's values.
func (d *DateRangePicker) HiddenWhen(expression *Expression) *DateRangePicker {
	for _, picker := range d.pickers() {
		picker.HiddenWhen(expression)
	}

	return d
}

func (d *DateRangePicker) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	var problems []error
	var children []schema.Component
	var inputs []bind.Input
	var columns []bind.Field
	for _, picker := range d.pickers() {
		column, err := picker.columnOf(probe)
		if err != nil {
			problems = append(problems, err)
			continue
		}
		columns = append(columns, column)
		if !isNullable(column.Type) {
			picker.Required()
		}
	}
	if len(columns) == 2 && valueType(columns[0].Type) != valueType(columns[1].Type) {
		problems = append(problems, fmt.Errorf("the %s and %s columns of a range hold different kinds of moments", columns[0].Column, columns[1].Column))
	}
	if d.label == "" {
		problems = append(problems, errors.New("a date range needs a Label, which names its group of inputs"))
	}
	for _, picker := range d.pickers() {
		component, bound, err := picker.bind(probe)
		if err != nil {
			problems = append(problems, err)
			continue
		}
		children = append(children, component)
		inputs = append(inputs, bound...)
	}
	if err := errors.Join(problems...); err != nil {
		return schema.Component{}, nil, err
	}
	end := &inputs[1]
	end.Rules = append(slices.Clone(end.Rules), endsFromStart{start: columns[0].Column, label: strings.ToLower(inputs[0].Label)})
	first := inputs[0]
	rangePicker := &schema.DateRangePicker{
		Children:    children,
		ColumnOrder: d.columnOrder,
		ColumnSpan:  d.columnSpan,
		ColumnStart: d.columnStart,
		HiddenOn:    d.start.hiddenOn,
		HiddenWhen:  first.Conditions.HiddenWhen,
		Label:       d.label,
		VisibleWhen: first.Conditions.VisibleWhen,
	}
	if d.helperText != "" {
		rangePicker.HelperText = new(d.helperText)
	}
	component, err := schema.ComponentOf(schema.BuiltinComponent{DateRangePicker: rangePicker})

	return component, inputs, err
}

// endsFromStart is the rule that a range's end isn't before its start, the
// field start.
type endsFromStart struct {
	start string
	label string
}

// Validate fails on an end before the start.
func (r endsFromStart) Validate(_ context.Context, field validation.Field) error {
	end, ok := momentOf(field.Value, time.UTC)
	start, started := momentOf(field.Other(r.start).Value, time.UTC)
	if !ok || !started {
		return nil
	}
	before := end.day.Before(start.day)
	if end.hasTime && start.hasTime {
		before = end.clock.Before(start.clock)
	}
	if before {
		return &validation.Failure{Rule: "after_or_equal", Message: "The :attribute field must be a date after or equal to :date.", Replace: map[string]string{"date": r.label}}
	}

	return nil
}
