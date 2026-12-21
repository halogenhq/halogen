// Package tests runs the TrashedFilter examples with the soft-deleting catalog.
package tests

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	trash "shop/docs/resources/soft-deletes/trashed-filter/admin"
	"shop/policies"
	"shop/tests"
)

// New boots Shop with the catalog that keeps deleted products.
func New(t testing.TB) *laraveltest.Client {
	panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		Resources(trash.Products(), admin.Categories())
	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{panel}
	}))
}
