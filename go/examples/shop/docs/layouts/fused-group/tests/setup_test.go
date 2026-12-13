// Package tests holds the test of the Go edition's page "FusedGroup"
// (docs/go/layouts/fused-group.md).
package tests

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/docs/layouts/fused-group/admin"
	"shop/policies"
)

// withAddresses serves the page's customers, whose addresses fuse their
// postal code and city, in Shop's panel.
var withAddresses = laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
	panel := halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).Resources(admin.Customers())
	options.Packages = []laravel.Package{react.New(), panel}
})
