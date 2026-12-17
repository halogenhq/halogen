package admin

import (
	"testing"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/halogentest"

	"shop/admin"
)

func TestTheCancellationBoots(t *testing.T) {
	orders := admin.Orders().RecordActions(action.NewRecordAction(CancelOrder{}))
	halogentest.AssertPanelBoots(t, admin.ContentLocales(Panel()).DatabaseNotifications(admin.Notifications).
		Resources(orders, admin.Customers(), admin.OrderItems(), admin.Products(), admin.Categories(), admin.Tags()))
}
