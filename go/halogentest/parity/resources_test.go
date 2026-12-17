package parity

import (
	"testing"
	"time"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/halogentest/conformance"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func init() { declarations["v1/soft-deletes.json"] = softDeletes }

func softDeletes(t testing.TB) []conformance.Parts {
	columns := func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title)).Filters(table.NewTrashedFilter()).FiltersLayout(schema.FiltersLayoutAboveContent)
	}
	trash := func(r *Resource[post]) *Resource[post] {
		policy := allowAll[post]()
		policy.Restore, policy.ForceDelete = policy.Update, policy.Delete
		return r.Policy(policy).SoftDeletes(func(p *post) **time.Time { return &p.DeletedAt })
	}
	return []conformance.Parts{
		{Resource: new(placedOf(t, columns, func(r *Resource[post]) *Resource[post] {
			return trash(r).RecordActions(action.NewDeleteAction(), action.NewRestoreAction(), action.NewForceDeleteAction()).ToolbarActions()
		}))},
		{Resource: new(placedOf(t, columns, func(r *Resource[post]) *Resource[post] {
			return trash(r).RecordActions().ToolbarActions(action.NewDeleteBulkAction(), action.NewRestoreBulkAction(), action.NewForceDeleteBulkAction())
		}))},
	}
}
