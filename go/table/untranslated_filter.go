package table

import (
	"cmp"
	"context"
	"fmt"
	"slices"
	"strings"

	"go.laravel.com/db"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/dialect"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// UntranslatedFilter lists the records whose translatable column has no
// value in the content locale that the user picks from the panel's: the
// locale absent from the column's map, or its value blank, which is what a
// translator works from. It is a select of the content locales, named after
// the column, as filter[summary]=vi.
type UntranslatedFilter struct{ filter }

// NewUntranslatedFilter returns the filter of the records without a value
// of field, a pointer to a db.JSON[any] field of the probe that holds a
// translatable column, in a content locale:
//
//	table.NewUntranslatedFilter(&p.Summary).Label("Summary not translated into")
func NewUntranslatedFilter[V any](field *V) *UntranslatedFilter {
	return &UntranslatedFilter{newFieldFilter(field)}
}

// Name sets the query parameter under filter. It defaults to the column's
// name.
func (f *UntranslatedFilter) Name(name string) *UntranslatedFilter { f.name = name; return f }

// Label sets the filter's label.
func (f *UntranslatedFilter) Label[T i18n.Words](label T) *UntranslatedFilter {
	f.label, f.labelKey = messages.WordsOf(label)
	return f
}

// AlwaysVisible keeps the filter on the list.
func (f *UntranslatedFilter) AlwaysVisible() *UntranslatedFilter { f.alwaysOn = true; return f }

// Promoted shows the filter as a button of its own beside the list's search,
// as a select filter's Promoted does.
func (f *UntranslatedFilter) Promoted() *UntranslatedFilter { f.promoted = true; return f }

// VisibleFor shows the filter only to the users whom ability allows, as a
// ternary filter's VisibleFor does.
func (f *UntranslatedFilter) VisibleFor[U any, A ~func() auth.Ability[U]](ability A) *UntranslatedFilter {
	f.visibleFor = bind.AbilityOf(ability)

	return f
}

func (f *UntranslatedFilter) bind(probe *bind.Probe) (schema.Filter, bind.Filter, error) {
	field, err := probe.Resolve(f.ptr)
	if err != nil {
		return schema.Filter{}, bind.Filter{}, err
	}
	if !bind.IsLocaleMap(field.Type) {
		return schema.Filter{}, bind.Filter{}, fmt.Errorf("the %s column's UntranslatedFilter reads a JSON map of content locales: make its field a db.JSON[any]", field.Column)
	}
	name := cmp.Or(f.name, field.Column)
	column := bind.TableOf(probe.Type()) + "." + field.Column
	// Each request offers the panel's content locales, labelled in its own language.
	shown, err := schema.FilterOf(schema.BuiltinFilter{SelectFilter: &schema.SelectFilter{
		FilterBase: f.base(name, cmp.Or(f.label, field.Label())),
		Options:    schema.FilterOptions{},
	}})
	constrain := func(ctx context.Context, value schema.FilterValue) ([]bind.Constraint, error) {
		codes := bind.ContentLocaleCodes(ctx)
		i := slices.IndexFunc(codes, func(code string) bool { return strings.EqualFold(code, value.Value) })
		if i < 0 {
			return nil, nil
		}
		locale := codes[i]

		return []bind.Constraint{{Op: bind.ConstraintScope, Scope: func(ctx context.Context, q rows.Rows) rows.Rows {
			return q.WhereRaw(dialect.Untranslated(db.From(ctx).Dialect(), column, locale))
		}}}, nil
	}

	return shown, bind.Filter{Name: name, Column: field.Column, Constrain: constrain, Locales: true}, err
}
