// Package tests holds the forms/date-time-picker examples for Go Shop.
package tests

//#region forms/date-time-picker/13
import (
	"testing"
	"time"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestFutureOrder(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	customer := client.Create(factories.Customer)
	orders := halogentest.ResourceAt("/admin/orders")
	orders.Store(t, client.ActingAs(&staff).Client, map[string]any{
		"number":           "10500",
		"customer_id":      customer.ID,
		"total":            "120.00",
		"shipping_country": "Canada",
		"placed_at":        date.Now(client.Context()).UTC().Add(24 * time.Hour).Format(time.RFC3339),
	}).AssertUnprocessable().AssertInvalid("placed_at")
}

//#endregion forms/date-time-picker/13
