// Package tests holds the tests of the Go edition's page "Table widgets"
// (docs/go/widgets/table-widgets.md), and boots its widgets on the home of
// Shop's panel.
package tests

//#region widgets/table-widgets/8
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestThePaidOrdersWaitToBePacked(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	paid := client.Create(factories.Order, func(o *models.Order) { o.Status = models.OrderStatusProcessing })
	pending := client.Create(factories.Order)

	response := client.ActingAs(&staff).Get("/admin/orders?tab=processing&search=" + paid.Number)

	halogentest.ReadList(t, response).AssertCanSeeTableRecords(paid.Number)

	response = client.ActingAs(&staff).Get("/admin/orders?tab=processing&search=" + pending.Number)

	halogentest.ReadList(t, response).AssertCanNotSeeTableRecords(pending.Number)
}

//#endregion widgets/table-widgets/8
