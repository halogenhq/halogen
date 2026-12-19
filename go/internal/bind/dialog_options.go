package bind

import (
	"encoding/json/jsontext"
	"fmt"
	"reflect"
)

// DialogOptions is the options that the dialog of an export or an import
// asks for: the modal of an action that runs nothing, whose NewInput's value
// the panel fills with the input that the request chose.
type DialogOptions struct {
	*Action
	// Input is the type of the input.
	Input reflect.Type
	// Decode returns the input that encoded, the JSON of one that the panel
	// filled, holds.
	Decode func(encoded jsontext.Value) (any, error)
}

// Problem says why part, such as "the email column", which reads options of
// the type input, can't: the dialog asks for none, or for others. It is nil
// when options asks for them.
func (o *DialogOptions) Problem(part string, input reflect.Type) error {
	switch {
	case o == nil:
		return fmt.Errorf("%s reads %s, which the dialog doesn't ask for: add its fields with Options", part, input)
	case o.Input != input:
		return fmt.Errorf("%s reads %s, but the dialog's Options ask for %s", part, input, o.Input)
	}

	return nil
}
