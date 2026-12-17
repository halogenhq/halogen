// Package validate validates a form's input through Laravel for Go's
// validator: the pieces that a resource's form and a form that writes no
// model, such as an action's modal, share, and the modal's own validation.
package validate

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"net/http"
	"reflect"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// Input returns the modal input I that the request's body holds, or its
// member named member, as a create's page writes it with the fields of
// inputs, whose probe is an I. Each field cleans its value first. A field
// that the user may not see or change, that an expression hides or
// disables, or that the form doesn't write, submits nothing; the others
// pass their rules, a field that the input leaves out takes its default,
// and each one that remains reaches I through its wire type and its
// Dehydrate. A body that fails is the framework's 422, with each field's
// errors under its name.
func Input[I any](r *web.Request, member string, inputs []bind.Input) (I, error) {
	var input I
	err := Fill(r, member, inputs, schema.OperationCreate, &input, nil)

	return input, err
}

// Fill writes the input that the request's body holds into target, a pointer
// to it, as Input does, for operation's page. On a create, a field that the input
// leaves out takes its default; on an edit, as a schema page's form with
// the data that its mount gave, it keeps target's value, as does a field
// that the user may not see or change. stored is that data, nil on a create.
func Fill(r *web.Request, member string, inputs []bind.Input, operation schema.Operation, target any, stored schema.ResourceRecord) error {
	_, err := FillWritten(r, member, inputs, operation, target, stored)

	return err
}

// FillWritten fills target as Fill does, and returns the inputs that it
// wrote: those that the body holds, and on a create those that took their
// default.
func FillWritten(r *web.Request, member string, inputs []bind.Input, operation schema.Operation, target any, stored schema.ResourceRecord) ([]bind.Input, error) {
	written, err := fill(r, member, inputs, operation, target, stored)
	filled := make([]bind.Input, len(written))
	for i, at := range written {
		filled[i] = inputs[at]
	}

	return filled, err
}

func fill(r *web.Request, member string, inputs []bind.Input, operation schema.Operation, target any, stored schema.ResourceRecord) ([]int, error) {
	Clean(r, inputs, operation, member)
	body, err := r.Bind[map[string]any]()
	if err != nil {
		return nil, err
	}
	submitted := body
	if member != "" {
		submitted, _ = body[member].(map[string]any)
	}
	if err := ItemsForProcessing(inputs, submitted); err != nil {
		return nil, err
	}
	access, err := bind.ResolveAccess(r, inputs)
	if err != nil {
		return nil, err
	}
	defaults, values, err := startValues(r, inputs, submitted, operation == schema.OperationCreate)
	if err != nil {
		return nil, err
	}
	states, unsettled, settled := bind.ResolveStates(inputs, values, operation, access)
	if !settled {
		var invalid validation.Errors
		for _, column := range unsettled {
			for _, field := range inputs {
				if field.Field.Column == column {
					invalid.Add(column, fmt.Sprintf("The %s field's expressions never settle.", field.AttributeIn(r)))
					break
				}
			}
		}
		return nil, &web.InputError{Fields: invalid}
	}

	wire := Wire(inputs, operation)
	var rules []validation.FieldRules
	var written, defaulted, validated []int
	var shown []bind.Input
	for i, field := range inputs {
		column := field.Field.Column
		if states.IsExcluded(column) {
			continue
		}
		shown = append(shown, field)
		if _, ok := defaults[i]; ok {
			defaulted = append(defaulted, i)
			continue
		}
		validated = append(validated, i)
		spec, err := fieldRules(r, field, wire.Elem().Field(i), operation, states.IsRequired(column))
		if err != nil {
			return nil, err
		}
		rules = append(rules, spec)
		if value, sent := submitted[column]; sent && field.Dehydrates(value) {
			written = append(written, i)
		}
	}
	chosen, err := Submitted(r, inputs, values, states, operation)
	if err != nil {
		return nil, err
	}
	failed := Items(r, inputs, validated, wire, operation, check(r, member, wire, submitted, rules))
	if err := joined(failed, Choices(r, shown, chosen, stored)); err != nil {
		return nil, err
	}
	// Binding sets every field of the wire, so the defaults go in after.
	for _, i := range defaulted {
		if err := json.Unmarshal(defaults[i], wire.Elem().Field(i).Addr().Interface()); err != nil {
			return nil, fmt.Errorf("halogen: the default of the modal's %s field: %w", inputs[i].Field.Column, err)
		}
		written = append(written, i)
	}

	into := reflect.ValueOf(target).Elem()
	for _, i := range written {
		field, value := inputs[i], wire.Elem().Field(i)
		column := into.FieldByIndex(field.Field.Index)
		if field.Dehydrate == nil {
			column.Set(value)
			continue
		}
		if err := field.Dehydrate(value, column); err != nil {
			return nil, fmt.Errorf("halogen: the modal's %s field: %w", field.Field.Column, err)
		}
	}

	return written, nil
}

// A check of one select alone, as the user leaves it, needs its failure though another field fails a rule.
func joined(rules, choices error) error {
	failed, ok := errors.AsType[*web.InputError](rules)
	if rules != nil && !ok || choices == nil {
		return rules
	}
	chosen, ok := errors.AsType[*web.InputError](choices)
	if !ok || rules == nil {
		return choices
	}
	fields := slices.Clone(failed.Fields)
	for _, field := range chosen.Fields {
		if !slices.ContainsFunc(failed.Fields, func(rule validation.FieldError) bool { return rule.Field == field.Field }) {
			fields = append(fields, field)
		}
	}

	return &web.InputError{Fields: fields, Bag: failed.Bag}
}

func fieldRules(ctx context.Context, field bind.Input, value reflect.Value, operation schema.Operation, required bool) (Field, error) {
	own := field.RulesOn(operation, required)
	chosen, err := chosenRule(ctx, field)
	if err != nil {
		return Field{}, err
	}
	if chosen != nil {
		own = append(own[:len(own):len(own)], chosen)
	}
	if unique, ok := ctx.Value(uniqueKey{}).(Unique); ok && field.Unique {
		rule, err := unique(ctx, field)
		if err != nil {
			return Field{}, err
		}
		own = append(own[:len(own):len(own)], rule)
	}

	return Field{Ptr: value.Addr().Interface(), Rules: WithMessages(own, field.MessagesIn(ctx)), Label: field.AttributeIn(ctx)}, nil
}

type uniqueKey struct{}

// Unique gives the rule that no other record of the model of a related
// record's layout, which [ItemsPath] names, holds the value of its field.
type Unique func(ctx context.Context, field bind.Input) (validation.Rule, error)

// WithUnique returns ctx, under which [Items] checks the unique fields of the
// related records' layouts with the rule that unique gives.
func WithUnique(ctx context.Context, unique Unique) context.Context {
	return context.WithValue(ctx, uniqueKey{}, unique)
}

type chosenKey struct{}

// Chosen gives the rule of a relationship select's value, such as that it
// is a record of the related model's resource's scope, or the field's
// Exists rule for another field.
type Chosen func(ctx context.Context, field bind.Input) (validation.Rule, error)

// WithChosen returns ctx, under which Fill checks each relationship select's
// value with the rule that chosen gives, in place of its Exists rule.
func WithChosen(ctx context.Context, chosen Chosen) context.Context {
	return context.WithValue(ctx, chosenKey{}, chosen)
}

func chosenRule(ctx context.Context, field bind.Input) (validation.Rule, error) {
	if chosen, ok := ctx.Value(chosenKey{}).(Chosen); ok {
		return chosen(ctx, field)
	}

	return field.Exists, nil
}

func check(r *web.Request, member string, wire reflect.Value, submitted map[string]any, rules []validation.FieldRules) error {
	if member == "" {
		return Into(r, wire.Interface(), rules...)
	}
	// The member is bound and validated on its own, so that a rule over
	// another field reads the member's field, not the body's.
	body := reflect.New(reflect.StructOf([]reflect.StructField{{
		Name: "Member",
		Type: wire.Elem().Type(),
		Tag:  reflect.StructTag(`json:"` + member + `"`),
	}}))
	if err := r.BindInto(body.Interface()); err != nil {
		return withoutMember(err, member)
	}
	wire.Elem().Set(body.Elem().Field(0))
	if submitted == nil {
		submitted = map[string]any{}
	}
	failed, err := validation.Validator{}.Validate(r.Context(), validation.Input{Target: wire.Interface(), Data: submitted, Fields: rules})
	if err != nil {
		return err
	}
	if len(failed) > 0 {
		return &web.InputError{Fields: failed}
	}

	return nil
}

// Into validates the request's body into target, as r.ValidateInto does. A
// Precognition request whose rules pass returns nil too, where the framework
// would end it: a form's items, its dependent options and its step's hook
// are checked after its rules.
func Into(r *web.Request, target any, rules ...validation.FieldRules) error {
	err := r.ValidateInto(target, rules...)
	if passed(err) {
		return nil
	}

	return err
}

// The error of a check that passed has no name, but web.Fail answers it with 204.
func passed(err error) bool {
	return err != nil && web.Fail(err).Status == http.StatusNoContent
}

func withoutMember(err error, member string) error {
	invalid, ok := errors.AsType[*web.InputError](err)
	if !ok {
		return err
	}
	fields := make(validation.Errors, len(invalid.Fields))
	for i, field := range invalid.Fields {
		field.Field = strings.TrimPrefix(field.Field, member+".")
		fields[i] = field
	}

	return &web.InputError{Fields: fields, Bag: invalid.Bag}
}

func startValues(ctx context.Context, inputs []bind.Input, submitted map[string]any, defaulted bool) (map[int]jsontext.Value, map[string]any, error) {
	defaults := map[int]jsontext.Value{}
	values := map[string]any{}
	for column, value := range submitted {
		values[column] = value
	}
	for i, field := range inputs {
		column := field.Field.Column
		if _, sent := submitted[column]; sent || !defaulted {
			continue
		}
		start := field.Default
		if field.DefaultFunc != nil {
			value, err := field.DefaultFunc(ctx)
			if err != nil {
				return nil, nil, err
			}
			start = value
		}
		if start == nil {
			continue
		}
		defaults[i] = start
		var value any
		if err := json.Unmarshal(start, &value); err != nil {
			return nil, nil, err
		}
		values[column] = value
	}

	return defaults, values, nil
}

// Clean has r clean the values of the fields that operation's page writes,
// as each field cleans its text, before anything reads them: a field's
// value, or each item of a list's, as a tags input's. The fields are the
// body's, or its member's when member names one.
func Clean(r *web.Request, inputs []bind.Input, operation schema.Operation, member string) {
	cleaners := map[string]func(context.Context, any) any{}
	for _, input := range inputs {
		if input.Clean != nil && input.Writes(operation) {
			cleaners[input.Field.Column] = input.Clean
		}
	}
	if len(cleaners) == 0 {
		return
	}
	r.Transform(func(key string, value any) any {
		if member != "" {
			var ok bool
			if key, ok = strings.CutPrefix(key, member+"."); !ok {
				return value
			}
		}
		column, _, _ := strings.Cut(key, ".")
		if clean, ok := cleaners[column]; ok {
			return clean(r, value)
		}

		return value
	})
}

// Wire returns a scratch value that a request's input binds to: a struct of
// a field per input, of the type that the input's value binds to, under its
// column's name, or under none for an input that operation doesn't write,
// since another input of its column may write it there.
func Wire(inputs []bind.Input, operation schema.Operation) reflect.Value {
	fields := make([]reflect.StructField, len(inputs))
	for i, input := range inputs {
		name := "-"
		if input.Writes(operation) {
			name = input.Field.Column
		}
		fields[i] = reflect.StructField{
			Name: "F" + strconv.Itoa(i),
			Type: input.WireType(),
			Tag:  reflect.StructTag(`json:"` + name + `"`),
		}
	}

	return reflect.New(reflect.StructOf(fields))
}

// Field is a form field's validation rules, as Laravel's validator takes
// them: the pointer to its member of the scratch value, its rules and the
// label that its messages name it by.
type Field struct {
	Ptr   any
	Rules []validation.Rule
	Label string
}

// FieldSpec returns the field's pointer, rules and label.
func (f Field) FieldSpec() (ptr any, rules []validation.Rule, label, invalid string) {
	return f.Ptr, f.Rules, f.Label, ""
}

// WithMessages returns rules with the messages that replace those of their
// failures, by the rule's name, or rules as they are without any.
func WithMessages(rules []validation.Rule, messages map[string]string) []validation.Rule {
	if len(messages) == 0 {
		return rules
	}
	wrapped := make([]validation.Rule, len(rules))
	for i, inner := range rules {
		switch inner := inner.(type) {
		case rule.EachRule:
			// The messages are the field's own, not its items'.
			wrapped[i] = inner
		case interface{ UnwrapRules() []validation.Rule }:
			wrapped[i] = rule.When(true, WithMessages(inner.UnwrapRules(), messages)...)
		default:
			wrapped[i] = messageRule{inner: inner, messages: messages}
		}
	}

	return wrapped
}

// It keeps what the validator reads of the rule itself.
type messageRule struct {
	inner    validation.Rule
	messages map[string]string
}

// Validate runs the inner rule and replaces its failure's message.
func (m messageRule) Validate(ctx context.Context, field validation.Field) error {
	err := m.inner.Validate(ctx, field)
	failure, ok := errors.AsType[*validation.Failure](err)
	if !ok {
		return err
	}
	message, ok := m.messages[failure.Rule]
	if !ok {
		return err
	}
	replaced := *failure
	replaced.Message = message

	return &replaced
}

// ResolveField resolves the fields that the inner rule names by pointer.
func (m messageRule) ResolveField(resolve func(ptr any) string) validation.Rule {
	if resolver, ok := m.inner.(interface {
		ResolveField(resolve func(any) string) validation.Rule
	}); ok {
		m.inner = resolver.ResolveField(resolve)
	}

	return m
}

// Implicit reports whether the inner rule runs on an absent or empty value.
func (m messageRule) Implicit() bool {
	implicit, ok := m.inner.(interface{ Implicit() bool })

	return ok && implicit.Implicit()
}

// Bail reports whether the inner rule stops the field's other rules when it
// fails.
func (m messageRule) Bail() bool {
	bail, ok := m.inner.(interface{ Bail() bool })

	return ok && bail.Bail()
}
