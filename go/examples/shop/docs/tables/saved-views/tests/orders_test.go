// Package tests holds the saved view's test of the page "Tabs & Saved Views"
// (docs/tables/tabs-and-saved-views.md).
package tests

//#region tables/saved-views/views-test
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestTheListOpensWithTheDefaultView(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	browser := client.ActingAs(&staff).Client.WithoutRedirects()
	orders := halogentest.ResourceAt("/admin/orders")
	view := halogentest.View{Name: "To pack", Query: "tab=pending", IsDefault: true}

	orders.SaveView(t, browser.From("/admin/orders"), view).AssertFound()

	browser.Get("/admin/orders").AssertRedirect("/admin/orders?tab=pending")
}

//#endregion tables/saved-views/views-test
