// Package tests checks the switch in "ToggleColumn".
package tests

//#region tables/toggle-column/7
import (
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestAnAdminFeaturesAProduct(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	product := client.Create(factories.Product, func(p *models.Product) { p.Name = "Cedar reading lamp" })
	const list = "/admin/products"
	record := list + "/" + product.Slug
	browser := client.ActingAs(&admin).Client
	page := browser.Get(list + "?search=Cedar").AssertOK()
	halogentest.AssertCanSeeTableRecords(t, page, product.Slug)
	halogentest.AssertTableColumnExists(t, page, "featured")
	saved := halogentest.UpdateColumn(browser.From(list), record, "featured", true, nil)
	halogentest.AssertNotified(t, saved, schema.StatusSuccess, "Product saved")
	halogentest.UpdateColumn(client.ActingAs(&staff).Client, record, "featured", false, nil).AssertForbidden()
	stored, err := model.Query[models.Product]().WhereEq("id", product.ID).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	if !stored.Featured {
		t.Error("the product should still be featured")
	}
}

//#endregion tables/toggle-column/7
