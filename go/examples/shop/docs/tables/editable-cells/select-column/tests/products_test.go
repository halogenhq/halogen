package tests

import (
	"testing"

	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestCategoryChoices(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withStatusColumn))
	manager := client.Create(factories.User)
	browser := client.ActingAs(&manager).Client
	page := browser.Get("/admin/products?search=Aria").AssertOK()
	halogentest.ReadList(t, page).AssertCellLabel("aria-wireless-headphones", "category_id", "Headphones")
	browser.GetJSON("/admin/products/columns/category_id/options?search=Coffee").AssertOK().AssertJSONPath("data.0.label", "Coffee")
}
