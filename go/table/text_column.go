package table

import (
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// TextColumn shows a column's value as text.
type TextColumn struct {
	field      any
	label      string
	sortable   bool
	searchable bool
}

// NewTextColumn returns a column that shows the column of field, a pointer
// to a field of the probe that the resource's table function receives:
//
//	table.NewTextColumn(&p.Name)
//
// Its label derives from the column's name, "Name" for name.
func NewTextColumn[V any](field *V) *TextColumn {
	return &TextColumn{field: field}
}

// Label sets the column's header in place of the one its column's name gives.
func (c *TextColumn) Label(label string) *TextColumn {
	c.label = label

	return c
}

// Sortable lets the column's header sort the table by it, ?sort=name, or
// ?sort=-name from the highest value down.
func (c *TextColumn) Sortable() *TextColumn {
	c.sortable = true

	return c
}

// Searchable makes the table's search, ?search=, look in the column.
func (c *TextColumn) Searchable() *TextColumn {
	c.searchable = true

	return c
}

func (c *TextColumn) bind(probe *bind.Probe) (*schema.TextColumn, error) {
	field, err := probe.Resolve(c.field)
	if err != nil {
		return nil, err
	}
	label := c.label
	if label == "" {
		label = field.Label()
	}

	return &schema.TextColumn{
		ColumnBase: schema.ColumnBase{
			Name:       field.Column,
			Label:      label,
			Sortable:   c.sortable,
			Searchable: c.searchable,
		},
	}, nil
}
