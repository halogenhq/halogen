// Package dialogoptions binds the options that the dialog of an export or an
// import asks for beside the file's columns, over an input of the host's.
package dialogoptions

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"

	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/schema"
)

// Member is the member of the request's body that holds the options, under
// which their errors go too.
const Member = "options"

// Bind resolves the options whose fields build returns over a probe of the
// input I, for the dialog of transfer, export or import.
func Bind[I any](transfer, label string, build func(in *I) []form.Component) (*bind.DialogOptions, error) {
	input := reflect.TypeFor[I]()
	if input.Kind() != reflect.Struct {
		return nil, fmt.Errorf("its options are a %s: take a struct that holds what the fields set", input)
	}
	probe, in := bind.NewProbe[I]()
	bound, err := bind.Declared(func() (bind.Form, error) { return form.New(build(in)...).BindForm(probe) })
	if err != nil {
		return nil, fmt.Errorf("its options: %w", err)
	}
	problems := bind.UniqueProblems(bound.Inputs)
	problems = append(problems, bind.FormActionsProblem(bound.Actions, "its options"))
	problems = append(problems, bind.MarkupProblem(bound.Entries, "its options"))
	problems = append(problems, bind.ModalProblems(bound.Inputs, "its options")...)
	for _, field := range bound.Inputs {
		if upload.TakesUploads(field) {
			problems = append(problems, fmt.Errorf("its options' %s field takes files, which the dialog uploads none of", field.Field.Column))
		}
		if field.CurrentPassword {
			problems = append(problems, fmt.Errorf("its options' %s field takes the current password, which a queue doesn't keep", field.Field.Column))
		}
	}
	options := &bind.DialogOptions{
		Action: &bind.Action{
			Schema:      schema.Action{Name: transfer, Label: label, Schema: bound.Schema.Components},
			Adjustments: bound.Adjustments,
			Inputs:      bound.Inputs,
		},
		Input: input,
		Decode: func(encoded jsontext.Value) (any, error) {
			chosen := new(I)
			if len(encoded) == 0 {
				return *chosen, nil
			}
			err := json.Unmarshal(encoded, chosen)
			return *chosen, err
		},
	}
	options.NewInput = func() any { return new(I) }

	return options, errors.Join(problems...)
}

// UnderMember moves the errors of an invalid choice of options under
// [Member], since the dialog shows the options beside fields of its own.
func UnderMember(err error) error {
	invalid, ok := errors.AsType[*web.InputError](err)
	if !ok {
		return err
	}
	fields := make(validation.Errors, len(invalid.Fields))
	for i, field := range invalid.Fields {
		fields[i] = validation.FieldError{Field: Member + "." + field.Field, Messages: field.Messages}
	}

	return &web.InputError{Fields: fields, Bag: invalid.Bag}
}
