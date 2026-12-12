package form

import (
	"fmt"
	"reflect"

	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// OneTimeCodeInput asks for a code with one box per digit.
type OneTimeCodeInput struct {
	field[*OneTimeCodeInput]
	length uint8
	submit bool
}

// NewOneTimeCodeInput binds a six-digit code to a text column, preserving leading zeros.
func NewOneTimeCodeInput[V any](field *V) *OneTimeCodeInput {
	c := &OneTimeCodeInput{length: 6}
	c.field = newField(c, field)
	return c
}

// Length sets the number of digits the field shows and validates.
func (c *OneTimeCodeInput) Length(length uint8) *OneTimeCodeInput {
	c.length = length
	return c
}

// SubmitOnCompletion submits the form when the last box fills.
func (c *OneTimeCodeInput) SubmitOnCompletion() *OneTimeCodeInput {
	c.submit = true
	return c
}

func (c *OneTimeCodeInput) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	column, err := probe.Resolve(c.ptr)
	if err != nil {
		return schema.Component{}, nil, err
	}
	if valueType(column.Type).Kind() != reflect.String {
		return schema.Component{}, nil, fmt.Errorf("the %s one-time code needs a text column to keep leading zeros: use a string", column.Column)
	}
	if c.length == 0 {
		return schema.Component{}, nil, fmt.Errorf("the %s one-time code needs at least one digit: set Length to a positive number", column.Column)
	}
	resolved, err := c.resolve(probe, rule.Digits(int(c.length)))
	if err != nil {
		return schema.Component{}, nil, err
	}
	code := &schema.OneTimeCodeInput{FieldBase: resolved.base, Length: c.length}
	setFlags(map[**bool]bool{&code.Nullable: isNullable(column.Type), &code.SubmitOnCompletion: c.submit})
	component, err := schema.ComponentOf(schema.BuiltinComponent{OneTimeCodeInput: code})
	return component, []bind.Input{resolved.input}, err
}
