package admin

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/react"

	"shop/database/factories"
	"shop/tests"
)

func TestAccountPages(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{react.New(), Panel()}
	}))
	client.Get("/admin/forgot-password").AssertOK()
	staff := client.Create(factories.User.State(factories.Staff))
	client.ActingAs(&staff).Get("/admin/profile").AssertOK()
}
