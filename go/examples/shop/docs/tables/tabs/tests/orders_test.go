// Package tests holds the test of the Go edition's page "Add tabs to a list"
// (docs/go/tables/tabs.md).
package tests

//#region tables/tabs/5
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestThePendingTabHoldsPendingOrders(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	pending := client.Create(factories.Order, func(o *models.Order) { o.Status = models.OrderStatusPending })
	shipped := client.Create(factories.Order, func(o *models.Order) { o.Status = models.OrderStatusShipped })

	response := client.ActingAs(&staff).Get("/admin/orders?tab=pending&search=" + pending.Number)

	halogentest.ReadList(t, response).AssertCanSeeTableRecords(pending.Number)

	response = client.ActingAs(&staff).Get("/admin/orders?tab=pending&search=" + shipped.Number)

	halogentest.ReadList(t, response).AssertCanNotSeeTableRecords(shipped.Number)
}

//#endregion tables/tabs/5
