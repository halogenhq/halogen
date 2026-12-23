package table

import (
	"cmp"
	"context"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/schema"
)

// TrashedFilter chooses whether the list includes or isolates deleted records.
type TrashedFilter struct{ filter }

// NewTrashedFilter returns the filter of a soft-deleting resource's trash.
func NewTrashedFilter() *TrashedFilter { return &TrashedFilter{filter{name: "trashed"}} }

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

func (f *TrashedFilter) bind(*bind.Probe) (schema.Filter, bind.Filter, error) {
	trashed := schema.TrashedFilter{FilterBase: f.base(f.name, cmp.Or(f.label, bind.Field{Column: f.name}.Label()))}
	shown, err := schema.FilterOf(schema.BuiltinFilter{TrashedFilter: &trashed})
	// The resource applies the choice before searches and counts.
	return shown, bind.Filter{Name: f.name, Constrain: func(context.Context, schema.FilterValue) ([]bind.Constraint, error) { return nil, nil }}, err
}
