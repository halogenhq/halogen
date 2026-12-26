package tests

import (
	"context"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/database/factories"
	"shop/docs/tables/custom-data/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

//#region test-and-deploy/test-resources/tables-3

func TestTiedRatesKeepTheirOrderAcrossPages(t *testing.T) {
	price := numeric.MustParse("8.50")
	rates := []admin.ShippingRate{
		{Service: "Priority", Price: price, Days: 2},
		{Service: "Ground", Price: numeric.MustParse("4.00"), Days: 5},
		{Service: "Express", Price: price, Days: 1},
		{Service: "Courier", Price: price, Days: 1},
	}
	page := admin.ShippingRatesPage(func(_ context.Context, user *models.User) ([]admin.ShippingRate, error) {
		if user.Role != models.RoleStaff {
			t.Fatalf("unexpected role %v", user.Role)
		}
		return rates, nil
	})
	panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Pages(page)
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{panel}
	}))
	staff := client.Create(factories.User.State(factories.Staff))
	browser := client.ActingAs(&staff)
	const list = "/admin/shipping-rates?table[sort]=-price"
	first := browser.Get(list).AssertOK()
	halogentest.ReadFormPage(t, first)
	first.AssertProp("table.records.total", 4).
		AssertProp("table.records.data.0.service", "Courier").
		AssertProp("table.records.data.1.service", "Express")
	second := browser.Get(list + "&table[page]=2").AssertOK()
	halogentest.ReadFormPage(t, second)
	second.AssertProp("table.records.data.0.service", "Priority").
		AssertProp("table.records.data.1.service", "Ground")

	cheapest := browser.Get("/admin/shipping-rates").AssertOK()
	halogentest.ReadFormPage(t, cheapest)
	cheapest.AssertProp("table.records.data.0.service", "Ground")
}

//#endregion test-and-deploy/test-resources/tables-3
