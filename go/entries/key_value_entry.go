package entries

import (
	"context"
	"fmt"
	"reflect"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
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

// KeyLabel sets the heading of the keys' column: words, or a catalog's
// label, which reads in the request's locale.
func (e *KeyValueEntry) KeyLabel[T i18n.Words](label T) *KeyValueEntry {
	words, key := messages.WordsOf(label)
	e.pairs.KeyLabel = &words
	e.setText("keyLabel", key)

	return e
}

// ValueLabel sets the heading of the values' column: words, or a catalog's
// label.
func (e *KeyValueEntry) ValueLabel[T i18n.Words](label T) *KeyValueEntry {
	words, key := messages.WordsOf(label)
	e.pairs.ValueLabel = &words
	e.setText("valueLabel", key)

	return e
}

// BindEntry binds the entry over probe in place.
func (e *KeyValueEntry) BindEntry(probe *bind.Probe, place bind.EntryPlace) (schema.Component, func(ctx context.Context) (map[string]any, error), error) {
	b, err := e.bind(probe, place)
	if err != nil && b.entry.Name == "" {
		return schema.Component{}, nil, err
	}
	problems := []error{err}
	if b.field != nil && bind.ValueType(b.field) != reflect.TypeFor[map[string]string]() {
		problems = append(problems, fmt.Errorf("the %s entry shows pairs of text, which its column, of type %s, doesn't hold: use a db.JSON[map[string]string]", b.entry.Name, b.field))
	}
	pairs := e.pairs
	pairs.EntryBase = b.base

	return e.finish(probe, b, schema.BuiltinComponent{KeyValueEntry: &pairs}, joinErrors(problems))
}
