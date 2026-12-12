package admin

//#region forms/one-time-code-input/4
import (
	"context"
	"fmt"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/database/factories"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestPhoneCode(t *testing.T) {
	var received []string
	confirm := ConfirmPhone{Verify: func(_ context.Context, _ *models.Customer, code string) error {
		received = append(received, code)
		return nil
	}}
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		customers := Customers().RecordActions(action.NewRecordAction(confirm))
		panel := halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).
			DatabaseNotifications(Notifications).Resources(customers)
		options.Packages = []laravel.Package{react.New(), Notifications, panel}
	}))
	staff := client.Create(factories.User.State(factories.Staff))
	customer := client.Create(factories.Customer)
	record := fmt.Sprintf("/admin/customers/%d", customer.ID)
	browser := client.ActingAs(&staff).From("/admin/customers").Client
	for _, code := range []string{"", "12345", "12345x"} {
		halogentest.CallAction(browser, record, "confirm-phone", PhoneCode{Code: code}).
			AssertUnprocessable().AssertInvalid("code")
	}
	halogentest.CallAction(browser, record, "confirm-phone", PhoneCode{Code: "012345"}).
		AssertFlash("toasts.0.title", "Phone confirmed.")
	if len(received) != 1 || received[0] != "012345" {
		t.Fatalf("verifier received %q", received)
	}
}

//#endregion forms/one-time-code-input/4
