package samples

import (
	"net/url"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/database/factories"
	wizard "shop/docs/forms/sections/wizard/admin"
	"shop/policies"
)

func TestTheOrdersWizardBoots(t *testing.T) {
	serve(t, plainOrders().Form(wizard.OrderForm), admin.Customers(), admin.OrderItems(), admin.Products(), admin.Categories(), admin.Tags())
}

func TestTheCustomerStepSuggestsWhereTheOrderShips(t *testing.T) {
	client := client(t, admin.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).
		DatabaseNotifications(admin.Notifications).
		Resources(plainOrders().Form(wizard.ShippingForm), admin.Customers()))
	staff := client.Create(factories.User.State(factories.Staff))
	customer := client.Create(factories.Customer)
	browser := client.ActingAs(&staff)

	step := browser.WithPrecognition().
		WithHeader("Precognition-Validate-Only", "customer_id").
		PostJSON("/admin/orders", map[string]any{"customer_id": customer.ID}).
		AssertSuccessfulPrecognition()
	state, err := url.PathUnescape(step.Header.Get("Halogen-Form-State"))
	if err != nil {
		t.Fatal(err)
	}
	if want := `{"state":{"shipping_country":"` + customer.Country + `"}}`; state != want {
		t.Errorf("the step sends %s, not %s", state, want)
	}
}
