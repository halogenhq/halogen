package validate

import (
	"context"
	"errors"
	"slices"
	"strings"

	"go.laravel.com/validation"
	"go.laravel.com/web"
)

// Precognition is what a Precognition request asks of a form: to validate
// the fields at the paths of Only, when it is Named, or every field.
type Precognition struct {
	Only  []string
	Named bool
}

type precognitionKey struct{}

// WithPrecognition returns ctx, the request's, holding what its Precognition
// headers ask, for its handler to read into the write or the run that it
// makes of the request. [Check] reads [Form.Asked] alone.
func WithPrecognition(ctx context.Context, asked Precognition) context.Context {
	return context.WithValue(ctx, precognitionKey{}, asked)
}

// PrecognitionOf returns what the Precognition request on ctx asks, and
// false for any other request. A handler reads it, never what validates.
func PrecognitionOf(ctx context.Context) (Precognition, bool) {
	asked, ok := ctx.Value(precognitionKey{}).(Precognition)

	return asked, ok
}

// A name covers itself and what is under it: members covers members.0.name.
func (p Precognition) covers(path string) bool {
	return !p.Named || slices.ContainsFunc(p.Only, func(name string) bool {
		return path == name || strings.HasPrefix(path, name+".")
	})
}

// Validates reports whether the rules of the field column run, which also
// hold those of the fields of its items.
func (p Precognition) Validates(column string) bool {
	return p.covers(column) || slices.ContainsFunc(p.Only, func(name string) bool {
		return strings.HasPrefix(name, column+".")
	})
}

// FailuresOf returns err with the failures of the fields that the request
// names alone, or nil when none are left.
func (p Precognition) FailuresOf(err error) error {
	invalid, ok := errors.AsType[*web.InputError](err)
	if !ok || !p.Named {
		return err
	}
	fields := slices.DeleteFunc(slices.Clone(invalid.Fields), func(field validation.FieldError) bool {
		return !p.covers(field.Field)
	})
	if len(fields) == 0 {
		return nil
	}

	return &web.InputError{Fields: fields, Bag: invalid.Bag}
}
