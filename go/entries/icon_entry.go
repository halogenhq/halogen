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

// IconEntry shows a value as an icon, as a table's IconColumn does: a check
// or a cross for a yes or no value, the icon that Icons gives the value, or
// without Icons the icon that the value names, as an icon picker stores it.
type IconEntry struct {
	entry[*IconEntry]

	icon      schema.IconEntry
	labelKeys messages.Labels
}

// NewIconEntry returns an entry of the column of field, a pointer to a field
// of the probe:
//
//	entries.NewIconEntry(&p.Published).Boolean()
func NewIconEntry[V any](field *V) *IconEntry {
	e := &IconEntry{}
	e.of(e, e.bindEntry, field)

	return e
}

// Boolean shows true as a check and false as a cross.
func (e *IconEntry) Boolean() *IconEntry {
	e.icon.Boolean = new(true)

	return e
}

// TrueIcon sets the icon of true, which makes the entry Boolean.
func (e *IconEntry) TrueIcon(icon schema.Icon) *IconEntry {
	e.icon.TrueIcon = icon

	return e.Boolean()
}

// FalseIcon sets the icon of false, which makes the entry Boolean.
func (e *IconEntry) FalseIcon(icon schema.Icon) *IconEntry {
	e.icon.FalseIcon = icon

	return e.Boolean()
}

// TrueColor sets the color of true, which makes the entry Boolean.
func (e *IconEntry) TrueColor(color schema.Color) *IconEntry {
	e.icon.TrueColor = color

	return e.Boolean()
}

// FalseColor sets the color of false, which makes the entry Boolean.
func (e *IconEntry) FalseColor(color schema.Color) *IconEntry {
	e.icon.FalseColor = color

	return e.Boolean()
}

// Icons sets the icon of each value, as table.ValueIcon gives it. A later
// icon of a value replaces the earlier one.
func (e *IconEntry) Icons(icons ...schema.ValueIcon) *IconEntry {
	e.icon.Icons = bind.AddIcons(e.icon.Icons, icons)

	return e
}

// EnumIcons shows the icon of each of values, such as each constant of an
// enum type, from their Icon method.
func (e *IconEntry) EnumIcons[E schema.Iconed](values ...E) *IconEntry {
	return e.Icons(bind.EnumIcons(values)...)
}

// Colors sets the color of each value, as table.ValueColor gives it. A
// later color of a value replaces the earlier one.
func (e *IconEntry) Colors(colors ...schema.ValueColor) *IconEntry {
	e.icon.Colors = bind.AddColors(e.icon.Colors, colors)

	return e
}

// EnumColors colors the icon of each of values, such as each constant of an enum
// type, by their Color method.
func (e *IconEntry) EnumColors[E schema.Colored](values ...E) *IconEntry {
	return e.Colors(bind.EnumColors(values)...)
}

// ColorFunc colors the icon with the color that color returns for the
// record, in place of Colors and the true and false colors, which show for "".
func (e *IconEntry) ColorFunc[M any](color func(record *M) schema.Color) *IconEntry {
	e.onRecord.colored(color)

	return e
}

// IconFunc shows the icon that icon returns for the record, in place of
// Icons and the true and false icons, which show for "". An infolist's entry
// alone takes it.
func (e *IconEntry) IconFunc[M any](icon func(record *M) schema.Icon) *IconEntry {
	e.onRecord.iconed(icon)

	return e
}

// Labels sets the words of each value, as table.ValueLabel gives them,
// which show beside its icon and name it to assistive technology. A
// later label of a value replaces the earlier one.
func (e *IconEntry) Labels(labels ...i18n.ValueLabel) *IconEntry {
	e.icon.Labels = bind.AddLabels(e.icon.Labels, &e.labelKeys, labels)

	return e
}

// EnumLabels shows the label of each of values in place of it, such as each
// constant of an enum type, from their Label method.
func (e *IconEntry) EnumLabels[E i18n.Labeled[T], T i18n.Words](values ...E) *IconEntry {
	return e.Labels(bind.EnumLabels(values)...)
}

// IconOnly shows each icon alone, with its value's label on hover and focus.
func (e *IconEntry) IconOnly() *IconEntry {
	e.icon.IconOnly = new(true)

	return e
}

// Size sets the size of the icons.
func (e *IconEntry) Size(size schema.IconSize) *IconEntry {
	e.icon.Size = size

	return e
}

// Wrap wraps the icons of a list onto more lines.
func (e *IconEntry) Wrap() *IconEntry {
	e.icon.Wrap = new(true)

	return e
}

func (e *IconEntry) bindEntry(probe *bind.Probe, place bind.EntryPlace) (schema.Component, func(ctx context.Context) (map[string]any, error), error) {
	b, err := e.bind(probe, place)
	if err != nil && b.entry.Name == "" {
		return schema.Component{}, nil, err
	}
	problems := []error{err}
	if e.icon.Boolean != nil && b.field != nil && bind.ValueType(b.field).Kind() != reflect.Bool {
		problems = append(problems, fmt.Errorf("the %s entry, whose type is %s, shows yes or no, which only a bool column holds", b.entry.Name, b.field))
	}
	icon := e.icon
	icon.EntryBase = b.base
	component, props, err := e.finish(probe, b, schema.BuiltinComponent{IconEntry: &icon}, joinErrors(problems))

	return component, withLabels(props, icon.Labels, e.labelKeys), err
}
