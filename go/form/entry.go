package form

import (
	"errors"
	"fmt"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/schema"
)

// Entry is what an entry of package entries embeds to be a component of a
// form, an infolist and their layouts: it binds the entry in its place, and
// marks the props that the entry takes for each request.
type Entry struct{ entryBinding }

// Its own name keeps the binding's type out of the documentation.
type entryBinding = bind.EntryBinding

// The entry's own binding places its problems.
func (e Entry) declaredAt() callsite.Site { return callsite.Site{} }

// A form's expressions run over its state, which an entry doesn't write, so only its layouts' pages hide it.
func (e Entry) bindWithin(probe *bind.Probe, outer visibility) (schema.Component, []bind.Input, error) {
	component, props, err := e.BindEntry(probe, bind.EntryPlace{
		HiddenOn:    outer.hiddenOn,
		VisibleFor:  outer.visibleFor,
		VisibleOn:   outer.visibleOn,
		Conditional: outer.visibleWhen != nil || outer.hiddenWhen != nil,
		Lazy:        outer.lazy,
		Infolist:    outer.infolist,
	})
	if err == nil && props != nil {
		outer.adjusting.mark(&component, bind.Adjustment{Props: props})
	}

	return component, nil, err
}

// Package entries binds an infolist's components through a form of them, in the infolist's columns.
func (f *Form) bindInfolist(probe *bind.Probe, what string, columns schema.Responsive[int]) (bind.Infolist, error) {
	adjusting := &adjusting{}
	children, inputs, err := bindChildren(probe, visibility{adjusting: adjusting, infolist: true}, f.components)
	adjustments, children, placeErr := adjusting.placed(children)
	problems := []error{err, placeErr}
	for _, input := range inputs {
		problems = append(problems, fmt.Errorf("%s holds the %s field, which writes: show its value with an entry, such as entries.NewTextEntry", what, input.Field.Column))
	}
	if actions := probe.TakeFormActions(); len(actions) > 0 {
		problems = append(problems, fmt.Errorf("%s holds the %s form action, which runs beside a form's fields: show a record action with an entry's SuffixAction", what, actions[0].Schema.Name))
	}

	return bind.Infolist{
		Schema:      schema.Infolist{Columns: columns, Components: children},
		Entries:     bind.Sharing(probe.TakeEntries(), ""),
		Adjustments: adjustments,
		Icons:       icons.Entries(children),
	}, errors.Join(problems...)
}
