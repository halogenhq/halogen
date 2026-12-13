package table

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"

	"go.laravel.com/auth"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// CustomFilter is a filter whose control a component of the host's asset
// module draws, registered under its component's name, with the host's own
// props, which the component's <name>.schema.json describes and
// halogentest.AssertCustomProps checks. The component writes the filter's
// value, the fields of a typed input that the list's query string carries
// as ?filter[name][key]=value, and QueryWithFunc narrows the list for it. A
// value that doesn't decode as the input leaves the list unfiltered by it.
type CustomFilter struct {
	filter

	component  string
	hostProps  any
	query      *bind.Callback
	decode     func(value schema.FilterValue) (any, bool)
	scope      func(ctx context.Context, query any, input any) (any, error)
	indicators func(input any) ([]*Indicator, *bind.Probe)
	problems   []error
}

// NewCustomFilter returns a filter named name, its key in ?filter[name]=,
// whose control the component registered as component draws:
//
//	table.NewCustomFilter("near", "VenueRadius").Props(VenueRadiusProps{Zoom: 11}).
//		QueryWithFunc(func(query *model.Builder[models.Meetup], user *models.User, near *Near) *model.Builder[models.Meetup] {
//			return query.WhereIn("venue_id", venuesWithin(near.Venue, near.Km))
//		})
func NewCustomFilter(name, component string) *CustomFilter {
	f := &CustomFilter{filter: filter{name: name}, component: component}
	if name == "" {
		f.problems = append(f.problems, errors.New("a custom filter has no name, its key in ?filter[name]="))
	}

	return f
}

// Props sets the host's own props, which the component receives as they
// encode to JSON.
func (f *CustomFilter) Props(props any) *CustomFilter {
	f.hostProps = props

	return f
}

// Label sets the filter's label in place of the one its name gives: words,
// or a catalog's label, which reads in the request's locale.
func (f *CustomFilter) Label[T i18n.Words](label T) *CustomFilter {
	f.label, f.labelKey = wordsOf(label)

	return f
}

// AlwaysVisible shows the filter whatever the user chooses, as a select
// filter's AlwaysVisible does.
func (f *CustomFilter) AlwaysVisible() *CustomFilter {
	f.set("alwaysOn", true)

	return f
}

// QueryWithFunc sets what narrow returns from the list's query for the user
// and the input I that the filter's value decodes to, each field from its
// ?filter[name][key]= as I's field of that JSON name takes it.
//
// The resource checks M and U against its own when the panel registers.
func (f *CustomFilter) QueryWithFunc[M any, U any, I any](narrow func(query *model.Builder[M], user *U, input *I) *model.Builder[M]) *CustomFilter {
	f.query = &bind.Callback{Model: reflect.TypeFor[M](), User: reflect.TypeFor[U](), Input: reflect.TypeFor[I]()}
	f.decode = func(value schema.FilterValue) (any, bool) {
		if value.Fields == nil {
			return nil, false
		}
		fields, ok := filterJSON(value, reflect.TypeFor[I]())
		if !ok {
			return nil, false
		}
		encoded, err := json.Marshal(fields)
		if err != nil {
			return nil, false
		}
		input := new(I)
		if json.Unmarshal(encoded, input) != nil {
			return nil, false
		}
		return input, true
	}
	f.scope = func(ctx context.Context, query any, input any) (any, error) {
		return narrow(query.(*model.Builder[M]), auth.User[U](ctx), input.(*I)), nil
	}

	return f
}

// IndicatorsFunc gives the chips that say above the list what the filter
// keeps, for the input that its value decodes to. Without them, the
// filter's chip says its label.
func (f *CustomFilter) IndicatorsFunc[I any](indicators func(input *I) []*Indicator) *CustomFilter {
	f.indicators = func(input any) ([]*Indicator, *bind.Probe) {
		typed, ok := input.(*I)
		if !ok {
			return nil, nil
		}
		return indicators(typed), bind.ProbeOf(typed)
	}

	return f
}

func (f *CustomFilter) bind(*bind.Probe) (schema.Filter, bind.Filter, error) {
	problems := append([]error(nil), f.problems...)
	if f.scope == nil {
		problems = append(problems, fmt.Errorf("the %s filter has no query: give it one with QueryWithFunc", f.name))
	}
	props := f.hostProps
	if props == nil {
		props = map[string]any{}
	}
	encoded, err := json.Marshal(props)
	if err != nil {
		problems = append(problems, fmt.Errorf("the %s filter's props: %w", f.name, err))
	}
	f.set("custom", "filter")
	f.set("props", jsontext.Value(encoded))
	filter, err := f.schema(f.component, f.name, cmp.Or(f.label, bind.Field{Column: f.name}.Label()))
	problems = append(problems, err)
	decode, scope := f.decode, f.scope
	result := bind.Filter{Name: f.name, Query: f.query, WithoutQuery: scope == nil}
	result.Constrain = func(_ context.Context, value schema.FilterValue) ([]bind.Constraint, error) {
		if decode == nil {
			return nil, nil
		}
		input, ok := decode(value)
		if !ok {
			return nil, nil
		}
		return []bind.Constraint{{Op: bind.ConstraintScope, Scope: func(ctx context.Context, query any) (any, error) {
			return scope(ctx, query, input)
		}}}, nil
	}
	if f.indicators != nil {
		name, indicators := f.name, f.indicators
		result.Indicators = func(_ context.Context, value schema.FilterValue) ([]schema.FilterIndicator, error) {
			if decode == nil {
				return nil, nil
			}
			input, ok := decode(value)
			if !ok {
				return nil, nil
			}
			listed, probe := indicators(input)
			return chips(name, listed, probe)
		}
	}

	return filter, result, errors.Join(problems...)
}
