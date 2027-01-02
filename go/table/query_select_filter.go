package table

import (
	"cmp"
	"context"
	"errors"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/model"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// QuerySelectFilter keeps the records that a query of its own keeps for the
// chosen options, as a [SelectFilter] keeps those whose column holds them.
// Its options are fixed with Options, or found on the server as the user
// types with SearchResultsFunc.
type QuerySelectFilter struct {
	filter

	shown      schema.SelectFilter
	optionKeys messages.Labels
	query      *bind.ValuedNarrowing[[]string]
	search     func(ctx context.Context, search string) ([]schema.SelectOption, error)
	labels     func(ctx context.Context, values []string) ([]schema.SelectOption, error)
	problems   []error
}

// NewQuerySelectFilter returns a filter named name, its key in
// ?filter[name]=, labelled from the name unless Label sets another, which
// keeps the records of the query that QueryFunc returns for the chosen
// options, as NewQueryTernaryFilter does for a yes or a no:
//
//	table.NewQuerySelectFilter("time_zone").
//		Multiple().
//		SearchResultsFunc(timeZonesMatching).
//		OptionLabelsFunc(timeZoneLabels).
//		QueryFunc(inTimeZones)
//
// The panel refuses to boot a filter without QueryFunc, or without options.
func NewQuerySelectFilter(name string) *QuerySelectFilter {
	f := &QuerySelectFilter{filter: newFilter(name)}
	if name == "" {
		f.problems = append(f.problems, errors.New("a select filter of a query has no name, its key in ?filter[name]="))
	}

	return f
}

// QueryFunc sets the filter's query: what narrow returns from the list's
// query for the request's context, the user and the chosen values, those
// that the filter offers in
// the order they were chosen, one for a filter that isn't Multiple. A value
// that it doesn't offer, as one that OptionLabelsFunc leaves out, never
// reaches narrow, and the list ignores a filter that keeps none.
//
// The filter keeps no record for a guest. The resource checks M and U
// against its own when the panel registers.
func (f *QuerySelectFilter) QueryFunc[M any, U any](narrow func(ctx context.Context, query *model.Builder[M], user *U, values []string) (*model.Builder[M], error)) *QuerySelectFilter {
	f.query = bind.ValuedQueryOf(narrow)

	return f
}

// SearchResultsFunc finds the options on the server as the user types, as
// form.Select's SearchResultsFunc does: search takes the search text, empty
// before the user types, and returns the options that match it, such as the
// first 50 time zones whose name holds it. The page asks the table's
// filter-options endpoint for them.
//
// The filter labels its chosen values with OptionLabelsFunc, which the list
// needs for its chips and to keep the values that it offers, so the panel
// fails to boot without it.
func (f *QuerySelectFilter) SearchResultsFunc(search func(ctx context.Context, search string) ([]schema.SelectOption, error)) *QuerySelectFilter {
	f.search = search

	return f
}

// OptionLabelsFunc labels the chosen values of a filter whose options
// SearchResultsFunc finds: labels takes the values, as the query string
// holds them, and returns the option of each that the filter offers, leaving
// out any other. The list labels its chips with it, and filters by the
// values that it labels alone.
func (f *QuerySelectFilter) OptionLabelsFunc(labels func(ctx context.Context, values []string) ([]schema.SelectOption, error)) *QuerySelectFilter {
	f.labels = labels

	return f
}

// Options sets the options, in the order the filter shows them, as
// form.Option("draft", "Draft") gives each.
func (f *QuerySelectFilter) Options(options ...form.SelectOption) *QuerySelectFilter {
	f.shown.Options, f.optionKeys = shownOptions(options)

	return f
}

// EnumOptions offers values, such as each constant of an enum type,
// labelled by their Label method, as a SelectFilter's EnumOptions does.
func (f *QuerySelectFilter) EnumOptions[E i18n.Labeled[T], T i18n.Words](values ...E) *QuerySelectFilter {
	return f.Options(enumOptions[E, T](values)...)
}

func (f *QuerySelectFilter) adjustment() bind.TableAdjustment {
	adjustment := f.filter.adjustment()
	adjustment.Options = f.optionKeys.Messages()

	return adjustment
}

// AlwaysVisible shows the filter whatever the user chooses, as a select
// filter's AlwaysVisible does.
func (f *QuerySelectFilter) AlwaysVisible() *QuerySelectFilter {
	f.alwaysOn = true

	return f
}

// Promoted shows the filter as a button of its own beside the list's search,
// as a select filter's Promoted does.
func (f *QuerySelectFilter) Promoted() *QuerySelectFilter {
	f.promoted = true

	return f
}

// VisibleFor shows the filter only to the users whom ability allows, as a
// ternary filter's VisibleFor does.
func (f *QuerySelectFilter) VisibleFor[U any, A ~func() auth.Ability[U]](ability A) *QuerySelectFilter {
	f.visibleFor = bind.AbilityOf(ability)

	return f
}

// Label sets the filter's label in place of the one its name gives.
func (f *QuerySelectFilter) Label[T i18n.Words](label T) *QuerySelectFilter {
	f.label, f.labelKey = messages.WordsOf(label)

	return f
}

// Placeholder sets the text of the filter's select while it keeps every
// record.
func (f *QuerySelectFilter) Placeholder[T i18n.Words](placeholder T) *QuerySelectFilter {
	words, key := messages.WordsOf(placeholder)
	f.shown.Placeholder = &words
	f.texts.set("placeholder", key)

	return f
}

// Multiple chooses several options, which the filter's query receives
// together.
func (f *QuerySelectFilter) Multiple() *QuerySelectFilter {
	f.shown.Multiple = new(true)

	return f
}

// Searchable lets the user type to narrow the options that Options gives.
func (f *QuerySelectFilter) Searchable() *QuerySelectFilter {
	f.shown.Searchable = new(true)

	return f
}

// Default keeps the records of value, an option's value, or for a multiple
// filter a slice of them, while the query string sets none of the table's
// filters, as a SelectFilter's Default does.
func (f *QuerySelectFilter) Default(value any) *QuerySelectFilter {
	list := reflect.ValueOf(value)
	if list.Kind() != reflect.Slice && list.Kind() != reflect.Array {
		f.shown.Default = &schema.FilterValue{Value: fmt.Sprint(value)}

		return f
	}
	texts := make([]string, list.Len())
	for i := range texts {
		texts[i] = fmt.Sprint(list.Index(i).Interface())
	}
	f.shown.Default = &schema.FilterValue{Values: texts}

	return f
}

func (f *QuerySelectFilter) bind(*bind.Probe) (schema.Filter, bind.Filter, error) {
	problems := slices.Clone(f.problems)
	shown := f.shown
	shown.FilterBase = f.base(f.name, cmp.Or(f.label, bind.Field{Column: f.name}.Label()))
	switch {
	case f.search != nil && len(shown.Options) > 0:
		problems = append(problems, fmt.Errorf("the %s filter finds its options with SearchResultsFunc and has Options too: keep one", f.name))
	case f.search != nil && f.labels == nil:
		problems = append(problems, fmt.Errorf("the %s filter finds its options with SearchResultsFunc and labels none of the chosen ones: add OptionLabelsFunc", f.name))
	case f.search == nil && f.labels != nil:
		problems = append(problems, fmt.Errorf("the %s filter labels with OptionLabelsFunc the options that it finds as the user types: add SearchResultsFunc, or drop OptionLabelsFunc and give it its Options", f.name))
	case f.search == nil && len(shown.Options) == 0:
		problems = append(problems, fmt.Errorf("the %s filter offers no option: give it its Options, or find them with SearchResultsFunc", f.name))
	}
	if f.search != nil {
		shown.SearchResults = new(true)
	}
	filter, err := schema.FilterOf(schema.BuiltinFilter{SelectFilter: &shown})
	problems = append(problems, err)
	options := make([]string, len(shown.Options))
	for i, option := range shown.Options {
		options[i] = option.Value
	}
	narrow, search, labels := f.query, f.search, f.labels
	bound := bind.Filter{
		Choices:      options,
		Name:         f.name,
		Default:      shown.Default,
		Callbacks:    narrow.Callbacks(),
		WithoutQuery: narrow == nil,
		Constrain: func(ctx context.Context, value schema.FilterValue) ([]bind.Constraint, error) {
			chosen := slices.DeleteFunc(append([]string{value.Value}, value.Values...), func(text string) bool { return text == "" })
			offered := options
			if search != nil && labels != nil && len(chosen) > 0 {
				labelled, err := labels(ctx, chosen)
				if err != nil {
					return nil, err
				}
				offered = make([]string, len(labelled))
				for i, option := range labelled {
					offered[i] = option.Value
				}
			}
			kept := slices.DeleteFunc(chosen, func(text string) bool { return !slices.Contains(offered, text) })
			if len(kept) == 0 || narrow == nil {
				return nil, nil
			}
			return []bind.Constraint{{Op: bind.ConstraintScope, Scope: func(ctx context.Context, query rows.Rows) rows.Rows {
				return narrow.Apply(ctx, query, kept)
			}}}, nil
		},
	}
	if search != nil && labels != nil {
		bound.Options = func(ctx context.Context, query bind.OptionsQuery) ([]schema.SelectOption, error) {
			return search(ctx, query.Search)
		}
		bound.OptionLabels = func(ctx context.Context, _ rows.Rows, values []string) ([]schema.SelectOption, error) {
			return labels(ctx, values)
		}
	}

	return filter, bound, errors.Join(problems...)
}
