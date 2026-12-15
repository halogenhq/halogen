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
	"strings"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/schema"
)

// saves are the pages that write a form.
var saves = []schema.Operation{schema.OperationCreate, schema.OperationEdit}

// Form is a resource's form: its components, laid out in a grid of columns.
type Form struct {
	components      []Component
	columns         schema.Responsive[int]
	maxWidth        schema.Width
	tableOfContents bool
	disabledWhen    *Expression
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
	f.columns = grid.Counts(columns)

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

// DisabledWhen locks the form while expression holds over the record that
// the edit page opens, such as an issue once it is sent: the page shows
// every field read-only and offers no save, and an update writes none of
// them. The create page, which has no record yet, never locks it.
//
//	form.New(...).DisabledWhen(form.Field(&i.Status).Eq(models.IssueStatusSent))
func (f *Form) DisabledWhen(expression *Expression) *Form {
	f.disabledWhen = expression

	return f
}

// BindForm resolves the form's fields over probe, the value that the
// resource's form function received. The panel calls it when it registers,
// and fails with every field that isn't a column. Two fields may share a
// column when no page writes it through both, such as a post's author that
// a hidden field fills on create and a read-only select shows on edit.
func (f *Form) BindForm(probe *bind.Probe) (bind.Form, error) {
	adjusting := &adjusting{}
	components, inputs, err := bindChildren(probe, visibility{adjusting: adjusting}, "the form", f.components)
	adjustments, components, placeErr := adjusting.placed(components)
	bound := bind.Form{
		Schema: schema.Form{
			Columns:         f.columns,
			Components:      components,
			MaxWidth:        f.maxWidth,
			TableOfContents: optional.Of(f.tableOfContents),
		},
		Inputs:      inputs,
		Adjustments: adjustments,
		Actions:     probe.TakeFormActions(),
		Entries:     probe.TakeEntries(),
		StepHooks:   probe.TakeStepHooks(),
	}
	problems := []error{err, placeErr}
	if f.disabledWhen != nil {
		expr, err := f.disabledWhen.resolve(probe)
		if err != nil {
			problems = append(problems, fmt.Errorf("the form's DisabledWhen: %w", err))
		} else {
			bound.DisabledWhen = &expr
		}
	}
	if cycle := expressionCycle(inputs); cycle != nil {
		problems = append(problems, fmt.Errorf("the expressions that hide or disable %s read one another in a cycle (%s → %s), so the form could never settle which fields it submits: a field's VisibleWhen, HiddenWhen and DisabledWhen can't read the field itself, nor a field whose own expressions read it",
			strings.Join(cycle, ", "), strings.Join(cycle, " → "), cycle[0]))
	}
	problems = append(problems, namesProblems(inputs, "the form")...)
	for i, input := range inputs {
		for _, other := range inputs[:i] {
			if other.Field.Column == input.Field.Column && slices.ContainsFunc(saves, func(operation schema.Operation) bool {
				return input.Writes(operation) && other.Writes(operation)
			}) {
				problems = append(problems, fmt.Errorf("the form has two fields that write %s's %s column on one page: keep one, or hide one there", probe.Model(), input.Field.Column))
				break
			}
		}
	}

	return bound, errors.Join(problems...)
}

// expressionCycle returns the fields whose VisibleWhen, HiddenWhen and
// DisabledWhen read one another in a cycle, each the next one's value and
// the last the first's, or nil. Hiding or disabling a field changes the
// value that decides it, so such expressions may never settle. RequiredWhen
// takes no part: requiring a field doesn't change its value.
func expressionCycle(inputs []bind.Input) []string {
	reads := map[string][]string{}
	var fields []string
	for _, input := range inputs {
		column := input.Field.Column
		if _, ok := reads[column]; !ok {
			fields = append(fields, column)
		}
		for _, expr := range []*schema.Expr{input.Conditions.VisibleWhen, input.Conditions.HiddenWhen, input.Conditions.DisabledWhen} {
			reads[column] = append(reads[column], fieldsRead(expr)...)
		}
	}
	done := map[string]bool{}
	var path []string
	var from func(field string) []string
	from = func(field string) []string {
		if start := slices.Index(path, field); start >= 0 {
			return slices.Clone(path[start:])
		}
		read, ok := reads[field]
		// A name that isn't a field of the form reads as null.
		if !ok || done[field] {
			return nil
		}
		path = append(path, field)
		for _, next := range read {
			if cycle := from(next); cycle != nil {
				return cycle
			}
		}
		path = path[:len(path)-1]
		done[field] = true

		return nil
	}
	for _, field := range fields {
		if cycle := from(field); cycle != nil {
			return cycle
		}
	}

	return nil
}

// fieldsRead returns the names of the fields whose values expr reads.
func fieldsRead(expr *schema.Expr) []string {
	if expr == nil {
		return nil
	}
	var names []string
	if expr.Field != nil {
		names = append(names, *expr.Field)
	}
	if expr.Than != nil && expr.Than.Field != nil {
		names = append(names, *expr.Than.Field)
	}
	for i := range expr.Exprs {
		names = append(names, fieldsRead(&expr.Exprs[i])...)
	}

	return append(names, fieldsRead(expr.Expr)...)
}
