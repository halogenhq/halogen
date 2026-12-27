package form

import (
	"context"
	"fmt"
	"reflect"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// Hidden is a field that the form carries without showing it, such as a
// value that a link to the create page sets.
type Hidden struct {
	field[*Hidden]

	fill     func(ctx context.Context) (any, error)
	fillType reflect.Type
}

// NewHidden returns a hidden field of the column of field, a pointer to a
// field of the probe that the resource's form function receives:
//
//	form.NewHidden(&p.AuthorID).Default(3)
func NewHidden[V any](field *V) *Hidden {
	h := &Hidden{}
	h.field = newField(h, field)

	return h
}

// Default sets the value the create page starts with, a value of the
// field's column, which a create also writes when the request leaves the
// field out.
func (h *Hidden) Default(value any) *Hidden {
	h.setDefault(value)

	return h
}

// FillOnCreateFunc writes the value that fill gives on create, for the
// request on ctx, whatever the request sends, such as the signed-in user's
// key as a post's author. The form never sends it, and the edit page never
// changes it:
//
//	form.NewHidden(&p.AuthorID).FillOnCreateFunc(func(ctx context.Context) (int64, error) {
//		return auth.User[models.User](ctx).ID, nil
//	})
func (h *Hidden) FillOnCreateFunc[V any](fill func(ctx context.Context) (V, error)) *Hidden {
	h.fill = func(ctx context.Context) (any, error) { return fill(ctx) }
	h.fillType = reflect.TypeFor[V]()

	return h
}

func (h *Hidden) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	resolved, err := h.resolve(probe)
	if err != nil {
		return schema.Component{}, nil, err
	}
	input := resolved.input
	input.Hidden = true
	if h.fill != nil {
		if !h.fillType.AssignableTo(resolved.field.Type) {
			return schema.Component{}, nil, fmt.Errorf("the %s field fills its column, of type %s, with a value of type %s", resolved.field.Column, resolved.field.Type, h.fillType)
		}
		if h.hasDefault || h.defaultFunc != nil {
			return schema.Component{}, nil, fmt.Errorf("the %s field fills its value on create, which no default changes: drop Default", resolved.field.Column)
		}
		input.Unwritten = operations
		input.FillOnCreate = h.fill
	}
	component, err := schema.ComponentOf(schema.BuiltinComponent{Hidden: &schema.Hidden{FieldBase: resolved.base}})

	return component, []bind.Input{input}, err
}
