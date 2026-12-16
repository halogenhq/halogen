package samples

import (
	"net/url"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/docs/layouts/wizard/admin"
)

func TestTheCustomerStepSuggestsWhereTheOrderShips(t *testing.T) {
	client := serve(t, admin.Orders())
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
	halogentest.AssertResourceBoots(t, admin.Orders())
}
