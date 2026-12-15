package form

import (
	"errors"
	"fmt"
	"maps"
	"reflect"

	"go.laravel.com/validation"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/schema"
)

// Radio is a field that chooses one of its options, all shown at once as
// radio buttons.
type Radio struct {
	field[*Radio]
	choices

	descriptions map[string]string
	inline       bool
}

// NewRadio returns a choice of the value of the column of field, a pointer
// to a field of the probe that the resource's form function receives, among
// options that a setter gives:
//
//	form.NewRadio(&p.Status).Options(form.Option("draft", "Draft"), form.Option("published", "Published"))
func NewRadio[V any](field *V) *Radio {
	r := &Radio{}
	r.field = newField(r, field)

	return r
}

// Options sets the options, in the order the radio shows them.
func (r *Radio) Options(options ...schema.SelectOption) *Radio {
	r.options = append(r.options, options...)

	return r
}

// EnumOptions offers values, such as each constant of an enum type, labelled
// by their Label method.
func (r *Radio) EnumOptions[E Labeled](values ...E) *Radio {
	for _, value := range values {
		r.options = append(r.options, Option(fmt.Sprint(value), value.Label()))
	}

	return r
}

// Boolean chooses Yes or No for a bool column.
func (r *Radio) Boolean() *Radio {
	r.boolean = true

	return r
}

// Descriptions shows a line under the labels of the options of their
// values.
func (r *Radio) Descriptions(descriptions map[string]string) *Radio {
	r.descriptions = descriptions

	return r
}

// Inline lays the options out in a row rather than stacked.
func (r *Radio) Inline() *Radio {
	r.inline = true

	return r
}

// Columns lays the options out in as many of columns as their container
// fits, each at least 14rem wide.
func (r *Radio) Columns(columns int) *Radio {
	r.columns = columnsOf(columns)

	return r
}

// ResponsiveColumns lays the options out in columns that follow their
// container's size.
func (r *Radio) ResponsiveColumns(columns schema.Responsive[int]) *Radio {
	r.columns = new(grid.Counts(columns))

	return r
}

// GridDirection fills the columns down, column by column, with
// schema.GridDirectionColumn, rather than across.
func (r *Radio) GridDirection(direction schema.GridDirection) *Radio {
	r.gridDirection = direction

	return r
}

// DisabledOptionsFunc shows the options whose values disabled reports
// without letting the user choose them, which the panel refuses too.
func (r *Radio) DisabledOptionsFunc(disabled func(value string) bool) *Radio {
	r.disabledFunc = disabled

	return r
}

// Default sets the value the create page starts with, one of the options,
// which a create also writes when the request leaves the field out.
func (r *Radio) Default(value any) *Radio {
	r.setDefault(value)

	return r
}

func (r *Radio) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	column, err := probe.Resolve(r.ptr)
	if err != nil {
		return schema.Component{}, nil, err
	}
	var problems []error
	if bind.IsList(column.Type) {
		problems = append(problems, fmt.Errorf("the %s radio chooses one value, but its column, of type %s, holds a list: use a CheckboxList", column.Column, column.Type))
	}
	if r.boolean && (valueType(column.Type).Kind() != reflect.Bool || len(r.options) > 0) {
		problems = append(problems, fmt.Errorf("the %s radio chooses Yes or No, which needs a bool column and no options", column.Column))
	}
	if !r.boolean && len(r.options) == 0 {
		problems = append(problems, fmt.Errorf("the %s radio has no options: call Options, EnumOptions or Boolean", column.Column))
	}
	problems = append(problems, r.check(column.Column, column.Type, map[string]map[string]bool{"description": keysOf(r.descriptions)})...)
	own := []validation.Rule{r.rule()}
	if r.boolean {
		own = []validation.Rule{sentBoolean}
	}
	resolved, err := r.resolve(probe, own...)
	if err != nil {
		problems = append(problems, err)
	}
	if err := errors.Join(problems...); err != nil {
		return schema.Component{}, nil, err
	}
	radio := &schema.Radio{
		FieldBase:       resolved.base,
		Columns:         r.columns,
		Descriptions:    r.descriptions,
		DisabledOptions: r.disabledValues(),
		GridDirection:   r.gridDirection,
		Options:         r.options,
	}
	setFlags(map[**bool]bool{&radio.Boolean: r.boolean, &radio.Inline: r.inline, &radio.Nullable: isNullable(column.Type)})
	component, err := schema.ComponentOf(schema.BuiltinComponent{Radio: radio})

	return component, []bind.Input{resolved.input}, err
}

// keysOf returns the keys of a map keyed by option values, as a set.
func keysOf[V any](keyed map[string]V) map[string]bool {
	keys := map[string]bool{}
	for key := range maps.Keys(keyed) {
		keys[key] = true
	}

	return keys
}

// setFlags sets each flag of a schema that is on to true, leaving the
// others out.
func setFlags(flags map[**bool]bool) {
	for flag, on := range flags {
		if on {
			*flag = new(true)
		}
	}
}
