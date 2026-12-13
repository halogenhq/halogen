package table

import (
	"cmp"
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/model"
	"go.laravel.com/validation"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// QueryFilter keeps the records of a query of its own, as Filament's Filter
// does: a checkbox, or a toggle, while ?filter[name]= is 1 or true, or with
// Schema, the values of a form of its own, ?filter[name][field]=, which its
// fields' rules validate. Invalid values leave the list unfiltered by it.
type QueryFilter struct {
	filter

	name string
	form func() (inputForm, error)
	// formAdjustments are what the form's components change for each
	// request, once the filter is bound.
	formAdjustments []bind.Adjustment
	query           *bind.Callback
	scope           func(ctx context.Context, query any) (any, error)
	inputScope      func(ctx context.Context, query any, input any) (any, error)
	indicators      func(input any) []*Indicator
	problems        []error
}

// inputForm is a query filter's form over its input: the schema that its
// control draws, and what reads its value.
type inputForm struct {
	// typ is the input's type.
	typ    reflect.Type
	schema schema.Form
	// adjustments are what its components change for each request.
	adjustments []bind.Adjustment
	// input returns the input that value's fields decode and validate to,
	// a pointer to the input's struct, and false for values that don't.
	input func(ctx context.Context, value schema.FilterValue) (any, bool, error)
	// probe returns the probe over an input, which resolves the pointers
	// that its indicators name.
	probe func(input any) *bind.Probe
}

// NewQueryFilter returns a filter named name, its key in ?filter[name]=,
// labelled from the name unless Label sets another, which keeps the records
// of the query that QueryFunc returns while it is on:
//
//	table.NewQueryFilter("mine").Label("My posts").Toggle().QueryFunc(mine)
func NewQueryFilter(name string) *QueryFilter {
	f := &QueryFilter{name: name}
	if name == "" {
		f.problems = append(f.problems, errors.New("a query filter has no name, its key in ?filter[name]="))
	}

	return f
}

// AlwaysVisible shows the filter whatever the user chooses, as a select
// filter's AlwaysVisible does.
func (f *QueryFilter) AlwaysVisible() *QueryFilter {
	f.set("alwaysOn", true)

	return f
}

// Label sets the filter's label in place of the one its name gives: words,
// or a catalog's label, which reads in the request's locale.
func (f *QueryFilter) Label[T i18n.Words](label T) *QueryFilter {
	f.label, f.labelKey = wordsOf(label)

	return f
}

// Toggle shows a toggle rather than a checkbox.
func (f *QueryFilter) Toggle() *QueryFilter {
	f.set("toggle", true)

	return f
}

// Default turns the filter on while the query string sets none of the
// table's filters, as when the list first opens. A filter with a form has
// no "on".
func (f *QueryFilter) Default() *QueryFilter {
	f.set("default", "1")

	return f
}

// QueryFunc sets the query of a filter without a form: what narrow returns
// from the list's query for the user while the filter is on:
//
//	f.QueryFunc(func(query *model.Builder[models.Post], user *models.User) *model.Builder[models.Post] {
//		return query.WhereEq("user_id", user.ID)
//	})
//
// The resource checks M and U against its own when the panel registers.
func (f *QueryFilter) QueryFunc[M any, U any](narrow func(query *model.Builder[M], user *U) *model.Builder[M]) *QueryFilter {
	f.query = &bind.Callback{Model: reflect.TypeFor[M](), User: reflect.TypeFor[U]()}
	f.scope = func(ctx context.Context, query any) (any, error) {
		return narrow(query.(*model.Builder[M]), auth.User[U](ctx)), nil
	}

	return f
}

// Schema collects the filter's value with the form that build returns over
// i, a probe of the input I, whose fields its fields point to, as a
// resource's form does over its model:
//
//	f.Schema(func(i *ReadingTime) *form.Form {
//		return form.New(form.NewTextInput(&i.Min).Integer().MinValue(1))
//	})
//
// QueryWithFunc then narrows the list for the input that the form's rules
// validated.
func (f *QueryFilter) Schema[I any](build func(i *I) *form.Form) *QueryFilter {
	f.form = func() (inputForm, error) {
		probe, i := bind.NewProbe[I]()
		bound, err := build(i).BindForm(probe)
		if err != nil {
			return inputForm{}, err
		}
		if problem := bind.FormActionsProblem(bound.Actions, "it"); problem != nil {
			return inputForm{}, problem
		}
		return inputForm{
			typ:         reflect.TypeFor[I](),
			schema:      bound.Schema,
			adjustments: bound.Adjustments,
			input: func(ctx context.Context, value schema.FilterValue) (any, bool, error) {
				return decodeInput[I](ctx, bound.Inputs, value)
			},
			probe: func(input any) *bind.Probe { return bind.ProbeOf(input.(*I)) },
		}, nil
	}

	return f
}

// QueryWithFunc sets the query of a filter with a form: what narrow returns
// from the list's query for the user and the input that the form's rules
// validated:
//
//	f.QueryWithFunc(func(query *model.Builder[models.Post], user *models.User, input *ReadingTime) *model.Builder[models.Post] {
//		if input.Min != nil {
//			query = query.WhereGe("reading_time", *input.Min)
//		}
//		return query
//	})
//
// The resource checks M and U against its own when the panel registers,
// and the filter I against its form's input.
func (f *QueryFilter) QueryWithFunc[M any, U any, I any](narrow func(query *model.Builder[M], user *U, input *I) *model.Builder[M]) *QueryFilter {
	f.query = &bind.Callback{Model: reflect.TypeFor[M](), User: reflect.TypeFor[U](), Input: reflect.TypeFor[I]()}
	f.inputScope = func(ctx context.Context, query any, input any) (any, error) {
		return narrow(query.(*model.Builder[M]), auth.User[U](ctx), input.(*I)), nil
	}

	return f
}

// IndicatorsFunc gives the chips that say above the list what a filter with
// a form keeps, for the input that its rules validated. Without them, the
// filter's chip says its label.
//
//	f.IndicatorsFunc(func(input *ReadingTime) []*table.Indicator {
//		if input.Min == nil {
//			return nil
//		}
//		return []*table.Indicator{table.NewIndicator(fmt.Sprintf("Reads in %d min or more", *input.Min)).Removing(&input.Min)}
//	})
func (f *QueryFilter) IndicatorsFunc[I any](indicators func(input *I) []*Indicator) *QueryFilter {
	f.indicators = func(input any) []*Indicator {
		typed, ok := input.(*I)
		if !ok {
			return nil
		}
		return indicators(typed)
	}

	return f
}

// adjustment returns the filter's label from a catalog and its form's
// adjustments, which apply to each request.
func (f *QueryFilter) adjustment() bind.TableAdjustment {
	adjustment := f.filter.adjustment()
	adjustment.Form = f.formAdjustments

	return adjustment
}

func (f *QueryFilter) bind(*bind.Probe) (schema.Filter, bind.Filter, error) {
	problems := append([]error(nil), f.problems...)
	var bound inputForm
	if f.form != nil {
		var err error
		if bound, err = f.form(); err != nil {
			problems = append(problems, fmt.Errorf("the %s filter's form: %w", f.name, err))
		}
		f.set("form", bound.schema)
		f.formAdjustments = bound.adjustments
		for _, prop := range f.props {
			if prop.name == "default" || prop.name == "toggle" {
				problems = append(problems, fmt.Errorf("the %s filter has a form, which is neither a toggle nor on by default", f.name))
			}
		}
	}
	switch {
	case f.form == nil && f.inputScope != nil:
		problems = append(problems, fmt.Errorf("the %s filter's QueryWithFunc reads the input of a form that it has none of: give it one with Schema, or use QueryFunc", f.name))
	case f.form != nil && f.scope != nil:
		problems = append(problems, fmt.Errorf("the %s filter has a form, whose input QueryWithFunc reads: use it in place of QueryFunc", f.name))
	case f.form == nil && f.indicators != nil:
		problems = append(problems, fmt.Errorf("the %s filter's indicators read the input of a form that it has none of: give it one with Schema", f.name))
	case f.form != nil && f.query != nil && f.query.Input != nil && bound.typ != nil && f.query.Input != bound.typ:
		problems = append(problems, fmt.Errorf("the %s filter's QueryWithFunc reads a *%s, but its form's input is %s", f.name, f.query.Input.Name(), bound.typ.Name()))
	}
	filter, err := f.schema("QueryFilter", f.name, cmp.Or(f.label, bind.Field{Column: f.name}.Label()))
	problems = append(problems, err)
	result := bind.Filter{
		Name:         f.name,
		Default:      defaultOf(f.props),
		Query:        f.query,
		WithoutQuery: f.scope == nil && f.inputScope == nil,
	}
	if f.form == nil {
		scope := f.scope
		result.Constrain = func(_ context.Context, value schema.FilterValue) ([]bind.Constraint, error) {
			if on, ok := choice(value); !ok || !on || value.Values != nil || value.Fields != nil {
				return nil, nil
			}
			return []bind.Constraint{{Op: bind.ConstraintScope, Scope: scope}}, nil
		}
		return filter, result, errors.Join(problems...)
	}
	scope, indicators := f.inputScope, f.indicators
	result.Constrain = func(ctx context.Context, value schema.FilterValue) ([]bind.Constraint, error) {
		input, ok, err := bound.input(ctx, value)
		if err != nil || !ok {
			return nil, err
		}
		return []bind.Constraint{{Op: bind.ConstraintScope, Scope: func(ctx context.Context, query any) (any, error) {
			return scope(ctx, query, input)
		}}}, nil
	}
	if indicators != nil {
		name := f.name
		result.Indicators = func(ctx context.Context, value schema.FilterValue) ([]schema.FilterIndicator, error) {
			input, ok, err := bound.input(ctx, value)
			if err != nil || !ok {
				return nil, err
			}
			return chips(name, indicators(input), bound.probe(input))
		}
	}

	return filter, result, errors.Join(problems...)
}

// decodeInput returns the input I that value's fields decode to, each
// field's value, its text, its list or its own fields, read as its field's
// wire type takes it, once inputs' rules pass on it, and false when value
// holds no fields, or fields that don't decode or fail the rules.
func decodeInput[I any](ctx context.Context, inputs []bind.Input, value schema.FilterValue) (any, bool, error) {
	if value.Fields == nil {
		return nil, false, nil
	}
	values := map[string]any{}
	for _, input := range inputs {
		sent, ok := value.Fields[input.Field.Column]
		if !ok {
			continue
		}
		decoded, ok := filterJSON(sent, input.WireType())
		if !ok {
			return nil, false, nil
		}
		if decoded != nil {
			values[input.Field.Column] = decoded
		}
	}
	encoded, err := json.Marshal(values)
	if err != nil {
		return nil, false, err
	}
	wire := validate.Wire(inputs, schema.OperationCreate)
	if json.Unmarshal(encoded, wire.Interface(), json.RejectUnknownMembers(false)) != nil {
		return nil, false, nil
	}
	rules := make([]validation.FieldRules, 0, len(inputs))
	for i, field := range inputs {
		rules = append(rules, validate.Field{Ptr: wire.Elem().Field(i).Addr().Interface(), Rules: field.RulesOn(schema.OperationCreate, false), Label: field.Attribute})
	}
	failures, err := validation.Validator{}.Validate(ctx, validation.Input{Target: wire.Interface(), Fields: rules})
	if err != nil || len(failures) > 0 {
		return nil, false, err
	}
	input := new(I)
	target := reflect.ValueOf(input).Elem()
	for i, field := range inputs {
		if _, ok := values[field.Field.Column]; !ok {
			continue
		}
		column := target.FieldByIndex(field.Field.Index)
		if field.Dehydrate == nil {
			column.Set(wire.Elem().Field(i))
			continue
		}
		if err := field.Dehydrate(wire.Elem().Field(i), column); err != nil {
			return nil, false, err
		}
	}

	return input, true, nil
}

// filterJSON returns a field's value in a filter's form as the JSON of t,
// the type that the field binds: each item of a list, each field of a
// struct or a map, or its text, or nil when it holds nothing, and false
// when it doesn't decode.
func filterJSON(value schema.FilterValue, t reflect.Type) (any, bool) {
	for t != nil && t.Kind() == reflect.Pointer {
		t = t.Elem()
	}
	switch {
	case t != nil && (t.Kind() == reflect.Slice || t.Kind() == reflect.Array):
		items := value.Values
		if items == nil && value.Value != "" {
			items = []string{value.Value}
		}
		if items == nil {
			return nil, true
		}
		list := make([]any, 0, len(items))
		for _, item := range items {
			decoded, ok := decode(item, t.Elem())
			if !ok {
				return nil, false
			}
			list = append(list, decoded)
		}
		return list, true
	case value.Fields != nil:
		fields := map[string]any{}
		for key, field := range value.Fields {
			decoded, ok := filterJSON(field, memberType(t, key))
			if !ok {
				return nil, false
			}
			if decoded != nil {
				fields[key] = decoded
			}
		}
		return fields, true
	case value.Value == "":
		return nil, true
	}

	return decode(value.Value, t)
}

// memberType returns the type of t's member key: a map's values', or the
// struct field's that JSON names key, or nil when t has none.
func memberType(t reflect.Type, key string) reflect.Type {
	switch {
	case t == nil:
		return nil
	case t.Kind() == reflect.Map:
		return t.Elem()
	case t.Kind() != reflect.Struct:
		return nil
	}
	for field := range t.Fields() {
		name, _, _ := strings.Cut(field.Tag.Get("json"), ",")
		if name == key || (name == "" && field.Name == key) {
			return field.Type
		}
	}

	return nil
}

// chips returns the schema of the filter name's indicators, whose fields
// probe resolves.
func chips(name string, indicators []*Indicator, probe *bind.Probe) ([]schema.FilterIndicator, error) {
	var chips []schema.FilterIndicator
	for _, indicator := range indicators {
		chip := schema.FilterIndicator{Label: indicator.label}
		if indicator.removable {
			chip.Removable = new(true)
		}
		if indicator.field != nil {
			field, err := probe.Resolve(indicator.field)
			if err != nil {
				return nil, fmt.Errorf("the %s filter's indicator %q: %w", name, indicator.label, err)
			}
			chip.Field = new(field.Column)
		}
		chips = append(chips, chip)
	}

	return chips, nil
}

// Indicator is a chip above the list that says what a query filter with a
// form keeps, which its IndicatorsFunc gives for its input.
type Indicator struct {
	label     string
	removable bool
	field     any
}

// NewIndicator returns a chip that says label, which the user can't remove
// on its own.
func NewIndicator(label string) *Indicator {
	return &Indicator{label: label}
}

// Removable lets the user remove the chip, which clears the whole filter.
func (i *Indicator) Removable() *Indicator {
	i.removable = true

	return i
}

// Removing lets the user remove the chip, which clears field, a pointer to
// a field of the input that IndicatorsFunc receives, and keeps the input's
// other fields.
func (i *Indicator) Removing(field any) *Indicator {
	i.removable, i.field = true, field

	return i
}
