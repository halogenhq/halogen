// Package tests publishes a draft of the page "Drafts & Publishing"
// (docs/resources/drafts-and-publishing.md).
package tests

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	drafts "shop/docs/resources/drafts-and-publishing/admin"
	"shop/policies"
	"shop/tests"
)

// New boots Shop with the catalog whose drafts a button publishes.
func New(t testing.TB) *laraveltest.Client {
	panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Resources(drafts.Products())
	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{panel}
	}))
}
