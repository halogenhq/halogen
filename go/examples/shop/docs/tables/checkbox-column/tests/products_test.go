// Package tests checks the product list in "CheckboxColumn".
package tests

//#region tables/checkbox-column/5
import (
	"testing"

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
	stored := client.Find[models.Product](product.ID)
	if stored.Featured {
		t.Error("a denied write featured the product")
	}
}

//#endregion tables/checkbox-column/5
