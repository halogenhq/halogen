// Package tests holds the forms/checkbox examples for Go Shop.
package tests

//#region forms/checkbox/5
import (
	"testing"
	"time"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestGiftWrap(t *testing.T) {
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
	input["gift_wrap"] = true
	orders.Update(t, browser, order.Number, input).AssertRedirectContains("/edit")
	saved := client.Find[models.Order](order.ID)
	if !saved.GiftWrap {
		t.Error("the order didn't keep the selected gift wrap")
	}
}

//#endregion forms/checkbox/5
