// Package validate validates a form's input through Laravel Go's
// validator: [Check] for a resource's form and for one that writes no
// model, such as an action's modal, and [Query] for the values of a query
// string.
package validate

import (
	"bytes"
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

	"go.laravel.com/auth"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/schema"
)

// Values returns the input that the request's body holds, by field, as the
// JSON that the body has, so that a number keeps every digit.
func Values(r *web.Request) (map[string]jsontext.Value, error) {
	input, err := r.Bind[map[string]any]()
	if err != nil {
		return nil, err
	}
	values := make(map[string]jsontext.Value, len(input))
	if r.IsJSON() && len(input) > 0 && r.JSONInto(&values) == nil {
		return values, nil
	}
	// A form, or a body that another copy of the request has read.
	clear(values)
	for name, value := range input {
		if values[name], err = json.Marshal(value); err != nil {
			return nil, err
		}
	}

	return values, nil
}

// Members returns the input that a member of a body holds, by field. One that
// is no object fails as an empty one does, on what its form requires.
func Members(held jsontext.Value) (map[string]jsontext.Value, error) {
	if held.Kind() != '{' {
		return nil, nil
	}
	var values map[string]jsontext.Value
	err := json.Unmarshal(held, &values)

	return values, err
}

// Cleaned returns values, the input of a form of inputs, with each text as
// its field cleans it.
func Cleaned(ctx context.Context, values map[string]jsontext.Value, inputs []bind.Input, operation schema.Operation) (map[string]any, error) {
	_, input, err := Form{Inputs: inputs, Operation: operation, Values: values}.sent(ctx)

	return input, err
}

// A Form is a form's input to validate, and what the write takes of it.
type Form struct {
	Inputs    []bind.Input
	Operation schema.Operation
	// Values is the input by field, as JSON.
	Values map[string]jsontext.Value
	// Stored is the record that an edit changes, or the data that a page's
	// form shows, and nil on a create.
	Stored schema.ResourceRecord
	// Access, when set, returns what the user may write of the input sent,
	// from what the fields' abilities allow.
	Access func(access bind.Access, sent map[string]any) (bind.Access, error)
	// Rules, when set, gives a field's rules over the record, beside its
	// own and in place of those that the context gives.
	Rules func(field bind.Input) ([]validation.Rule, error)
	// Lost are the rules of the lists whose items leave out a password that
	// the save would lose, by column.
	Lost map[string]validation.Rule
	// Whole makes a create write a field that Values leaves out too.
	Whole bool
	// Formless is whether no form sent Values, so that nobody filled an
	// extra input that they leave out.
	Formless bool
	// EveryChoice checks the choices that Values leaves out too, since a
	// change of one field can invalidate a choice that depends on it.
	EveryChoice bool
	// Asked is what a Precognition request asks to validate, or nil for a
	// write.
	Asked *Precognition
	// Button is the save button that sent Values, whose own it puts in place
	// of theirs, or nil. A button that the page doesn't offer is a 403.
	Button *bind.SaveButton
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
	inputs             []bind.Input
}

// Into writes the fields that the input writes into target, a pointer to a
// value of the form's probe, such as an action's modal input or a page's
// data, through their wire types and their Dehydrate. A field that the input
// leaves out keeps target's value.
func (c Checked) Into(target any) error {
	into := reflect.ValueOf(target).Elem()
	for _, i := range c.Written {
		field, value := c.inputs[i], c.Wire.Elem().Field(i)
		column := into.FieldByIndex(field.Field.Index)
		if field.Dehydrate == nil {
			column.Set(value)
			continue
		}
		if err := field.Dehydrate(value, column); err != nil {
			return fmt.Errorf("halogen: the %s field: %w", field.Field.Column, err)
		}
	}

	return nil
}

// Fields returns the inputs that the input writes.
func (c Checked) Fields() []bind.Input {
	return Form{Inputs: c.inputs}.Fields(c.Written)
}

// Check validates the form's values. Each field cleans its value first. A
// field that the user may not see or change, that an expression hides or
// disables, or that the form doesn't write, submits nothing: it is neither
// validated nor written, whatever the values hold. On a create, a field that
// they leave out takes its default, and the expressions read an edit's from
// the stored record. Once the rules of the fields and of their items pass,
// each choice is checked against the options that the server finds. A failure
// is the framework's 422, with each field's errors under its name. An input
// that passes the rules and lacks the confirmation that stands for the
// user's password fails with a 423.
func Check(ctx context.Context, form Form) (Checked, error) {
	asked := Precognition{}
	if form.Asked != nil {
		asked = *form.Asked
	}
	body, sent, err := form.sent(ctx)
	if err != nil {
		return Checked{}, err
	}
	if err := ItemsForProcessing(form.Inputs, sent); err != nil {
		return Checked{}, err
	}
	access, err := bind.ResolveAccess(ctx, form.Inputs)
	if err != nil {
		return Checked{}, err
	}
	if form.Access != nil {
		if access, err = form.Access(access, sent); err != nil {
			return Checked{}, err
		}
	}
	if form.Button != nil {
		if form, err = form.pressed(ctx, access, sent); err != nil {
			return Checked{}, err
		}
		if body, sent, err = form.sent(ctx); err != nil {
			return Checked{}, err
		}
	}
	defaults, values, err := form.startValues(ctx, sent)
	if err != nil {
		return Checked{}, err
	}
	read := bind.InLocale(form.Inputs, values, bind.FirstContentLocale(ctx))
	states, unsettled, settled := bind.ResolveStates(form.Inputs, read, form.Operation, access)
	if !settled {
		return Checked{}, form.unsettled(ctx, unsettled, asked)
	}
	around := bind.Around(form.Inputs, read, states)

	// A default is validated as the create page sends it.
	for i, start := range defaults {
		body[form.Inputs[i].Field.Column] = start
	}
	chosen := sent
	if form.Operation == schema.OperationCreate {
		chosen = values
	}
	checked, failed := form.bound(withKept(withAround(ctx, around), form), body, chosen, states, defaults, asked)
	checked.Sent = sent
	// The binder reports a value of the wrong type whatever the rules, and
	// binds every field, which the rules of the named fields may read.
	if err := asked.FailuresOf(failed); err != nil {
		return Checked{}, err
	}
	submitted, err := Submitted(ctx, form.Inputs, chosen, around, states, form.Operation)
	if err != nil {
		return Checked{}, err
	}
	choices := form.Inputs
	if !form.EveryChoice {
		choices = form.Fields(checked.Validated)
	}
	if err := asked.FailuresOf(Choices(ctx, bind.OfPage(choices, form.Operation), submitted, form.Stored)); err != nil {
		return Checked{}, err
	}
	if form.Asked == nil && form.requiresPassword(ctx, values, access) {
		if err := bind.Confirm(ctx); err != nil {
			return Checked{}, err
		}
	}

	return checked, nil
}

// pressed returns the form with what its button sets in place. A field that these values disable still writes what the
// user gave it while it was open, and one of the button's own fields that they hide or disable refuses the button.
func (f Form) pressed(ctx context.Context, access bind.Access, sent map[string]any) (Form, error) {
	open, submitted, err := f.states(ctx, access, sent)
	if err != nil {
		return f, err
	}
	offered, err := f.Button.Offers(ctx, f.Operation, access, submitted)
	if err != nil {
		return f, err
	}
	if !offered {
		return f, auth.Allow(false)
	}
	f.Inputs = slices.Clone(f.Inputs)
	for i, field := range f.Inputs {
		_, isSet := f.Button.Schema.Values[field.Field.Column]
		if !isSet && !open.IsExcluded(field.Field.Column) {
			f.Inputs[i].Conditions.DisabledWhen = nil
		}
	}
	f.Values = f.Button.Place(f.Values)
	if _, sent, err = f.sent(ctx); err != nil {
		return f, err
	}
	pressed, _, err := f.states(ctx, access, sent)
	if err != nil {
		return f, err
	}
	for column := range f.Button.Schema.Values {
		if pressed.IsExcluded(column) {
			return f, auth.Allow(false)
		}
	}

	return f, nil
}

// states resolves the form's conditions over sent, and returns what it submits, as the conditions read it.
func (f Form) states(ctx context.Context, access bind.Access, sent map[string]any) (bind.States, map[string]any, error) {
	_, values, err := f.startValues(ctx, sent)
	if err != nil {
		return bind.States{}, nil, err
	}
	values = bind.InLocale(f.Inputs, values, bind.FirstContentLocale(ctx))
	states, _, _ := bind.ResolveStates(f.Inputs, values, f.Operation, access)
	submitted := maps.Clone(values)
	maps.DeleteFunc(submitted, func(column string, _ any) bool { return states.IsExcluded(column) })

	return states, submitted, nil
}

// requiresPassword reports whether the form requires the password of a user
// whom access asks for none.
func (f Form) requiresPassword(ctx context.Context, values map[string]any, access bind.Access) bool {
	shown, columns := access.Confirmed()
	if len(columns) == 0 {
		return false
	}
	values = maps.Clone(values)
	for _, column := range columns {
		delete(values, column)
	}
	states, _, settled := bind.ResolveStates(f.Inputs, bind.InLocale(f.Inputs, values, bind.FirstContentLocale(ctx)), f.Operation, shown)

	return !settled || slices.ContainsFunc(f.Inputs, func(field bind.Input) bool {
		column := field.Field.Column
		return slices.Contains(columns, column) && field.Writes(f.Operation) && !states.IsExcluded(column) && (!field.Field.Extra || !f.Formless) &&
			(states.IsRequired(column) || slices.Contains(field.RequiredOn, f.Operation))
	})
}

// Writable returns the columns that a save of the form writes when it sends
// them, over its stored values alone: those of the inputs that write on its
// operation, which neither the user's access, the form's Access nor an
// expression keeps out.
func Writable(ctx context.Context, form Form) (map[string]bool, error) {
	access, err := bind.ResolveAccess(ctx, form.Inputs)
	if err != nil {
		return nil, err
	}
	if form.Access != nil {
		if access, err = form.Access(access, map[string]any{}); err != nil {
			return nil, err
		}
	}
	_, values, err := form.startValues(ctx, map[string]any{})
	if err != nil {
		return nil, err
	}
	states, unsettled, _ := bind.ResolveStates(form.Inputs, bind.InLocale(form.Inputs, values, bind.FirstContentLocale(ctx)), form.Operation, access)
	writable := map[string]bool{}
	for _, field := range form.Inputs {
		column := field.Field.Column
		if field.Writes(form.Operation) && !states.IsExcluded(column) && !slices.Contains(unsettled, column) {
			writable[column] = true
		}
	}

	return writable, nil
}

// Fields returns the form's inputs at the indexes of at.
func (f Form) Fields(at []int) []bind.Input {
	fields := make([]bind.Input, len(at))
	for i, index := range at {
		fields[i] = f.Inputs[index]
	}

	return fields
}

// sent returns the values as their fields clean them, as JSON and decoded.
func (f Form) sent(ctx context.Context) (map[string]jsontext.Value, map[string]any, error) {
	body, sent := make(map[string]jsontext.Value, len(f.Values)), make(map[string]any, len(f.Values))
	maps.Copy(body, f.Values)
	for name, encoded := range f.Values {
		var value any
		if len(encoded) > 0 {
			if err := json.Unmarshal(encoded, &value); err != nil {
				return nil, nil, err
			}
		}
		sent[name] = value
	}
	for _, name := range clean(ctx, f.Inputs, sent, f.Operation) {
		var err error
		if body[name], err = json.Marshal(sent[name]); err != nil {
			return nil, nil, err
		}
	}

	return body, sent, nil
}

// bound runs the rules of the fields that states leaves and asked names over body, the JSON of sent, where the fields of
// defaults hold their own.
func (f Form) bound(ctx context.Context, body any, sent map[string]any, states bind.States, defaults map[int]jsontext.Value, asked Precognition) (Checked, error) {
	checked := Checked{Sent: sent, Wire: Wire(f.Inputs, f.Operation), inputs: f.Inputs}
	var rules []validation.FieldRules
	var translations []translated
	for i, field := range f.Inputs {
		column := field.Field.Column
		value, isSent := sent[column]
		_, isDefault := defaults[i]
		if !field.Writes(f.Operation) || states.IsExcluded(column) || !asked.Validates(column) || field.Field.Extra && f.Formless && (!isSent || isDefault) {
			continue
		}
		checked.Validated = append(checked.Validated, i)
		written := (isSent || f.Whole && f.Operation == schema.OperationCreate) && field.Dehydrates(value)
		if written {
			checked.Written = append(checked.Written, i)
		}
		required := states.IsRequired(column) || slices.Contains(field.RequiredOn, f.Operation)
		if field.Translatable {
			translations = append(translations, translated{input: field, value: value, required: required})
			continue
		}
		own, err := f.rules(ctx, field, states.IsRequired(column) || isSent && value == nil && field.NeedsValue)
		if err != nil {
			return Checked{}, err
		}
		member := checked.Wire.Elem().Field(i)
		rules = append(rules, Field{Ptr: member.Addr().Interface(), Rules: WithMessages(own, field.MessagesIn(ctx)), Label: field.AttributeIn(ctx), Invalid: mismatched(ctx, member.Type())})
	}

	r, err := requestOf(ctx, body)
	if err != nil {
		return Checked{}, err
	}
	failed := items(ctx, f.Inputs, checked.Validated, checked.Wire, f.Operation, r.ValidateInto(checked.Wire.Interface(), rules...))

	return checked, validateTranslations(ctx, translations, f.Operation, failed)
}

type translated struct {
	input    bind.Input
	value    any
	required bool
}

// Each content locale's value takes the field's rules under the field's column and the locale, as title.vi, labelled with
// the locale's name, and the locales that the field requires take required. A value that isn't a map of locales fails
// under the field.
func validateTranslations(ctx context.Context, fields []translated, operation schema.Operation, failed error) error {
	if len(fields) == 0 {
		return failed
	}
	var invalid validation.Errors
	bag := ""
	if failed != nil {
		input, ok := errors.AsType[*web.InputError](failed)
		if !ok {
			return failed
		}
		invalid, bag = input.Fields, input.Bag
	}
	locales, _ := bind.ContentLocalesOf(ctx)
	first := bind.FirstContentLocale(ctx)
	for _, field := range fields {
		column, attribute := field.input.Field.Column, field.input.AttributeIn(ctx)
		values, ok := field.value.(map[string]any)
		if !ok && field.value != nil {
			invalid.Add(column, messages.Attribute(messages.Message(ctx, "validation.invalid"), attribute))
			continue
		}
		var required []string
		if field.required {
			required = field.input.LocalesRequired(first)
		}
		inputs := make([]bind.Input, len(locales.Available))
		for i, locale := range locales.Available {
			inputs[i] = bind.Input{
				Field:     bind.Field{Column: locale.Code, Type: reflect.TypeFor[*string]()},
				Attribute: fmt.Sprintf("%s (%s)", attribute, locale.Label),
				Rules:     field.input.Rules,
				Messages:  field.input.Messages,
			}
			if slices.Contains(required, locale.Code) {
				inputs[i].RequiredOn = []schema.Operation{operation}
			}
		}
		body := map[string]any{}
		for _, locale := range locales.Available {
			body[locale.Code] = values[locale.Code]
		}
		_, err := Form{Inputs: inputs, Operation: operation}.bound(ctx, body, body, bind.States{}, nil, Precognition{})
		if err == nil {
			continue
		}
		failures, ok := errors.AsType[*web.InputError](err)
		if !ok {
			return err
		}
		for _, failure := range failures.Fields {
			for _, message := range failure.Messages {
				invalid.Add(column+"."+failure.Field, message)
			}
		}
	}
	if len(invalid) == 0 {
		return nil
	}

	return &web.InputError{Fields: invalid, Bag: bag}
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

	if lost := f.Lost[field.Field.Column]; lost != nil {
		more = append(slices.Clone(more), lost)
	}

	return slices.Concat(field.RulesOn(f.Operation, required), more), nil
}

func (f Form) unsettled(ctx context.Context, columns []string, asked Precognition) error {
	var invalid validation.Errors
	for _, column := range columns {
		at := slices.IndexFunc(f.Inputs, func(field bind.Input) bool { return field.Field.Column == column && field.Writes(f.Operation) })
		if at >= 0 && asked.Validates(column) {
			invalid.Add(column, messages.Attribute(messages.Message(ctx, "validation.unsettled"), f.Inputs[at].AttributeIn(ctx)))
		}
	}

	return &web.InputError{Fields: invalid}
}

// startValues returns sent with the values that the form's other fields start with, which the expressions read too: on a
// create their defaults, as the fields clean them, which come back by the fields' indexes, and on an edit those of the
// stored record.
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
		var value any
		if err := json.Unmarshal(start, &value); err != nil {
			return nil, nil, err
		}
		if f.Operation == schema.OperationCreate && field.Clean != nil {
			if cleaned := cleanEach(ctx, value, field.Clean); !reflect.DeepEqual(cleaned, value) {
				value = cleaned
				if start, err = json.Marshal(value); err != nil {
					return nil, nil, err
				}
			}
		}
		if f.Operation == schema.OperationCreate {
			defaults[i] = start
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
	chosen, err := ChosenRule(ctx, field)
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

// ChosenRule returns the rule that a relationship select's value is one that
// the user on ctx may choose, as [WithChosen] gives it, or else the field's
// Exists rule, which is nil for any other field.
func ChosenRule(ctx context.Context, field bind.Input) (validation.Rule, error) {
	if chosen, ok := ctx.Value(chosenKey{}).(Chosen); ok {
		return chosen(ctx, field)
	}

	return field.Exists, nil
}

// requestOf returns a request whose body is the JSON of input, since the framework binds and validates nothing else.
func requestOf(ctx context.Context, input any) (*web.Request, error) {
	body, err := json.Marshal(input)
	if err != nil {
		return nil, err
	}
	request, err := http.NewRequestWithContext(ctx, http.MethodPost, "/", bytes.NewReader(body))
	if err != nil {
		return nil, err
	}
	request.Header.Set("Content-Type", "application/json")
	r := web.NewRequest(request)
	// The request that brought the input passed the application's own limits.
	r.SetLimits(web.Limits{Body: web.NoLimit, Uploads: web.NoLimit, Fields: web.NoLimit, Files: web.NoLimit})

	// The context of web.NewRequest carries a bare kernel's services, which would shadow the application's.
	return r.WithContext(ctx), nil
}

// clean puts in values each value as its field cleans it, before anything reads them, and returns the fields that it
// changed. A list's texts, such as tags, are cleaned one by one.
func clean(ctx context.Context, inputs []bind.Input, values map[string]any, operation schema.Operation) []string {
	var changed []string
	for _, input := range inputs {
		column := input.Field.Column
		value, sent := values[column]
		if !sent || input.Clean == nil || !input.Writes(operation) {
			continue
		}
		if cleaned := cleanEach(ctx, value, input.Clean); !reflect.DeepEqual(cleaned, value) {
			values[column] = cleaned
			changed = append(changed, column)
		}
	}

	return changed
}

func cleanEach(ctx context.Context, value any, clean func(context.Context, any) any) any {
	switch value := value.(type) {
	case []any:
		cleaned := make([]any, len(value))
		for i, item := range value {
			cleaned[i] = cleanEach(ctx, item, clean)
		}
		return cleaned
	case map[string]any:
		cleaned := make(map[string]any, len(value))
		for name, item := range value {
			cleaned[name] = cleanEach(ctx, item, clean)
		}
		return cleaned
	}

	return clean(ctx, value)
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

// Field is a field's validation rules, as Laravel's validator takes them:
// the pointer to its member of the value, its rules, the label that its
// messages name it by and the message of a value that its type doesn't take.
type Field struct {
	Ptr     any
	Rules   []validation.Rule
	Label   string
	Invalid string
}

// FieldSpec returns the field's pointer, rules, label and type's message.
func (f Field) FieldSpec() (ptr any, rules []validation.Rule, label, invalid string) {
	return f.Ptr, f.Rules, f.Label, f.Invalid
}

// Worded returns fields whose rules' failures read core's catalog in the
// request's locale, as a form's fields' do.
func Worded(fields ...validation.FieldRules) []validation.FieldRules {
	worded := make([]validation.FieldRules, len(fields))
	for i, field := range fields {
		ptr, rules, label, invalid := field.FieldSpec()
		worded[i] = Field{Ptr: ptr, Rules: WithMessages(rules, nil), Label: label, Invalid: invalid}
	}

	return worded
}

// WithMessages returns rules whose failures read in the request's locale:
// the message that messages gives the rule, by its name, or else the one of
// core's catalog that words a framework rule's.
func WithMessages(rules []validation.Rule, messages map[string]string) []validation.Rule {
	wrapped := make([]validation.Rule, len(rules))
	for i, inner := range rules {
		switch inner := inner.(type) {
		case rule.EachRule:
			// The messages are the field's own, not its items'.
			items, label, invalid := inner.EachSpec()
			wrapped[i] = rule.Each(WithMessages(items, nil)...).Label(label).Invalid(invalid)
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

// Validate runs the inner rule and replaces its failures' messages: a
// password's has one for each requirement that it misses.
func (m messageRule) Validate(ctx context.Context, field validation.Field) error {
	err := m.inner.Validate(ctx, field)
	if joined, ok := err.(interface{ Unwrap() []error }); ok {
		failures := joined.Unwrap()
		worded := make([]error, len(failures))
		for i, failure := range failures {
			worded[i] = m.word(ctx, failure, field)
		}

		return errors.Join(worded...)
	}

	return m.word(ctx, err, field)
}

func (m messageRule) word(ctx context.Context, err error, field validation.Field) error {
	failure, ok := errors.AsType[*validation.Failure](err)
	if !ok {
		return err
	}
	message, ok := m.messages[failure.Rule]
	if !ok && failure.Message == "" {
		message = frameworkMessage(ctx, failure.Rule, field)
	}
	if message == "" {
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
