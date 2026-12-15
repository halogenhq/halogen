package posts

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func TestAViewerReadsTheListWithoutItsActions(t *testing.T) {
	client := tests.New(t)

	tests.As(t, client, models.RoleViewer).Get("/admin/forge/posts").AssertOK().
		AssertProp("resource.table.readOnly", true).
		AssertProp("resource.table.recordActions", []any{}).
		AssertProp("resource.table.toolbarActions", []any{}).
		AssertPropMissing("resource.table.emptyStateActions").
		AssertProp("recordActions", nil).
		AssertProp("bulkActions", nil)

	tests.As(t, client, models.RoleEditor).Get("/admin/forge/posts").AssertOK().
		AssertPropMissing("resource.table.readOnly").
		AssertProp("resource.table.emptyStateActions", []any{"sync-partner-feed"})
}

func TestAViewersForcedRunOnTheReadOnlyListIsForbidden(t *testing.T) {
	client := tests.New(t)
	viewer := tests.As(t, client, models.RoleViewer)
	halogentest.CallBulkAction(viewer, "/admin/forge/posts", "delete", []any{"2"}, nil).AssertForbidden()
	// The export is the toolbar's, which a read-only list doesn't offer.
	halogentest.Export(viewer, "/admin/forge/posts", halogentest.ExportChoice{Columns: []string{"title"}}).AssertForbidden()
}
