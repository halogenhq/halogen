// Package tests holds the forms/radio examples for Go Shop.
package tests

//#region forms/radio/12
import (
	"testing"
	"time"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestShippingMethod(t *testing.T) {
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
	input["shipping_method"] = "drone"
	orders.Update(t, browser, order.Number, input).AssertUnprocessable().AssertInvalid("shipping_method")
	input["shipping_method"] = "express"
	orders.Update(t, browser, order.Number, input).AssertRedirectContains("/edit")
	saved, err := model.Find[models.Order](client.Context(), order.ID)
	if err != nil {
		t.Fatal(err)
	}
	if saved.ShippingMethod != models.ShippingMethodExpress {
		t.Error("the order didn't keep the selected shipping method")
	}
}

//#endregion forms/radio/12
