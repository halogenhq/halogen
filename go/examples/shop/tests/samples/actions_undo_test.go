package samples

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/admin"
	"shop/database/factories"
	undoable "shop/docs/actions/undo/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func orderShop(t *testing.T) *laraveltest.Client {
	orders := admin.Orders().
		RecordActions(action.NewRecordAction(undoable.CancelOrder{}), action.NewRecordAction(undoable.ReopenOrder{})).
		ToolbarActions(action.NewBulkAction(undoable.MarkSelectedAsShipped{}))
	panel := halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).
		DatabaseTransactions().DatabaseNotifications(admin.Notifications).
		Resources(orders, admin.Customers(), admin.OrderItems(), admin.Products(), admin.Categories(), admin.Tags())
	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{react.New(), admin.Notifications, panel}
	}))
}

func TestUndoRestoresTheShipmentOnce(t *testing.T) {
	client := orderShop(t)
	user := client.Create(factories.User)
	order := client.Create(factories.Order)
	delivered := client.Create(factories.Order, func(o *models.Order) { o.Status = models.OrderStatusDelivered })
	const list = "/admin/orders"
	browser := client.ActingAs(&user).Client.From(list)
	shipped := halogentest.CallBulkAction(browser, list, "mark-selected-as-shipped", []string{order.Number, delivered.Number}, nil)
	client.AssertDatabaseHas("orders", db.Values{"id": order.ID, "status": "shipped"})
	undo := halogentest.UndoURL(t, shipped)
	restored := browser.PostJSON(undo, map[string]any{})
	halogentest.AssertNotified(t, restored, schema.StatusSuccess, "Undone.")
	client.AssertDatabaseHas("orders", db.Values{"id": order.ID, "status": "pending", "shipped_at": nil})
	client.AssertDatabaseHas("orders", db.Values{"id": delivered.ID, "status": "delivered"})
	browser.PostJSON(undo, map[string]any{}).AssertNotFound()
}

func TestReopeningReservesTheStockAgain(t *testing.T) {
	client := orderShop(t)
	user := client.Create(factories.User)
	item := client.Create(factories.OrderItem)
	order, err := model.Find[models.Order](client.Context(), item.OrderID)
	if err != nil {
		t.Fatal(err)
	}
	browser := client.ActingAs(&user).Client.From("/admin/orders")
	cancelled := halogentest.CallAction(browser, "/admin/orders/"+order.Number, "cancel-order", nil)
	client.AssertDatabaseHas("products", db.Values{"id": item.ProductID, "stock": item.Quantity})
	client.AssertDatabaseHas("orders", db.Values{"id": item.OrderID, "status": "cancelled"})
	reopen := halogentest.ToastActionURL(t, cancelled, "reopen-order")
	halogentest.AssertNotified(t, browser.PostJSON(reopen, map[string]any{}), schema.StatusSuccess, "Order reopened.")
	client.AssertDatabaseHas("products", db.Values{"id": item.ProductID, "stock": 0})
	client.AssertDatabaseHas("orders", db.Values{"id": item.OrderID, "status": "pending"})
	browser.PostJSON(reopen, map[string]any{}).AssertForbidden()
}
