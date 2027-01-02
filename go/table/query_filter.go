package table

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/model"
	"go.laravel.com/validation"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// QueryFilter keeps the records of a query of its own, as Filament's Filter
// does: a checkbox, or a toggle, while ?filter[name]= is 1 or true. A
// filter over the values of a form of its own is a [FormQueryFilter].
type QueryFilter struct {
	filter

	shown    schema.QueryFilter
	narrowed bind.Narrowed
	problems []error
}

// NewQueryFilter returns a filter named name, its key in ?filter[name]=,
// labelled from the name unless Label sets another, which keeps the records
// that Scope or QueryFunc keeps while it is on:
//
//	table.NewQueryFilter("published").Toggle().Scope(models.Published)
func NewQueryFilter(name string) *QueryFilter {
	f := &QueryFilter{filter: newFilter(name)}
	if name == "" {
		f.problems = append(f.problems, errors.New("a query filter has no name, its key in ?filter[name]="))
	}

	return f
}

// AlwaysVisible shows the filter whatever the user chooses, as a select
// filter's AlwaysVisible does.
func (f *QueryFilter) AlwaysVisible() *QueryFilter {
	f.alwaysOn = true

	return f
}

// Promoted shows the filter as a button of its own beside the list's search,
// as a select filter's Promoted does.
func (f *QueryFilter) Promoted() *QueryFilter {
	f.promoted = true

	return f
}

// VisibleFor shows the filter only to the users whom ability allows, as a
// ternary filter's VisibleFor does.
func (f *QueryFilter) VisibleFor[U any, A ~func() auth.Ability[U]](ability A) *QueryFilter {
	f.visibleFor = bind.AbilityOf(ability)

	return f
}

// Label sets the filter's label in place of the one its name gives.
func (f *QueryFilter) Label[T i18n.Words](label T) *QueryFilter {
	f.label, f.labelKey = messages.WordsOf(label)

	return f
}

// Toggle shows a toggle rather than a checkbox.
func (f *QueryFilter) Toggle() *QueryFilter {
	f.shown.Toggle = new(true)

	return f
}

// Default turns the filter on while the query string sets none of the
// table's filters, as when the list first opens.
func (f *QueryFilter) Default() *QueryFilter {
	f.shown.Default = "1"

	return f
}

// Scope keeps the list to the records that scope keeps while the filter is
// on:
//
//	f.Scope(func(query *model.Builder[models.Product]) *model.Builder[models.Product] {
//		return query.WhereLt("stock", 10)
//	})
//
// The resource checks M against its own model when the panel registers.
func (f *QueryFilter) Scope[M any](scope func(query *model.Builder[M]) *model.Builder[M]) *QueryFilter {
	f.narrowed.Scope = bind.ScopeOf(scope)

	return f
}

// QueryFunc sets the filter's query: what narrow returns from the list's
// query for the request on ctx and its user while the filter is on:
//
//	f.QueryFunc(func(ctx context.Context, query *model.Builder[models.Post], user *models.User) (*model.Builder[models.Post], error) {
//		return query.WhereEq("user_id", user.ID), nil
//	})
//
// The filter keeps no record for a guest. The resource checks M and U
// against its own when the panel registers.
func (f *QueryFilter) QueryFunc[M any, U any](narrow func(ctx context.Context, query *model.Builder[M], user *U) (*model.Builder[M], error)) *QueryFilter {
	f.narrowed.Query = bind.QueryOf(narrow)

	return f
}

func (f *QueryFilter) bind(*bind.Probe) (schema.Filter, bind.Filter, error) {
	problems := slices.Clone(f.problems)
	shown := f.shown
	shown.FilterBase = f.base(f.name, cmp.Or(f.label, bind.Field{Column: f.name}.Label()))
	filter, err := schema.FilterOf(schema.BuiltinFilter{QueryFilter: &shown})
	narrowed := f.narrowed
	problems = append(problems, err, narrowed.Problem("the "+f.name+" filter's"))
	result := bind.Filter{
		Name:         f.name,
		Default:      defaultOf(shown.Default),
		Callbacks:    narrowed.Callbacks(),
		WithoutQuery: !narrowed.IsSet(),
		Constrain: func(_ context.Context, value schema.FilterValue) ([]bind.Constraint, error) {
			if on, ok := choice(value); !ok || !on || value.Values != nil || value.Fields != nil {
				return nil, nil
			}
			return []bind.Constraint{{Op: bind.ConstraintScope, Scope: narrowed.Apply}}, nil
		},
	}

	return filter, result, errors.Join(problems...)
}

// FormQueryFilter keeps the records of a query of its own over the values
// of a form of its own, ?filter[name][field]=, which its fields' rules
// validate into its input I. Values that the rules refuse leave the list
// unfiltered by it.
type FormQueryFilter[I any] struct {
	filter

	build func(i *I) *form.Form
	// What the form's components change for each request, once the filter is bound.
	formAdjustments []bind.Adjustment
	fields          []bind.Input
	query           *bind.ValuedNarrowing[*I]
	indicators      func(ctx context.Context, input *I) []*Indicator
	problems        []error
}

// NewFormQueryFilter returns a filter named name, its key in
// ?filter[name]=, labelled from the name unless Label sets another, which
// collects its value with the form that build returns over i, a probe of
// the input I, whose fields its fields point to, as a resource's form does
// over its model:
//
//	table.NewFormQueryFilter("reading_time", func(i *ReadingTime) *form.Form {
//		return form.New(form.NewTextInput(&i.Min).Integer().MinValue(1))
//	}).QueryFunc(readingTime)
func NewFormQueryFilter[I any](name string, build func(i *I) *form.Form) *FormQueryFilter[I] {
	f := &FormQueryFilter[I]{filter: newFilter(name), build: build}
	if name == "" {
		f.problems = append(f.problems, errors.New("a query filter has no name, its key in ?filter[name]="))
	}

	return f
}

// AlwaysVisible shows the filter whatever the user chooses, as a select
// filter's AlwaysVisible does.
func (f *FormQueryFilter[I]) AlwaysVisible() *FormQueryFilter[I] {
	f.alwaysOn = true

	return f
}

// Promoted shows the filter as a button of its own beside the list's search,
// as a select filter's Promoted does.
func (f *FormQueryFilter[I]) Promoted() *FormQueryFilter[I] {
	f.promoted = true

	return f
}

// VisibleFor shows the filter only to the users whom ability allows, as a
// ternary filter's VisibleFor does.
func (f *FormQueryFilter[I]) VisibleFor[U any, A ~func() auth.Ability[U]](ability A) *FormQueryFilter[I] {
	f.visibleFor = bind.AbilityOf(ability)

	return f
}

// Label sets the filter's label in place of the one its name gives.
func (f *FormQueryFilter[I]) Label[T i18n.Words](label T) *FormQueryFilter[I] {
	f.label, f.labelKey = messages.WordsOf(label)

	return f
}

// QueryFunc sets the filter's query: what narrow returns from the list's
// query for the user and the input that the form's rules validated:
//
//	f.QueryFunc(func(ctx context.Context, query *model.Builder[models.Post], user *models.User, input *ReadingTime) (*model.Builder[models.Post], error) {
//		if input.Min != nil {
//			query = query.WhereGe("reading_time", *input.Min)
//		}
//		return query, nil
//	})
//
// The filter keeps no record for a guest. The resource checks M and U
// against its own when the panel registers.
func (f *FormQueryFilter[I]) QueryFunc[M any, U any](narrow func(ctx context.Context, query *model.Builder[M], user *U, input *I) (*model.Builder[M], error)) *FormQueryFilter[I] {
	f.query = bind.ValuedQueryOf(narrow)

	return f
}

// IndicatorsFunc gives the chips that say above the list what the filter
// keeps, for the input that its form's rules validated. Without them, the
// filter's chip says its label.
//
//	f.IndicatorsFunc(func(_ context.Context, input *ReadingTime) []*table.Indicator {
//		if input.Min == nil {
//			return nil
//		}
//		return []*table.Indicator{table.NewIndicator(fmt.Sprintf("Reads in %d min or more", *input.Min)).Removing(&input.Min)}
//	})
func (f *FormQueryFilter[I]) IndicatorsFunc(indicators func(ctx context.Context, input *I) []*Indicator) *FormQueryFilter[I] {
	f.indicators = indicators

	return f
}

func (f *FormQueryFilter[I]) adjustment() bind.TableAdjustment {
	adjustment := f.filter.adjustment()
	adjustment.Form, adjustment.Fields = f.formAdjustments, f.fields

	return adjustment
}

func (f *FormQueryFilter[I]) bind(*bind.Probe) (schema.Filter, bind.Filter, error) {
	problems := slices.Clone(f.problems)
	probe, i := bind.NewProbe[I]()
	bound, err := bind.Declared(func() (bind.Form, error) { return f.build(i).BindForm(probe) })
	if err == nil {
		err = cmp.Or(bind.FormActionsProblem(bound.Actions, "it"), bind.MarkupProblem(bound.Entries, "it"))
	}
	if err != nil {
		problems = append(problems, callsite.Within("the "+f.name+" filter's form", err))
	}
	f.formAdjustments, f.fields = bound.Adjustments, bound.Inputs
	shown := schema.QueryFilter{
		FilterBase: f.base(f.name, cmp.Or(f.label, bind.Field{Column: f.name}.Label())),
		Form:       &bound.Schema,
	}
	filter, err := schema.FilterOf(schema.BuiltinFilter{QueryFilter: &shown})
	problems = append(problems, err)
	input := func(ctx context.Context, value schema.FilterValue) (*I, bool, error) {
		read, values, err := decodeInput[I](ctx, bound.Inputs, value)
		return read, values != nil, err
	}
	narrow, indicators := f.query, f.indicators
	result := bind.Filter{
		Name:   f.name,
		Inputs: bound.Inputs,
		FormValues: func(ctx context.Context, value schema.FilterValue) (map[string]jsontext.Value, error) {
			_, values, err := decodeInput[I](ctx, bound.Inputs, value)
			return values, err
		},
		Callbacks:    narrow.Callbacks(),
		WithoutQuery: narrow == nil,
		Constrain: func(ctx context.Context, value schema.FilterValue) ([]bind.Constraint, error) {
			read, ok, err := input(ctx, value)
			if err != nil || !ok {
				return nil, err
			}
			return []bind.Constraint{{Op: bind.ConstraintScope, Scope: func(ctx context.Context, query rows.Rows) rows.Rows {
				return narrow.Apply(ctx, query, read)
			}}}, nil
		},
	}
	if indicators != nil {
		name := f.name
		result.Indicators = func(ctx context.Context, value schema.FilterValue) ([]schema.FilterIndicator, error) {
			read, ok, err := input(ctx, value)
			if err != nil || !ok {
				return nil, err
			}
			return chips(ctx, name, indicators(ctx, read), bind.ProbeOf(read))
		}
	}

	return filter, result, errors.Join(problems...)
}

// decodeInput returns the input that value gives the fields of inputs, with each field's value as JSON, by column, or
// no values for one that the form's rules refuse.
func decodeInput[I any](ctx context.Context, inputs []bind.Input, value schema.FilterValue) (*I, map[string]jsontext.Value, error) {
	if value.Fields == nil {
		return nil, nil, nil
	}
	access, err := bind.ResolveAccess(ctx, inputs)
	if err != nil {
		return nil, nil, err
	}
	sent, isLocked := map[string]any{}, false
	for _, input := range inputs {
		text, ok := value.Fields[input.Field.Column]
		if ok && access.IsLocked(input.Field.Column) {
			isLocked = true
			continue
		}
		if !ok {
			continue
		}
		decoded, ok := filterJSON(text, input.WireType())
		if !ok {
			return nil, nil, nil
		}
		if decoded != nil {
			sent[input.Field.Column] = decoded
		}
	}
	// The user may set none of the fields that value holds.
	if isLocked && len(sent) == 0 {
		return nil, nil, nil
	}
	encoded, err := json.Marshal(sent)
	if err != nil {
		return nil, nil, err
	}
	wire := validate.Wire(inputs, schema.OperationCreate)
	if json.Unmarshal(encoded, wire.Interface(), json.RejectUnknownMembers(false)) != nil {
		return nil, nil, nil
	}
	rules := make([]validation.FieldRules, 0, len(inputs))
	for i, field := range inputs {
		own := field.RulesOn(schema.OperationCreate, false)
		chosen, err := validate.ChosenRule(ctx, field)
		if err != nil {
			return nil, nil, err
		}
		if chosen != nil {
			own = append(own[:len(own):len(own)], chosen)
		}
		rules = append(rules, validate.Field{Ptr: wire.Elem().Field(i).Addr().Interface(), Rules: own, Label: field.Attribute})
	}
	failures, err := validation.Validator{}.Validate(ctx, validation.Input{Target: wire.Interface(), Data: sent, Fields: rules})
	if err != nil || len(failures) > 0 {
		return nil, nil, err
	}
	input, values := new(I), map[string]jsontext.Value{}
	target := reflect.ValueOf(input).Elem()
	for i, field := range inputs {
		if _, ok := sent[field.Field.Column]; !ok {
			continue
		}
		member := wire.Elem().Field(i)
		if values[field.Field.Column], err = json.Marshal(member.Interface()); err != nil {
			return nil, nil, err
		}
		column := target.FieldByIndex(field.Field.Index)
		if field.Dehydrate == nil {
			column.Set(member)
			continue
		}
		if err := field.Dehydrate(member, column); err != nil {
			return nil, nil, err
		}
	}

	return input, values, nil
}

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
			decoded, ok := filterJSON(field, bind.MemberType(t, key))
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

func chips(ctx context.Context, name string, indicators []*Indicator, probe *bind.Probe) ([]schema.FilterIndicator, error) {
	var chips []schema.FilterIndicator
	for _, indicator := range indicators {
		chip := schema.FilterIndicator{Label: indicator.label.Message(ctx)}
		if indicator.removable {
			chip.Removable = new(true)
		}
		if indicator.field != nil {
			field, err := probe.Resolve(indicator.field)
			if err != nil {
				return nil, fmt.Errorf("the %s filter's indicator %q: %w", name, chip.Label, err)
			}
			chip.Field = new(field.Column)
		}
		chips = append(chips, chip)
	}

	return chips, nil
}

// Indicator is a chip above the list that says what a form query filter or
// a custom filter keeps, which its IndicatorsFunc gives for its input.
type Indicator struct {
	label     i18n.Label
	removable bool
	field     any
}

// NewIndicator returns a chip that says label, and which the user can't
// remove on its own.
func NewIndicator[T i18n.Words](label T) *Indicator {
	return &Indicator{label: i18n.LabelOf(label)}
}

// Removable lets the user remove the chip, which clears the whole filter.
func (i *Indicator) Removable() *Indicator {
	i.removable = true

	return i
}

// Removing lets the user remove the chip, which clears field, a pointer to
// a field of the input that IndicatorsFunc receives, and keeps the input's
// other fields.
func (i *Indicator) Removing[V any](field *V) *Indicator {
	i.removable, i.field = true, field

	return i
}
