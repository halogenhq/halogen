package form

import (
	"context"
	"errors"
	"fmt"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// Entry is what an entry of package entries embeds to be a component of a
// form, an infolist and their layouts: it binds the entry in its place, and
// marks the props that the entry takes for each request.
type Entry struct {
	binder EntryBinder
}

// EntryBinder is an entry, which binds itself where place says and records
// itself on the probe with AddEntry. props, when set, returns the props that
// it takes for each request, such as its label in the request's locale.
type EntryBinder interface {
	BindEntry(probe *bind.Probe, place bind.EntryPlace) (component schema.Component, props func(ctx context.Context) (map[string]any, error), err error)
}

// EntryOf returns the Entry that entry embeds.
func EntryOf(entry EntryBinder) Entry {
	return Entry{binder: entry}
}

// bindWithin binds the entry inside layouts whose visibility is outer. Only
// the pages that they leave out hide it: their expressions run over a form's
// state, which an entry doesn't write.
func (e Entry) bindWithin(probe *bind.Probe, outer visibility) (schema.Component, []bind.Input, error) {
	component, props, err := e.binder.BindEntry(probe, bind.EntryPlace{
		HiddenOn:   outer.hiddenOn,
		VisibleFor: outer.visibleFor,
		VisibleOn:  outer.visibleOn,
		Lazy:       outer.lazy,
		Infolist:   outer.infolist,
	})
	if err == nil && props != nil {
		outer.adjusting.mark(&component, bind.Adjustment{Props: props})
	}

	return component, nil, err
}

// BindInfolist binds components as an infolist's, entries and layouts of
// them laid out in columns, for package entries. what names the infolist in
// a problem.
func BindInfolist(probe *bind.Probe, what string, columns schema.Responsive[int], components []Component) (bind.Infolist, error) {
	adjusting := &adjusting{}
	children, inputs, err := bindChildren(probe, visibility{adjusting: adjusting, infolist: true}, what, components)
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
		Entries:     probe.TakeEntries(),
		Adjustments: adjustments,
	}, errors.Join(problems...)
}
