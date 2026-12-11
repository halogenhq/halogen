package form

import (
	"context"
	"encoding/json/jsontext"
	"errors"
	"fmt"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// Action is an action that a form shows beside a field, in a section's
// header or footer, in a callout or in a row among its components, such as
// an *action.FormAction, which the server runs on the form's state, or an
// *action.ClientAction, which the browser runs alone. The form binds it over
// its model.
type Action interface {
	BindFormAction(probe *bind.Probe) (bind.FormAction, error)
}

// bindActions binds actions beside the field of column, none for a layout's,
// keeps them for the form that the probe binds, and returns their schema.
func bindActions(probe *bind.Probe, column string, actions []Action) ([]schema.FormAction, error) {
	var bound []schema.FormAction
	var problems []error
	for i, action := range actions {
		form, err := action.BindFormAction(probe)
		if err != nil {
			problems = append(problems, fmt.Errorf("action %d: %w", i+1, err))
			continue
		}
		if form.Section != "" {
			problems = append(problems, fmt.Errorf("action %d saves a section: put it in a section's FooterActions", i+1))
			continue
		}
		form.Field = column
		probe.AddFormAction(form)
		bound = append(bound, form.Schema)
	}

	return bound, errors.Join(problems...)
}

// Actions is a row of actions among a form's components.
type Actions struct {
	placed[*Actions]

	actions []Action
}

// NewActions returns a row of actions:
//
//	form.NewActions(action.NewFormAction(CheckLinks{}))
func NewActions(actions ...Action) *Actions {
	a := &Actions{actions: actions}
	a.self = a

	return a
}

func (a *Actions) bindWithin(probe *bind.Probe, outer visibility) (schema.Component, []bind.Input, error) {
	shown, err := a.visibility(probe, outer, "the row of actions")
	actions, actionsErr := bindActions(probe, "", a.actions)
	component := schema.Component{Component: "Actions", Props: map[string]jsontext.Value{}}
	componentErr := setProps(&component, map[string]any{
		"actions":     actions,
		"columnSpan":  a.columnSpan,
		"columnStart": a.columnStart,
		"columnOrder": a.columnOrder,
		"hiddenOn":    shown.hiddenOn,
		"visibleWhen": shown.visibleWhen,
		"hiddenWhen":  shown.hiddenWhen,
	})

	return component, nil, errors.Join(err, actionsErr, componentErr)
}

// fieldActions are the actions beside a field: next to its hint, and at the
// start and the end of its input's box.
type fieldActions struct {
	hint   []Action
	prefix []Action
	suffix []Action
}

// HintAction adds an action next to the field's hint, such as one that
// shortens its value.
func (f *field[F]) HintAction(action Action) F {
	f.actions.hint = append(f.actions.hint, action)

	return f.self
}

// PrefixAction adds an action at the start of the field's input's box.
func (f *field[F]) PrefixAction(action Action) F {
	f.actions.prefix = append(f.actions.prefix, action)

	return f.self
}

// SuffixAction adds an action at the end of the field's input's box, such as
// one that copies its value.
func (f *field[F]) SuffixAction(action Action) F {
	f.actions.suffix = append(f.actions.suffix, action)

	return f.self
}

// apply binds the field's actions beside its column and sets them on base.
func (a fieldActions) apply(probe *bind.Probe, column string, base *schema.FieldBase) error {
	var problems []error
	var err error
	if base.HintActions, err = bindActions(probe, column, a.hint); err != nil {
		problems = append(problems, fmt.Errorf("%s's hint actions: %w", column, err))
	}
	if base.PrefixActions, err = bindActions(probe, column, a.prefix); err != nil {
		problems = append(problems, fmt.Errorf("%s's prefix actions: %w", column, err))
	}
	if base.SuffixActions, err = bindActions(probe, column, a.suffix); err != nil {
		problems = append(problems, fmt.Errorf("%s's suffix actions: %w", column, err))
	}

	return errors.Join(problems...)
}

// RunState runs run on a form's state on operation's page, values by column
// as the browser holds them, over probe, the form's model, and returns what
// it changed. A form action runs on it.
func RunState(ctx context.Context, probe *bind.Probe, operation schema.Operation, values map[string]jsontext.Value, run func(state *State) error) (schema.FormStatePatch, error) {
	state := &State{operation: operation, values: values, probe: probe}
	if err := run(state); err != nil {
		return schema.FormStatePatch{}, err
	}
	if err := errors.Join(state.problems...); err != nil {
		return schema.FormStatePatch{}, err
	}

	return state.patch, nil
}
