package entries

import (
	"context"
	"encoding/json/v2"
	"fmt"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// CustomEntry is an entry that a component of the host's asset module draws,
// registered under its component's name, with the host's own props, which
// the component's <name>.schema.json describes and
// halogentest.AssertCustomProps checks.
type CustomEntry struct {
	entry[*CustomEntry]

	component string
	hostProps any
}

// NewCustomEntry returns an entry of the column of field, a pointer to a
// field of the probe, that the component registered as component draws:
//
//	entries.NewCustomEntry(&p.Rating, "rating-stars").Props(map[string]any{"max": 5})
func NewCustomEntry[V any](field *V, component string) *CustomEntry {
	e := &CustomEntry{component: component}
	e.of(e, e, field)

	return e
}

// Props sets the host's own props, which the component receives as they
// encode to JSON.
func (e *CustomEntry) Props(props any) *CustomEntry {
	e.hostProps = props

	return e
}

// BindEntry binds the entry over probe in place.
func (e *CustomEntry) BindEntry(probe *bind.Probe, place bind.EntryPlace) (schema.Component, func(ctx context.Context) (map[string]any, error), error) {
	b, err := e.bind(probe, place)
	if err != nil && b.entry.Name == "" {
		return schema.Component{}, nil, err
	}
	props := e.hostProps
	if props == nil {
		props = map[string]any{}
	}
	encodedProps, propsErr := json.Marshal(props)
	if propsErr != nil {
		return schema.Component{}, nil, fmt.Errorf("the %s entry's props: %w", b.entry.Name, propsErr)
	}
	encoded, encodeErr := json.Marshal(schema.CustomEntry{EntryBase: b.base, Component: e.component, Custom: "entry", Props: encodedProps})
	var component schema.Component
	if encodeErr == nil {
		encodeErr = json.Unmarshal(encoded, &component)
	}
	if err = joinErrors([]error{err, encodeErr}); err != nil {
		return component, nil, err
	}
	probe.AddEntry(b.entry)

	return component, e.props(), nil
}
