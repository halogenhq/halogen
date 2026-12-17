package tests

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	shop "shop/admin"
	"shop/docs/layouts/section-and-fieldset/admin"
	"shop/policies"
)

// withStatusSection serves the page's orders, whose status saves on its own.
var withStatusSection = laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
	panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		DatabaseNotifications(shop.Notifications).
		Resources(admin.Orders().Form(admin.StatusForm), shop.Customers())
	options.Packages = []laravel.Package{panel}
})
