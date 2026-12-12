package parity

import (
	"testing"
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func init() { declarations["resources/soft-deletes"] = softDeletes }

func softDeletes(t testing.TB) []any {
	columns := func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title)).Filters(table.NewTrashedFilter()).FiltersLayout(schema.FiltersLayoutAboveContent)
	}
	trash := func(r *halogen.Resource[post, staff]) *halogen.Resource[post, staff] {
		policy := allowAll[post]()
		policy.Restore, policy.ForceDelete = policy.Update, policy.Delete
		return r.Policy(policy).SoftDeletes(func(p *post) **time.Time { return &p.DeletedAt })
	}
	return []any{
		clicking(placedCase(t, "the trash's filter, the restore in the row, and a delete without confirmation beside the delete for good", columns, func(r *halogen.Resource[post, staff]) *halogen.Resource[post, staff] {
			return trash(r).RecordActions(action.NewDeleteAction(), action.NewRestoreAction(), action.NewForceDeleteAction()).ToolbarActions()
		}, firstPost(t), role("combobox", "Trashed"), roleNamed("button", "actions.restore"), roleNamed("menuitem", "actions.delete"), roleNamed("menuitem", "actions.force_delete")), roleNamed("button", "table.actions.open")),
		clicking(placedCase(t, "the selected records' delete, restore and delete for good", columns, func(r *halogen.Resource[post, staff]) *halogen.Resource[post, staff] {
			return trash(r).RecordActions().ToolbarActions(action.NewDeleteBulkAction(), action.NewRestoreBulkAction(), action.NewForceDeleteBulkAction())
		}, firstPost(t), roleNamed("button", "table.selection.delete"), roleNamed("button", "table.selection.restore"), roleNamed("button", "table.selection.force_delete")), roleNamed("checkbox", "table.selection.select_row")),
	}
}
