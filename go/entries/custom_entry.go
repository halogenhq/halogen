package entries

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/schema"
)

// CustomEntry is an entry that a component of the host's asset module draws,
// registered under its component's name, with the host's own props, which
// the component's <name>.schema.json describes and
// halogentest.AssertCustomProps checks.
type CustomEntry struct {
	entry[*CustomEntry]

	component     string
	hostProps     any
	hostPropsFunc func(ctx context.Context) (any, error)
}

// NewCustomEntry returns an entry of the column of field, a pointer to a
// field of the probe, that the component registered as component draws:
//
//	entries.NewCustomEntry(&p.Rating, "rating-stars").Props(map[string]any{"max": 5})
func NewCustomEntry[V any](field *V, component string) *CustomEntry {
	e := &CustomEntry{component: component}
	e.of(e, e.bindEntry, field)

	return e
}

// NewComputedCustomEntry returns an entry named name, which also gives its
// default label, of what state computes from a record of M for the request on
// ctx, that the component registered as component draws. Name it apart from
// the form's fields:
//
//	entries.NewComputedCustomEntry("place", "MapPreview", func(_ context.Context, v *models.Venue) place { return placeOf(v) })
func NewComputedCustomEntry[M, V any](name, component string, state func(ctx context.Context, record *M) V) *CustomEntry {
	e := &CustomEntry{component: component}
	ofComputed(&e.entry, e, e.bindEntry, name, state)

	return e
}

// NewRelatedCustomEntry returns an entry of the related value that a
// plugin's field keeps in rows of its own, over field, the pointer to the
// field of the probe that no column holds which the form's field takes too,
// that the component registered as component draws, such as a media
// collection's thumbnails. The record that the View page reads holds the
// value, for a user who sees the field:
//
//	entries.NewRelatedCustomEntry(&m.Photos, "MediaThumbnails")
func NewRelatedCustomEntry[V any](field *V, component string) *CustomEntry {
	e := &CustomEntry{component: component}
	e.ofRelated(e, e.bindEntry, field)

	return e
}

// Props sets the host's own props, which the component receives as they
// encode to JSON, each time the panel builds a request's schema: an
// i18n.Label in them encodes as its message in the request's locale, with
// its :name placeholders for the component to fill.
func (e *CustomEntry) Props(props any) *CustomEntry {
	e.hostProps = props

	return e
}

// PropsFunc computes the host's own props for the request on ctx, in place of
// Props, such as from what [halogenhq.dev/halogen.PluginOf] gives. Its error
// fails the request.
func (e *CustomEntry) PropsFunc(props func(ctx context.Context) (any, error)) *CustomEntry {
	e.hostPropsFunc = props

	return e
}

func (e *CustomEntry) bindEntry(probe *bind.Probe, place bind.EntryPlace) (schema.Component, func(ctx context.Context) (map[string]any, error), error) {
	b, err := e.bind(probe, place)
	if err != nil && b.entry.Name == "" {
		return schema.Component{}, nil, err
	}
	encodedProps, requestProps, propsErr := messages.Props(e.hostProps, e.hostPropsFunc)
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

	return component, withHostProps(e.props(), requestProps), nil
}

// withHostProps returns the props that labels gives an entry for a request,
// with its host's own as host encodes them.
func withHostProps(labels func(ctx context.Context) (map[string]any, error), host func(ctx context.Context) (jsontext.Value, error)) func(ctx context.Context) (map[string]any, error) {
	if host == nil {
		return labels
	}

	return func(ctx context.Context) (map[string]any, error) {
		props := map[string]any{}
		if labels != nil {
			var err error
			if props, err = labels(ctx); err != nil {
				return nil, err
			}
		}
		encoded, err := host(ctx)
		if err != nil {
			return nil, err
		}
		props["props"] = encoded
		return props, nil
	}
}
