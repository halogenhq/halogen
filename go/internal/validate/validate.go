// Package validate validates a form's input through Laravel for Go's
// validator: [Check] for a resource's form and for one that writes no
// model, such as an action's modal, and [Query] for the values of a query
// string.
package validate

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"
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
// member named member, once [Check] passes it as a create of the fields of
// inputs, whose probe is an I. Each field that it writes reaches I through
// its wire type and its Dehydrate.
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
	form := Form{Inputs: inputs, Operation: operation, Member: member, Stored: stored}
	checked, err := Check(r, form)
	if err != nil {
		return nil, err
	}
	into := reflect.ValueOf(target).Elem()
	for _, i := range checked.Written {
		field, value := inputs[i], checked.Wire.Elem().Field(i)
		column := into.FieldByIndex(field.Field.Index)
		if field.Dehydrate == nil {
			column.Set(value)
			continue
		}
		if err := field.Dehydrate(value, column); err != nil {
			return nil, fmt.Errorf("halogen: the %s field: %w", field.Field.Column, err)
		}
	}

	return form.Fields(checked.Written), nil
}

// A Form is a form's input to validate, and what the write takes of it.
type Form struct {
	Inputs    []bind.Input
	Operation schema.Operation
	// Member names the member of the body that holds the input, or nothing
	// when the body is the input.
	Member string
	// Stored is the record that an edit changes, or the data that a page's
	// form shows, and nil on a create.
	Stored schema.ResourceRecord
	// Access, when set, returns what the user may write of the input sent,
	// from what the fields' abilities allow.
	Access func(access bind.Access, sent map[string]any) (bind.Access, error)
	// Rules, when set, gives a field's rules over the record, beside its
	// own and in place of those that the context gives.
	Rules func(field bind.Input) ([]validation.Rule, error)
	// Whole makes a create write a field that the body leaves out too.
	Whole bool
	// Formless is whether no form sent the body, so that nobody filled an
	// extra input that it leaves out.
	Formless bool
	// EveryChoice checks the choices that the body leaves out too, since a
	// change of one field can invalidate a choice that depends on it.
	EveryChoice bool
}

// Checked is an input that passed its form's rules.
type Checked struct {
	// Sent holds the input by column, with each text as its field cleans it.
	Sent map[string]any
	// Wire holds the input bound to [Wire], and the defaults of a create.
	Wire reflect.Value
	// Validated and Written index the form's inputs: those whose rules ran,
	// and those that the write takes.
	Validated, Written []int
}

// Check validates the input that the request's body holds. Each field
// cleans its value first. A field that the user may not see or change, that
// an expression hides or disables, or that the form doesn't write, submits
// nothing: it is neither validated nor written, whatever the body holds. On
// a create, a field that the body leaves out takes its default, and the
// expressions read an edit's from the stored record. Once the rules of the
// fields and of their items pass, each choice is checked against the options
// that the server finds. A failure is the framework's 422, with each field's
// errors under its name.
//
// Under [WithPrecognition], only the fields that the request names are
// validated.
func Check(r *web.Request, form Form) (Checked, error) {
	asked, _ := PrecognitionOf(r)
	clean(r, form.Inputs, form.Operation, form.Member)
	sent, err := r.Bind[map[string]any]()
	if err != nil {
		return Checked{}, err
	}
	if form.Member != "" {
		sent, _ = sent[form.Member].(map[string]any)
	}
	if err := ItemsForProcessing(form.Inputs, sent); err != nil {
		return Checked{}, err
	}
	access, err := bind.ResolveAccess(r, form.Inputs)
	if err != nil {
		return Checked{}, err
	}
	if form.Access != nil {
		if access, err = form.Access(access, sent); err != nil {
			return Checked{}, err
		}
	}
	defaults, values, err := form.startValues(r, sent)
	if err != nil {
		return Checked{}, err
	}
	states, unsettled, settled := bind.ResolveStates(form.Inputs, values, form.Operation, access)
	if !settled {
		return Checked{}, form.unsettled(r, unsettled, asked)
	}

	checked, failed := form.bound(r, sent, states, defaults, asked)
	// The binder reports a value of the wrong type whatever the rules, and
	// binds every field, which the rules of the named fields may read.
	if err := asked.FailuresOf(failed); err != nil {
		return Checked{}, err
	}
	chosen := sent
	if form.Operation == schema.OperationCreate {
		chosen = values
	}
	submitted, err := Submitted(r, form.Inputs, chosen, states, form.Operation)
	if err != nil {
		return Checked{}, err
	}
	choices := form.Inputs
	if !form.EveryChoice {
		choices = form.Fields(checked.Validated)
	}
	if err := asked.FailuresOf(Choices(r, choices, submitted, form.Stored)); err != nil {
		return Checked{}, err
	}
	// Binding sets every field of the wire, so the defaults go in after.
	for _, i := range checked.Validated {
		start, ok := defaults[i]
		if !ok {
			continue
		}
		if err := json.Unmarshal(start, checked.Wire.Elem().Field(i).Addr().Interface()); err != nil {
			return Checked{}, fmt.Errorf("halogen: the default of the %s field: %w", form.Inputs[i].Field.Column, err)
		}
		checked.Written = append(checked.Written, i)
	}

	return checked, nil
}

// Fields returns the form's inputs at the indexes of at.
func (f Form) Fields(at []int) []bind.Input {
	fields := make([]bind.Input, len(at))
	for i, index := range at {
		fields[i] = f.Inputs[index]
	}

	return fields
}

// bound runs the rules of the fields that states leaves and asked names over the input that the body of r holds, but for
// those that start with a default.
func (f Form) bound(r *web.Request, sent map[string]any, states bind.States, defaults map[int]jsontext.Value, asked Precognition) (Checked, error) {
	checked := Checked{Sent: sent, Wire: Wire(f.Inputs, f.Operation)}
	var rules []validation.FieldRules
	for i, field := range f.Inputs {
		column := field.Field.Column
		value, isSent := sent[column]
		if !field.Writes(f.Operation) || states.IsExcluded(column) || !asked.Validates(column) || field.Field.Extra && !isSent && f.Formless {
			continue
		}
		checked.Validated = append(checked.Validated, i)
		if _, ok := defaults[i]; ok {
			continue
		}
		own, err := f.rules(r, field, states.IsRequired(column))
		if err != nil {
			return Checked{}, err
		}
		rules = append(rules, Field{Ptr: checked.Wire.Elem().Field(i).Addr().Interface(), Rules: WithMessages(own, field.MessagesIn(r)), Label: field.AttributeIn(r)})
		if (isSent || f.Whole && f.Operation == schema.OperationCreate) && field.Dehydrates(value) {
			checked.Written = append(checked.Written, i)
		}
	}

	return checked, items(r, f.Inputs, checked.Validated, checked.Wire, f.Operation, check(r, f.Member, checked.Wire, sent, rules))
}

func (f Form) rules(ctx context.Context, field bind.Input, required bool) ([]validation.Rule, error) {
	over := f.Rules
	if over == nil {
		over = func(field bind.Input) ([]validation.Rule, error) { return contextRules(ctx, field) }
	}
	more, err := over(field)
	if err != nil {
		return nil, err
	}

	return slices.Concat(field.RulesOn(f.Operation, required), more), nil
}

func (f Form) unsettled(ctx context.Context, columns []string, asked Precognition) error {
	var invalid validation.Errors
	for _, column := range columns {
		at := slices.IndexFunc(f.Inputs, func(field bind.Input) bool { return field.Field.Column == column && field.Writes(f.Operation) })
		if at >= 0 && asked.Validates(column) {
			invalid.Add(column, fmt.Sprintf("The %s field's expressions never settle.", f.Inputs[at].AttributeIn(ctx)))
		}
	}

	return &web.InputError{Fields: invalid}
}

// startValues returns sent with the values that the form's other fields start with, which the expressions read too: on a
// create their defaults, which come back by the fields' indexes, and on an edit those of the stored record.
func (f Form) startValues(ctx context.Context, sent map[string]any) (map[int]jsontext.Value, map[string]any, error) {
	defaults := map[int]jsontext.Value{}
	values := make(map[string]any, len(sent))
	maps.Copy(values, sent)
	for i, field := range f.Inputs {
		column := field.Field.Column
		if _, isSent := sent[column]; isSent || !field.Writes(f.Operation) {
			continue
		}
		start, err := f.start(ctx, field)
		if err != nil {
			return nil, nil, err
		}
		if start == nil {
			continue
		}
		if f.Operation == schema.OperationCreate {
			defaults[i] = start
		}
		var value any
		if err := json.Unmarshal(start, &value); err != nil {
			return nil, nil, err
		}
		values[column] = value
	}

	return defaults, values, nil
}

func (f Form) start(ctx context.Context, field bind.Input) (jsontext.Value, error) {
	switch {
	case f.Operation == schema.OperationCreate && field.DefaultFunc != nil:
		return field.DefaultFunc(ctx)
	case f.Operation == schema.OperationCreate:
		return field.Default, nil
	case f.Stored == nil || field.Field.Extra:
		return nil, nil
	case field.Format != nil:
		return field.Format(f.Stored[field.Field.Column])
	}

	return f.Stored[field.Field.Column], nil
}

// The rules of a field that no record's form gives its own: those of its relationship, and in a related record's layout
// that no other record holds its value.
func contextRules(ctx context.Context, field bind.Input) ([]validation.Rule, error) {
	var rules []validation.Rule
	chosen, err := chosenRule(ctx, field)
	if err != nil {
		return nil, err
	}
	if chosen != nil {
		rules = append(rules, chosen)
	}
	if unique, ok := ctx.Value(uniqueKey{}).(Unique); ok && field.Unique {
		rule, err := unique(ctx, field)
		if err != nil {
			return nil, err
		}
		rules = append(rules, rule)
	}

	return rules, nil
}

type uniqueKey struct{}

// Unique gives the rule that no other record of the model of a related
// record's layout, which [ItemsPath] names, holds the value of its field.
type Unique func(ctx context.Context, field bind.Input) (validation.Rule, error)

// WithUnique returns ctx, under which [Check] checks the unique fields of the
// related records' layouts with the rule that unique gives.
func WithUnique(ctx context.Context, unique Unique) context.Context {
	return context.WithValue(ctx, uniqueKey{}, unique)
}

type chosenKey struct{}

// Chosen gives the rule of a relationship select's value, such as that it
// is a record of the related model's resource's scope, or the field's
// Exists rule for another field.
type Chosen func(ctx context.Context, field bind.Input) (validation.Rule, error)

// WithChosen returns ctx, under which [Check] checks each relationship
// select's value with the rule that chosen gives, in place of its Exists
// rule.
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
		// The framework ends a Precognition request whose rules pass, before
		// its items, its choices and its step's hook are checked.
		if err := r.ValidateInto(wire.Interface(), rules...); !passed(err) {
			return err
		}
		return nil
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

// clean has r clean the values of the fields that operation's page writes, as each field cleans its text, before
// anything reads them: a field's value, or each item of a list's, as a tags input's.
func clean(r *web.Request, inputs []bind.Input, operation schema.Operation, member string) {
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
		if cleaner, ok := cleaners[column]; ok {
			return cleaner(r, value)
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
