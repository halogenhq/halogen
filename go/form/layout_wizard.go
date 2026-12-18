package form

import (
	"context"
	"errors"
	"fmt"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/schema"
)

// Wizard is a form filled in one [Step] at a time. The panel validates each
// step's fields before the next one opens, over the Precognition protocol on
// the form's own route, and the form submits on the last step. The page keeps
// the open step's key, the slug of its label, in the step query string.
type Wizard struct {
	layout[*Wizard]

	steps         []*Step
	skippableOn   []schema.Operation
	startOnStep   int
	submitLabel   string
	texts         textKeys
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
	return w.SkippableOn(schema.OperationCreate, schema.OperationEdit)
}

// SkippableOn lets the user open any step on the pages of operations alone,
// as for a record whose steps were all filled in once:
//
//	form.NewWizard().SkippableOn(schema.OperationEdit)
func (w *Wizard) SkippableOn(operations ...schema.Operation) *Wizard {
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
// step, rather than the page's own: words, or a catalog's label.
func (w *Wizard) SubmitLabel[T i18n.Words](label T) *Wizard {
	var key *i18n.Label
	w.submitLabel, key = messages.WordsOf(label)
	w.texts.set("submitLabel", key)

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
		markTexts(&child, outer, step.texts)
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
		SubmitLabel:   optional.Of(w.submitLabel),
	}
	if w.startOnStep > 0 && w.startOnStep <= len(w.steps) {
		wizard.StartStep = new(w.steps[w.startOnStep-1].key())
	}

	component, inputs, err := builtin(schema.BuiltinComponent{Wizard: wizard}, inputs, problems...)
	markTexts(&component, outer, w.texts)

	return component, inputs, err
}

// Step is one step of a [Wizard], which lays its components out in its own
// columns, or else in the form's. A step that its conditions hide is skipped.
type Step struct {
	pane[*Step]

	label           string
	description     string
	texts           textKeys
	icon            schema.Icon
	columns         *schema.Responsive[int]
	components      []Component
	afterValidation func(ctx context.Context, state *State) error
}

// NewStep returns a step named label, words or a catalog's label, which
// reads in the request's locale, and whose key in the step query string is
// the slug of its words in en.
func NewStep[T i18n.Words](label T) *Step {
	words, key := messages.WordsOf(label)
	s := &Step{label: words}
	s.texts.set("label", key)
	s.self = s

	return s
}

// Schema adds components to the step.
func (s *Step) Schema(components ...Component) *Step {
	s.components = append(s.components, components...)

	return s
}

// Description sets the text under the step's name: words, or a catalog's
// label.
func (s *Step) Description[T i18n.Words](description T) *Step {
	var key *i18n.Label
	s.description, key = messages.WordsOf(description)
	s.texts.set("description", key)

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
	s.columns = new(grid.Counts(columns))

	return s
}

// AfterValidation runs hook on the server once "Next" finds the step's
// fields valid, before the wizard opens the next step, over the form's state
// as it validated, without writing the record. hook fails the step with a
// web.InputError on its fields, which the step shows as it shows their
// rules' errors, or sets the values of the next steps' fields and changes
// how the page shows them, which the page takes before it opens the next
// step:
//
//	form.NewStep("Venue").
//		Schema(form.NewSelect(&m.VenueID).Relationship(&m.Venue, "name").Required()).
//		AfterValidation(func(ctx context.Context, state *form.State) error {
//			if venue, ok := state.Get(&m.VenueID); ok {
//				state.Set(&m.Capacity, capacityOf(ctx, venue))
//			}
//			return nil
//		})
//
// It runs on the Precognition request that validates exactly the step's
// fields that the page shows the user, which "Next" sends. hook sets only
// the fields that the user may change, and the save validates every field
// again. The create and edit forms of a resource and of a relation manager,
// an action's modal and the form of a schema page that submits run it: the
// panel fails to boot with it anywhere else.
func (s *Step) AfterValidation(hook func(ctx context.Context, state *State) error) *Step {
	s.afterValidation = hook

	return s
}

func (s *Step) key() string {
	return names.Kebab(s.label)
}

func (s *Step) bindStep(probe *bind.Probe, outer visibility) (schema.Component, []bind.Input, error) {
	what := fmt.Sprintf("the %q step", s.label)
	shown, err := s.visibility(probe, outer, what)
	children, inputs, childErr := bindChildren(probe, shown, what, s.components)
	if s.afterValidation != nil {
		if !probe.AllowsStepHooks() {
			childErr = errors.Join(childErr, fmt.Errorf("%s can't run its AfterValidation: only the forms of a resource, of a relation manager and of a schema page that submits, and an action's modal, run it", what))
		} else {
			fields := make([]string, 0, len(inputs))
			for _, input := range inputs {
				fields = append(fields, input.Field.Column)
			}
			probe.AddStepHook(bind.StepHook{Step: s.label, Fields: fields, Run: stateUpdated(probe, s.afterValidation)})
		}
	}

	return builtin(schema.BuiltinComponent{Step: &schema.Step{
		Visibility:  shown.schema(),
		Children:    children,
		Columns:     s.columns,
		Description: optional.Of(s.description),
		Icon:        s.icon,
		Key:         s.key(),
		Label:       s.label,
	}}, inputs, err, childErr)
}
