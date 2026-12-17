// Package tests runs the lens of the Go edition's page "Offer another view of
// a resource" (docs/go/resources/lenses.md).
package tests

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	lenses "shop/docs/resources/lenses/admin"
	"shop/policies"
	"shop/tests"
)

// New boots Shop with the catalog that lists the products to restock.
func New(t testing.TB) *laraveltest.Client {
	panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		Resources(lenses.Products(), admin.Categories())
	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{panel}
	}))
}
