package form

import (
	"context"
	"errors"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/validation"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// IconPicker is a field that picks an icon by its drawing, among those of the
// panel's icon sets and Lucide's, and stores its name in a text column, such
// as newspaper or custom:phosphor-icons-house, which an icon column and an
// icon entry draw. It refuses a name that nothing draws.
type IconPicker struct {
	field[*IconPicker]

	only []schema.Icon
}

// NewIconPicker returns a picker of the icon that the text column of field
// names, a pointer to a field of the probe that the resource's form function
// receives:
//
//	form.NewIconPicker(&c.Icon).Only(schema.IconNewspaper, schema.IconMic)
func NewIconPicker[V any](field *V) *IconPicker {
	i := &IconPicker{}
	i.field = newField(i, field)

	return i
}

// Only offers these icons alone, in this order, and refuses any other but the
// one that the record holds. One may be an icon that the panel's asset module
// registers.
func (i *IconPicker) Only(offered ...schema.Icon) *IconPicker {
	i.only = offered

	return i
}

// Default sets the icon the create page starts with, which a create also
// writes when the request leaves the field out.
func (i *IconPicker) Default(icon schema.Icon) *IconPicker {
	i.setDefault(string(icon))

	return i
}

func (i *IconPicker) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	column, err := probe.Resolve(i.ptr)
	if err != nil {
		return schema.Component{}, nil, err
	}
	var problems []error
	if valueType(column.Type).Kind() != reflect.String {
		problems = append(problems, fmt.Errorf("the %s icon picker writes an icon's name, which its column, of type %s, can't hold: use a string column", column.Column, column.Type))
	}
	i.needsChoice = needsChoice(column.Type)
	resolved, err := i.resolve(probe, pickable{only: i.only})
	if err != nil {
		problems = append(problems, err)
	}
	if len(i.only) > 0 {
		names := make([]string, len(i.only))
		for n, icon := range i.only {
			names[n] = string(icon)
		}
		problems = append(problems, defaultProblem(column.Column, resolved.base.Default, names))
	}
	if err := errors.Join(problems...); err != nil {
		return schema.Component{}, nil, err
	}
	withoutEmptyChoice(&resolved.input, column.Type, nil)
	resolved.input.Icons = &bind.Icons{Only: i.only}
	picker := &schema.IconPicker{FieldBase: resolved.base}
	setFlags(map[**bool]bool{&picker.Nullable: isNullable(column.Type)})
	component, err := schema.ComponentOf(schema.BuiltinComponent{IconPicker: picker})

	return component, []bind.Input{resolved.input}, err
}

type pickable struct {
	only []schema.Icon
}

// Validate fails on a name that the picker doesn't offer.
func (p pickable) Validate(ctx context.Context, field validation.Field) error {
	text, _ := field.Value.(string)
	pointer, ok := field.Value.(*string)
	if field.Value == nil || ok && pointer == nil {
		return nil
	}
	if ok {
		text = *pointer
	}
	icon := schema.Icon(text)
	if slices.Contains(p.only, icon) || len(p.only) == 0 && icons.IsDrawn(icon) {
		return nil
	}
	if slices.Contains(validate.Kept(ctx, field.Path), text) {
		return nil
	}

	return &validation.Failure{Rule: "in", Message: messages.Message(ctx, "validation.in")}
}

// Implicit runs the rule on a text of spaces, which Laravel skips as blank.
func (pickable) Implicit() bool {
	return true
}
