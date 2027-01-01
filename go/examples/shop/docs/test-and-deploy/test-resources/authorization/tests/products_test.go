// Package tests holds the examples for docs/testing/resources.md.
package tests

//#region test-and-deploy/test-resources/authorization-1
import (
	"testing"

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
	halogentest.ReadList(t, page).
		AssertCanSeeTableRecords(product.Slug).
		AssertRecordForbidden(schema.RecordAbilityUpdate, product.Slug)
	browser.Get(record + "/edit").AssertForbidden()
	response := browser.From(list).WithHeader("If-Match", "*").PatchJSON(record, map[string]any{"name": "Renamed"})
	halogentest.AssertNotified(t, response, schema.StatusDanger, "Only an admin changes the catalog.")
	stored := client.Find[models.Product](product.ID)
	if stored.Name != product.Name {
		t.Fatalf("name changed to %q", stored.Name)
	}
}

//#endregion test-and-deploy/test-resources/authorization-1
