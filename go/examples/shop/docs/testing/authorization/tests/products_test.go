// Package tests checks catalog access for "Test authorization".
package tests

//#region testing/authorization/1
import (
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestStaffReadTheCatalogWithoutChangingIt(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	product := client.Create(factories.Product, func(p *models.Product) { p.Name = "Cedar bedside lamp" })
	browser := client.ActingAs(&staff).Client
	const list = "/admin/products"
	record := list + "/" + product.Slug
	page := browser.Get(list+"?search=Cedar").AssertOK().AssertProp("canCreate", false)
	halogentest.AssertCanSeeTableRecords(t, page, product.Slug)
	halogentest.AssertRecordForbidden(t, page, schema.RecordAbilityUpdate, product.Slug)
	browser.Get(record + "/edit").AssertForbidden()
	response := browser.From(list).PatchJSON(record, map[string]any{"name": "Renamed"})
	halogentest.AssertNotified(t, response, schema.StatusDanger, "Only an admin changes the catalog.")
	stored, err := model.Find[models.Product](client.Context(), product.ID)
	if err != nil {
		t.Fatal(err)
	}
	if stored.Name != product.Name {
		t.Fatalf("name changed to %q", stored.Name)
	}
}

//#endregion testing/authorization/1
