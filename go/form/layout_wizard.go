package form

import (
	"fmt"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/schema"
)

// Wizard is a form filled in one [Step] at a time. The panel validates each
// step's fields before the next one opens, over the Precognition protocol on
// the form's own route, and the form submits on the last step. The page keeps
// the open step's key, the slug of its label, in the step query string.
type Wizard struct {
	layout[*Wizard]

	steps         []*Step
	skippableOn   []halogen.Operation
	startOnStep   int
	submitLabel   string
	completedIcon schema.Icon
}

// NewWizard returns a wizard, which Step adds to:
//
//	form.NewWizard().Step(form.NewStep("Draft").Schema(...)).Step(form.NewStep("Publish").Schema(...))
func NewWizard() *Wizard {
	w := &Wizard{}
	w.self = w

	return w
}

// Step adds step after the others.
func (w *Wizard) Step(step *Step) *Wizard {
	w.steps = append(w.steps, step)

	return w
}

// Skippable lets the user open any step from the list of steps, without
// validating the steps before it, on the create and the edit page.
func (w *Wizard) Skippable() *Wizard {
	return w.SkippableOn(halogen.OperationCreate, halogen.OperationEdit)
}

// SkippableOn lets the user open any step on the pages of operations alone,
// as for a record whose steps were all filled in once:
//
//	form.NewWizard().SkippableOn(halogen.OperationEdit)
func (w *Wizard) SkippableOn(operations ...halogen.Operation) *Wizard {
	w.skippableOn = appendNew(w.skippableOn, operations...)

	return w
}

// StartOnStep opens the step at position, counted from one, when the URL
// names none. The first opens otherwise, and when no step is at position.
func (w *Wizard) StartOnStep(position int) *Wizard {
	w.startOnStep = position

	return w
}

// SubmitLabel writes label on the button that submits the form on the last
// step, rather than the page's own.
func (w *Wizard) SubmitLabel(label string) *Wizard {
	w.submitLabel = label

	return w
}

// CompletedIcon shows icon on each step that the user has completed, rather
// than a check.
func (w *Wizard) CompletedIcon(icon schema.Icon) *Wizard {
	w.completedIcon = icon

	return w
}

func (w *Wizard) bindWithin(probe *bind.Probe, outer visibility) (schema.Component, []bind.Input, error) {
	shown, err := w.visibility(probe, outer, "a wizard")
	problems := []error{err}
	children := []schema.Component{}
	var inputs []bind.Input
	for _, step := range w.steps {
		child, bound, err := step.bindStep(probe, shown)
		if err != nil {
			problems = append(problems, err)
			continue
		}
		gate(&child, step, shown)
		children = append(children, child)
		inputs = append(inputs, bound...)
	}
	wizard := &schema.Wizard{
		Visibility:    shown.schema(),
		Children:      children,
		ColumnOrder:   w.columnOrder,
		ColumnSpan:    w.columnSpan,
		ColumnStart:   w.columnStart,
		CompletedIcon: w.completedIcon,
		SkippableOn:   w.skippableOn,
		SubmitLabel:   textOrNil(w.submitLabel),
	}
	if w.startOnStep > 0 && w.startOnStep <= len(w.steps) {
		wizard.StartStep = new(w.steps[w.startOnStep-1].key())
	}

	return builtin(schema.BuiltinComponent{Wizard: wizard}, inputs, problems...)
}

// Step is one step of a [Wizard], which lays its components out in its own
// columns, or else in the form's. A step that its conditions hide is skipped.
type Step struct {
	pane[*Step]

	label       string
	description string
	icon        schema.Icon
	columns     *schema.Responsive[int]
	components  []Component
}

// NewStep returns a step named label, whose key in the step query string is
// label's slug.
func NewStep(label string) *Step {
	s := &Step{label: label}
	s.self = s

	return s
}

// Schema adds components to the step.
func (s *Step) Schema(components ...Component) *Step {
	s.components = append(s.components, components...)

	return s
}

// Description sets the text under the step's name.
func (s *Step) Description(description string) *Step {
	s.description = description

	return s
}

// Icon sets the step's icon.
func (s *Step) Icon(icon schema.Icon) *Step {
	s.icon = icon

	return s
}

// Columns lays the step's components out in as many of columns as its
// container fits, one on a narrow screen.
func (s *Step) Columns(columns int) *Step {
	s.columns = new(grid.Columns(columns))

	return s
}

// ResponsiveColumns lays the step's components out in columns that follow
// the container's size.
func (s *Step) ResponsiveColumns(columns schema.Responsive[int]) *Step {
	s.columns = &columns

	return s
}

func (s *Step) key() string {
	return halogen.Kebab(s.label)
}

func (s *Step) bindStep(probe *bind.Probe, outer visibility) (schema.Component, []bind.Input, error) {
	what := fmt.Sprintf("the %q step", s.label)
	shown, err := s.visibility(probe, outer, what)
	children, inputs, childErr := bindChildren(probe, shown, what, s.components)

	return builtin(schema.BuiltinComponent{Step: &schema.Step{
		Visibility:  shown.schema(),
		Children:    children,
		Columns:     s.columns,
		Description: textOrNil(s.description),
		Icon:        s.icon,
		Key:         s.key(),
		Label:       s.label,
	}}, inputs, err, childErr)
}
