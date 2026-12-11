// Package tests holds the test of the Go edition's page "Decide who may use a
// panel" (docs/go/users-and-access/panel-access.md).
package tests

//#region users-and-access/panel-access/7
import (
	"testing"

	"go.laravel.com/model"

	"shop/models"
	"shop/tests"
)

func TestTheWholeTeamOpensThePanel(t *testing.T) {
	client := tests.New(t)
	staff, err := model.Query[models.User]().WhereEq("role", models.RoleStaff).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	client.ActingAs(&staff).Get("/admin/products").AssertOK()
	client.Get("/admin/products").AssertRedirect("/admin/login")
}

//#endregion users-and-access/panel-access/7
