package table

import (
	"errors"
	"fmt"
	"reflect"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// ColorColumn is a column that shows its value, a CSS color such as
// #2563eb, as a swatch named by the color, or a swatch per color of a list
// column:
//
//	table.NewColorColumn(&t.Color).Copyable()
type ColorColumn struct {
	column[*ColorColumn]

	copyable bool
	wrap     bool
}

// NewColorColumn returns a column of the colors that field's column holds.
func NewColorColumn[V any](field *V) *ColorColumn {
	c := &ColorColumn{}
	c.column = newColumn(c, field)

	return c
}

// Copyable adds a button that copies the color to the clipboard.
func (c *ColorColumn) Copyable() *ColorColumn {
	c.copyable = true

	return c
}

// Wrap wraps the swatches of a list column onto more lines, rather than
// keeping them on one.
func (c *ColorColumn) Wrap() *ColorColumn {
	c.wrap = true

	return c
}

func (c *ColorColumn) bind(probe *bind.Probe) (bound, error) {
	shown, base, err := c.resolve(probe)
	if err != nil {
		return bound{}, err
	}
	var problems []error
	field := shown.field
	list := bind.IsList(field.Type)
	text := field.Type
	if text.Kind() == reflect.Pointer {
		text = text.Elem()
	}
	if shown.computed == nil && !list && text.Kind() != reflect.String {
		problems = append(problems, fmt.Errorf("the %s column shows CSS colors, which its column, whose type is %s, doesn't hold: use a string column, or a list of them", field.Column, field.Type))
	}
	if c.wrap && !list {
		problems = append(problems, fmt.Errorf("the %s column shows one color, which Wrap doesn't apply to", field.Column))
	}
	if c.searchable && list {
		problems = append(problems, fmt.Errorf("the %s column holds a list, which the search, matching text with LIKE, can't look in: leave Searchable off", field.Column))
	}
	color := &schema.ColorColumn{ColumnBase: base}
	if c.copyable {
		color.Copyable = new(true)
	}
	if c.wrap {
		color.Wrap = new(true)
	}

	return bound{base: &color.ColumnBase, label: c.shownLabel(), source: shown, builtin: schema.BuiltinColumn{ColorColumn: color}}, errors.Join(problems...)
}
