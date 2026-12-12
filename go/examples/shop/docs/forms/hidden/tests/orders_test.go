// Package tests holds the forms/hidden examples for Go Shop.
package tests

//#region forms/hidden/4
import (
	"testing"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestPhoneOrder(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	customer := client.Create(factories.Customer)
	orders := halogentest.ResourceAt("/admin/orders")
	admin := client.Create(factories.User)
	orders.Store(t, client.ActingAs(&staff).Client, map[string]any{
		"number":           "10500",
		"customer_id":      customer.ID,
		"total":            "120.00",
		"shipping_country": "Canada",
		"placed_at":        date.Now(client.Context()).UTC().Add(-time.Minute).Format(time.RFC3339),
		"user_id":          admin.ID,
	}).AssertRedirectContains("/edit")
	order, err := model.Query[models.Order]().WhereEq("number", "10500").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	if order.UserID == nil || *order.UserID != staff.ID {
		t.Error("the order should belong to the staff member who took it")
	}
}

//#endregion forms/hidden/4
