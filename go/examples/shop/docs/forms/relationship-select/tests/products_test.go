// Package tests holds the test of the Go edition's page "Relationship
// selects" (docs/go/forms/relationship-select.md).
package tests

//#region forms/relationship-select/16
import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	shop "shop/admin"
	"shop/database/factories"
	"shop/docs/forms/relationship-select/admin"
	"shop/policies"
	"shop/tests"
)

// withTagCreation serves Shop's panel with a product form that creates tags.
// A test of Shop's own panel leaves the option out of tests.New.
func withTagCreation(_ testing.TB, options *laravel.Options) {
	products := admin.Products().Form(admin.TagsForm)
	panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		Resources(products, shop.Categories(), shop.Tags())
	options.Packages = []laravel.Package{panel}
}

func TestOnlyAdminsAddTagsFromAProduct(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withTagCreation))
	owner := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	openBox := map[string]any{"name": "Open box", "slug": "open-box"}

	client.ActingAs(&staff).
		PostJSON("/admin/products/fields/tags/option-form", openBox).
		AssertForbidden()
	client.ActingAs(&owner).WithoutRedirects().
		PostJSON("/admin/products/fields/tags/option-form", openBox).
		AssertFound()
	client.AssertDatabaseHas("tags", db.Values{"name": "Open box"})

	options := client.ActingAs(&staff).
		GetJSON("/admin/products/fields/tags/options?search=open").
		AssertOK().
		JSON[[]schema.SelectOption]()
	if len(options) != 1 || options[0].Label != "Open box" {
		t.Errorf("the search for open offers %v", options)
	}
}

//#endregion forms/relationship-select/16
