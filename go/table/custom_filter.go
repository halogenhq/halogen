package table

import (
	"cmp"
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/model"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// CustomFilter is a filter whose control a component of the host's asset
// module draws, registered under its component's name, with the host's own
// props, which the component's <name>.schema.json describes and
// halogentest.AssertCustomProps checks. The component writes the filter's
// value, the fields of its input I that the list's query string carries as
// ?filter[name][key]=value, and QueryFunc narrows the list for it. A value
// that doesn't decode as I leaves the list unfiltered by it.
type CustomFilter[I any] struct {
	filter

	component     string
	hostProps     any
	hostPropsFunc func(ctx context.Context) (any, error)
	query         *bind.ValuedNarrowing[*I]
	indicators    func(ctx context.Context, input *I) []*Indicator
	problems      []error
}

// NewCustomFilter returns a filter named name, its key in ?filter[name]=,
// whose control the component registered as component draws, and whose
// value decodes to the input I:
//
//	table.NewCustomFilter[Near]("near", "VenueRadius").Props(VenueRadiusProps{Zoom: 11}).
//		QueryFunc(func(ctx context.Context, query *model.Builder[models.Meetup], user *models.User, near *Near) *model.Builder[models.Meetup] {
//			return query.WhereIn("venue_id", venuesWithin(near.Venue, near.Km))
//		})
func NewCustomFilter[I any](name, component string) *CustomFilter[I] {
	f := &CustomFilter[I]{filter: newFilter(name), component: component}
	if name == "" {
		f.problems = append(f.problems, errors.New("a custom filter has no name, its key in ?filter[name]="))
	}

	return f
}

// Props sets the host's own props, which the component receives as they
// encode to JSON, each time the panel builds a request's schema: an
// i18n.Label in them encodes as its message in the request's locale, with
// its :name placeholders for the component to fill.
func (f *CustomFilter[I]) Props(props any) *CustomFilter[I] {
	f.hostProps = props

	return f
}

// PropsFunc computes the host's own props for the request on ctx, in place of
// Props, such as from what [halogenhq.dev/halogen.PluginOf] gives. Its error
// fails the request.
func (f *CustomFilter[I]) PropsFunc(props func(ctx context.Context) (any, error)) *CustomFilter[I] {
	f.hostPropsFunc = props

	return f
}

// Bind reports props that don't encode.
func (f *CustomFilter[I]) adjustment() bind.TableAdjustment {
	adjustment := f.filter.adjustment()
	_, adjustment.HostProps, _ = messages.Props(f.hostProps, f.hostPropsFunc)

	return adjustment
}

// Label sets the filter's label in place of the one its name gives.
func (f *CustomFilter[I]) Label[T i18n.Words](label T) *CustomFilter[I] {
	f.label, f.labelKey = messages.WordsOf(label)

	return f
}

// AlwaysVisible shows the filter whatever the user chooses, as a select
// filter's AlwaysVisible does.
func (f *CustomFilter[I]) AlwaysVisible() *CustomFilter[I] {
	f.alwaysOn = true

	return f
}

// Promoted shows the filter as a button of its own beside the list's search,
// as a select filter's Promoted does.
func (f *CustomFilter[I]) Promoted() *CustomFilter[I] {
	f.promoted = true

	return f
}

// VisibleFor shows the filter only to the users whom ability allows, as a
// ternary filter's VisibleFor does.
func (f *CustomFilter[I]) VisibleFor[U any, A ~func() auth.Ability[U]](ability A) *CustomFilter[I] {
	f.visibleFor = bind.AbilityOf(ability)

	return f
}

// QueryFunc sets what narrow returns from the list's query for the user and
// the input that the filter's value decodes to, each field from its
// ?filter[name][key]= as I's field of that JSON name takes it.
//
// The filter keeps no record for a guest. The resource checks M and U
// against its own when the panel registers.
func (f *CustomFilter[I]) QueryFunc[M any, U any](narrow func(ctx context.Context, query *model.Builder[M], user *U, input *I) (*model.Builder[M], error)) *CustomFilter[I] {
	f.query = bind.ValuedQueryOf(narrow)

	return f
}

// IndicatorsFunc gives the chips that say above the list what the filter
// keeps, for the input that its value decodes to. Without them, the
// filter's chip says its label.
func (f *CustomFilter[I]) IndicatorsFunc(indicators func(ctx context.Context, input *I) []*Indicator) *CustomFilter[I] {
	f.indicators = indicators

	return f
}

func (f *CustomFilter[I]) decode(value schema.FilterValue) (*I, bool) {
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

func (f *CustomFilter[I]) bind(*bind.Probe) (schema.Filter, bind.Filter, error) {
	problems := slices.Clone(f.problems)
	if f.query == nil {
		problems = append(problems, fmt.Errorf("the %s filter has no query: give it one with QueryFunc", f.name))
	}
	encoded, _, err := messages.Props(f.hostProps, f.hostPropsFunc)
	if err != nil {
		problems = append(problems, fmt.Errorf("the %s filter's props: %w", f.name, err))
	}
	base := f.base(f.name, cmp.Or(f.label, bind.Field{Column: f.name}.Label()))
	custom := schema.CustomFilter{
		AlwaysOn:  base.AlwaysOn,
		Component: f.component,
		Custom:    "filter",
		Label:     base.Label,
		Name:      base.Name,
		Promoted:  base.Promoted,
		Props:     encoded,
	}
	var filter schema.Filter
	shown, err := json.Marshal(custom)
	if err == nil {
		err = json.Unmarshal(shown, &filter)
	}
	problems = append(problems, err)
	narrow := f.query
	result := bind.Filter{Name: f.name, Input: reflect.TypeFor[I](), Callbacks: narrow.Callbacks(), WithoutQuery: narrow == nil}
	result.Constrain = func(_ context.Context, value schema.FilterValue) ([]bind.Constraint, error) {
		input, ok := f.decode(value)
		if narrow == nil || !ok {
			return nil, nil
		}
		return []bind.Constraint{{Op: bind.ConstraintScope, Scope: func(ctx context.Context, query rows.Rows) rows.Rows {
			return narrow.Apply(ctx, query, input)
		}}}, nil
	}
	if f.indicators != nil {
		name, indicators := f.name, f.indicators
		result.Indicators = func(ctx context.Context, value schema.FilterValue) ([]schema.FilterIndicator, error) {
			input, ok := f.decode(value)
			if !ok {
				return nil, nil
			}
			return chips(ctx, name, indicators(ctx, input), bind.ProbeOf(input))
		}
	}

	return filter, result, errors.Join(problems...)
}
