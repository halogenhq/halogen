package form

import (
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"slices"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/validation"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/schema"
)

// DateRangePicker is one calendar that picks a range of dates, or of dates
// and times, from its start to its end: a control over two pickers, each of
// which writes its own column.
type DateRangePicker struct {
	start, end *DateTimePicker
	label      string
	labelKey   *i18n.Label
	// The first column, whose name labels a range that sets no label, as the
	// range binds it.
	attribute     string
	helperText    string
	helperTextKey *i18n.Label
	columnSpan    *schema.Responsive[schema.ColumnSpan]
	columnStart   *schema.Responsive[int]
	columnOrder   *schema.Responsive[int]
}

// NewDateRangePicker returns a range over the columns of start and end,
// pointers to fields of the probe that the resource's form function
// receives, which hold the same kind of moment. The end may not come before
// the start, a start that isn't nullable requires both, and a range of
// nullable columns requires each end while the other is filled:
//
//	form.NewDateRangePicker(&m.StartsAt, &m.EndsAt).Label("When").MinutesStep(15)
func NewDateRangePicker[S, E Moment](start *S, end *E) *DateRangePicker {
	return &DateRangePicker{start: NewDateTimePicker(start), end: NewDateTimePicker(end)}
}

func (d *DateRangePicker) pickers() []*DateTimePicker {
	return []*DateTimePicker{d.start, d.end}
}

// Label sets the range's label, which names its group of inputs, in place
// of the start's: words, or a catalog's label, which reads in the request's
// locale.
func (d *DateRangePicker) Label[T i18n.Words](label T) *DateRangePicker {
	d.label, d.labelKey = messages.WordsOf(label)

	return d
}

// StartLabel labels the range's first end in place of its column's name:
// words, or a catalog's label, which reads in the request's locale.
func (d *DateRangePicker) StartLabel[T i18n.Words](label T) *DateRangePicker {
	d.start.Label(label)

	return d
}

// EndLabel labels the range's last end, as StartLabel labels its first.
func (d *DateRangePicker) EndLabel[T i18n.Words](label T) *DateRangePicker {
	d.end.Label(label)

	return d
}

// HelperText sets the text under the inputs: words, or a catalog's label,
// which reads in the request's locale.
func (d *DateRangePicker) HelperText[T i18n.Words](text T) *DateRangePicker {
	d.helperText, d.helperTextKey = messages.WordsOf(text)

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

// Seconds picks the seconds of both ends too, even when the panel's
// FormDefaults leave them out.
func (d *DateRangePicker) Seconds() *DateRangePicker {
	for _, picker := range d.pickers() {
		picker.Seconds()
	}

	return d
}

// AfterDate requires a start after date, as [DateTimePicker.AfterDate]
// does.
func (d *DateRangePicker) AfterDate(date RelativeDate) *DateRangePicker {
	d.start.AfterDate(date)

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

// ResponsiveColumnSpan spans columns of the form's grid by the container's
// size, as ColumnSpan does at every size.
func (d *DateRangePicker) ResponsiveColumnSpan(span schema.Responsive[schema.ColumnSpan]) *DateRangePicker {
	d.columnSpan = &span

	return d
}

// ColumnStart starts the range at a column of the form's grid.
func (d *DateRangePicker) ColumnStart(start schema.Responsive[int]) *DateRangePicker {
	d.columnStart = new(grid.Counts(start))

	return d
}

// ColumnOrder sets where the range sits in the grid's order.
func (d *DateRangePicker) ColumnOrder(order schema.Responsive[int]) *DateRangePicker {
	d.columnOrder = &order

	return d
}

// HiddenOn hides the range on the pages of operations, where the panel
// writes neither end.
func (d *DateRangePicker) HiddenOn(operations ...schema.Operation) *DateRangePicker {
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
		switch {
		case isNullable(column.Type):
		case picker == d.start:
			d.Required()
		default:
			picker.Required()
		}
	}
	if len(columns) == 2 && valueType(columns[0].Type) != valueType(columns[1].Type) {
		problems = append(problems, fmt.Errorf("the %s and %s columns of a range hold different kinds of moments", columns[0].Column, columns[1].Column))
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
	end.Rules = append(slices.Clone(end.Rules), endsFromStart{start: columns[0].Column, label: inputs[0].AttributeIn})
	for i, input := range inputs {
		other := inputs[1-i]
		if isNullable(columns[0].Type) && isNullable(input.Field.Type) {
			inputs[i].Rules = append(slices.Clone(input.Rules), requiredWith{other: other.Field.Column, label: other.AttributeIn})
		}
	}
	first := inputs[0]
	label := d.label
	d.attribute = ""
	if label == "" {
		label, d.attribute = columns[0].Label(), columns[0].Column
	}
	rangePicker := &schema.DateRangePicker{
		Children:    children,
		ColumnOrder: d.columnOrder,
		ColumnSpan:  d.columnSpan,
		ColumnStart: d.columnStart,
		HiddenOn:    d.start.hiddenOn,
		HiddenWhen:  first.Conditions.HiddenWhen,
		Label:       label,
		VisibleWhen: first.Conditions.VisibleWhen,
	}
	if d.helperText != "" {
		rangePicker.HelperText = new(d.helperText)
	}
	component, err := schema.ComponentOf(schema.BuiltinComponent{DateRangePicker: rangePicker})

	return component, inputs, err
}

func (d *DateRangePicker) bindWithin(probe *bind.Probe, outer visibility) (schema.Component, []bind.Input, error) {
	component, inputs, err := d.bind(probe)
	if err != nil {
		return component, inputs, err
	}
	label := d.labelKey
	if label == nil && d.attribute != "" {
		label = new(i18n.AttributeLabel(d.attribute))
	}
	if label != nil || d.helperTextKey != nil {
		helperText := d.helperTextKey
		outer.adjusting.mark(&component, bind.Adjustment{Props: func(ctx context.Context) (map[string]any, error) {
			props := map[string]any{}
			if label != nil {
				props["label"] = label.Message(ctx)
			}
			if helperText != nil {
				props["helperText"] = helperText.Message(ctx)
			}
			return props, nil
		}})
	}
	if err := d.finishEnds(&component, inputs, outer); err != nil {
		return component, inputs, err
	}

	return shownWithin(component, inputs, outer)
}

// Each end reads its label from a catalog in the request's locale, and
// follows the panel's seconds unless the range sets them.
func (d *DateRangePicker) finishEnds(component *schema.Component, inputs []bind.Input, outer visibility) error {
	var children []schema.Component
	if err := json.Unmarshal(component.Props["children"], &children); err != nil {
		return err
	}
	for i, picker := range d.pickers() {
		label, seconds := picker.shownLabel(), picker.followsSeconds()
		if label != nil {
			inputs[i].LabelKey = label
			inputs[i].AttributeFunc = func(ctx context.Context) string { return attributeOf(label.Message(ctx)) }
		}
		if label == nil && !seconds {
			continue
		}
		outer.adjusting.mark(&children[i], bind.Adjustment{Props: func(ctx context.Context) (map[string]any, error) {
			props := map[string]any{}
			if label != nil {
				props["label"] = label.Message(ctx)
			}
			if seconds && bind.FormDefaultsOf(ctx).WithoutSeconds {
				props["withoutSeconds"] = true
			}
			return props, nil
		}})
	}
	encoded, err := json.Marshal(children)
	component.Props["children"] = encoded

	return err
}

// As Laravel's required_with, on the server alone.
// The paired field's name, which reads in the request's locale.
type requiredWith struct {
	other string
	label func(ctx context.Context) string
}

// Validate fails on an empty end beside a filled one.
func (r requiredWith) Validate(ctx context.Context, field validation.Field) error {
	if !field.Empty() || field.Other(r.other).Empty() {
		return nil
	}

	return &validation.Failure{Rule: string(RuleKindRequired), Message: messages.Message(ctx, "validation.required_with"), Replace: map[string]string{"values": r.label(ctx)}}
}

// Implicit runs the rule on an empty end.
func (requiredWith) Implicit() bool {
	return true
}

type endsFromStart struct {
	start string
	label func(ctx context.Context) string
}

// Validate fails on an end before the start.
func (r endsFromStart) Validate(ctx context.Context, field validation.Field) error {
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
		return &validation.Failure{Rule: "after_or_equal", Message: messages.Message(ctx, "validation.after_or_equal"), Replace: map[string]string{"date": r.label(ctx)}}
	}

	return nil
}
