// Package tests holds the tests for docs/users-and-access/index.md.
package tests

//#region users-and-access/index/panel-access-7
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

//#endregion users-and-access/index/panel-access-7
