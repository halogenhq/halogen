package table

import (
	"encoding/json/v2"
	"errors"
	"fmt"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// column is what every column shares: the model's column it shows, its
// header, and how the user sorts, searches and toggles it. A column type
// embeds it over itself, C, which each setter returns so that the column's
// own setters chain after it.
type column[C any] struct {
	self C
	ptr  any
	// counted is whether ptr points to a relationship whose records the
	// column counts, rather than to a column.
	counted bool

	label                  string
	sortable               bool
	searchable             bool
	toggleable             bool
	toggledHiddenByDefault bool
	width                  string
	visibleFrom            schema.ContainerSize
	headerTooltip          string
	alignment              schema.Alignment
	problems               []error
}

func newColumn[C any](self C, ptr any) column[C] {
	return column[C]{self: self, ptr: ptr}
}

// Label sets the column's header in place of the one its column's name
// gives, "Created at" for created_at.
func (c *column[C]) Label(label string) C {
	c.label = label

	return c.self
}

// Sortable lets the column's header sort the table by it, ?sort=name, or
// ?sort=-name from the highest value down. Records without a value come
// last in both directions.
func (c *column[C]) Sortable() C {
	c.sortable = true

	return c.self
}

// Searchable makes the table's search, ?search=, look in the column.
func (c *column[C]) Searchable() C {
	c.searchable = true

	return c.self
}

// Toggleable lets the user hide and show the column from the table's
// column manager.
func (c *column[C]) Toggleable() C {
	c.toggleable = true

	return c.self
}

// ToggleableHiddenByDefault lets the user show the column from the table's
// column manager, where it starts hidden.
func (c *column[C]) ToggleableHiddenByDefault() C {
	c.toggleable, c.toggledHiddenByDefault = true, true

	return c.self
}

// Width sets the column's width, a CSS length such as "40%" or "12rem".
func (c *column[C]) Width(width string) C {
	c.width = width

	return c.self
}

// VisibleFrom shows the column from the container size size up, and leaves
// it out of narrower tables.
func (c *column[C]) VisibleFrom(size schema.ContainerSize) C {
	c.visibleFrom = size

	return c.self
}

// HeaderTooltip sets a tooltip on the column's header, which says more of
// what it shows.
func (c *column[C]) HeaderTooltip(tooltip string) C {
	c.headerTooltip = tooltip

	return c.self
}

// Alignment aligns the column's cells and header, such as
// schema.AlignmentEnd for numbers.
func (c *column[C]) Alignment(alignment schema.Alignment) C {
	c.alignment = alignment

	return c.self
}

// resolve resolves the column over probe and returns its base schema, and
// for a count, the relationship that it counts.
func (c *column[C]) resolve(probe *bind.Probe) (bind.Field, schema.ColumnBase, string, error) {
	field, counts, err := c.field(probe)
	if err != nil {
		return bind.Field{}, schema.ColumnBase{}, "", err
	}
	label := c.label
	if label == "" {
		label = field.Label()
	}
	base := schema.ColumnBase{
		Name:        field.Column,
		Label:       label,
		Sortable:    c.sortable,
		Searchable:  c.searchable,
		Toggleable:  c.toggleable,
		VisibleFrom: c.visibleFrom,
		Alignment:   c.alignment,
	}
	if c.toggledHiddenByDefault {
		base.ToggledHiddenByDefault = new(true)
	}
	if c.width != "" {
		base.Width = new(c.width)
	}
	if c.headerTooltip != "" {
		base.HeaderTooltip = new(c.headerTooltip)
	}

	return field, base, counts, errors.Join(c.problems...)
}

// field returns the model's column that the column shows, or for a count,
// the attribute that holds it and the relationship that it counts.
func (c *column[C]) field(probe *bind.Probe) (bind.Field, string, error) {
	if !c.counted {
		field, err := probe.Resolve(c.ptr)

		return field, "", err
	}
	relation, err := probe.Relation(c.ptr)
	if err != nil {
		return bind.Field{}, "", err
	}
	if relation.Kind == "morph_to" {
		return bind.Field{}, "", fmt.Errorf("the %s relationship is a morph_to, which relates one record: count a relationship's records", relation.Name)
	}
	field, err := probe.Count(relation)
	if err != nil {
		return bind.Field{}, "", err
	}
	if c.searchable {
		return bind.Field{}, "", fmt.Errorf("the %s column counts records, which a search can't look in: leave Searchable off", field.Column)
	}

	return field, relation.Name, nil
}

// bound is a column once its model's column is known: its base, which the
// table's cards place, whether it shows as a badge, the relationship that it
// counts, and its schema.
type bound struct {
	base  *schema.ColumnBase
	badge bool
	// count is the relationship whose records the column counts, if any.
	count   string
	builtin schema.BuiltinColumn
}

// ValueColor returns the color of the cells whose value is value.
func ValueColor(value any, color schema.Color) schema.ValueColor {
	encoded, _ := json.Marshal(value)

	return schema.ValueColor{Value: encoded, Color: color}
}

// ValueLabel returns the text that the cells whose value is value show.
func ValueLabel(value any, label string) schema.ValueLabel {
	encoded, _ := json.Marshal(value)

	return schema.ValueLabel{Value: encoded, Label: label}
}

// ValueIcon returns the icon of the cells whose value is value.
func ValueIcon(value any, icon schema.Icon) schema.ValueIcon {
	encoded, _ := json.Marshal(value)

	return schema.ValueIcon{Value: encoded, Icon: icon}
}

// checkValues returns a problem for each value of a cell's colors, labels or
// icons that isn't JSON.
func checkValues(column string, values ...[]byte) error {
	for _, value := range values {
		if len(value) == 0 {
			return fmt.Errorf("the %s column maps a value that isn't text, a number or a boolean", column)
		}
	}

	return nil
}
