package samples

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/mail"
	"go.laravel.com/mailtest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/database/factories"
	extra "shop/docs/forms/field-basics/extra-inputs/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestAnExtraInputReachesTheHooksAndNoColumn(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := admin.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).DatabaseNotifications(admin.Notifications).
			Resources(extra.Orders(), extra.Customers(), admin.OrderItems(), admin.Products(), admin.Categories(), admin.Tags())
		options.Packages = []laravel.Package{panel}
	}))
	staff := client.Create(factories.User.State(factories.Staff))
	browser := client.ActingAs(&staff).Client.WithoutRedirects()
	customer := client.Create(factories.Customer)
	messages := mailtest.New(client)

	order := func(number string, confirm bool) map[string]any {
		return map[string]any{
			"number":            number,
			"customer_id":       customer.ID,
			"total":             "42.50",
			"shipping_country":  "France",
			"placed_at":         "2026-12-15T10:30:00Z",
			"send_confirmation": confirm,
		}
	}
	orders := halogentest.ResourceAt("/admin/orders")
	orders.Store(t, browser.From("/admin/orders/create"), order("EX-1001", false)).AssertRedirect("/admin/orders/EX-1001/edit")
	messages.AssertQueuedTimes[mail.Message](0)
	orders.Store(t, browser.From("/admin/orders/create"), order("EX-1002", true)).AssertRedirect("/admin/orders/EX-1002/edit")
	messages.AssertQueuedTimes[mail.Message](1)
	messages.AssertQueued(func(message mail.Message, email mail.QueuedEmail) bool {
		return email.HasTo(customer.Email) && message.Subject == "Your order #EX-1002"
	})

	customers := halogentest.ResourceAt("/admin/customers")
	person := map[string]any{"name": "Lina Ortiz", "email": "lina@example.com", "email_confirmation": "lina@example.org", "country": "Spain"}
	customers.Store(t, browser.From("/admin/customers/create"), person).AssertUnprocessable().AssertInvalid("email")
	person["email_confirmation"] = "lina@example.com"
	customers.Store(t, browser.From("/admin/customers/create"), person).AssertFound()
	if _, err := model.Query[models.Customer]().WhereEq("email", "lina@example.com").First(client.Context()); err != nil {
		t.Fatalf("the customer isn't saved: %v", err)
	}
}
