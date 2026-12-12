// Package tests holds the examples for "Test tables".
package tests

//#region testing/tables/1
import (
	"fmt"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestStaffFindActiveHeadphones(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	shelf := client.Create(factories.Category)
	product := factories.Product.For("category", shelf)
	active := func(name string) func(*models.Product) {
		return func(p *models.Product) {
			p.Name, p.Status = name, models.ProductStatusActive
		}
	}
	aria := client.Create(product, active("Aria headphones"))
	solo := client.Create(product, active("Solo headphones"))
	draft := client.Create(product, func(p *models.Product) { p.Name = "Echo headphones" })
	cable := client.Create(product, active("Studio cable"))

	url := fmt.Sprintf("/admin/products?search=headphones&sort=-name&filter[status]=active&filter[category]=%d", shelf.ID)
	page := client.ActingAs(&staff).Get(url).AssertOK()
	halogentest.AssertTableFilterExists(t, page, "status")
	halogentest.AssertCountTableRecords(t, page, 2)
	halogentest.AssertCanSeeTableRecords(t, page, aria.Slug, solo.Slug)
	halogentest.AssertCanNotSeeTableRecords(t, page, draft.Slug, cable.Slug)
	page.AssertProp("records.data.0.name", solo.Name)
}

//#endregion testing/tables/1
