package entries

import (
	"context"
	"fmt"
	"reflect"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// KeyValueEntry shows a JSON object of text as a table, one row per key.
type KeyValueEntry struct {
	entry[*KeyValueEntry]

	pairs schema.KeyValueEntry
}

// NewKeyValueEntry returns an entry of the column of field, a pointer to a
// field of the probe that holds an object of text:
//
//	entries.NewKeyValueEntry(&p.Sources).KeyLabel("Outlet")
func NewKeyValueEntry[V any](field *V) *KeyValueEntry {
	e := &KeyValueEntry{}
	e.of(e, e, field)

	return e
}

// KeyLabel sets the heading of the keys' column.
func (e *KeyValueEntry) KeyLabel(label string) *KeyValueEntry {
	e.pairs.KeyLabel = &label

	return e
}

// ValueLabel sets the heading of the values' column.
func (e *KeyValueEntry) ValueLabel(label string) *KeyValueEntry {
	e.pairs.ValueLabel = &label

	return e
}

// BindEntry binds the entry over probe in place.
func (e *KeyValueEntry) BindEntry(probe *bind.Probe, place bind.EntryPlace) (schema.Component, func(ctx context.Context) (map[string]any, error), error) {
	b, err := e.bind(probe, place)
	if err != nil && b.entry.Name == "" {
		return schema.Component{}, nil, err
	}
	problems := []error{err}
	if b.field != nil && valueOf(b.field) != reflect.TypeFor[map[string]string]() {
		problems = append(problems, fmt.Errorf("the %s entry shows pairs of text, which its column, of type %s, doesn't hold: use a db.JSON[map[string]string]", b.entry.Name, b.field))
	}
	pairs := e.pairs
	pairs.EntryBase = b.base

	return e.finish(probe, b, schema.BuiltinComponent{KeyValueEntry: &pairs}, joinErrors(problems))
}
