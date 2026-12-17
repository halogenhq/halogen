package tests

//#region resources/lenses/2
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
)

func TestTheLowStockLensListsTheProductsToRestock(t *testing.T) {
	client := New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	stocked := func(units int) func(*models.Product) {
		return func(p *models.Product) { p.Status, p.Stock = models.ProductStatusActive, units }
	}
	low := client.Create(factories.Product, stocked(9))
	enough := client.Create(factories.Product, stocked(10))

	lens := client.ActingAs(&staff).Get("/admin/products/lenses/low-stock").AssertOK()

	halogentest.ReadList(t, lens).
		AssertCanSeeTableRecords(low.Slug).
		AssertCanNotSeeTableRecords(enough.Slug)
}

//#endregion resources/lenses/2
