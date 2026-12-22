// Package tests holds the test samples of the page "Editable Columns"
// (docs/tables/editable-columns.md).
package tests

//#region tables/editable-cells/5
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
	product := client.Create(factories.Product, func(p *models.Product) { p.Name = "Linen armchair" })
	browser := client.ActingAs(&staff).Client
	page := browser.Get("/admin/products?search=Linen").AssertOK()
	halogentest.ReadList(t, page).AssertCanSeeTableRecords(product.Slug)
	halogentest.UpdateColumn(browser, "/admin/products/"+product.Slug, "featured", true, nil).AssertForbidden()
	stored := client.Find[models.Product](product.ID)
	if stored.Featured {
		t.Fatal("staff changed the home page")
	}
}

//#endregion tables/editable-cells/5
