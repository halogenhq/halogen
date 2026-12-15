// Package tests checks access for "Edit records in the table".
package tests

//#region tables/editable-cells/5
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
	product := client.Create(factories.Product, func(p *models.Product) { p.Name = "Linen armchair" })
	browser := client.ActingAs(&staff).Client
	page := browser.Get("/admin/products?search=Linen").AssertOK()
	halogentest.ReadList(t, page).AssertCanSeeTableRecords(product.Slug)
	halogentest.UpdateColumn(browser, "/admin/products/"+product.Slug, "featured", true, nil).AssertForbidden()
	stored, err := model.Find[models.Product](client.Context(), product.ID)
	if err != nil {
		t.Fatal(err)
	}
	if stored.Featured {
		t.Fatal("staff changed the home page")
	}
}

//#endregion tables/editable-cells/5
