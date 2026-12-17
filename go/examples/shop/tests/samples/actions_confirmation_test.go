package samples

import (
	"net/http"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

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
		orders := ownActions(admin.Orders().RecordActions(action.NewRecordAction(confirmation.ReviewOrder{}), action.NewRecordAction(confirmation.RefundOrder{})))
		products := admin.Products().RecordActions(action.NewRecordAction(confirmation.Restock{}))
		panel := admin.ContentLocales(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).DatabaseNotifications(admin.Notifications).
			Resources(orders, admin.Customers(), admin.OrderItems(), products, admin.Categories(), admin.Tags())
		options.Packages = []laravel.Package{panel}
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
	halogentest.ConfirmPassword(browser, "/admin", "password").AssertRedirect(list + "?action=refund-order&record=" + order.Number)
	halogentest.CallAction(browser.From(list), record, "refund-order", nil).AssertFound()
	saved := client.Find[models.Order](order.ID)
	if saved.Status != models.OrderStatusCancelled {
		t.Fatalf("status %s", saved.Status)
	}
}
