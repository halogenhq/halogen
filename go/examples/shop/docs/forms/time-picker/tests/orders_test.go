// Package tests holds the forms/time-picker examples for Go Shop.
package tests

//#region forms/time-picker/8
import (
	"testing"
	"time"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestDeliveryWindow(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order)
	orders := halogentest.ResourceAt("/admin/orders")
	browser := client.ActingAs(&staff).Client
	input := map[string]any{
		"number":           order.Number,
		"customer_id":      order.CustomerID,
		"total":            order.Total.String(),
		"shipping_country": order.ShippingCountry,
		"placed_at":        order.PlacedAt.UTC().Format(time.RFC3339),
	}
	input["deliver_after"] = "22:00:00"
	orders.Update(t, browser, order.Number, input).AssertUnprocessable().AssertInvalid("deliver_after")
	input["deliver_after"] = "18:15:00"
	orders.Update(t, browser, order.Number, input).AssertUnprocessable().AssertInvalid("deliver_after")
	input["deliver_after"] = "18:30:00"
	orders.Update(t, browser, order.Number, input).AssertRedirectContains("/edit")
	saved, err := model.Find[models.Order](client.Context(), order.ID)
	if err != nil {
		t.Fatal(err)
	}
	if saved.DeliverAfter == nil || *saved.DeliverAfter != "18:30:00" {
		t.Error("expected delivery at 18:30")
	}
}

//#endregion forms/time-picker/8
