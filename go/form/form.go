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
	components      []Component
	columns         schema.Responsive[int]
	maxWidth        schema.Width
	tableOfContents bool
}

// Component is a part of a form: a field, such as a [TextInput], a layout
// that holds components, such as a [Section], or content that writes
// nothing, such as a [Callout].
type Component interface {
	// bindWithin resolves the component over probe, inside layouts whose
	// visibility is outer, and returns its schema and the inputs of its
	// fields.
	bindWithin(probe *bind.Probe, outer visibility) (schema.Component, []bind.Input, error)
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

// MaxWidth sets how wide the form is at most. Without it, the form fills
// the page's content width.
func (f *Form) MaxWidth(width schema.Width) *Form {
	f.maxWidth = width

	return f
}

// TableOfContents lists the headings of the form's sections beside it, as
// links that jump to each one.
func (f *Form) TableOfContents() *Form {
	f.tableOfContents = true

	return f
}

// BindForm resolves the form's fields over probe, the value that the
// resource's form function received. The panel calls it when it registers,
// and fails with every field that isn't a column.
func (f *Form) BindForm(probe *bind.Probe) (bind.Form, error) {
	components, inputs, err := bindChildren(probe, visibility{}, "the form", f.components)
	bound := bind.Form{
		Schema: schema.Form{
			Columns:         f.columns,
			Components:      components,
			MaxWidth:        f.maxWidth,
			TableOfContents: flagOn(f.tableOfContents),
		},
		Inputs: inputs,
	}
	problems := []error{err}
	names := map[string]bool{}
	for _, input := range inputs {
		if names[input.Field.Column] {
			problems = append(problems, fmt.Errorf("the form has two fields of %s's %s column: keep one", probe.Model(), input.Field.Column))
		}
		names[input.Field.Column] = true
	}

	return bound, errors.Join(problems...)
}
