package samples

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/database/factories"
	filament "shop/docs/getting-started/coming-from-filament/admin"
	"shop/policies"
	"shop/tests"
)

func TestOnlyAdminsCanEditTheFeaturedFlag(t *testing.T) {
	panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Resources(filament.Products(), admin.Categories())
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{react.New(), panel}
	}))
	manager := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	const edit = "/admin/products/aria-wireless-headphones/edit"
	page := halogentest.ReadFormPage(t, client.ActingAs(&manager).Get(edit).AssertOK())
	if page.Field("name")["component"] != "TextInput" || page.Field("featured")["component"] != "Toggle" {
		t.Error("expected a text input for the name and a toggle for the featured flag")
	}
	reader := client.ActingAs(&staff)
	found := reader.Get("/admin/products?search=Aria").AssertOK()
	halogentest.ReadList(t, found).AssertCountTableRecords(1)
	found.AssertProp("records.data.0.name", "Aria Wireless Headphones")
	reader.Get(edit).AssertForbidden()
}
