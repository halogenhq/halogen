package parity

import (
	"testing"
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func init() { declarations["v1/soft-deletes.json"] = softDeletes }

func softDeletes(t testing.TB) []halogentest.Parts {
	columns := func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title)).Filters(table.NewTrashedFilter()).FiltersLayout(schema.FiltersLayoutAboveContent)
	}
	trash := func(r *halogen.Resource[post, staff]) *halogen.Resource[post, staff] {
		policy := allowAll[post]()
		policy.Restore, policy.ForceDelete = policy.Update, policy.Delete
		return r.Policy(policy).SoftDeletes(func(p *post) **time.Time { return &p.DeletedAt })
	}
	return []halogentest.Parts{
		{Resource: new(placedOf(t, columns, func(r *halogen.Resource[post, staff]) *halogen.Resource[post, staff] {
			return trash(r).RecordActions(action.NewDeleteAction(), action.NewRestoreAction(), action.NewForceDeleteAction()).ToolbarActions()
		}))},
		{Resource: new(placedOf(t, columns, func(r *halogen.Resource[post, staff]) *halogen.Resource[post, staff] {
			return trash(r).RecordActions().ToolbarActions(action.NewDeleteBulkAction(), action.NewRestoreBulkAction(), action.NewForceDeleteBulkAction())
		}))},
	}
}
