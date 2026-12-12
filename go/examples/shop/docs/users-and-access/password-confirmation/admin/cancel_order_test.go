package admin

import (
	"net/http"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestCancellationWaitsForConfirmationAndExpires(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		orders := admin.Orders().RecordActions(action.NewRecordAction(CancelOrder{}))
		panel := Panel().DatabaseNotifications(admin.Notifications).
			Resources(orders, admin.Customers(), admin.OrderItems(), admin.Products(), admin.Categories(), admin.Tags())
		options.Packages = []laravel.Package{react.New(), admin.Notifications, panel}
	})).Freeze()
	order := client.Create(factories.Order)
	manager := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	const list = "/admin/orders"
	record := list + "/" + order.Number
	halogentest.CallAction(client.ActingAs(&staff).Client, record, "cancel-order", nil).AssertForbidden()
	browser := client.ActingAs(&manager).Client.WithoutRedirects()
	halogentest.CallAction(browser, record, "cancel-order", nil).AssertStatus(http.StatusLocked)
	browser.From(list).WithHeader("X-Inertia", "true").
		PostJSON(record+"/actions/cancel-order", map[string]any{}).AssertRedirect("/admin/confirm-password")
	halogentest.ConfirmPassword(browser, "/admin", "password").
		AssertRedirect(list + "?action=cancel-order&record=" + order.Number)
	saved, err := model.Find[models.Order](client.Context(), order.ID)
	if err != nil || saved.Status != order.Status {
		t.Fatalf("confirmation changed order %s to %s, error %v", order.Number, saved.Status, err)
	}
	halogentest.CallAction(browser.From(list), record, "cancel-order", nil).AssertFound()
	saved, err = model.Find[models.Order](client.Context(), order.ID)
	if err != nil || saved.Status != models.OrderStatusCancelled {
		t.Fatalf("expected cancellation, got %s, error %v", saved.Status, err)
	}
	client.TravelTo(client.Now().Add(15 * time.Minute))
	other := client.Create(factories.Order)
	halogentest.CallAction(browser, list+"/"+other.Number, "cancel-order", nil).AssertStatus(http.StatusLocked)
}
