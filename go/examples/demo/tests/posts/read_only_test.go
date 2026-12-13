package posts

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func TestAViewerReadsTheListWithoutItsActions(t *testing.T) {
	client := tests.New(t)
	actAs := halogentest.ActAsFirst[models.User](t, client.Context(), "role")

	actAs(client.Client.NewBrowser(), "viewer").Get("/admin/forge/posts").AssertOK().
		AssertProp("resource.table.readOnly", true).
		AssertProp("resource.table.recordActions", []any{}).
		AssertProp("resource.table.toolbarActions", []any{}).
		AssertPropMissing("resource.table.emptyStateActions").
		AssertProp("recordActions", nil).
		AssertProp("bulkActions", nil)

	actAs(client.Client.NewBrowser(), "editor").Get("/admin/forge/posts").AssertOK().
		AssertPropMissing("resource.table.readOnly").
		AssertProp("resource.table.emptyStateActions", []any{"sync-partner-feed"})
}

func TestAViewersForcedRunOnTheReadOnlyListIsForbidden(t *testing.T) {
	client := tests.New(t)
	viewer := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "viewer")
	halogentest.CallBulkAction(viewer, "/admin/forge/posts", "delete", []string{"2"}, nil).AssertForbidden()
	// The export is the toolbar's, which a read-only list doesn't offer.
	halogentest.Export(viewer, "/admin/forge/posts", halogentest.ExportChoice{Columns: []string{"title"}}).AssertForbidden()
}
