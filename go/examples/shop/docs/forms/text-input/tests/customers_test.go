// Package tests holds the test of the Go edition's page "TextInput"
// (docs/go/forms/text-input.md).
package tests

//#region forms/text-input/36
import (
	"net/url"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"shop/models"
	"shop/tests"
)

func TestANameIsSavedWithoutItsSpaces(t *testing.T) {
	client := tests.New(t)
	staff, err := model.Query[models.User]().WhereEq("role", models.RoleStaff).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	client.ActingAs(&staff).
		From("/admin/customers/create").
		Post("/admin/customers", url.Values{
			"name":    {"  Ada Lovelace  "},
			"email":   {"ada@example.com"},
			"country": {"United Kingdom"},
		}).
		AssertRedirectContains("/edit")
	client.AssertDatabaseHas("customers", db.Values{"name": "Ada Lovelace"})
}

//#endregion forms/text-input/36
