package posts

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func TestAViewersForcedRunOnTheReadOnlyListIsForbidden(t *testing.T) {
	client := tests.New(t)
	viewer := tests.As(t, client, models.RoleViewer)
	halogentest.CallBulkAction(viewer, "/admin/forge/posts", "delete", []any{"2"}, nil).AssertForbidden()
	// The export is the toolbar's, which a read-only list doesn't offer.
	halogentest.Export(viewer, "/admin/forge/posts", halogentest.ExportChoice{Columns: []string{"title"}}).AssertForbidden()
}
