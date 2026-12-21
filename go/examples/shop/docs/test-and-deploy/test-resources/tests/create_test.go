package tests

//#region test-and-deploy/test-resources/8
import (
	"fmt"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestAnOrderStartsWithTheChosenCustomer(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	customer := client.Create(factories.Customer)
	url := fmt.Sprintf("/admin/orders/create?fill[customer_id]=%d", customer.ID)
	page := halogentest.ReadFormPage(t, client.ActingAs(&staff).Get(url).AssertOK())
	if value := page.Field("customer_id")["default"]; value != float64(customer.ID) {
		t.Fatalf("expected customer %d, got %v", customer.ID, value)
	}
}

//#endregion test-and-deploy/test-resources/8
