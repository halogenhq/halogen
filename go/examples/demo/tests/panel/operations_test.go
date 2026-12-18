package panel

import (
	"testing"

	"demo/models"
	"demo/tests"
)

// The module's own tests cover the cards, the lists and the actions.
func TestTheEditorsAndTheAdminsSeeTheQueuedWorkAndTheViewersDont(t *testing.T) {
	client := tests.New(t)
	for _, page := range []string{"queues", "failed-jobs", "batches", "workflow-runs", "schedule"} {
		url := "/admin/forge/operations/" + page
		for _, role := range []models.Role{models.RoleAdmin, models.RoleEditor} {
			tests.As(t, client, role).Get(url).AssertOK()
		}
		for _, role := range []models.Role{models.RoleAuthor, models.RoleViewer} {
			tests.As(t, client, role).Get(url).AssertForbidden()
		}
	}
}
