// Package form builds a resource's create and edit form from fields over
// its model's columns. Each field takes a pointer to a field of the probe
// that the resource's form function receives, such as
// form.NewTextInput(&p.Name), which the panel resolves to the column when it
// registers.
package form

import (
	"errors"
	"fmt"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/schema"
)

// Form is a resource's form: its components, laid out in a grid of columns.
type Form struct {
	components []Component
	columns    int
}

// Component is a part of a form: a field, such as a [TextInput].
type Component interface {
	// bind resolves the component's field over probe and returns its schema
	// and the input that it writes.
	bind(probe *bind.Probe) (schema.Component, bind.Input, error)
}

// New returns a form of components, which lays them out in as many of two
// columns as its container fits.
func New(components ...Component) *Form {
	return &Form{components: components, columns: 2}
}

// Columns lays the form out in as many of columns as its container fits,
// one on a narrow screen.
func (f *Form) Columns(columns int) *Form {
	f.columns = columns

	return f
}

// BindForm resolves the form's fields over probe, the value that the
// resource's form function received. The panel calls it when it registers,
// and fails with every field that isn't a column.
func (f *Form) BindForm(probe *bind.Probe) (bind.Form, error) {
	bound := bind.Form{Schema: schema.Form{Columns: grid.Columns(f.columns)}}
	var problems []error
	names := map[string]bool{}
	for i, component := range f.components {
		component, input, err := component.bind(probe)
		if err != nil {
			problems = append(problems, fmt.Errorf("the form's component %d: %w", i+1, err))
			continue
		}
		if names[input.Field.Column] {
			problems = append(problems, fmt.Errorf("the form has two fields of %s's %s column: keep one", probe.Model(), input.Field.Column))
		}
		names[input.Field.Column] = true
		bound.Schema.Components = append(bound.Schema.Components, component)
		bound.Inputs = append(bound.Inputs, input)
	}

	return bound, errors.Join(problems...)
}
