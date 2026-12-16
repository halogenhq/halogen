// Package tests holds the test of the Go edition's page "TextInputColumn"
// (docs/go/tables/text-input-column.md).
package tests

//#region tables/text-input-column/10
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestAStockCountIsNeverNegative(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	product := client.Create(factories.Product, func(p *models.Product) { p.Stock = 12 })

	browser := client.ActingAs(&admin).Client.From("/admin/products")
	halogentest.UpdateColumn(browser, "/admin/products/"+product.Slug, "stock", -3, nil).
		AssertUnprocessable().
		AssertInvalid("stock")
	if stored := client.Find[models.Product](product.ID); stored.Stock != 12 {
		t.Errorf("the stock is %d, not 12", stored.Stock)
	}
}

//#endregion tables/text-input-column/10
