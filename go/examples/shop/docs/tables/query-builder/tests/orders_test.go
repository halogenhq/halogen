// Package tests checks the order segment for "QueryBuilder".
package tests

//#region tables/query-builder/7
import (
	"testing"
	"time"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestOrdersWaitingForShipment(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	waiting := client.Create(factories.Order)
	shipped := client.Create(factories.Order, func(o *models.Order) {
		o.ShippedAt = new(time.Now())
		o.Status = models.OrderStatusShipped
	})
	const list = "/admin/orders?filter[builder][0][constraint]=shipped_at&filter[builder][0][operator]=is_filled.inverse"
	browser := client.ActingAs(&admin)
	open := browser.Get(list + "&search=" + waiting.Number).AssertOK()
	halogentest.ReadList(t, open).AssertCanSeeTableRecords(waiting.Number)
	sent := browser.Get(list + "&search=" + shipped.Number).AssertOK()
	halogentest.ReadList(t, sent).AssertCountTableRecords(0)
}

//#endregion tables/query-builder/7
