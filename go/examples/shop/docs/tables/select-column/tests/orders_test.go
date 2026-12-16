// Package tests checks the status choice for "SelectColumn".
package tests

//#region tables/select-column/10
import (
	"testing"

	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestStaffMoveAnOrderToProcessing(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withStatusColumn))
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order)
	browser := client.ActingAs(&staff).Client.From("/admin/orders")
	record := "/admin/orders/" + order.Number
	saved := halogentest.UpdateColumn(browser, record, "status", models.OrderStatusProcessing, nil)
	halogentest.AssertNotified(t, saved, schema.StatusSuccess, "Order saved")
	halogentest.UpdateColumn(browser, record, "status", "lost", nil).AssertUnprocessable().AssertInvalid("status")
	stored := client.Find[models.Order](order.ID)
	if stored.Status != models.OrderStatusProcessing {
		t.Fatalf("status is %s", stored.Status)
	}
}

//#endregion tables/select-column/10
