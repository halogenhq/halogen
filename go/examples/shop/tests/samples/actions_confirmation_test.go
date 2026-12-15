package samples

import (
	"net/http"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/database/factories"
	confirmation "shop/docs/actions/confirmation/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestRefundRequiresAnAdminAndRecentConfirmation(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		orders := admin.Orders().RecordActions(action.NewRecordAction(confirmation.ReviewOrder{}), action.NewRecordAction(confirmation.RefundOrder{}))
		products := admin.Products().RecordActions(action.NewRecordAction(confirmation.Restock{}))
		panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).DatabaseNotifications(admin.Notifications).
			Resources(orders, admin.Customers(), admin.OrderItems(), products, admin.Categories(), admin.Tags())
		options.Packages = []laravel.Package{react.New(), admin.Notifications, panel}
	}))
	staff := client.Create(factories.User.State(factories.Staff))
	manager := client.Create(factories.User)
	order := client.Create(factories.Order)
	const list = "/admin/orders"
	record := list + "/" + order.Number
	reader := client.ActingAs(&staff).Client
	halogentest.CallAction(reader, record, "refund-order", nil).AssertForbidden()
	page := reader.Get("/admin/products?search=Aria").AssertOK()
	halogentest.ReadList(t, page).AssertRecordActionDisabled("aria-wireless-headphones", "restock", "Only an admin changes the catalog.")
	browser := client.ActingAs(&manager).Client.WithoutRedirects()
	modal := halogentest.ActionModal(t, browser, list, "cancel-order", order.Number)
	if modal.Content == nil {
		t.Fatal("the cancellation must show order details")
	}
	halogentest.CallAction(browser.From(list), record, "refund-order", nil).AssertStatus(http.StatusLocked)
	halogentest.ConfirmPassword(browser, "/admin", "password").AssertRedirect("/admin")
	halogentest.CallAction(browser.From(list), record, "refund-order", nil).AssertFound()
	saved, err := model.Find[models.Order](client.Context(), order.ID)
	if err != nil || saved.Status != models.OrderStatusCancelled {
		t.Fatalf("status %s, error %v", saved.Status, err)
	}
}
