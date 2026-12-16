package bind

import (
	"context"
	"encoding/json/v2"
	"maps"
	"reflect"

	"halogenhq.dev/halogen/schema"
)

// Entry is an entry of a form or an infolist as the panel reads it for each
// record: whether it shows, its state and the URL it links to.
type Entry struct {
	// Name is the entry's key in the record.
	Name string
	// HiddenOn is the pages that leave it out, its layouts' among them.
	HiddenOn []schema.Operation
	// Lazy is the key of the lazy section that holds it, or "" outside one.
	Lazy string
	// VisibleFor, when set, reports whether the user on ctx sees it, as its
	// own VisibleFor and its layouts' decide.
	VisibleFor func(ctx context.Context) (bool, error)
	// VisibleOn, when set, reports whether it shows on record.
	VisibleOn func(record any) bool
	// Relations is the relationships whose records its state reads, which
	// the page loads with the record through their related models'
	// resources.
	Relations []Relation
	// State returns its state on record, whose attributes, as the browser
	// receives them, are attributes.
	State func(ctx context.Context, record any, attributes schema.ResourceRecord) (any, error)
	// URL, when set, returns the URL that it links to on record, or "".
	URL func(record any) string
	// SuffixAction is the type of the resource's record action that follows
	// its value, if any.
	SuffixAction reflect.Type
	// SuffixURLAction is the URL action that follows its value, if any.
	SuffixURLAction *Action
	// Aggregate, when set, is the aggregate of related records that it
	// shows, which the page computes with the record.
	Aggregate *Aggregate
}

// IsHiddenOn reports whether the page of operation leaves the entry out.
func (e Entry) IsHiddenOn(operation schema.Operation) bool {
	for _, hidden := range e.HiddenOn {
		if hidden == operation {
			return true
		}
	}

	return false
}

// EntryPlace is where an entry binds: the pages that its layouts leave out,
// the users whom they show to, the records that they show on, the lazy
// section that holds it and whether it is an infolist's rather than a
// form's.
type EntryPlace struct {
	HiddenOn   []schema.Operation
	VisibleFor []func(ctx context.Context) (bool, error)
	VisibleOn  []func(record any) bool
	Lazy       string
	Infolist   bool
}

// Infolist is a bound infolist: its schema, its entries, and what its
// layouts change for each request.
type Infolist struct {
	Schema      schema.Infolist
	Entries     []Entry
	Adjustments []Adjustment
}

// AddEntry records entry, which the form or the infolist that binds it
// takes with TakeEntries.
func (p *Probe) AddEntry(entry Entry) {
	p.entries = append(p.entries, entry)
}

// TakeEntries returns the entries bound since the last call, and forgets
// them.
func (p *Probe) TakeEntries() []Entry {
	entries := p.entries
	p.entries = nil

	return entries
}

// ShownComponents returns components without the hidden entries and the
// layouts that they leave empty, with each entry's suffix action of
// actions.
func ShownComponents(components []schema.Component, hidden map[string]bool, actions map[string]schema.EntryAction) ([]schema.Component, error) {
	if len(hidden) == 0 && len(actions) == 0 {
		return components, nil
	}
	shown := make([]schema.Component, 0, len(components))
	for _, component := range components {
		if value, ok := component.Props["name"]; ok {
			var name string
			if err := json.Unmarshal(value, &name); err != nil {
				return nil, err
			}
			if hidden[name] {
				continue
			}
			if action, ok := actions[name]; ok {
				encoded, err := json.Marshal(action)
				if err != nil {
					return nil, err
				}
				component.Props = maps.Clone(component.Props)
				component.Props["suffixAction"] = encoded
			}
			shown = append(shown, component)
			continue
		}
		value, ok := component.Props["children"]
		if !ok {
			shown = append(shown, component)
			continue
		}
		var children []schema.Component
		if err := json.Unmarshal(value, &children); err != nil {
			return nil, err
		}
		kept, err := ShownComponents(children, hidden, actions)
		if err != nil {
			return nil, err
		}
		if len(children) > 0 && len(kept) == 0 {
			continue
		}
		encoded, err := json.Marshal(kept)
		if err != nil {
			return nil, err
		}
		component.Props = maps.Clone(component.Props)
		component.Props["children"] = encoded
		shown = append(shown, component)
	}

	return shown, nil
}
