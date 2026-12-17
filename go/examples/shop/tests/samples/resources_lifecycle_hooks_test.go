package samples

import (
	"strconv"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/factory"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/admin"
	"shop/database/factories"
	hooks "shop/docs/resources/lifecycle-hooks/admin"
	filled "shop/docs/resources/lifecycle-hooks/filled"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestTheHooksKeepACustomerAndDateAShipment(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := admin.ContentLocales(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).DatabaseNotifications(admin.Notifications).
			Resources(hooks.Orders(), hooks.Customers(), admin.OrderItems(), hooks.Products(), admin.Categories(), admin.Tags())
		options.Packages = []laravel.Package{panel}
	}))
	manager := client.Create(factories.User)
	browser := client.ActingAs(&manager).Client.WithoutRedirects()

	pending := client.Create(factories.Order)
	customer := client.Find[models.Customer](pending.CustomerID)
	refused := halogentest.CallAction(client.ActingAs(&manager).Client.From("/admin/customers"), "/admin/customers/"+strconv.FormatInt(customer.ID, 10), "delete", nil)
	halogentest.AssertNotified(t, refused, schema.StatusDanger, customer.Name+" has 1 orders to ship. Ship or cancel them first.")
	client.AssertDatabaseHas("customers", map[string]any{"id": customer.ID})

	edit := "/admin/orders/" + pending.Number + "/edit"
	page := browser.From(edit).Get(edit).AssertOK()
	input := halogentest.ReadFormPage(t, page).Submitted()
	input["status"], input["shipped_at"] = models.OrderStatusShipped, nil
	halogentest.ResourceAt("/admin/orders").SubmittedFrom(t, page).Update(t, browser.From(edit), pending.Number, input).AssertValid()
	if shipped := client.Find[models.Order](pending.ID); shipped.ShippedAt == nil {
		t.Error("a shipment without a time isn't dated")
	}
}

func TestAnOrderThatLeftWithoutATimeShowsItsPlacement(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := admin.ContentLocales(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).DatabaseNotifications(admin.Notifications).
			Resources(filled.Orders(), admin.Customers(), admin.OrderItems(), admin.Products(), admin.Categories(), admin.Tags())
		options.Packages = []laravel.Package{panel}
	}))
	manager := client.Create(factories.User)
	shipped := client.Create(factories.Order.State(func(_ *factory.Faker, order *models.Order) {
		order.Status = models.OrderStatusShipped
	}))

	page := halogentest.ReadFormPage(t, client.ActingAs(&manager).Get("/admin/orders/"+shipped.Number+"/edit"))
	if page.Submitted()["shipped_at"] == nil {
		t.Error("the edit page starts the shipment time empty")
	}
	if stored := client.Find[models.Order](shipped.ID); stored.ShippedAt != nil {
		t.Error("filling the form wrote the shipment time")
	}
}
