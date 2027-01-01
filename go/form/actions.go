package form

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/schema"
)

// Action is an action that a form shows beside a field, in a section's
// header or footer, in a callout or in a row among its components, such as
// an *action.FormAction, which the server runs on the form's state, or an
// *action.ClientAction, which the browser runs alone. The form binds it over
// its model.
type Action interface {
	formActionBinder
}

// Its own name keeps the binder's type out of the documentation.
type formActionBinder = bind.FormActionBinder[*State]

// actionWords word, by name, the texts of the form actions and of their
// modals in each request's language.
type actionWords map[string]func(ctx context.Context, action *schema.Action) error

func (w actionWords) add(action bind.FormAction) actionWords {
	var modal []bind.Adjustment
	if action.Modal != nil {
		modal = action.Modal.Adjustments
	}
	if action.Words == nil && len(modal) == 0 {
		return w
	}
	if w == nil {
		w = actionWords{}
	}
	w[action.Schema.Name] = func(ctx context.Context, shown *schema.Action) error {
		if action.Words != nil {
			action.Words(ctx, shown)
		}
		if len(modal) == 0 {
			return nil
		}
		worded, err := bind.Adjust(ctx, modal, schema.Form{Components: shown.Schema})
		shown.Schema = worded.Components

		return err
	}

	return w
}

// in returns actions as the request on ctx reads them.
func (w actionWords) in(ctx context.Context, actions []schema.FormAction) ([]schema.FormAction, error) {
	worded := make([]schema.FormAction, len(actions))
	for i, action := range actions {
		var err error
		if worded[i], err = w.word(ctx, action); err != nil {
			return nil, err
		}
	}

	return worded, nil
}

// word returns action as the request on ctx reads it.
func (w actionWords) word(ctx context.Context, action schema.FormAction) (schema.FormAction, error) {
	word, ok := w[action.Name]
	if !ok {
		return action, nil
	}
	err := word(ctx, &action.Action)

	return action, err
}

// mark words the actions that component holds in props, by prop, in each
// request's locale.
func (w actionWords) mark(component *schema.Component, outer visibility, props map[string]func(ctx context.Context) (any, error)) {
	if len(w) == 0 || outer.adjusting == nil {
		return
	}
	outer.adjusting.mark(component, bind.Adjustment{Props: func(ctx context.Context) (map[string]any, error) {
		worded := make(map[string]any, len(props))
		for prop, actions := range props {
			var err error
			if worded[prop], err = actions(ctx); err != nil {
				return nil, err
			}
		}
		return worded, nil
	}})
}

func bindActions(probe *bind.Probe, column string, actions []Action) ([]schema.FormAction, actionWords, error) {
	var bound []schema.FormAction
	var words actionWords
	var problems []error
	for _, action := range actions {
		form, err := action.BindFormAction(probe, runState)
		if err != nil {
			problems = append(problems, err)
			continue
		}
		if form.Section != "" {
			problems = append(problems, fmt.Errorf("the %s action saves a section: put it in a section's FooterActions", form.Section))
			continue
		}
		form.Field = column
		probe.AddFormAction(form)
		bound = append(bound, form.Schema)
		words = words.add(form)
	}

	return bound, words, errors.Join(problems...)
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
	a.self, a.site = a, callsite.Here()

	return a
}

func (a *Actions) bindWithin(probe *bind.Probe, outer visibility) (schema.Component, []bind.Input, error) {
	shown, err := a.visibility(probe, outer, "the row of actions")
	actions, words, actionsErr := bindActions(probe, "", a.actions)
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
	words.mark(&component, outer, map[string]func(ctx context.Context) (any, error){
		"actions": func(ctx context.Context) (any, error) { return words.in(ctx, actions) },
	})

	return component, nil, errors.Join(err, actionsErr, componentErr)
}

type fieldActions struct {
	hint   []Action
	prefix []Action
	suffix []Action
	// The bound actions' words, which the field's props read in each
	// request's locale.
	words actionWords
}

// HintAction adds an action next to the field's hint, such as one that
// shortens its value.
func (f *field[Self]) HintAction(action Action) Self {
	f.actions.hint = append(f.actions.hint, action)

	return f.self
}

func (a *fieldActions) apply(probe *bind.Probe, column string, base *schema.FieldBase) error {
	var problems []error
	a.words = nil
	for _, place := range []struct {
		what    string
		actions []Action
		bound   *[]schema.FormAction
	}{
		{"hint", a.hint, &base.HintActions},
		{"prefix", a.prefix, &base.PrefixActions},
		{"suffix", a.suffix, &base.SuffixActions},
	} {
		bound, words, err := bindActions(probe, column, place.actions)
		if err != nil {
			problems = append(problems, callsite.Within(column+"'s "+place.what+" actions", err))
		}
		*place.bound = bound
		if len(words) > 0 && a.words == nil {
			a.words = actionWords{}
		}
		maps.Copy(a.words, words)
	}

	return errors.Join(problems...)
}

// props returns the field's actions as each request reads them, from those
// of component, or nil when none has words.
func (a *fieldActions) props(component *schema.Component) (func(ctx context.Context) (map[string]any, error), error) {
	if len(a.words) == 0 {
		return nil, nil
	}
	lists := map[string][]schema.FormAction{}
	for _, prop := range []string{"hintActions", "prefixActions", "suffixActions"} {
		if len(component.Props[prop]) == 0 {
			continue
		}
		var actions []schema.FormAction
		if err := json.Unmarshal(component.Props[prop], &actions); err != nil {
			return nil, err
		}
		lists[prop] = actions
	}
	words := a.words

	return func(ctx context.Context) (map[string]any, error) {
		worded := make(map[string]any, len(lists))
		for prop, actions := range lists {
			var err error
			if worded[prop], err = words.in(ctx, actions); err != nil {
				return nil, err
			}
		}
		return worded, nil
	}, nil
}

// A form action and a live field's AfterStateUpdated run on the state.
func runState(ctx context.Context, probe *bind.Probe, held bind.FormState, hook func(ctx context.Context, state *State) error) (schema.FormStatePatch, error) {
	state := newState(probe, held)
	if err := hook(ctx, state); err != nil {
		return schema.FormStatePatch{}, err
	}
	if err := errors.Join(state.problems...); err != nil {
		return schema.FormStatePatch{}, err
	}

	return state.patch(), nil
}
