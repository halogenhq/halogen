// Package tests checks the order totals in the TextColumn guide.
package tests

//#region tables/text-column/34
import (
	"testing"

	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestOrdersExposeTheirTotal(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order, func(o *models.Order) {
		o.Total = numeric.MustParse("49.95")
	})
	page := client.ActingAs(&staff).Get("/admin/orders?search=" + order.Number).AssertOK()
	halogentest.AssertTableColumnExists(t, page, "total")
	halogentest.AssertCanSeeTableRecords(t, page, order.Number)
	page.AssertProp("records.data.0.total", "49.95")
}

//#endregion tables/text-column/34
