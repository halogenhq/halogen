package tests

import (
	"testing"

	laravel "go.laravel.com"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	columns "shop/docs/tables/icon-column/admin"
	"shop/policies"
)

// withOverdueStatus serves Shop's panel with the orders table of the
// record color sample, which a test of your own table leaves out.
func withOverdueStatus(_ testing.TB, options *laravel.Options) {
	panel := admin.ContentLocales(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).
		DatabaseNotifications(admin.Notifications).
		Resources(admin.Orders().Table(columns.OverdueTable), admin.Customers(), admin.OrderItems(), admin.Products(), admin.Categories(), admin.Tags())
	options.Packages = []laravel.Package{panel}
}
