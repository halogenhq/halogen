// Package validate runs the rules of a form that writes no model, such as
// an action's modal, over the struct that its fields point into: the
// request's body binds into the struct and each field's rules run on its
// member, as a resource's form runs them on its model.
package validate

import (
	"reflect"

	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// Into binds r's body into target, and validates each input's member of
// values, a pointer to the struct whose probe bound inputs, which is target
// or one of its members, with the input's rules on operation's page, its
// messages and its label in the request's locale. A body that fails is the framework's 422, with
// each field's errors under its path in the body.
func Into(r *web.Request, target, values any, inputs []bind.Input, operation schema.Operation) error {
	value := reflect.ValueOf(values)
	rules := make([]validation.FieldRules, 0, len(inputs))
	for _, input := range inputs {
		if !input.Writes(operation) {
			continue
		}
		rules = append(rules, field{
			ptr:   input.Field.In(value),
			rules: input.RulesOn(operation, false),
			label: input.AttributeIn(r),
		})
	}

	return r.ValidateInto(target, rules...)
}

// field is one input's rules over its member of the struct.
type field struct {
	ptr   any
	rules []validation.Rule
	label string
}

// FieldSpec returns the member's pointer, its rules and its label.
func (f field) FieldSpec() (ptr any, rules []validation.Rule, label, invalid string) {
	return f.ptr, f.rules, f.label, ""
}
