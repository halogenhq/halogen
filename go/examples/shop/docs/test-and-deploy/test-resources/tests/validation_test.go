package tests

//#region test-and-deploy/test-resources/5
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestACustomerNeedsAnEmail(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	browser := client.ActingAs(&staff).Client
	customers := halogentest.ResourceAt("/admin/customers")
	input := map[string]any{"name": "Mai Pham", "country": "Vietnam", "email": ""}
	customers.Store(t, browser, input).AssertUnprocessable().AssertInvalid("email")

	create := browser.Get("/admin/customers/create").AssertOK()
	rejected := customers.SubmittedFrom(t, create).Store(t, browser, input).
		AssertRedirectBackWithErrors("email")
	halogentest.ReadFormPage(t, rejected).AssertHasFormErrors("email")
	halogentest.AssertNotNotified(t, rejected)
}

//#endregion test-and-deploy/test-resources/5
