package form

import (
	"context"
	"errors"
	"fmt"
	"reflect"
	"strings"

	"github.com/mazznoer/csscolorparser"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// ColorPicker is a field that picks a color, which its text column stores
// as CSS text in the picker's format: hex by default, such as #f59e0b.
type ColorPicker struct {
	field[*ColorPicker]

	format   schema.ColorFormat
	alpha    bool
	swatches []string
}

// NewColorPicker returns a picker of the color that the text column of
// field holds, a pointer to a field of the probe that the resource's form
// function receives:
//
//	form.NewColorPicker(&c.Color).Swatches("#f97316", "#0ea5e9")
func NewColorPicker[V any](field *V) *ColorPicker {
	c := &ColorPicker{}
	c.field = newField(c, field)

	return c
}

// Format writes the color in format, such as schema.ColorFormatOKLCH, in
// place of hex, and refuses a color in another notation.
func (c *ColorPicker) Format(format schema.ColorFormat) *ColorPicker {
	c.format = format

	return c
}

// Alpha lets the color be transparent, which a slider then sets.
func (c *ColorPicker) Alpha() *ColorPicker {
	c.alpha = true

	return c
}

// Swatches offers colors to choose at once, as CSS colors.
func (c *ColorPicker) Swatches(colors ...string) *ColorPicker {
	c.swatches = append(c.swatches, colors...)

	return c
}

// Default sets the color the create page starts with, which a create also
// writes when the request leaves the field out.
func (c *ColorPicker) Default(color string) *ColorPicker {
	c.setDefault(color)

	return c
}

func (c *ColorPicker) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	column, err := probe.Resolve(c.ptr)
	if err != nil {
		return schema.Component{}, nil, err
	}
	var problems []error
	if valueType(column.Type).Kind() != reflect.String {
		problems = append(problems, fmt.Errorf("the %s color picker writes CSS text, which its column, of type %s, can't hold: use a string column", column.Column, column.Type))
	}
	format := c.format
	if format == schema.ColorFormatHex {
		format = ""
	}
	own := []validation.Rule{rule.HexColor}
	if format != "" {
		own = []validation.Rule{notation{format: format}}
	}
	resolved, err := c.resolve(probe, own...)
	if err != nil {
		problems = append(problems, err)
	}
	if err := errors.Join(problems...); err != nil {
		return schema.Component{}, nil, err
	}
	picker := &schema.ColorPicker{FieldBase: resolved.base, Format: format, Swatches: c.swatches}
	setFlags(map[**bool]bool{&picker.Alpha: c.alpha, &picker.Nullable: isNullable(column.Type)})
	component, err := schema.ComponentOf(schema.BuiltinComponent{ColorPicker: picker})

	return component, []bind.Input{resolved.input}, err
}

// notation is the rule that a color is CSS text in a picker's format, other
// than hex, which Laravel for Go's hex_color rule checks.
type notation struct {
	format schema.ColorFormat
}

// Validate fails on text that isn't a color written in the format's CSS
// functions.
func (n notation) Validate(_ context.Context, field validation.Field) error {
	if field.Empty() {
		return nil
	}
	functions := map[schema.ColorFormat][]string{
		schema.ColorFormatRGB:   {"rgb(", "rgba("},
		schema.ColorFormatHSL:   {"hsl(", "hsla("},
		schema.ColorFormatOKLCH: {"oklch("},
	}[n.format]
	text, _ := field.Value.(string)
	if pointer, ok := field.Value.(*string); ok && pointer != nil {
		text = *pointer
	}
	text = strings.TrimSpace(text)
	for _, function := range functions {
		if strings.HasPrefix(text, function) {
			if _, err := csscolorparser.Parse(text); err == nil {
				return nil
			}
		}
	}

	return &validation.Failure{Rule: "color", Message: "The :attribute field must be a valid color."}
}
