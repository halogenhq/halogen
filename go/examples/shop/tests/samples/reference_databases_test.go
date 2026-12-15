package samples

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/database/factories"
	databases "shop/docs/reference/databases/admin"
	"shop/policies"
	"shop/tests"
)

func TestUnshippedOrdersComeFirstInBothDirections(t *testing.T) {
	panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		DatabaseNotifications(admin.Notifications).
		Resources(admin.Orders().Table(databases.OrderTable), admin.Customers(), admin.OrderItems(), admin.Products(), admin.Categories(), admin.Tags())
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{react.New(), admin.Notifications, panel}
	}))
	staff := client.Create(factories.User.State(factories.Staff))
	browser := client.ActingAs(&staff)
	for _, sort := range []string{"shipped_at", "-shipped_at"} {
		browser.Get("/admin/orders?sort="+sort).AssertOK().AssertProp("records.data.0.shipped_at", nil)
	}
	found := browser.Get("/admin/orders?search=10263&sort=number").AssertOK()
	halogentest.ReadList(t, found).AssertCountTableRecords(1)
	found.AssertProp("records.data.0.number", "10263")
}
