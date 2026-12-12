// Package tests checks the product list in "CheckboxColumn".
package tests

//#region tables/checkbox-column/5
import (
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestStaffCannotFeatureAProduct(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	product := client.Create(factories.Product)
	browser := client.ActingAs(&staff).Client
	halogentest.UpdateColumn(browser, "/admin/products/"+product.Slug, "featured", true, nil).AssertForbidden()
	stored, err := model.Query[models.Product]().WhereEq("id", product.ID).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	if stored.Featured {
		t.Error("a denied write featured the product")
	}
}

//#endregion tables/checkbox-column/5
