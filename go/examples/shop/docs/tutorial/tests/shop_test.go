// Package tests exercises the tutorial's panel in Shop.
package tests

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/react"

	"shop/docs/tutorial/admin"
	"shop/tests"
)

// New runs Shop with the tutorial's resources and dashboard.
func New(t testing.TB) *laraveltest.Client {
	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{react.New(), admin.Panel()}
	}))
}
