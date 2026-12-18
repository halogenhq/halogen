package panel

import (
	"testing"

	"go.laravel.com/laraveltest"

	"demo/models"
	"demo/tests"
)

// The module's own tests cover the runs, the downloads and the cards.
func TestTheAdminsSeeTheBackupsAndTheRestOfTheStaffDont(t *testing.T) {
	client := tests.New(t, laraveltest.FakeDisk("backups"))
	tests.As(t, client, models.RoleAdmin).Get("/admin/forge/backups").AssertOK()
	for _, role := range []models.Role{models.RoleEditor, models.RoleViewer} {
		tests.As(t, client, role).Get("/admin/forge/backups").AssertForbidden()
	}
}
