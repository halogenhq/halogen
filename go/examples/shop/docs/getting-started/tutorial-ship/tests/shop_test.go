// Package tests exercises the tutorial's panel in Shop.
package tests

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"shop/docs/getting-started/tutorial/admin"
	"shop/tests"
)

// New runs Shop with the tutorial's resources and dashboard.
func New(t testing.TB) *laraveltest.Client {
	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{admin.Panel()}
	}))
}
