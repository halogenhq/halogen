package form

import (
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// CustomField is a field that a component of the host's asset module draws,
// registered under its component's name, with the host's own props, which
// the component's <name>.schema.json describes and
// halogentest.AssertCustomProps checks. The component writes the column's
// value as it encodes to JSON, which the column's type reads back.
type CustomField struct {
	field[*CustomField]

	component       string
	hostProps       any
	related         bind.RelatedValue
	search          RelatedSearcher
	relatedProblems func() []string
}

// NewCustomField returns a field of the column of field, a pointer to a
// field of the probe, that the component registered as component draws:
//
//	form.NewCustomField(&p.Location, "MapPicker").Props(MapPickerProps{Zoom: 12})
func NewCustomField[V any](field *V, component string) *CustomField {
	c := &CustomField{component: component}
	c.field = newField(c, field)

	return c
}

// Props sets the host's own props, which the component receives as they
// encode to JSON.
func (c *CustomField) Props(props any) *CustomField {
	c.hostProps = props

	return c
}

// Default sets the value the create page starts with, a value of the
// field's column, which a create also writes when the request leaves the
// field out.
func (c *CustomField) Default(value any) *CustomField {
	c.setDefault(value)

	return c
}

func (c *CustomField) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	resolved, err := c.resolve(probe)
	if err != nil {
		return schema.Component{}, nil, err
	}
	if c.relatedProblems != nil {
		var problems []error
		for _, problem := range c.relatedProblems() {
			problems = append(problems, fmt.Errorf("the %s field: %s", resolved.field.Column, problem))
		}
		if err := errors.Join(problems...); err != nil {
			return schema.Component{}, nil, err
		}
	}
	props := c.hostProps
	if props == nil {
		props = map[string]any{}
	}
	encodedProps, err := json.Marshal(props)
	if err != nil {
		return schema.Component{}, nil, fmt.Errorf("the %s field's props: %w", resolved.field.Column, err)
	}
	input := resolved.input
	input.RelatedValue = c.related
	if c.search != nil {
		input.Options = func(ctx context.Context, query bind.OptionsQuery) ([]schema.SelectOption, error) {
			return c.search.Search(ctx, query.Search)
		}
		input.OptionLabels = func(ctx context.Context, _ rows.Rows, values []string) ([]schema.SelectOption, error) {
			return c.search.Labels(ctx, values)
		}
	}
	if wire, dehydrate := unwrapped(resolved.field.Type); wire != nil {
		input.Wire, input.Dehydrate = wire, dehydrate
	}
	var component schema.Component
	encoded, err := json.Marshal(schema.CustomField{FieldBase: resolved.base, Component: c.component, Custom: "field", Props: encodedProps})
	if err == nil {
		err = json.Unmarshal(encoded, &component)
	}

	return component, []bind.Input{input}, err
}
