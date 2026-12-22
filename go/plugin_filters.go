package halogen

import (
	"context"
	"errors"
	"fmt"
	"slices"

	"go.laravel.com/auth"
	"go.laravel.com/db"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// PanelFilter is a filter that a panel adds to the lists of its resources,
// such as a plugin's roles: a select whose options the plugin gives, which
// keeps the records whose key is among those that a query of the plugin's
// own tables selects for the chosen options.
type PanelFilter[U auth.Authenticatable] struct {
	engine *panelFilter
}

type panelFilter struct {
	name                     string
	label, placeholder       string
	labelKey, placeholderKey *i18n.Label
	multiple, alwaysOn       bool
	promoted                 bool
	options                  []form.SelectOption
	keys                     func(ctx context.Context, slug string, values []string) *db.Query
	search                   func(ctx context.Context, search string) ([]schema.SelectOption, error)
	labels                   func(ctx context.Context, values []string) ([]schema.SelectOption, error)
}

// NewPanelFilter returns the filter name, its key in ?filter[name]=, which
// keeps the records of the resource slug whose primary key is among those
// that keys selects for the chosen values and the user, nil for a guest.
// keys reads the plugin's own tables, never the resource's, and selects one
// column:
//
//	halogen.NewPanelFilter("roles", func(ctx context.Context, slug string, roles []string, _ *models.User) *db.Query {
//		return db.Table("model_has_roles").Select("model_id").WhereIn("role_id", roles)
//	}).Multiple().SearchResultsFunc(rolesMatching).OptionLabelsFunc(roleLabels)
//
// A value reaches keys only when the filter offers it, and the list ignores a
// filter that keeps none. The panel fails to boot a filter without options,
// as a table's NewQuerySelectFilter.
func NewPanelFilter[U auth.Authenticatable](name string, keys func(ctx context.Context, slug string, values []string, user *U) *db.Query) *PanelFilter[U] {
	return &PanelFilter[U]{&panelFilter{name: name, keys: func(ctx context.Context, slug string, values []string) *db.Query {
		return keys(ctx, slug, values, auth.User[U](ctx))
	}}}
}

// Label sets the filter's label in place of the one its name gives.
func (f *PanelFilter[U]) Label[T i18n.Words](label T) *PanelFilter[U] {
	f.engine.label, f.engine.labelKey = messages.WordsOf(label)

	return f
}

// Placeholder sets the text of the filter's select while it keeps every
// record.
func (f *PanelFilter[U]) Placeholder[T i18n.Words](text T) *PanelFilter[U] {
	f.engine.placeholder, f.engine.placeholderKey = messages.WordsOf(text)

	return f
}

// Multiple chooses several options, which keys receives together.
func (f *PanelFilter[U]) Multiple() *PanelFilter[U] {
	f.engine.multiple = true

	return f
}

// AlwaysVisible shows the filter whatever the user chooses, as a table's
// select filter's AlwaysVisible does.
func (f *PanelFilter[U]) AlwaysVisible() *PanelFilter[U] {
	f.engine.alwaysOn = true

	return f
}

// Promoted shows the filter as a button of its own beside the list's search,
// as a table's select filter's Promoted does.
func (f *PanelFilter[U]) Promoted() *PanelFilter[U] {
	f.engine.promoted = true

	return f
}

// Options sets the options, in the order the filter shows them, as
// form.Option("editor", "Editor") gives each.
func (f *PanelFilter[U]) Options(options ...form.SelectOption) *PanelFilter[U] {
	f.engine.options = options

	return f
}

// SearchResultsFunc finds the options on the server as the user types, in
// place of Options, as a table's QuerySelectFilter's SearchResultsFunc does:
// search takes the search text, empty before the user types, and returns the
// options that match it, such as the first 50 roles whose name holds it. The
// page asks the table's filter-options endpoint for them.
//
// The filter labels its chosen values with OptionLabelsFunc, so the panel
// fails to boot without it.
func (f *PanelFilter[U]) SearchResultsFunc(search func(ctx context.Context, search string) ([]schema.SelectOption, error)) *PanelFilter[U] {
	f.engine.search = search

	return f
}

// OptionLabelsFunc labels the chosen values of a filter whose options
// SearchResultsFunc finds: labels takes them, as the query string holds them,
// and returns the option of each that the filter offers, leaving out any
// other. The list labels its chips with it, and keys receives the values that
// it labels alone.
func (f *PanelFilter[U]) OptionLabelsFunc(labels func(ctx context.Context, values []string) ([]schema.SelectOption, error)) *PanelFilter[U] {
	f.engine.labels = labels

	return f
}

// The filter's schema in the locale of ctx.
func (f *panelFilter) schema(ctx context.Context) (schema.Filter, error) {
	shown := schema.SelectFilter{FilterBase: schema.FilterBase{Name: f.name, Label: message(ctx, f.label, f.labelKey)}}
	if shown.Label == "" {
		shown.Label = i18n.AttributeLabel(f.name).Message(ctx)
	}
	if f.alwaysOn {
		shown.AlwaysOn = new(true)
	}
	if f.promoted {
		shown.Promoted = new(true)
	}
	if f.multiple {
		shown.Multiple = new(true)
	}
	if placeholder := message(ctx, f.placeholder, f.placeholderKey); placeholder != "" {
		shown.Placeholder = &placeholder
	}
	for _, option := range f.options {
		shown.Options = append(shown.Options, schema.SelectOption{Value: option.Value, Label: option.Label.Message(ctx)})
	}
	if f.search != nil {
		shown.SearchResults = new(true)
	}

	return schema.FilterOf(schema.BuiltinFilter{SelectFilter: &shown})
}

func (f *panelFilter) problem() error {
	switch {
	case f.name == "":
		return errors.New("it adds a filter without a name, its key in ?filter[name]=: give NewPanelFilter one")
	case f.search != nil && len(f.options) > 0:
		return fmt.Errorf("it adds the %s filter, which finds its options with SearchResultsFunc and has Options too: keep one", f.name)
	case f.search != nil && f.labels == nil:
		return fmt.Errorf("it adds the %s filter, which finds its options with SearchResultsFunc and labels none of the chosen ones: add OptionLabelsFunc", f.name)
	case f.search == nil && f.labels != nil:
		return fmt.Errorf("it adds the %s filter, which labels with OptionLabelsFunc the options that it finds as the user types: add SearchResultsFunc, or drop OptionLabelsFunc and give it its Options", f.name)
	case f.search == nil && len(f.options) == 0:
		return fmt.Errorf("it adds the %s filter, which offers no option: give it its Options, or find them with SearchResultsFunc", f.name)
	}

	return nil
}

// The filter over list, which keeps the records whose key is among those that its query selects.
func (f *panelFilter) bind(list *resource) (schema.Filter, bind.Filter, error) {
	shown, err := f.schema(context.Background())
	options := make([]string, len(f.options))
	for i, option := range f.options {
		options[i] = option.Value
	}
	slug, column, keys, search, labels := list.Labels().Slug, list.resolved.keyColumn, f.keys, f.search, f.labels
	bound := bind.Filter{
		Name:    f.name,
		Choices: options,
		Constrain: func(ctx context.Context, value schema.FilterValue) ([]bind.Constraint, error) {
			chosen := slices.DeleteFunc(append([]string{value.Value}, value.Values...), func(text string) bool { return text == "" })
			offered := options
			if search != nil && len(chosen) > 0 {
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
			if len(kept) == 0 {
				return nil, nil
			}
			return []bind.Constraint{{Column: column, Op: bind.ConstraintInSub, Sub: func(ctx context.Context) *db.Query {
				return keys(ctx, slug, kept)
			}}}, nil
		},
	}
	if search != nil {
		bound.Options = func(ctx context.Context, query bind.OptionsQuery) ([]schema.SelectOption, error) {
			return search(ctx, query.Search)
		}
		bound.OptionLabels = func(ctx context.Context, _ rows.Rows, values []string) ([]schema.SelectOption, error) {
			return labels(ctx, values)
		}
	}

	return shown, bound, err
}

// listIn returns the list as the request's panel shows it, with the filters that the panel adds.
func (r *resource) listIn(ctx context.Context) *bind.Table {
	if added := additionsOf(ctx, r); added != nil && added.list != nil {
		return added.list
	}

	return &r.resolved.list
}
