package entries

import (
	"context"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// CodeEntry shows a value as code, highlighted in its language, in the
// panel's monospace font. A JSON value that isn't text shows indented.
type CodeEntry struct {
	entry[*CodeEntry]

	code schema.CodeEntry
}

// NewCodeEntry returns an entry of the column of field, a pointer to a field
// of the probe:
//
//	entries.NewCodeEntry(&p.SchemaMarkup).Language(schema.LanguageJSON)
func NewCodeEntry[V any](field *V) *CodeEntry {
	e := &CodeEntry{}
	e.of(e, e, field)

	return e
}

// Language highlights the code as language.
func (e *CodeEntry) Language(language schema.Language) *CodeEntry {
	e.code.Language = language

	return e
}

// Copyable adds a button that copies the code to the clipboard.
func (e *CodeEntry) Copyable() *CodeEntry {
	e.code.Copyable = new(true)

	return e
}

// BindEntry binds the entry over probe in place.
func (e *CodeEntry) BindEntry(probe *bind.Probe, place bind.EntryPlace) (schema.Component, func(ctx context.Context) (map[string]any, error), error) {
	b, err := e.bind(probe, place)
	if err != nil && b.entry.Name == "" {
		return schema.Component{}, nil, err
	}
	code := e.code
	code.EntryBase = b.base

	return e.finish(probe, b, schema.BuiltinComponent{CodeEntry: &code}, err)
}
