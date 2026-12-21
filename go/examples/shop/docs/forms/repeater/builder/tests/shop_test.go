package tests

import (
	"testing"

	laravel "go.laravel.com"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	builder "shop/docs/forms/repeater/builder/admin"
	"shop/policies"
)

// withPageBuilder serves Shop's panel with the categories of the page's
// sample, whose page is a builder of blocks, which a test of your own panel
// leaves out.
func withPageBuilder(_ testing.TB, options *laravel.Options) {
	panel := admin.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).
		DatabaseNotifications(admin.Notifications).
		Resources(builder.Categories(), admin.Orders(), admin.Customers(), admin.OrderItems(), admin.Products(), admin.Tags())
	options.Packages = []laravel.Package{panel}
}
