package tests

import (
	"testing"

	laravel "go.laravel.com"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	columns "shop/docs/tables/progress-column/admin"
	"shop/policies"
)

// withCostColumn serves Shop's panel with the products table of the maximum's
// sample, which a test of your own table leaves out.
func withCostColumn(_ testing.TB, options *laravel.Options) {
	panel := admin.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).
		DatabaseNotifications(admin.Notifications).
		Resources(admin.Orders(), admin.Customers(), admin.OrderItems(), admin.Products().Table(columns.CostTable), admin.Categories(), admin.Tags())
	options.Packages = []laravel.Package{panel}
}
