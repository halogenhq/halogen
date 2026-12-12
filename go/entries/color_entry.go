package entries

import (
	"context"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// ColorEntry shows a value, a CSS color such as "#2563eb", as a swatch named
// by the color, or a swatch for each color of a list.
type ColorEntry struct {
	entry[*ColorEntry]

	color schema.ColorEntry
}

// NewColorEntry returns an entry of the column of field, a pointer to a
// field of the probe:
//
//	entries.NewColorEntry(&p.AccentColor).Copyable()
func NewColorEntry[V any](field *V) *ColorEntry {
	e := &ColorEntry{}
	e.of(e, e, field)

	return e
}

// Copyable adds a button that copies the color to the clipboard.
func (e *ColorEntry) Copyable() *ColorEntry {
	e.color.Copyable = new(true)

	return e
}

// Wrap wraps the swatches of a list onto more lines.
func (e *ColorEntry) Wrap() *ColorEntry {
	e.color.Wrap = new(true)

	return e
}

// BindEntry binds the entry over probe in place.
func (e *ColorEntry) BindEntry(probe *bind.Probe, place bind.EntryPlace) (schema.Component, func(ctx context.Context) (map[string]any, error), error) {
	b, err := e.bind(probe, place)
	if err != nil && b.entry.Name == "" {
		return schema.Component{}, nil, err
	}
	color := e.color
	color.EntryBase = b.base

	return e.finish(probe, b, schema.BuiltinComponent{ColorEntry: &color}, err)
}
