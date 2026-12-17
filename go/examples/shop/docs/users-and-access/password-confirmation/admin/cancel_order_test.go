package admin

import (
	"testing"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"

	"shop/admin"
	"shop/models"
)

func TestTheCancellationBoots(t *testing.T) {
	// Shop's AI access opens its own actions, which these replace.
	orders := admin.Orders().RecordActions(action.NewRecordAction(CancelOrder{})).
		AI(func(*models.Order) *ai.Access { return ai.NewReadAccess() })
	halogentest.AssertPanelBoots(t, admin.ContentLocales(Panel()).DatabaseNotifications(admin.Notifications).
		Resources(orders, admin.Customers(), admin.OrderItems(), admin.Products(), admin.Categories(), admin.Tags()))
}
