// Package form builds a resource's create and edit form from fields over
// its model's columns. Each field takes a pointer to a field of the probe
// that the resource's form function receives, such as
// form.NewTextInput(&p.Name), which the panel resolves to the column when it
// registers.
package form

import (
	"errors"
	"fmt"
	"slices"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/schema"
)

// saves are the pages that write a form.
var saves = []schema.Operation{schema.OperationCreate, schema.OperationEdit}

// Form is a resource's form: its components, laid out in a grid of columns.
type Form struct {
	components []Component
	columns    schema.Responsive[int]
}

// Component is a part of a form: a field, such as a [TextInput], or a
// control over several fields, such as a [DateRangePicker].
type Component interface {
	// bind resolves the component's fields over probe and returns its schema
	// and the inputs that it writes.
	bind(probe *bind.Probe) (schema.Component, []bind.Input, error)
}

// New returns a form of components, which lays them out in as many of two
// columns as its container fits.
func New(components ...Component) *Form {
	return &Form{components: components, columns: grid.Columns(2)}
}

// Columns lays the form out in as many of columns as its container fits,
// each at least 14rem wide, one on a narrow screen.
func (f *Form) Columns(columns int) *Form {
	f.columns = grid.Columns(columns)

	return f
}

// ResponsiveColumns lays the form out in columns that follow the
// container's size:
//
//	form.New(...).ResponsiveColumns(schema.NewResponsive(1).From(schema.ContainerSizeMD, 2))
func (f *Form) ResponsiveColumns(columns schema.Responsive[int]) *Form {
	f.columns = columns

	return f
}

// BindForm resolves the form's fields over probe, the value that the
// resource's form function received. The panel calls it when it registers,
// and fails with every field that isn't a column. Two fields may share a
// column when no page writes it through both, such as a post's author that
// a hidden field fills on create and a read-only select shows on edit.
func (f *Form) BindForm(probe *bind.Probe) (bind.Form, error) {
	bound := bind.Form{Schema: schema.Form{Columns: f.columns}}
	var problems []error
	for i, component := range f.components {
		component, inputs, err := component.bind(probe)
		if err != nil {
			problems = append(problems, fmt.Errorf("the form's component %d: %w", i+1, err))
			continue
		}
		for _, input := range inputs {
			for _, other := range bound.Inputs {
				if other.Field.Column == input.Field.Column && slices.ContainsFunc(saves, func(operation schema.Operation) bool {
					return input.Writes(operation) && other.Writes(operation)
				}) {
					problems = append(problems, fmt.Errorf("the form has two fields that write %s's %s column on one page: keep one, or hide one there", probe.Model(), input.Field.Column))
					break
				}
			}
			bound.Inputs = append(bound.Inputs, input)
		}
		// A field that fills its value on create shows on no page.
		if !slices.ContainsFunc(inputs, func(input bind.Input) bool { return input.FillOnCreate != nil }) {
			bound.Schema.Components = append(bound.Schema.Components, component)
		}
	}

	return bound, errors.Join(problems...)
}
