// Package tests holds the test of the Go edition's page "Select"
// (docs/go/forms/select.md).
package tests

//#region forms/select/25
import (
	"net/url"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/database/factories"
	"shop/docs/forms/select/admin"
	"shop/policies"
	"shop/tests"
)

// withCountrySelect serves Shop's panel with the page's customers, whose
// country is one of five. A test of Shop's own panel leaves the option out
// of tests.New.
func withCountrySelect(_ testing.TB, options *laravel.Options) {
	panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Resources(admin.Customers())
	options.Packages = []laravel.Package{panel}
}

func TestAnUnshippedCountryIsRefused(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withCountrySelect))
	staff := client.Create(factories.User.State(factories.Staff))

	client.ActingAs(&staff).
		From("/admin/customers/create").
		Post("/admin/customers", url.Values{
			"name":    {"Ada Lovelace"},
			"email":   {"ada@example.com"},
			"country": {"Atlantis"},
		}).
		AssertRedirectBackWithErrors("country")
	client.AssertDatabaseMissing("customers", db.Values{"email": "ada@example.com"})
}

//#endregion forms/select/25
