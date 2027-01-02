package table

import (
	"cmp"
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// TrashedFilter chooses whether the list includes or isolates deleted records.
type TrashedFilter struct{ filter }

// NewTrashedFilter returns the filter of a soft-deleting resource's trash.
func NewTrashedFilter() *TrashedFilter { return &TrashedFilter{newFilter("trashed")} }

// Name sets the query parameter under filter.
func (f *TrashedFilter) Name(name string) *TrashedFilter { f.name = name; return f }

// Label sets the filter's label.
func (f *TrashedFilter) Label[T i18n.Words](label T) *TrashedFilter {
	f.label, f.labelKey = messages.WordsOf(label)
	return f
}

// AlwaysVisible keeps the filter on the list.
func (f *TrashedFilter) AlwaysVisible() *TrashedFilter { f.alwaysOn = true; return f }

// Promoted shows the filter as a button of its own beside the list's search,
// as a select filter's Promoted does.
func (f *TrashedFilter) Promoted() *TrashedFilter { f.promoted = true; return f }

// VisibleFor shows the filter only to the users whom ability allows, as a
// ternary filter's VisibleFor does.
func (f *TrashedFilter) VisibleFor[U any, A ~func() auth.Ability[U]](ability A) *TrashedFilter {
	f.visibleFor = bind.AbilityOf(ability)

	return f
}

func (f *TrashedFilter) bind(*bind.Probe) (schema.Filter, bind.Filter, error) {
	trashed := schema.TrashedFilter{FilterBase: f.base(f.name, cmp.Or(f.label, bind.Field{Column: f.name}.Label()))}
	shown, err := schema.FilterOf(schema.BuiltinFilter{TrashedFilter: &trashed})
	constrain := func(_ context.Context, value schema.FilterValue) ([]bind.Constraint, error) {
		if _, ok := choice(value); !ok {
			return nil, nil
		}
		// The resource applies the choice before searches and counts.
		return []bind.Constraint{{Op: bind.ConstraintScope, Scope: func(_ context.Context, query rows.Rows) rows.Rows { return query }}}, nil
	}
	return shown, bind.Filter{Name: f.name, Constrain: constrain}, err
}
