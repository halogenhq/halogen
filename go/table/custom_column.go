package table

import (
	"encoding/json/v2"
	"fmt"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// CustomColumn is a column whose cells a component of the host's asset
// module draws, registered under its component's name, with the host's own
// props, which the component's <name>.schema.json describes and
// halogentest.AssertCustomProps checks. Each cell receives the record's
// value of the column as it encodes to JSON.
type CustomColumn struct {
	column[*CustomColumn]

	component string
	hostProps any
}

// NewCustomColumn returns a column of field's column, a pointer to a field
// of the probe, whose cells the component registered as component draws:
//
//	table.NewCustomColumn(&p.Location, "LocationColumn").Props(LocationProps{Zoom: 15})
func NewCustomColumn[V any](field *V, component string) *CustomColumn {
	c := &CustomColumn{component: component}
	c.column = newColumn(c, field)

	return c
}

// Props sets the host's own props, which the component receives as they
// encode to JSON.
func (c *CustomColumn) Props(props any) *CustomColumn {
	c.hostProps = props

	return c
}

func (c *CustomColumn) bind(probe *bind.Probe) (bound, error) {
	shown, base, err := c.resolve(probe)
	if err != nil {
		return bound{}, err
	}
	props := c.hostProps
	if props == nil {
		props = map[string]any{}
	}
	encoded, err := json.Marshal(props)
	if err != nil {
		return bound{}, fmt.Errorf("the %s column's props: %w", shown.field.Column, err)
	}
	custom := &schema.CustomColumn{ColumnBase: base, Component: c.component, Custom: "column", Props: encoded}

	return bound{base: &custom.ColumnBase, label: c.labelKey, source: shown, custom: custom}, nil
}

// schema returns the column as the table's schema holds it.
func (b bound) schema() (schema.Column, error) {
	if b.custom == nil {
		return schema.ColumnOf(b.builtin)
	}
	var column schema.Column
	encoded, err := json.Marshal(b.custom)
	if err != nil {
		return column, err
	}

	return column, json.Unmarshal(encoded, &column)
}
