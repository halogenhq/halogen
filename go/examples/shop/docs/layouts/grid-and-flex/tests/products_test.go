// Package tests holds the test of the Go edition's page "Grid, Flex and
// container sizes" (docs/go/layouts/grid-and-flex.md).
package tests

//#region layouts/grid-and-flex/5
import (
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"shop/models"
	"shop/tests"
)

func TestTheProductFormOpens(t *testing.T) {
	client := tests.New(t)
	admin, err := model.Query[models.User]().WhereEq("role", models.RoleAdmin).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	page := client.ActingAs(&admin).Get("/admin/products/create").AssertOK()
	halogentest.ReadFormPage(t, page).
		AssertFormFieldExists("price").
		AssertFormFieldExists("sku").
		AssertFormFieldExists("stock")
}

//#endregion layouts/grid-and-flex/5
